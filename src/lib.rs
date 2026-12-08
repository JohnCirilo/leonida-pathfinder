use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self { Self { x, y } }
    fn manhattan(self, other: Self) -> u32 { self.x.abs_diff(other.x) + self.y.abs_diff(other.y) }
}

#[derive(Debug)]
pub struct Grid {
    width: u32,
    height: u32,
    blocked: HashSet<Point>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum NavigationError {
    OutOfBounds(Point),
    Blocked(Point),
    SameCell(Point),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Node {
    cost: u32,
    point: Point,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost).then_with(|| other.point.cmp(&self.point))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

impl Grid {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, blocked: HashSet::new() }
    }

    pub fn set_blocked(&mut self, point: Point, blocked: bool) -> Result<(), NavigationError> {
        self.validate(point)?;
        if blocked { self.blocked.insert(point); } else { self.blocked.remove(&point); }
        Ok(())
    }

    pub fn find_path(&self, start: Point, goal: Point) -> Result<Option<Vec<Point>>, NavigationError> {
        self.validate(start)?;
        self.validate(goal)?;
        if self.blocked.contains(&start) { return Err(NavigationError::Blocked(start)); }
        if self.blocked.contains(&goal) { return Err(NavigationError::Blocked(goal)); }
        if start == goal { return Ok(Some(vec![start])); }

        let mut frontier = BinaryHeap::new();
        let mut came_from = HashMap::new();
        let mut cost_so_far = HashMap::new();
        frontier.push(Node { cost: start.manhattan(goal), point: start });
        came_from.insert(start, None);
        cost_so_far.insert(start, 0);

        while let Some(Node { point: current, .. }) = frontier.pop() {
            if current == goal {
                let mut path = vec![current];
                let mut cursor = current;
                while let Some(Some(previous)) = came_from.get(&cursor).copied() {
                    path.push(previous);
                    cursor = previous;
                }
                path.reverse();
                return Ok(Some(path));
            }
            let current_cost = cost_so_far[&current];
            for next in self.neighbors(current) {
                let new_cost = current_cost + 1;
                if new_cost < *cost_so_far.get(&next).unwrap_or(&u32::MAX) {
                    cost_so_far.insert(next, new_cost);
                    came_from.insert(next, Some(current));
                    frontier.push(Node { cost: new_cost + next.manhattan(goal), point: next });
                }
            }
        }
        Ok(None)
    }

    fn validate(&self, point: Point) -> Result<(), NavigationError> {
        if point.x < 0 || point.y < 0 || point.x >= self.width as i32 || point.y >= self.height as i32 {
            Err(NavigationError::OutOfBounds(point))
        } else { Ok(()) }
    }

    fn neighbors(&self, point: Point) -> impl Iterator<Item = Point> + use<'_> {
        let candidates = [
            Point::new(point.x + 1, point.y), Point::new(point.x - 1, point.y),
            Point::new(point.x, point.y + 1), Point::new(point.x, point.y - 1),
        ];
        candidates.into_iter().filter(|candidate| {
            candidate.x >= 0 && candidate.y >= 0 && candidate.x < self.width as i32 && candidate.y < self.height as i32 && !self.blocked.contains(candidate)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_around_a_wall() {
        let mut grid = Grid::new(5, 5);
        for y in 0..4 { grid.set_blocked(Point::new(2, y), true).unwrap(); }
        let path = grid.find_path(Point::new(0, 0), Point::new(4, 0)).unwrap().unwrap();
        assert_eq!(path.first(), Some(&Point::new(0, 0)));
        assert_eq!(path.last(), Some(&Point::new(4, 0)));
        assert!(path.contains(&Point::new(2, 4)));
        assert_eq!(path.len(), 13);
    }

    #[test]
    fn reports_unreachable_goals() {
        let mut grid = Grid::new(3, 3);
        grid.set_blocked(Point::new(1, 0), true).unwrap();
        grid.set_blocked(Point::new(0, 1), true).unwrap();
        assert_eq!(grid.find_path(Point::new(0, 0), Point::new(2, 2)).unwrap(), None);
    }

    #[test]
    fn validates_cells() {
        let grid = Grid::new(2, 2);
        assert!(matches!(grid.find_path(Point::new(-1, 0), Point::new(1, 1)), Err(NavigationError::OutOfBounds(_))));
        assert_eq!(grid.find_path(Point::new(0, 0), Point::new(0, 0)).unwrap(), Some(vec![Point::new(0, 0)]));
    }
}
