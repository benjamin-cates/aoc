// Part 1: 13 mins, 38 secs
// Part 2: 13 mins, 57 secs

fn main() {
    let input: &str = include_str!("../data/04.txt");
    let now = std::time::Instant::now();
    println!("Part 1: {} ({:?})", part1(input), now.elapsed());
    let now = std::time::Instant::now();
    println!("Part 2: {} ({:?})", part2(input), now.elapsed());
}

fn part1(input: &str) -> usize {
    let mut instructions = 0;
    for barcode in input.lines() {
        'len_loop: for length in 1..=barcode.len() {
            let mut digits = vec![b'?'; length];
            for x in 0..barcode.len() {
                if barcode.as_bytes()[x] != b'?' {
                    if digits[x % length] == b'?' {
                        digits[x % length] = barcode.as_bytes()[x];
                    } else if digits[x % length] != barcode.as_bytes()[x] {
                        continue 'len_loop;
                    }
                }
            }
            instructions += length;
            break;
        }
    }
    instructions
}

fn part2(input: &str) -> usize {
    let long_barcode = input.replace("\n", "");
    part1(long_barcode.as_ref())
}

#[cfg(test)]
#[test]
fn test_example() {
    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(part1(input), 16);
    assert_eq!(part2(input), 16);
}
