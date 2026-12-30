#![expect(clippy::unwrap_used, reason = "TODO(debt) - replace unwrap with ? or expect")]

use anyhow::Context;
use common::math;
use log::trace;
use std::collections::{HashMap, HashSet};

type Data = i32;
type Asteroid = (Data, Data);

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let asteroids = parse_asteroids(input);
    let best_location = find_best_location(&asteroids);
    Ok(normalize_directions(best_location, &asteroids).len())
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let asteroids = parse_asteroids(input);
    let base = find_best_location(&asteroids);
    let (x, y) =
        vaporize(base, &asteroids, 200).context("the input has fewer than 200 asteroids to vaporize")?;

    Ok((x * 100) + y)
}

fn vaporize(
    base: (Data, Data),
    asteroids: &HashSet<(Data, Data)>,
    number_of_asteroids: usize,
) -> Option<(Data, Data)> {
    let asteroids_by_normalized_vector = group_asteroids_by_normalized_vector(base, asteroids);

    let mut asteroids_with_angle = Vec::new();

    for (key, value) in asteroids_by_normalized_vector {
        let angle = calculate_angle((0, 0), key);

        trace!("({angle}) {value:?}");

        for (index, value) in value.into_iter().enumerate() {
            let modifier = (index * 360) as f32;

            trace!("({}) -> ({})", angle, angle + modifier);

            let angle_and_coordinates = (angle + modifier, value);

            asteroids_with_angle.push(angle_and_coordinates);
        }
    }

    asteroids_with_angle.sort_by(|(k1, _), (k2, _)| k1.partial_cmp(k2).unwrap());

    for (index, (angle, asteroid)) in asteroids_with_angle.iter().enumerate() {
        trace!(
            "[{index}] {asteroid:?} is at angle of {angle} degrees"
        );
    }

    asteroids_with_angle
        .get(number_of_asteroids - 1)
        .map(|(_, asteroid)| *asteroid)
}

fn group_asteroids_by_normalized_vector(
    source: (Data, Data),
    asteroids: &HashSet<(Data, Data)>,
) -> HashMap<(Data, Data), Vec<(Data, Data)>> {
    let mut asteroids_by_normalized_vector = HashMap::new();

    // group asteroids by vector
    for asteroid in asteroids {
        if *asteroid == source {
            continue;
        }

        let normalized_direction = normalize_direction(source, *asteroid);

        trace!(
            "{source:?} -> {asteroid:?} => {normalized_direction:?}"
        );

        asteroids_by_normalized_vector
            .entry(normalized_direction)
            .or_insert_with(Vec::new);

        asteroids_by_normalized_vector
            .get_mut(&normalized_direction)
            .unwrap()
            .push(*asteroid);
    }

    for asteroids in asteroids_by_normalized_vector.values_mut() {
        asteroids.sort_by(|(a, b), (x, y)| {
            let subtracted_vector_1 = (source.0 - a, source.1 - b);
            let subtracted_vector_1 = (subtracted_vector_1.0 as f32, subtracted_vector_1.1 as f32);

            let norm_1 = ((subtracted_vector_1.0 * subtracted_vector_1.0)
                + (subtracted_vector_1.1 * subtracted_vector_1.1))
                .sqrt();

            let subtracted_vector_2 = (source.0 - x, source.1 - y);
            let subtracted_vector_2 = (subtracted_vector_2.0 as f32, subtracted_vector_2.1 as f32);

            let norm_2 = ((subtracted_vector_2.0 * subtracted_vector_2.0)
                + (subtracted_vector_2.1 * subtracted_vector_2.1))
                .sqrt();

            trace!("{:?} -> {:?} => {:?}", source, (a, b), norm_1);
            trace!("{:?} -> {:?} => {:?}", source, (x, y), norm_2);

            norm_1.partial_cmp(&norm_2).unwrap()
        });
    }

    asteroids_by_normalized_vector
}

fn find_best_location(asteroids: &HashSet<(Data, Data)>) -> (Data, Data) {
    *asteroids
        .iter()
        .max_by_key(|asteroid| normalize_directions(**asteroid, asteroids).len())
        .unwrap()
}

fn normalize_directions(
    source: (Data, Data),
    asteroids: &HashSet<(Data, Data)>,
) -> HashSet<(Data, Data)> {
    let mut normalized_vectors = HashSet::new();

    for asteroid in asteroids {
        if *asteroid == source {
            continue;
        }

        let normalized_vector = normalize_direction(source, *asteroid);

        normalized_vectors.insert(normalized_vector);
    }

    normalized_vectors
}

fn normalize_direction(source: (Data, Data), target: (Data, Data)) -> (Data, Data) {
    let delta_x = target.0 - source.0;
    let delta_y = target.1 - source.1;

    let divisor = math::gcd(delta_x, delta_y) as Data;

    let x = delta_x / divisor * divisor.signum();
    let y = delta_y / divisor * divisor.signum();

    (x, y)
}

/*
 * There's probably a better way to solve this
 * We want angles to increase clockwise
 * We also want to rotate the plane (since upper-left in puzzle-space is (0,0))
 * Experimentally, this seems to work
 */
fn calculate_angle(source: Asteroid, target: Asteroid) -> f32 {
    let subtracted_vector = (source.0 - target.0, source.1 - target.1);
    let subtracted_vector = (subtracted_vector.0 as f32, subtracted_vector.1 as f32);

    let mut angle = subtracted_vector.1.atan2(subtracted_vector.0).to_degrees() - 90.0;

    // info!(
    //     "[{:?} {:?}] subtracted vector {:?} ({})",
    //     source, target, subtracted_vector, angle
    // );

    while angle < 0.0 {
        // info!("adding 360 degrees");
        angle += 360.0;
    }

    while angle >= 360.0 {
        // info!("removing 360 degrees");
        angle -= 360.0;
    }

    angle
}

fn parse_asteroids(i: &str) -> HashSet<Asteroid> {
    let mut x = 0;
    let mut y = 0;

    let mut asteroids = HashSet::new();

    for c in i.chars() {
        if c == '\n' {
            x = 0;
            y += 1;
        } else {
            if c == '#' {
                asteroids.insert((x, y));
            }

            x += 1;
        }
    }

    asteroids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_asteroids() {
        let input = ".#..#\n.....\n#####\n....#\n...##";

        let asteroids = parse_asteroids(input);

        assert_eq!(
            asteroids,
            vec![
                (1, 0),
                (4, 0),
                (0, 2),
                (1, 2),
                (2, 2),
                (3, 2),
                (4, 2),
                (4, 3),
                (3, 4),
                (4, 4)
            ]
            .into_iter()
            .collect()
        );
    }

    #[test]
    fn test_normalize_direction() {
        let source = (3, 4);
        let target = (1, 0);

        let normalized = normalize_direction(source, target);
        assert_eq!(normalized, (-1, -2));

        let normalized = normalize_direction(target, source);
        assert_eq!(normalized, (1, 2));

        let target = (2, 2);

        let normalized = normalize_direction(source, target);
        assert_eq!(normalized, (-1, -2));
    }

    #[test]
    fn test_angle() {
        let source = (3, 4);

        let target = (3, 0);
        let angle = calculate_angle(source, target);
        assert!(angle <= f32::EPSILON);

        let target = (3, 1);
        let angle = calculate_angle(source, target);
        assert!(angle <= f32::EPSILON);

        let target = (4, 3);
        let angle = calculate_angle(source, target);
        assert!((angle - 45.0) <= f32::EPSILON);

        let target = (3, 5);
        let angle = calculate_angle(source, target);
        assert!((angle - 180.0) <= f32::EPSILON);

        let target = (4, 4);
        let angle = calculate_angle(source, target);
        assert!((angle - 90.0) <= f32::EPSILON);

        let target = (2, 4);
        let angle = calculate_angle(source, target);
        assert!((angle - 270.0) <= f32::EPSILON);

        let source = (8, 3);

        let target = (8, 1);
        let angle = calculate_angle(source, target);
        assert!(angle <= f32::EPSILON);
    }

    #[test]
    fn test_group_asteroids_by_normalized_vector() {
        let source = (8, 3);

        let asteroids = vec![(8, 1), (8, 0), (9, 2)].into_iter().collect();

        let grouped = group_asteroids_by_normalized_vector(source, &asteroids);

        assert_eq!(grouped.get(&(0, -1)), Some(&vec![(8, 1), (8, 0)]));
    }

    #[test]
    fn test_vaporize_small() {
        let asteroids = vec![(8, 3), (8, 1), (8, 0), (9, 2)].into_iter().collect();

        let source = (8, 3);

        let first_vaporized = vaporize(source, &asteroids, 1);
        assert_eq!(first_vaporized, Some((8, 1)));

        let second_vaporized = vaporize(source, &asteroids, 2);
        assert_eq!(second_vaporized, Some((9, 2)));

        let third_vaporized = vaporize(source, &asteroids, 3);
        assert_eq!(third_vaporized, Some((8, 0)));
    }

    #[test]
    fn test_vaporize() {
        let input = ".#....#####...#..\n##...##.#####..##\n##...#...#.#####.\n..#.....X...###..\n..#.#.....#....##";
        let asteroids = parse_asteroids(input);

        let base = (8, 3);

        let first_vaporized = vaporize(base, &asteroids, 1);
        assert_eq!(first_vaporized, Some((8, 1)));
    }

    #[test]
    fn test_vaporize_large() {
        let input = ".#..##.###...#######\n##.############..##.\n.#.######.########.#\n.###.#######.####.#.\n#####.##.#.##.###.##\n..#####..#.#########\n####################\n#.####....###.#.#.##\n##.#################\n#####.##.###..####..\n..######..##.#######\n####.##.####...##..#\n.#####..#.######.###\n##...#.##########...\n#.##########.#######\n.####.#.###.###.#.##\n....##.##.###..#####\n.#.#.###########.###\n#.#.#.#####.####.###\n###.##.####.##.#..##";
        let asteroids = parse_asteroids(input);

        let base = (11, 13);

        let first_vaporized = vaporize(base, &asteroids, 1);
        assert_eq!(first_vaporized, Some((11, 12)));

        let second_vaporized = vaporize(base, &asteroids, 2);
        assert_eq!(second_vaporized, Some((12, 1)));

        let third_vaporized = vaporize(base, &asteroids, 3);
        assert_eq!(third_vaporized, Some((12, 2)));

        let tenth_vaporized = vaporize(base, &asteroids, 10);
        assert_eq!(tenth_vaporized, Some((12, 8)));

        let twentieth_vaporized = vaporize(base, &asteroids, 20);
        assert_eq!(twentieth_vaporized, Some((16, 0)));

        let fiftieth_vaporized = vaporize(base, &asteroids, 50);
        assert_eq!(fiftieth_vaporized, Some((16, 9)));

        let hundredth_vaporized = vaporize(base, &asteroids, 100);
        assert_eq!(hundredth_vaporized, Some((10, 16)));

        let hundred_ninety_ninth_vaporized = vaporize(base, &asteroids, 199);
        assert_eq!(hundred_ninety_ninth_vaporized, Some((9, 6)));

        let two_hundredth_vaporized = vaporize(base, &asteroids, 200);
        assert_eq!(two_hundredth_vaporized, Some((8, 2)));

        let two_hundred_first_vaporized = vaporize(base, &asteroids, 201);
        assert_eq!(two_hundred_first_vaporized, Some((10, 9)));

        let two_hundred_ninety_ninth_vaporized = vaporize(base, &asteroids, 299);
        assert_eq!(two_hundred_ninety_ninth_vaporized, Some((11, 1)));
    }
}
