# Leonida Pathfinder

A small, deterministic **A\*** navigation library for grid-based open-world and top-down game prototypes. It routes around obstacles, rejects blocked or out-of-bounds endpoints, and returns `None` when no route exists.

## Features

- Orthogonal A\* pathfinding with Manhattan costs
- Dynamic blocked cells
- Deterministic tie-breaking
- Input validation and unreachable-route handling
- Unit tests and a runnable example
- No external crates or game-engine dependency

## Run the example

```sh
cargo run --example demo
```

## Test

```sh
cargo test
```

## Library sketch

```rust
use leonida_pathfinder::{Grid, Point};

let mut grid = Grid::new(20, 20);
grid.set_blocked(Point::new(5, 5), true)?;
let route = grid.find_path(Point::new(0, 0), Point::new(10, 10))?;
# Ok::<(), leonida_pathfinder::NavigationError>(())
```

This is an independent game-development utility inspired by open-world navigation problems. It is not affiliated with or endorsed by Rockstar Games.

## License

MIT
