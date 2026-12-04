//! The scene being edited: current document, undo history, saved state.

use crate::commands::{Outcome, SceneCommand};
use crate::scene::SceneFile;

/// Most steps kept for undo.
pub const MAX_UNDO_STEPS: usize = 200;
/// Rough memory the history may hold. Each step keeps a whole scene, so a
/// large scene keeps fewer steps: about 40 at 1000 objects.
pub const MAX_UNDO_BYTES: usize = 128 * 1024 * 1024;
/// Estimate of what one object costs in memory (its component data as
/// parsed JSON), for the budget above.
const BYTES_PER_OBJECT: usize = 3 * 1024;

#[derive(Debug, Clone)]
struct Step {
    label: String,
    scene: SceneFile,
    /// Identifies the state `scene` holds.
    stamp: u64,
}

/// Applies transactions to a scene and remembers how to go back.
///
/// `revision` grows on every change of the document, including undo and
/// redo: a host compares it to know that what it shows is stale. Whether the
/// scene differs from the file is tracked apart, so that undoing back to the
/// saved state makes the scene clean again.
#[derive(Debug, Clone)]
pub struct SceneEditor {
    scene: SceneFile,
    revision: u64,
    stamp: u64,
    saved_stamp: u64,
    next_stamp: u64,
    undo: Vec<Step>,
    redo: Vec<Step>,
}

impl SceneEditor {
    pub fn new(scene: SceneFile) -> Self {
        Self {
            scene,
            revision: 0,
            stamp: 0,
            saved_stamp: 0,
            next_stamp: 1,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn scene(&self) -> &SceneFile {
        &self.scene
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// True when the scene differs from what was last saved or loaded.
    pub fn is_modified(&self) -> bool {
        self.stamp != self.saved_stamp
    }

    /// Call after the scene was written to disk.
    pub fn mark_saved(&mut self) {
        self.saved_stamp = self.stamp;
    }

    /// Replaces the document with the form Save wrote: asset references by
    /// identifier, the newest format (ADR 0007). Not an undo step: the
    /// scene is clean afterwards, and the earlier steps keep their form,
    /// which stays valid.
    pub fn replace_saved(&mut self, scene: SceneFile) {
        if scene != self.scene {
            self.scene = scene;
            self.stamp = self.next_stamp;
            self.next_stamp += 1;
            self.revision += 1;
        }
        self.saved_stamp = self.stamp;
    }

    /// Applies a change that follows something outside the document, an
    /// asset renamed on disk, to the scene and to every step of its history:
    /// undo never brings back a path that no longer exists. The scene then
    /// differs from its file until the next save. Returns whether anything
    /// changed.
    pub fn rewrite(&mut self, change: impl Fn(&mut SceneFile) -> bool) -> bool {
        let mut changed = change(&mut self.scene);
        for step in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            changed |= change(&mut step.scene);
        }
        if changed {
            self.stamp = self.next_stamp;
            self.next_stamp += 1;
            self.revision += 1;
            // No state of the history matches the file any more.
            self.saved_stamp = u64::MAX;
        }
        changed
    }

    /// Label of the step undo would revert.
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|step| step.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|step| step.label.as_str())
    }

    /// Runs a group of commands as one undoable step. On error nothing changes.
    /// A transaction that leaves the scene as it was is not recorded.
    pub fn transact(&mut self, label: &str, commands: &[SceneCommand]) -> Result<Outcome, String> {
        let (scene, outcome) = self.scene.transact(commands)?;
        if scene == self.scene {
            return Ok(outcome);
        }
        let before = std::mem::replace(&mut self.scene, scene);
        self.undo.push(Step {
            label: label.to_owned(),
            scene: before,
            stamp: self.stamp,
        });
        self.redo.clear();
        self.stamp = self.next_stamp;
        self.next_stamp += 1;
        self.revision += 1;
        self.trim();
        Ok(outcome)
    }

    /// Returns the label of the step that was undone.
    pub fn undo(&mut self) -> Option<String> {
        let step = self.undo.pop()?;
        let label = step.label.clone();
        let current = std::mem::replace(&mut self.scene, step.scene);
        self.redo.push(Step {
            label: step.label,
            scene: current,
            stamp: self.stamp,
        });
        self.stamp = step.stamp;
        self.revision += 1;
        Some(label)
    }

    pub fn redo(&mut self) -> Option<String> {
        let step = self.redo.pop()?;
        let label = step.label.clone();
        let current = std::mem::replace(&mut self.scene, step.scene);
        self.undo.push(Step {
            label: step.label,
            scene: current,
            stamp: self.stamp,
        });
        self.stamp = step.stamp;
        self.revision += 1;
        Some(label)
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    /// Drops the oldest steps beyond the count and memory budgets.
    fn trim(&mut self) {
        let cost = |step: &Step| step.scene.objects.len().max(1) * BYTES_PER_OBJECT;
        let mut drop = self.undo.len().saturating_sub(MAX_UNDO_STEPS);
        let mut total: usize = self.undo[drop..].iter().map(cost).sum();
        // Always keep the latest step, whatever it weighs.
        while drop + 1 < self.undo.len() && total > MAX_UNDO_BYTES {
            total -= cost(&self.undo[drop]);
            drop += 1;
        }
        self.undo.drain(..drop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Uuid;
    use crate::scene::SceneObject;

    fn rename(id: Uuid, name: &str) -> SceneCommand {
        SceneCommand::Rename {
            id,
            name: name.into(),
        }
    }

    fn editor() -> (SceneEditor, Uuid) {
        let mut scene = SceneFile::new("Test");
        let object = SceneObject::new("Crate");
        let id = object.id;
        scene.objects.push(object);
        (SceneEditor::new(scene), id)
    }

    #[test]
    fn undo_and_redo_give_back_equal_documents() {
        let (mut editor, id) = editor();
        let original = editor.scene().clone();
        editor.transact("Rename", &[rename(id, "Box")]).unwrap();
        let renamed = editor.scene().clone();
        assert_eq!(editor.revision(), 1);
        assert_eq!(editor.undo_label(), Some("Rename"));

        assert_eq!(editor.undo().as_deref(), Some("Rename"));
        assert_eq!(editor.scene(), &original);
        assert_eq!(editor.revision(), 2, "undo is a change the host must see");
        assert_eq!(editor.redo_label(), Some("Rename"));

        assert_eq!(editor.redo().as_deref(), Some("Rename"));
        assert_eq!(editor.scene(), &renamed);
        assert_eq!(editor.undo(), Some("Rename".into()));
        assert_eq!(editor.undo(), None);
    }

    #[test]
    fn a_failed_transaction_changes_nothing() {
        let (mut editor, id) = editor();
        let before = editor.scene().clone();
        let error = editor
            .transact(
                "Bad",
                &[rename(id, "Fine"), rename(Uuid::new_v4(), "Ghost")],
            )
            .unwrap_err();
        assert!(error.contains("does not exist"), "{error}");
        assert_eq!(editor.scene(), &before);
        assert_eq!(editor.revision(), 0);
        assert_eq!(editor.undo_depth(), 0);
        assert!(!editor.is_modified());
    }

    #[test]
    fn a_new_change_clears_redo() {
        let (mut editor, id) = editor();
        editor.transact("A", &[rename(id, "A")]).unwrap();
        editor.undo();
        editor.transact("B", &[rename(id, "B")]).unwrap();
        assert_eq!(editor.redo_label(), None);
        assert_eq!(editor.redo(), None);
    }

    #[test]
    fn modified_follows_the_saved_state_through_undo() {
        let (mut editor, id) = editor();
        assert!(!editor.is_modified());
        editor.transact("A", &[rename(id, "A")]).unwrap();
        assert!(editor.is_modified());
        editor.mark_saved();
        assert!(!editor.is_modified());
        editor.transact("B", &[rename(id, "B")]).unwrap();
        assert!(editor.is_modified());
        editor.undo();
        assert!(!editor.is_modified(), "back to the saved state");
        editor.undo();
        assert!(editor.is_modified(), "older than the saved state");
        editor.redo();
        assert!(!editor.is_modified());
    }

    #[test]
    fn a_change_that_changes_nothing_is_not_recorded() {
        let (mut editor, id) = editor();
        editor.transact("Same", &[rename(id, "Crate")]).unwrap();
        assert_eq!(editor.undo_depth(), 0);
        assert_eq!(editor.revision(), 0);
        assert!(!editor.is_modified());
    }

    #[test]
    fn history_is_bounded() {
        let (mut editor, id) = editor();
        for index in 0..MAX_UNDO_STEPS + 50 {
            editor
                .transact("Rename", &[rename(id, &format!("Name {index}"))])
                .unwrap();
        }
        assert_eq!(editor.undo_depth(), MAX_UNDO_STEPS);
    }

    #[test]
    fn a_large_scene_keeps_fewer_steps_but_always_the_last_one() {
        let mut scene = SceneFile::new("Big");
        for index in 0..2000 {
            scene
                .objects
                .push(SceneObject::new(format!("Object {index}")));
        }
        let id = scene.objects[0].id;
        let mut editor = SceneEditor::new(scene);
        for index in 0..60 {
            editor
                .transact("Rename", &[rename(id, &format!("Name {index}"))])
                .unwrap();
        }
        let kept = editor.undo_depth();
        assert!(
            kept >= 1 && kept * 2000 * 3 * 1024 <= MAX_UNDO_BYTES,
            "{kept} steps"
        );
        assert!(editor.undo().is_some());
    }

    #[test]
    fn a_rewrite_reaches_the_whole_history_and_leaves_the_scene_to_save() {
        let mut editor = SceneEditor::new(SceneFile::new("Main"));
        editor.mark_saved();
        let add = |name: &str| SceneCommand::CreateObject {
            id: None,
            name: name.into(),
            parent: None,
            components: Default::default(),
        };
        editor.transact("A", &[add("old")]).unwrap();
        editor.transact("B", &[add("other")]).unwrap();
        let revision = editor.revision();
        let renamed = editor.rewrite(|scene| {
            let mut changed = false;
            for object in scene.objects.iter_mut().filter(|o| o.name == "old") {
                object.name = "new".into();
                changed = true;
            }
            changed
        });
        assert!(renamed && editor.is_modified() && editor.revision() > revision);
        editor.undo();
        assert_eq!(
            editor
                .scene()
                .objects
                .iter()
                .map(|o| o.name.as_str())
                .collect::<Vec<_>>(),
            ["new"]
        );
        editor.undo();
        assert!(
            editor.is_modified(),
            "no state of the history matches the file any more"
        );
        editor.redo();
        editor.redo();
        assert!(!editor.rewrite(|_| false));
    }
}
