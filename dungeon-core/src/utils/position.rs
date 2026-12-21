use super::direction::Direction;

/// Position of a cell on the floor as (x, y).
pub type Position = (i32, i32);

/// The cell next to the position in the direction.
pub fn neighbour(position: Position, direction: Direction) -> Position {
    let (delta_x, delta_y) = direction.value();
    (
        position.0 + i32::from(delta_x),
        position.1 + i32::from(delta_y),
    )
}

/// Squared distance between two positions, enough to compare distances.
pub fn squared_distance(first: Position, second: Position) -> i32 {
    let delta_x = first.0 - second.0;
    let delta_y = first.1 - second.1;
    delta_x * delta_x + delta_y * delta_y
}

/// True if the positions share a side, diagonal cells are not next to each other.
pub fn is_next_to(first: Position, second: Position) -> bool {
    (first.0 - second.0).abs() + (first.1 - second.1).abs() == 1
}
