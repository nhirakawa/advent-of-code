use anyhow::anyhow;
use common::parse::griderator;
use itertools::Itertools;
use std::collections::HashSet;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let grid: Grid = griderator(input).collect();
    Ok(grid.squares().count())
}

pub fn part_two(_input: &str) -> anyhow::Result<impl ToString> {
    Err::<usize, _>(anyhow!("Not implemented"))
}

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
struct Position([u64; 2]);

struct Grid {
    width: u64,
    height: u64,
    grid: HashSet<Position>,
}

impl From<(u64, u64)> for Position {
    fn from((x, y): (u64, u64)) -> Self {
        Self([x, y])
    }
}

impl Grid {
    fn squares(&self) -> impl Iterator<Item = Position> + '_ {
        (0..self.height)
            .cartesian_product(0..self.width)
            .map(|(y, x)| Position([x, y]))
            .filter(move |pos| self.grid.contains(pos))
            .flat_map(|position| std::iter::repeat(position).zip(self.top_right_corners(position)))
            .filter(|(top_left_corner, top_right_corner)| {
                self.is_square(*top_left_corner, *top_right_corner)
            })
            .map(|(top_left_corner, _)| top_left_corner)
    }

    /// Given the top corners, returns true if a square can be formed (i.e. the bottom corners are present in the grid)
    fn is_square(&self, top_left_corner: Position, top_right_corner: Position) -> bool {
        let distance = top_right_corner.0[0] - top_left_corner.0[0];

        let bottom_left_corner = Position([top_left_corner.0[0], top_left_corner.0[1] + distance]);
        let bottom_right_corner =
            Position([top_right_corner.0[0], top_right_corner.0[1] + distance]);

        self.grid.contains(&top_left_corner)
            && self.grid.contains(&top_right_corner)
            && self.grid.contains(&bottom_left_corner)
            && self.grid.contains(&bottom_right_corner)
    }

    /// Returns an iterator of top right corners (positions that are strictly to the right of `top_left_corner`)
    fn top_right_corners(&self, top_left_corner: Position) -> impl Iterator<Item = Position> {
        let Position([x, y]) = top_left_corner;

        ((x + 1)..self.width)
            .map(move |x| Position([x, y]))
            .filter(move |&p| self.grid.contains(&p))
    }
}

impl FromIterator<((u64, u64), char)> for Grid {
    fn from_iter<I: IntoIterator<Item = ((u64, u64), char)>>(iter: I) -> Self {
        let mut width = 0;
        let mut height = 0;
        let mut grid = HashSet::new();

        for ((x, y), ch) in iter {
            width = width.max(x + 1);
            height = height.max(y + 1);

            if ch == '#' {
                grid.insert(Position([x, y]));
            }
        }

        Self {
            width,
            height,
            grid,
        }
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
                Position([0, 0]),
                Position([4, 0]),
                Position([0, 4]),
                Position([4, 4]),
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
            grid.top_right_corners(Position([0, 0])).collect::<Vec<_>>(),
            vec![Position([4, 0])]
        );
        assert_eq!(
            grid.top_right_corners(Position([2, 2])).collect::<Vec<_>>(),
            vec![Position([4, 2])]
        );
    }

    #[test]
    fn test_top_right_corners_multiple() {
        let grid = top_right_corners_grid();

        assert_eq!(
            grid.top_right_corners(Position([0, 4])).collect::<Vec<_>>(),
            vec![Position([2, 4]), Position([4, 4])]
        );
    }

    #[test]
    fn test_top_right_corners_none() {
        let grid = top_right_corners_grid();

        // Rightmost column
        assert_eq!(grid.top_right_corners(Position([4, 4])).count(), 0);
        // Empty row
        assert_eq!(grid.top_right_corners(Position([0, 1])).count(), 0);
    }

    #[test]
    fn test_is_square() {
        let grid = top_right_corners_grid();

        assert!(grid.is_square(Position([0, 0]), Position([4, 0])));
        assert!(grid.is_square(Position([2, 2]), Position([4, 2])));
    }

    #[test]
    fn test_is_square_bottom_out_of_bounds() {
        let grid = top_right_corners_grid();

        assert!(!grid.is_square(Position([0, 4]), Position([2, 4])));
        assert!(!grid.is_square(Position([0, 4]), Position([4, 4])));
        assert!(!grid.is_square(Position([2, 4]), Position([4, 4])));
    }

    #[test]
    fn test_is_square_missing_top_corner() {
        let grid = top_right_corners_grid();

        // Bottom corners (0,4) and (2,4) are present, but the top left is not
        assert!(!grid.is_square(Position([0, 2]), Position([2, 2])));
        // Top right is not present
        assert!(!grid.is_square(Position([0, 0]), Position([2, 0])));
    }

    #[test]
    fn test_top_right_corners_from_empty_cell() {
        let grid = top_right_corners_grid();

        assert_eq!(
            grid.top_right_corners(Position([0, 2])).collect::<Vec<_>>(),
            vec![Position([2, 2]), Position([4, 2])]
        );
    }
}
