fn main() {
    const INPUT: &str = include_str!("../../res/day-01.txt");

    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

fn part1(s: &str) -> usize {
    let ids = sorted_ids(s);
    let chunks = sorted_chunks(&ids);

    chunks.iter().rev().take(3).map(|chunk| chunk[0]).product()
}

fn part2(s: &str) -> usize {
    let ids = sorted_ids(s);
    let chunks = sorted_chunks(&ids);

    chunks.iter().take(3).map(|chunk| chunk[0]).product()
}

fn sorted_ids(s: &str) -> Vec<usize> {
    let mut ids: Vec<_> = s.lines().map(|id| id.parse().unwrap()).collect();

    ids.sort_unstable();

    ids
}

fn sorted_chunks(ids: &[usize]) -> Vec<&[usize]> {
    let mut chunks: Vec<_> = ids.chunk_by(PartialEq::eq).collect();

    chunks.sort_unstable_by_key(|chunk| chunk.len());

    chunks
}
