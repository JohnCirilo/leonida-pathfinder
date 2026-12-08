use leonida_pathfinder::{Grid, Point};

fn main() {
    let mut grid = Grid::new(7, 5);
    for y in 0..4 { grid.set_blocked(Point::new(3, y), true).unwrap(); }
    let path = grid.find_path(Point::new(0, 0), Point::new(6, 0)).unwrap();
    match path {
        Some(points) => {
            println!("Route with {} waypoints:", points.len());
            for point in points { println!("  ({}, {})", point.x, point.y); }
        }
        None => println!("No route available"),
    }
}
