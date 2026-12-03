use fixedbitset::FixedBitSet;

fn main() {
    const INPUT: &str = include_str!("../../res/day-03.txt");

    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

fn part1(s: &str) -> usize {
    let (map, extent) = parse_map(s);

    (0..map.len())
        .filter(|&i| map.contains(i))
        .flat_map(|i| {
            // The amount of possible offsets is equal to the amount
            // remaining rows/columns, whichever is smaller
            (1..(extent - i / extent).min(extent - i % extent))
                .map(move |offset| (i, offset))
        })
        .filter(|&(i, offset)| {
            // Top left
            map.contains(i)
                // Top right
                && map.contains(i + offset)
                // Bottom left
                && map.contains(i + (offset * extent))
                // Bottom right
                && map.contains((i + offset) + (offset * extent))
        })
        .count()
}

fn part2(s: &str) -> usize {
    let (map, extent) = parse_map(s);

    (0..map.len())
        .flat_map(|i| {
            (1..(extent - i / extent).min(extent - i % extent)).flat_map(
                move |offset| {
                    // There are `offset` possible rotations
                    (0..offset).map(move |rotation| (i, offset, rotation))
                },
            )
        })
        .filter(|(i, offset, rotation)| {
            // Top left (moves right with rotation)
            map.contains(i + rotation)
                // Top right (moves down with rotation)
                && map.contains((i + offset) + (rotation * extent))
                // Bottom left (moves up with rotation)
                && map.contains(i + ((offset - rotation) * extent))
                // Bottom right (moves left with rotation)
                && map.contains((i + offset - rotation) + (offset * extent))
        })
        .count()
}

fn parse_map(s: &str) -> (FixedBitSet, usize) {
    let mut rows = s.lines().peekable();
    let extent = rows.peek().unwrap().len();

    let mut map = FixedBitSet::with_capacity(extent * extent);

    for (i, square) in rows.map(str::chars).flatten().enumerate() {
        if square == '#' {
            map.set(i, true);
        }
    }

    (map, extent)
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        #[rustfmt::skip]
        let one_square = [
            concat!(
                "#...#\n",
                ".....\n",
                ".....\n",
                ".....\n",
                "#...#",
            ),
            concat!(
                ".#..#\n",
                ".....\n",
                ".....\n",
                ".#..#\n",
                ".....",
            ),
            concat!(
                ".....\n",
                ".....\n",
                ".##..\n",
                ".##..\n",
                ".....",
            ),
            concat!(
                "#.###\n",
                ".##.#\n",
                "##.##\n",
                ".#.#.\n",
                ".##.#",
            ),
        ];

        for s in one_square {
            assert_eq!(super::part1(s), 1);
        }
    }

    #[test]
    fn part2() {
        #[rustfmt::skip]
        let one_square = [
            concat!(
                "#...#\n",
                ".....\n",
                ".....\n",
                ".....\n",
                "#...#",
            ),
            concat!(
                ".#...\n",
                "....#\n",
                ".....\n",
                "#....\n",
                "...#.",
            ),
            concat!(
                "..#..\n",
                ".....\n",
                "#...#\n",
                ".....\n",
                "..#..",
            ),
            concat!(
                "....#..\n",
                ".......\n",
                "#......\n",
                ".......\n",
                "......#\n",
                ".......\n",
                "..#....",
            ),
        ];

        for s in one_square {
            assert_eq!(super::part2(s), 1, "s: {s:?}");
        }
    }
}
