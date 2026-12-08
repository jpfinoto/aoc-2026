use aoc_toolkit::prelude::*;
use itertools::Itertools;

pub struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}

#[solution(day = 8, part = 1)]
fn solve_part_1(input: Input) -> String {
    let start_length = input.seed.len();
    (0..input.password_length)
        .map(|char_index| {
            let offset = char_index + input.password_start - 1;
            let password_index = pos_of_index(offset, start_length);
            input.seed.chars().nth(password_index).unwrap()
        })
        .collect()
}

#[solution(day = 8, part = 2)]
fn solve_part_2(input: Input) -> String {
    solve_part_1(Input {
        seed: input.seed,
        password_start: input.password_start + 100000000000000,
        password_length: input.password_length,
    })
}

#[cfg(test)]
fn expand(input: &str, steps: usize) -> String {
    let mut s = input.to_string();
    for step in 0..steps {
        assert!(step < s.len());

        let start = step;
        let length = step + 1;

        s = format!(
            "{s}{}",
            s[start..start + length].chars().rev().collect::<String>()
        )
    }

    s
}

/// returns which of the original characters the nth character of the expanded string is
fn pos_of_index(mut i: usize, start_length: usize) -> usize {
    let total_steps = num_steps_for_length(start_length, i + 1);
    // println!("total_steps: {total_steps}");
    for step in (0..=total_steps).rev() {
        // println!("step: {step}");
        i = reverse_one_step(step, i, start_length);
    }

    debug_assert!(i < start_length);

    i
}

/// moves index i from step n to step n - 1
fn reverse_one_step(n: usize, i: usize, start_length: usize) -> usize {
    let total_length = total_length_of_step(n, start_length);
    assert!(i < total_length);

    if n == 0 {
        return i;
    }

    let prev_length = total_length_of_step(n - 1, start_length);

    if i < prev_length {
        // it was created on a previous expansion
        return i;
    }

    debug_assert!(
        n == total_length - prev_length,
        "you should expand by exactly n chars"
    );

    let index_into_expansion = i - prev_length;

    debug_assert!(
        index_into_expansion < n,
        "index_into_expansion should be less than n"
    );

    // the window starts at position (n - 1), then we look at the inverted position of the index
    // into the expansion, then a -1 for some reason
    (n - 1) + (n - index_into_expansion) - 1
}

fn total_length_of_step(n: usize, start_length: usize) -> usize {
    start_length + n * (n + 1) / 2
}

fn num_steps_for_length(start_length: usize, length: usize) -> usize {
    for step in 0.. {
        if total_length_of_step(step, start_length) >= length {
            return step;
        }
    }

    unreachable!()
}

#[parser]
fn parse_input(input: &PuzzleInput) -> Input {
    let (seed_line, start_line, length_line) =
        input.get_lines().collect_tuple().expect("invalid input");

    Input {
        seed: seed_line.split(':').nth(1).unwrap().trim().to_string(),
        password_start: start_line
            .split(':')
            .nth(1)
            .and_then(|s| s.trim().parse().ok())
            .unwrap(),
        password_length: length_line
            .split(':')
            .nth(1)
            .and_then(|s| s.trim().parse().ok())
            .unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_1() {
        aoc_test!(8, 1, "dceacbed", TEST_INPUT);
    }

    #[test]
    fn test_part_2() {
        aoc_test!(8, 2, "edebcaac", TEST_INPUT);
    }

    #[test]
    fn text_expand() {
        let mut s = "01234".to_string();
        let k = s.len();
        println!("{:02} {s} -> {k}", 0);
        for n in 1..=20 {
            let length = k + n * (n + 1) / 2;
            s = expand(&s, n);
            println!("{n:02} {s} -> {} == {length}", s.len());
        }
    }

    #[test]
    fn test_reverse_steps() {
        assert_eq!(pos_of_index(0, 10), 0);
        // [A]B -> AB[A]
        assert_eq!(pos_of_index(2, 2), 0);
        // AB -> A[B]A -> ABA[B]A
        assert_eq!(pos_of_index(3, 2), 1);
        // ABC -> ABCA -> ABCA[B]A
        assert_eq!(pos_of_index(4, 3), 1);
        // ABC -> ABCA -> [A]BCABA -> ABC[A]BACBA -> ABCABACBAACB[A]
        assert_eq!(pos_of_index(12, 3), 0);
    }

    #[test]
    fn test_matches_expansion() {
        let seed = "0123456789";
        let expanded = expand(seed, 100);
        let generated: String = (0..expanded.len())
            .map(|i| seed.chars().nth(pos_of_index(i, seed.len())).unwrap())
            .collect();

        assert_eq!(expanded, generated);
    }

    #[test]
    fn test_expansion() {
        let seed = "abcde";
        assert_eq!(
            expand(seed, 11),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }
}
