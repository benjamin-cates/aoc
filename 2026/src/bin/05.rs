// Part 1: 15 mins, 51 secs
// Part 2: 20 mins, 15 secs
use std::collections::BTreeSet;

fn main() {
    let input: &str = include_str!("../data/05.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Button {
    Press(usize),
    Times(usize),
    Divide(usize),
    Replace(usize, usize),
    Backspace,
    Oct,
}

fn parse_button(button: &str) -> Button {
    if button.len() == 1 {
        Button::Press(button.parse().unwrap())
    } else if button.as_bytes()[0] == b'/' {
        Button::Divide(button[1..].parse().unwrap())
    } else if button.as_bytes()[0] == b'*' {
        Button::Times(button[1..].parse().unwrap())
    } else if button.as_bytes()[0] == b'b' {
        Button::Backspace
    } else if button.as_bytes()[0] == b'o' {
        Button::Oct
    } else {
        Button::Replace(button[0..1].parse().unwrap(), button[3..4].parse().unwrap())
    }
}

fn press_button(button: Button, state: usize) -> usize {
    match button {
        Button::Press(digit) => state * 10 + digit,
        Button::Times(mult) => state * mult,
        Button::Divide(div) => state / div,
        Button::Backspace => state / 10,
        Button::Oct => format!("{:o}", state).parse().unwrap(),
        Button::Replace(start, end) => format!("{state}")
            .replace(&format!("{start}"), &format!("{end}"))
            .parse()
            .unwrap(),
    }
}

fn part1(input: &str) -> usize {
    let buttons = input
        .split(" ")
        .map(|str| parse_button(&str[1..(str.len() - 1)]))
        .collect::<Vec<_>>();
    let mut list: BTreeSet<usize> = BTreeSet::new();
    for x in 0..buttons.len() {
        for y in 0..buttons.len() {
            for z in 0..buttons.len() {
                list.insert(press_button(
                    buttons[x],
                    press_button(buttons[y], press_button(buttons[z], 0)),
                ));
            }
        }
    }
    list.iter().sum()
}

fn part2(input: &str) -> usize {
    let buttons = input
        .split(" ")
        .map(|str| parse_button(&str[1..(str.len() - 1)]))
        .collect::<Vec<_>>();
    let mut list: BTreeSet<usize> = BTreeSet::new();
    list.insert(0);
    let mut old_list_len = 0;
    while old_list_len != list.len() {
        old_list_len = list.len();
        for start in list.clone().iter().copied() {
            for button in buttons.iter().cloned() {
                let new = press_button(button, start);
                if new < 10000 {
                    list.insert(new);
                }
            }
        }
    }
    list.iter().sum()
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part1(input), 4268);
    assert_eq!(part2(input), 35332647);
}
