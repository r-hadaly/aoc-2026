use std::collections::HashSet;
use std::fmt::NumBuffer;

fn main() {
    const INPUT: &str = include_str!("../../res/day-05.txt");

    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

fn part1(s: &str) -> usize {
    let ops: Box<[_]> = s.split(' ').collect();

    let mut reachable = HashSet::with_capacity(ops.len().pow(3));

    for a in &ops {
        for b in &ops {
            for c in &ops {
                let n = [a, b, c].into_iter().fold(0, |n, op| eval(n, op));

                reachable.insert(n);
            }
        }
    }

    reachable.into_iter().sum()
}

fn part2(s: &str) -> usize {
    let ops: Box<[_]> = s.split(' ').collect();

    let mut reachable = HashSet::new();
    let mut stack = Vec::new();

    stack.push((0, 0));

    while let Some((n, index)) = stack.last_mut() {
        let op = ops[*index];
        let result = eval(*n, op);

        if result / 10_000 == 0 && !reachable.contains(&result) {
            stack.push((result, 0));
            reachable.insert(result);

            continue;
        }

        let next = *index + 1;

        if next == ops.len() {
            stack.pop();

            continue;
        }

        *index = next;
    }

    reachable.into_iter().sum()
}

fn eval(n: usize, s: &str) -> usize {
    let inner = s.strip_circumfix('[', ']').unwrap();

    fn parse(s: &str) -> usize {
        s.parse().unwrap()
    }

    // `[oct]`
    if inner == "oct" {
        return parse(&format!("{n:o}"));
    }

    // `[bksp]`
    if inner == "bksp" {
        return n / 10;
    }

    // `[*A]`
    if let Some(rhs) = inner.strip_prefix('*') {
        return n * parse(rhs);
    }

    // `[/A]`
    if let Some(rhs) = inner.strip_prefix('/') {
        return n / parse(rhs);
    }

    // `[A->B]`
    if let Some((lhs, rhs)) = inner.split_once("->") {
        let mut buf = NumBuffer::new();

        return parse(&n.format_into(&mut buf).replace(lhs, rhs));
    }

    // `[A]`
    n * 10 + parse(inner)
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1() {
        assert_eq!(super::part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(EXAMPLE), 35332647);
    }
}
