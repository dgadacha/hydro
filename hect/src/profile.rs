//! Versioned conformance profiles: `hect/spec/profiles/<id>.json`.
//!
//! A profile lists what it requires, whatever the engine can do today. A
//! requirement without an executable test is reported NOT_IMPLEMENTED.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Requirement {
    Mandatory,
    Optional,
    /// Out of scope for this profile; listed so that the exclusion is visible.
    Excluded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub suite: String,
    pub title: String,
    pub requirement: Requirement,
    /// Why it is optional or excluded, or what is missing for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,
    pub id: String,
    pub version: String,
    /// `frozen`: requirements may not change without a new version.
    /// `draft`: still being written; never used to qualify.
    pub state: String,
    pub frozen_on: Option<String>,
    pub description: String,
    #[serde(default)]
    pub includes: Vec<String>,
    pub tests: Vec<Entry>,
}

/// A profile with the entries of the profiles it includes, first come first kept.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub profile: Profile,
    /// `(profile id, version)` of the profile and everything it includes.
    pub chain: Vec<(String, String)>,
    pub entries: Vec<Entry>,
}

fn is_test_id(id: &str) -> bool {
    let mut parts = id.split('-');
    parts.next() == Some("HECT")
        && id.len() <= 40
        && id
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
        && id
            .rsplit('-')
            .next()
            .is_some_and(|n| n.len() == 3 && n.chars().all(|c| c.is_ascii_digit()))
}

fn read(dir: &Path, id: &str) -> Result<Profile, String> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!("invalid profile name: {id:?}"));
    }
    let path = dir.join(format!("{id}.json"));
    let text = std::fs::read_to_string(&path).map_err(|error| {
        format!(
            "unknown profile {id}: cannot read {}: {error}",
            path.display()
        )
    })?;
    let profile: Profile = serde_json::from_str(&text)
        .map_err(|error| format!("invalid profile {}: {error}", path.display()))?;
    if profile.schema_version != 1 {
        return Err(format!(
            "{}: schemaVersion {} is not supported",
            path.display(),
            profile.schema_version
        ));
    }
    if profile.id != id {
        return Err(format!("{}: its id is {:?}", path.display(), profile.id));
    }
    if !matches!(profile.state.as_str(), "frozen" | "draft") {
        return Err(format!("{}: state must be frozen or draft", path.display()));
    }
    if profile.state == "frozen" && profile.frozen_on.is_none() {
        return Err(format!(
            "{}: a frozen profile needs frozenOn",
            path.display()
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for entry in &profile.tests {
        if !is_test_id(&entry.id) {
            return Err(format!(
                "{}: invalid test id {:?}",
                path.display(),
                entry.id
            ));
        }
        if !seen.insert(entry.id.clone()) {
            return Err(format!("{}: {} is listed twice", path.display(), entry.id));
        }
        if entry.requirement != Requirement::Mandatory && entry.note.is_none() {
            return Err(format!(
                "{}: {} is not mandatory and needs a note saying why",
                path.display(),
                entry.id
            ));
        }
    }
    Ok(profile)
}

pub fn load(dir: &Path, id: &str) -> Result<Resolved, String> {
    let profile = read(dir, id)?;
    let mut chain = Vec::new();
    let mut entries: Vec<Entry> = Vec::new();
    let mut stack = vec![id.to_owned()];
    collect(dir, &profile, &mut stack, &mut chain, &mut entries)?;
    Ok(Resolved {
        profile,
        chain,
        entries,
    })
}

fn collect(
    dir: &Path,
    profile: &Profile,
    stack: &mut Vec<String>,
    chain: &mut Vec<(String, String)>,
    entries: &mut Vec<Entry>,
) -> Result<(), String> {
    chain.push((profile.id.clone(), profile.version.clone()));
    for entry in &profile.tests {
        if !entries.iter().any(|known| known.id == entry.id) {
            entries.push(entry.clone());
        }
    }
    for included in &profile.includes {
        if stack.contains(included) {
            return Err(format!(
                "profile {} includes itself through {included}",
                stack[0]
            ));
        }
        let inner = read(dir, included)?;
        stack.push(included.clone());
        collect(dir, &inner, stack, chain, entries)?;
        stack.pop();
    }
    Ok(())
}
