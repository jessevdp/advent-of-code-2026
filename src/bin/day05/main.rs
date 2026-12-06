mod buttons;
mod screen;

use std::collections::HashSet;

use buttons::Button;

use aoc::runner;

use crate::{
    buttons::{
        append::AppendButton, backspace::BackspaceButton, divide::DivideButton,
        multiply::MultiplyButton, octal::OctalButton, replace::ReplaceButton,
    },
    screen::Screen,
};

fn main() {
    runner::run(5, part1, part2);
}

fn part1(input: &str) -> u64 {
    let buttons = parse(input);
    let mut screens = HashSet::from([Screen(0)]);

    for _ in 0..3 {
        let mut next = Vec::new();
        for &screen in &screens {
            for button in &buttons {
                next.push(button.push(screen));
            }
        }
        screens.extend(next);
    }

    screens.iter().map(|s| s.value()).sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse(input);

    let mut visited = HashSet::new();
    let mut queue = vec![Screen(0)];

    while let Some(screen) = queue.pop() {
        for button in &buttons {
            let result = button.push(screen);
            if result.value() > 9999 {
                continue;
            }
            if visited.insert(result) {
                queue.push(result);
            }
        }
    }

    visited.iter().map(|s| s.value()).sum()
}

fn parse(input: &str) -> Vec<Box<dyn Button>> {
    input
        .split_whitespace()
        .map(|raw| -> Box<dyn Button> {
            let raw = raw.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

            if let Some(rest) = raw.strip_prefix('*') {
                Box::new(MultiplyButton {
                    factor: rest.parse().unwrap(),
                })
            } else if let Some(rest) = raw.strip_prefix('/') {
                Box::new(DivideButton {
                    divisor: rest.parse().unwrap(),
                })
            } else if let Some((from, to)) = raw.split_once("->") {
                Box::new(ReplaceButton {
                    from: from.parse().unwrap(),
                    to: to.parse().unwrap(),
                })
            } else if raw == "oct" {
                Box::new(OctalButton)
            } else if raw == "bksp" {
                Box::new(BackspaceButton)
            } else {
                let value = raw.parse().unwrap();
                Box::new(AppendButton { value })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_matches_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_matches_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
