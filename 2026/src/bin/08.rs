// Part 1: 14 mins, 39 secs
// Part 2: 41 mins, 43 secs

fn main() {
    let now = std::time::Instant::now();
    println!(
        "Part 1: {} ({:?})",
        part1("tqwjdmvk", 1622, 16),
        now.elapsed()
    );
    let now = std::time::Instant::now();
    println!(
        "Part 2: {} ({:?})",
        part2("tqwjdmvk", 100000000001622, 16),
        now.elapsed()
    );
}

fn process_step(str: &mut String, step_id: usize) {
    for x in (step_id..(2 * step_id)).rev() {
        str.push(str.as_bytes()[x - 1] as char);
    }
}

fn part1(seed: &str, start: usize, length: usize) -> String {
    let mut string = seed.to_string();
    let mut step = 1;
    while string.len() < start + length + 1 {
        process_step(&mut string, step);
        step += 1;
    }
    println!("{string}");
    string.as_str()[(start - 1)..(start + length - 1)].to_owned()
}

fn get_char(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        return seed.as_bytes()[pos] as char;
    }
    let index = (pos - seed.len()) as i64;
    // Reverse lookup of triangle number
    // Triangle numbers follow: T = x*(x+1)/2
    // So the reverse is x = (-1 + sqrt(1+8*T)) / 2 (Source: thank you Reddit r/math !!)
    let triangle_index = ((-1.0 + (index as f64 * 8.0 + 1.0).sqrt()) / 2.0).floor() as i64;
    // Find what index it is within that triangle segment
    let index_within_triangle = index - ((triangle_index * (triangle_index + 1)) / 2);
    // New index = triangle_id + reverse of triangle index
    let new_index =
        (triangle_index as i64 + (triangle_index as i64 - index_within_triangle)) as usize;
    return get_char(seed, new_index);
}

fn part2(seed: &str, start: usize, length: usize) -> String {
    ((start - 1)..(start - 1 + length))
        .map(|x| get_char(seed, x, 1))
        .collect::<String>()
}

#[cfg(test)]
#[test]
fn test_example() {
    assert_eq!(part1("abcde", 60, 8), format!("dceacbed"));
    assert_eq!(part2("abcde", 100000000000060, 8), format!("edebcaac"));
}
