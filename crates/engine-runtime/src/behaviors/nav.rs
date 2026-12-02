//! Navigation on a flat level: a grid of the ground, cells blocked where a
//! wall stands at the height of a character, and paths found around them.
//!
//! The grid is built from the solid colliders of the world, at the height
//! of the characters that navigate, and built again when a solid thing
//! moves or is switched on or off (a door that opens), at most four times a
//! second. Characters themselves and moving bodies are not obstacles.
//!
//! One floor only: stairs, ramps and floors above one another are not
//! known. A character that has no path walks straight, as before.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use bevy::prelude::*;

/// Size of a cell, in meters.
pub const CELL: f32 = 0.25;
/// Room kept around walls, in meters: about the radius of a character.
pub const CLEARANCE: f32 = 0.4;
/// Most cells a grid may have; a bigger level gets bigger cells.
const MAX_CELLS: usize = 1_000_000;
/// Most cells a search may look at before giving up.
const MAX_EXPANSIONS: usize = 200_000;

/// The ground, cut into square cells, each free or blocked.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    /// The corner of cell (0, 0), on X and Z.
    pub origin: Vec2,
    pub cell: f32,
    pub width: usize,
    pub depth: usize,
    blocked: Vec<bool>,
}

impl Grid {
    /// A free grid covering `min`..`max` on X and Z.
    pub fn new(min: Vec2, max: Vec2) -> Self {
        let size = (max - min).max(Vec2::splat(CELL));
        let mut cell = CELL;
        while ((size.x / cell).ceil() * (size.y / cell).ceil()) as usize > MAX_CELLS {
            cell *= 2.0;
        }
        let width = (size.x / cell).ceil() as usize + 1;
        let depth = (size.y / cell).ceil() as usize + 1;
        Self {
            origin: min,
            cell,
            width,
            depth,
            blocked: vec![false; width * depth],
        }
    }

    /// The cell that holds a point, if it is on the grid.
    pub fn cell_of(&self, point: Vec2) -> Option<(usize, usize)> {
        let at = (point - self.origin) / self.cell;
        if at.x < 0.0 || at.y < 0.0 {
            return None;
        }
        let (x, z) = (at.x as usize, at.y as usize);
        (x < self.width && z < self.depth).then_some((x, z))
    }

    /// The middle of a cell.
    pub fn center(&self, (x, z): (usize, usize)) -> Vec2 {
        self.origin + (Vec2::new(x as f32, z as f32) + 0.5) * self.cell
    }

    pub fn is_blocked(&self, (x, z): (usize, usize)) -> bool {
        self.blocked[z * self.width + x]
    }

    pub fn set_blocked(&mut self, (x, z): (usize, usize), blocked: bool) {
        self.blocked[z * self.width + x] = blocked;
    }

    /// The cells whose middle is within `min`..`max`.
    pub fn cells_within(&self, min: Vec2, max: Vec2) -> impl Iterator<Item = (usize, usize)> {
        let low = ((min - self.origin) / self.cell - 0.5)
            .ceil()
            .max(Vec2::ZERO);
        let high = ((max - self.origin) / self.cell - 0.5).floor();
        let (x0, z0) = (low.x as usize, low.y as usize);
        let x1 = (high.x.max(-1.0) as isize).min(self.width as isize - 1);
        let z1 = (high.y.max(-1.0) as isize).min(self.depth as isize - 1);
        (z0 as isize..=z1)
            .flat_map(move |z| (x0 as isize..=x1).map(move |x| (x as usize, z as usize)))
    }

    /// The free cell nearest to `cell`, within `reach` cells.
    fn nearest_free(&self, cell: (usize, usize), reach: usize) -> Option<(usize, usize)> {
        if !self.is_blocked(cell) {
            return Some(cell);
        }
        let mut best: Option<((usize, usize), usize)> = None;
        for dz in -(reach as isize)..=reach as isize {
            for dx in -(reach as isize)..=reach as isize {
                let (x, z) = (cell.0 as isize + dx, cell.1 as isize + dz);
                if x < 0 || z < 0 || x >= self.width as isize || z >= self.depth as isize {
                    continue;
                }
                let here = (x as usize, z as usize);
                let distance = (dx * dx + dz * dz) as usize;
                if !self.is_blocked(here) && best.is_none_or(|(_, d)| distance < d) {
                    best = Some((here, distance));
                }
            }
        }
        best.map(|(cell, _)| cell)
    }

    /// Nothing blocked on the straight line from `a` to `b`.
    pub fn clear_line(&self, a: Vec2, b: Vec2) -> bool {
        let steps = ((b - a).length() / (self.cell * 0.5)).ceil().max(1.0) as usize;
        (0..=steps).all(|step| {
            let point = a.lerp(b, step as f32 / steps as f32);
            self.cell_of(point)
                .is_none_or(|cell| !self.is_blocked(cell))
        })
    }

    /// A path from `from` to `to` around blocked cells, as points to walk
    /// through, `to` last; `None` when there is none. A blocked start or end
    /// (pressed against a wall) uses the nearest free cell.
    pub fn path(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        let start = self.nearest_free(self.cell_of(from)?, 4)?;
        let goal = self.nearest_free(self.cell_of(to)?, 8)?;
        if self.clear_line(from, to) {
            return Some(vec![to]);
        }
        let cells = self.search(start, goal)?;
        // Only the turns: from each point, the farthest one in plain view.
        let points: Vec<Vec2> = cells.iter().map(|cell| self.center(*cell)).collect();
        let mut path = Vec::new();
        let mut here = from;
        let mut index = 0;
        while index < points.len() {
            let mut next = index;
            while next + 1 < points.len() && self.clear_line(here, points[next + 1]) {
                next += 1;
            }
            here = points[next];
            path.push(here);
            index = next + 1;
        }
        if let Some(last) = path.last_mut()
            && self.clear_line(*last, to)
        {
            *last = to;
        }
        Some(path)
    }

    /// A* over the cells, eight directions, no corner cut.
    fn search(&self, start: (usize, usize), goal: (usize, usize)) -> Option<Vec<(usize, usize)>> {
        #[derive(PartialEq)]
        struct Open(f32, (usize, usize));
        impl Eq for Open {}
        impl Ord for Open {
            fn cmp(&self, other: &Self) -> Ordering {
                other.0.total_cmp(&self.0)
            }
        }
        impl PartialOrd for Open {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        let guess = |(x, z): (usize, usize)| {
            let (dx, dz) = (
                (x as f32 - goal.0 as f32).abs(),
                (z as f32 - goal.1 as f32).abs(),
            );
            dx.max(dz) + (std::f32::consts::SQRT_2 - 1.0) * dx.min(dz)
        };
        let mut open = BinaryHeap::from([Open(guess(start), start)]);
        let mut cost: HashMap<(usize, usize), f32> = HashMap::from([(start, 0.0)]);
        let mut came: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
        let mut expanded = 0;
        while let Some(Open(_, cell)) = open.pop() {
            if cell == goal {
                let mut path = vec![cell];
                let mut at = cell;
                while let Some(previous) = came.get(&at) {
                    at = *previous;
                    path.push(at);
                }
                path.reverse();
                return Some(path);
            }
            expanded += 1;
            if expanded > MAX_EXPANSIONS {
                return None;
            }
            let here = cost[&cell];
            for (dx, dz) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let (x, z) = (cell.0 as isize + dx, cell.1 as isize + dz);
                if x < 0 || z < 0 || x >= self.width as isize || z >= self.depth as isize {
                    continue;
                }
                let next = (x as usize, z as usize);
                if self.is_blocked(next) {
                    continue;
                }
                // A diagonal only between two free cells: no corner cut.
                if dx != 0
                    && dz != 0
                    && (self.is_blocked((x as usize, cell.1))
                        || self.is_blocked((cell.0, z as usize)))
                {
                    continue;
                }
                let step = if dx != 0 && dz != 0 {
                    std::f32::consts::SQRT_2
                } else {
                    1.0
                };
                let through = here + step;
                if cost.get(&next).is_none_or(|known| through < *known) {
                    cost.insert(next, through);
                    came.insert(next, cell);
                    open.push(Open(through + guess(next), next));
                }
            }
        }
        None
    }
}

/// The grid of the level, built again when what blocks the way changes.
#[derive(Resource, Debug, Default)]
pub struct NavGrid {
    pub grid: Option<Grid>,
    /// Grows at each build: paths found on an older grid are found again.
    pub version: u64,
    /// Something solid moved or was switched on or off since the last build.
    dirty: bool,
    /// Seconds since the last build.
    since: f32,
}

/// Seconds between two builds, at least, while things keep changing.
const REBUILD_EVERY: f32 = 0.25;

pub struct NavPlugin;

impl Plugin for NavPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NavGrid>().add_systems(
            FixedUpdate,
            (notice_changes, build_grid)
                .chain()
                .before(super::follow::FollowSet),
        );
    }
}

/// A solid thing moved (a door), appeared, or was switched on or off.
#[allow(clippy::type_complexity)]
fn notice_changes(
    mut nav: ResMut<NavGrid>,
    moved: Query<
        Entity,
        (
            With<bevy_rapier3d::prelude::Collider>,
            Without<super::motor::CharacterMotor>,
            Or<(
                Changed<GlobalTransform>,
                Added<bevy_rapier3d::prelude::Collider>,
                Added<bevy_rapier3d::prelude::ColliderDisabled>,
            )>,
        ),
    >,
    mut enabled: RemovedComponents<bevy_rapier3d::prelude::ColliderDisabled>,
    characters: Query<(), With<super::motor::CharacterMotor>>,
    parents: Query<&ChildOf>,
) {
    // What a character carries (a zombie's bite) moves with it: not a wall.
    let carried = |entity: Entity| {
        std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent))
            .any(|e| characters.contains(e))
    };
    if moved.iter().any(|entity| !carried(entity)) || enabled.read().next().is_some() {
        nav.dirty = true;
    }
}

/// Builds the grid at the height of the characters that navigate: cells
/// where a solid collider comes within `CLEARANCE` of a point at the knees
/// or at the head of a character are blocked.
#[allow(clippy::type_complexity)]
fn build_grid(
    time: Res<Time>,
    mut nav: ResMut<NavGrid>,
    context: bevy_rapier3d::prelude::ReadRapierContext,
    walkers: Query<(&Transform, &super::follow::FollowTarget)>,
    characters: Query<(), With<super::motor::CharacterMotor>>,
    parents: Query<&ChildOf>,
) {
    use bevy_rapier3d::parry::math::Vector;
    use bevy_rapier3d::rapier::prelude::RigidBodyType;

    nav.since += time.delta_secs();
    let navigating: Vec<Vec3> = walkers
        .iter()
        .filter(|(_, follow)| follow.navigate)
        .map(|(place, _)| place.translation)
        .collect();
    if navigating.is_empty() || !(nav.dirty || nav.grid.is_none()) || nav.since < REBUILD_EVERY {
        return;
    }
    let Ok(context) = context.single() else {
        return;
    };
    // The centers of the characters: the grid is for their floor.
    let middle = navigating.iter().map(|p| p.y).sum::<f32>() / navigating.len() as f32;
    let heights = [middle - 0.3, middle + 0.4];
    let (low, high) = (heights[0] - CLEARANCE, heights[1] + CLEARANCE);

    // The solid colliders that stand at that height.
    let mut solids = Vec::new();
    for (handle, collider) in context.colliders.colliders.iter() {
        if collider.is_sensor() || !collider.is_enabled() {
            continue;
        }
        let moving = collider
            .parent()
            .and_then(|body| context.rigidbody_set.bodies.get(body))
            .is_some_and(|body| body.body_type() == RigidBodyType::Dynamic);
        if moving {
            continue;
        }
        // Characters are not walls: theirs or a child's collider.
        if let Some(entity) = context.colliders.collider_entity(handle)
            && std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent))
                .any(|e| characters.contains(e))
        {
            continue;
        }
        let aabb = collider.compute_aabb();
        if aabb.maxs.y < low || aabb.mins.y > high {
            continue;
        }
        solids.push((collider, aabb));
    }

    // The grid covers the walls and the characters, with room around.
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for (_, aabb) in &solids {
        min = min.min(Vec2::new(aabb.mins.x, aabb.mins.z));
        max = max.max(Vec2::new(aabb.maxs.x, aabb.maxs.z));
    }
    for place in &navigating {
        min = min.min(place.xz());
        max = max.max(place.xz());
    }
    let margin = Vec2::splat(4.0);
    let mut grid = Grid::new(min - margin, max + margin);
    for (collider, aabb) in &solids {
        let reach = Vec2::splat(CLEARANCE);
        let cells: Vec<(usize, usize)> = grid
            .cells_within(
                Vec2::new(aabb.mins.x, aabb.mins.z) - reach,
                Vec2::new(aabb.maxs.x, aabb.maxs.z) + reach,
            )
            .collect();
        for cell in cells {
            let at = grid.center(cell);
            let blocked = heights.iter().any(|y| {
                collider.shape().distance_to_point(
                    collider.position(),
                    Vector::new(at.x, *y, at.y),
                    true,
                ) <= CLEARANCE
            });
            if blocked {
                grid.set_blocked(cell, true);
            }
        }
    }
    nav.grid = Some(grid);
    nav.version += 1;
    nav.dirty = false;
    nav.since = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 10 x 10 m room with a wall across at z = 5, from x = 0 to 8: the way
    /// round is by x = 9.
    fn room() -> Grid {
        let mut grid = Grid::new(Vec2::ZERO, Vec2::splat(10.0));
        let cells: Vec<_> = grid
            .cells_within(Vec2::new(0.0, 4.8), Vec2::new(8.0, 5.2))
            .collect();
        for cell in cells {
            grid.set_blocked(cell, true);
        }
        grid
    }

    #[test]
    fn a_free_line_is_walked_straight() {
        let grid = room();
        assert_eq!(
            grid.path(Vec2::new(2.0, 1.0), Vec2::new(7.0, 3.0)),
            Some(vec![Vec2::new(7.0, 3.0)])
        );
    }

    #[test]
    fn a_wall_is_walked_around_by_its_end() {
        let grid = room();
        let (from, to) = (Vec2::new(2.0, 2.0), Vec2::new(2.0, 8.0));
        let path = grid.path(from, to).unwrap();
        assert_eq!(*path.last().unwrap(), to);
        // Every leg is in plain view, and the path passes the end of the wall.
        let mut here = from;
        for point in &path {
            assert!(
                grid.clear_line(here, *point),
                "{here} to {point} crosses the wall"
            );
            here = *point;
        }
        assert!(path.iter().any(|p| p.x > 8.0), "{path:?}");
        assert!(path.len() <= 3, "only the turns: {path:?}");
    }

    #[test]
    fn no_way_through_a_closed_wall() {
        let mut grid = room();
        let cells: Vec<_> = grid
            .cells_within(Vec2::new(8.0, 4.8), Vec2::new(11.0, 5.2))
            .collect();
        for cell in cells {
            grid.set_blocked(cell, true);
        }
        assert_eq!(grid.path(Vec2::new(2.0, 2.0), Vec2::new(2.0, 8.0)), None);
        // Opened again (a door), the way is back.
        let cells: Vec<_> = grid
            .cells_within(Vec2::new(8.5, 4.8), Vec2::new(11.0, 5.2))
            .collect();
        for cell in cells {
            grid.set_blocked(cell, false);
        }
        assert!(
            grid.path(Vec2::new(2.0, 2.0), Vec2::new(2.0, 8.0))
                .is_some()
        );
    }

    #[test]
    fn a_start_against_a_wall_uses_the_nearest_free_cell() {
        let grid = room();
        // On the wall itself: still a path.
        assert!(
            grid.path(Vec2::new(4.0, 5.0), Vec2::new(4.0, 8.0))
                .is_some()
        );
        assert_eq!(
            grid.path(Vec2::new(-5.0, 0.0), Vec2::new(4.0, 8.0)),
            None,
            "off the grid"
        );
    }

    #[test]
    fn a_huge_level_gets_bigger_cells() {
        let grid = Grid::new(Vec2::ZERO, Vec2::splat(1000.0));
        assert!(grid.cell > CELL);
        assert!(grid.width * grid.depth <= MAX_CELLS + 2 * grid.width + 1);
    }
}
