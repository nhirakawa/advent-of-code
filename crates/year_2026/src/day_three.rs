use common::parse::griderator;
use itertools::Itertools;
use std::collections::HashSet;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let grid: Grid = griderator(input).collect();
    Ok(grid.axis_aligned_squares())
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let grid: Grid = griderator(input).collect();
    // Each square is counted 4 times - once per vertex
    // TODO(optimization) - represent a square as a normalized set of positions, and count unique sets
    Ok(grid.squares() / 4)
}

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
struct Position(i64, i64);

struct Grid {
    width: i64,
    height: i64,
    grid: HashSet<Position>,
}

/// A vector representing the Manhattan distance between 2 positions
///
/// ManhattanDistance.0 represents the distance in the x-axis
/// ManhattanDistance.1 represents the distance in the y-axis
#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
struct ManhattanDistance(i64, i64);

impl From<(i64, i64)> for Position {
    fn from((x, y): (i64, i64)) -> Self {
        Self(x, y)
    }
}

impl Grid {
    fn axis_aligned_squares(&self) -> usize {
        (0..self.height)
            .cartesian_product(0..self.width)
            .map(|(y, x)| Position(x, y))
            .filter(move |pos| self.grid.contains(pos))
            .flat_map(|position| std::iter::repeat(position).zip(self.top_right_corners(position)))
            .filter(|(top_left_corner, top_right_corner)| {
                self.is_square(*top_left_corner, *top_right_corner)
            })
            .map(|(top_left_corner, _)| top_left_corner)
            .count()
    }

    fn squares(&self) -> u64 {
        let mut count = 0;

        for top_left_corner in self.grid.iter() {
            for top_right_corner in self.grid.iter() {
                if top_left_corner == top_right_corner {
                    continue;
                }

                let distance = ManhattanDistance::between(*top_left_corner, *top_right_corner);

                let bottom_right_corner = distance.rotate_right().apply(*top_right_corner);
                let bottom_left_corner = distance
                    .rotate_right()
                    .rotate_right()
                    .apply(bottom_right_corner);

                if self.grid.contains(&bottom_right_corner)
                    && self.grid.contains(&bottom_left_corner)
                {
                    count += 1;
                }
            }
        }

        count
    }

    /// Given the top corners, returns true if a square can be formed (i.e. the bottom corners are present in the grid)
    fn is_square(&self, top_left_corner: Position, top_right_corner: Position) -> bool {
        let distance = top_right_corner.0 - top_left_corner.0;

        let bottom_left_corner = Position(top_left_corner.0, top_left_corner.1 + distance);
        let bottom_right_corner = Position(top_right_corner.0, top_right_corner.1 + distance);

        self.grid.contains(&top_left_corner)
            && self.grid.contains(&top_right_corner)
            && self.grid.contains(&bottom_left_corner)
            && self.grid.contains(&bottom_right_corner)
    }

    /// Returns an iterator of top right corners (positions that are strictly to the right of `top_left_corner`)
    fn top_right_corners(&self, top_left_corner: Position) -> impl Iterator<Item = Position> {
        let Position(x, y) = top_left_corner;

        ((x + 1)..self.width)
            .map(move |x| Position(x, y))
            .filter(move |&p| self.grid.contains(&p))
    }
}

impl FromIterator<((i64, i64), char)> for Grid {
    fn from_iter<I: IntoIterator<Item = ((i64, i64), char)>>(iter: I) -> Self {
        let mut width = 0;
        let mut height = 0;
        let mut grid = HashSet::new();

        for ((x, y), ch) in iter {
            width = width.max(x + 1);
            height = height.max(y + 1);

            if ch == '#' {
                grid.insert(Position(x, y));
            }
        }

        Self {
            width,
            height,
            grid,
        }
    }
}

impl ManhattanDistance {
    /// Determines the Manhattan distance from first to second
    fn between(first: Position, second: Position) -> ManhattanDistance {
        let x = second.0 - first.0;
        let y = second.1 - first.1;
        ManhattanDistance(x, y)
    }

    /// Rotates the vector 90° clockwise (with y increasing downward, as in the grid)
    fn rotate_right(&self) -> ManhattanDistance {
        ManhattanDistance(-self.1, self.0)
    }

    fn apply(&self, position: Position) -> Position {
        Position(position.0 + self.0, position.1 + self.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::parse::griderator;
    use indoc::indoc;

    #[test]
    fn test_grid_from_iter() {
        let input = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        let grid: Grid = griderator(input).collect();

        assert_eq!(grid.width, 5);
        assert_eq!(grid.height, 5);
        assert_eq!(
            grid.grid,
            HashSet::from([
                Position(0, 0),
                Position(4, 0),
                Position(0, 4),
                Position(4, 4),
            ])
        );
    }

    fn top_right_corners_grid() -> Grid {
        let input = indoc! {"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        "};
        griderator(input).collect()
    }

    #[test]
    fn test_top_right_corners_single() {
        let grid = top_right_corners_grid();

        assert_eq!(
            grid.top_right_corners(Position(0, 0)).collect::<Vec<_>>(),
            vec![Position(4, 0)]
        );
        assert_eq!(
            grid.top_right_corners(Position(2, 2)).collect::<Vec<_>>(),
            vec![Position(4, 2)]
        );
    }

    #[test]
    fn test_top_right_corners_multiple() {
        let grid = top_right_corners_grid();

        assert_eq!(
            grid.top_right_corners(Position(0, 4)).collect::<Vec<_>>(),
            vec![Position(2, 4), Position(4, 4)]
        );
    }

    #[test]
    fn test_top_right_corners_none() {
        let grid = top_right_corners_grid();

        // Rightmost column
        assert_eq!(grid.top_right_corners(Position(4, 4)).count(), 0);
        // Empty row
        assert_eq!(grid.top_right_corners(Position(0, 1)).count(), 0);
    }

    #[test]
    fn test_is_square() {
        let grid = top_right_corners_grid();

        assert!(grid.is_square(Position(0, 0), Position(4, 0)));
        assert!(grid.is_square(Position(2, 2), Position(4, 2)));
    }

    #[test]
    fn test_is_square_bottom_out_of_bounds() {
        let grid = top_right_corners_grid();

        assert!(!grid.is_square(Position(0, 4), Position(2, 4)));
        assert!(!grid.is_square(Position(0, 4), Position(4, 4)));
        assert!(!grid.is_square(Position(2, 4), Position(4, 4)));
    }

    #[test]
    fn test_is_square_missing_top_corner() {
        let grid = top_right_corners_grid();

        // Bottom corners (0,4) and (2,4) are present, but the top left is not
        assert!(!grid.is_square(Position(0, 2), Position(2, 2)));
        // Top right is not present
        assert!(!grid.is_square(Position(0, 0), Position(2, 0)));
    }

    #[test]
    fn test_top_right_corners_from_empty_cell() {
        let grid = top_right_corners_grid();

        assert_eq!(
            grid.top_right_corners(Position(0, 2)).collect::<Vec<_>>(),
            vec![Position(2, 2), Position(4, 2)]
        );
    }

    #[test]
    fn test_rotate_right() {
        // Right -> down -> left -> up (y increases downward)
        assert_eq!(
            ManhattanDistance(1, 0).rotate_right(),
            ManhattanDistance(0, 1)
        );
        assert_eq!(
            ManhattanDistance(0, 1).rotate_right(),
            ManhattanDistance(-1, 0)
        );
        assert_eq!(
            ManhattanDistance(-1, 0).rotate_right(),
            ManhattanDistance(0, -1)
        );
        assert_eq!(
            ManhattanDistance(0, -1).rotate_right(),
            ManhattanDistance(1, 0)
        );
        assert_eq!(
            ManhattanDistance(2, 1).rotate_right(),
            ManhattanDistance(-1, 2)
        );
    }

    #[test]
    fn test_rotate_right_full_turn() {
        let distance = ManhattanDistance(3, -2);

        assert_eq!(
            distance
                .rotate_right()
                .rotate_right()
                .rotate_right()
                .rotate_right(),
            distance
        );
    }

    #[test]
    fn test_apply() {
        assert_eq!(
            ManhattanDistance(2, 3).apply(Position(1, 1)),
            Position(3, 4)
        );
        assert_eq!(
            ManhattanDistance(-2, -3).apply(Position(1, 1)),
            Position(-1, -2)
        );
        assert_eq!(
            ManhattanDistance(0, 0).apply(Position(5, 7)),
            Position(5, 7)
        );
    }

    #[test]
    fn test_apply_between() {
        let first = Position(1, 4);
        let second = Position(3, 0);

        assert_eq!(
            ManhattanDistance::between(first, second).apply(first),
            second
        );
    }

    #[test]
    fn test_rotate_right_traces_tilted_square() {
        // Corners of a square tilted by the vector (2, 1)
        let top_left = Position(0, 1);
        let top_right = Position(2, 2);
        let distance = ManhattanDistance::between(top_left, top_right);

        let bottom_right = distance.rotate_right().apply(top_right);
        let bottom_left = distance.rotate_right().rotate_right().apply(bottom_right);

        assert_eq!(bottom_right, Position(1, 4));
        assert_eq!(bottom_left, Position(-1, 3));
        assert_eq!(
            distance
                .rotate_right()
                .rotate_right()
                .rotate_right()
                .apply(bottom_left),
            top_left
        );
    }
}
