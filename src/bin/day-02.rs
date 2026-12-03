fn main() {
    const INPUT: &str = include_str!("../../res/day-02.txt");

    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

const N: usize = 6;

fn part1(s: &str) -> usize {
    s.chars()
        .map(index)
        .fold(0, |i, index| i + distance(i % N, index))
}

fn part2(s: &str) -> usize {
    part1(&rearranged(s))
}

const fn index(waypoint: char) -> usize {
    match waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unimplemented!(),
    }
}

const fn distance(a: usize, b: usize) -> usize {
    (N + b - a - 1) % N + 1
}

fn rearranged(s: &str) -> String {
    let mut waypoints: Box<[_]> = s.chars().collect();

    (0..waypoints.len())
        .scan(0, |current, i| {
            let (offset, &next) = waypoints[i..]
                .iter()
                .enumerate()
                .max_by_key(|(_, next)| distance(*current, index(**next)))
                .unwrap();

            waypoints.swap(i, i + offset);

            *current = index(next);

            Some(next)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::part1("r"), 6);
        assert_eq!(super::part1("o"), 1);
        assert_eq!(super::part1("y"), 2);
        assert_eq!(super::part1("g"), 3);
        assert_eq!(super::part1("b"), 4);
        assert_eq!(super::part1("v"), 5);

        assert_eq!(super::part1("obbvb"), 16);
        assert_eq!(super::part1("roygbv"), 11);
        assert_eq!(super::part1("vbgyor"), 30);
        assert_eq!(super::part1("vvvvvv"), 35);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2("rybryb"), 32);
        assert_eq!(super::part2("vrvbvg"), 33);
        assert_eq!(super::part2("groovyyoyo"), 55);
        assert_eq!(super::part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn rearranged() {
        for (s, rearranged) in [
            ("rybryb", "rrbbyy"),
            ("vrvbvg", "rvvvbg"),
            ("groovyyoyo", "rvgyyyoooo"),
            ("roygbvroygbvroygbv", "rrrvvvbbbgggyyyooo"),
        ] {
            assert_eq!(super::rearranged(s), rearranged, "s: {s:?}");
        }
    }
}
