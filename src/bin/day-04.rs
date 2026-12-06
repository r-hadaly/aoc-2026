fn main() {
    const INPUT: &str = include_str!("../../res/day-04.txt");

    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

fn part1(s: &str) -> usize {
    debug_assert!(s.is_ascii());

    s.lines()
        .map(|line| {
            let barcode = line.as_bytes();

            for len in 1..barcode.len() {
                if (0..len).all(|i| {
                    let mut column = barcode[i..].iter().step_by(len);

                    let Some(&first) = column.find(|&&color| color != b'?')
                    else {
                        return true;
                    };

                    column.all(|&color| color == first || color == b'?')
                }) {
                    return len;
                }
            }

            barcode.len()
        })
        .sum()
}

fn part2(s: &str) -> usize {
    let joined: String = s.lines().collect();

    part1(&joined)
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::part1("rgbrgbrgbr"), 3);
        assert_eq!(super::part1("?rv"), 2);
        assert_eq!(super::part1("o??v???y"), 5);
        assert_eq!(super::part1("??bg?v??"), 4);
        assert_eq!(super::part1("??b?????"), 1);
        assert_eq!(super::part1("???"), 1);
    }

    #[test]
    fn part2() {
        let example = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(super::part2(example), 16);
    }
}
