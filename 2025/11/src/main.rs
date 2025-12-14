use std::collections::HashMap;

fn part1(input: &str) -> i64 {
    let mut connections: HashMap<&str, Vec<&str>> = HashMap::new();
    input.lines().for_each(|line| {
        let splits = line.split(":").collect::<Vec<&str>>();
        let key = splits[0];
        let values = splits[1].split_whitespace().collect::<Vec<&str>>();
        connections.insert(key, values);
    });
    let mut heads: Vec<&str> = connections.get("you").unwrap().to_vec();
    let mut output = 0;
    while let Some(current) = heads.pop() {
        let next = connections.get(current).unwrap();
        if next.contains(&"out") {
            output += 1;
            continue;
        }
        heads.extend_from_slice(next);
    }
    return output;
}

fn dfs(
    head: &str,
    connections: &HashMap<&str, Vec<&str>>,
    fft: bool,
    dac: bool,
    memo: &mut HashMap<(String, bool, bool), i64>,
) -> i64 {
    if head == "out" {
        if fft && dac {
            return 1;
        } else {
            return 0;
        }
    }
    let fft = fft || head == "fft";
    let dac = dac || head == "dac";
    let next = connections.get(head).unwrap();
    let mut num_paths: i64 = 0;
    next.iter().for_each(|connection| {
        if let Some(memo) = memo.get(&(connection.to_string(), fft, dac)) {
            num_paths += memo;
        } else {
            let path_result = dfs(connection, connections, fft, dac, memo);
            memo.insert((connection.to_string(), fft, dac), path_result);
            num_paths += path_result;
        }
    });
    return num_paths;
}

fn part2(input: &str) -> i64 {
    let mut connections: HashMap<&str, Vec<&str>> = HashMap::new();
    input.lines().for_each(|line| {
        let splits = line.split(":").collect::<Vec<&str>>();
        let key = splits[0];
        let values = splits[1].split_whitespace().collect::<Vec<&str>>();
        connections.insert(key, values);
    });
    let mut memo: HashMap<(String, bool, bool), i64> = HashMap::new();
    let output = dfs("svr", &connections, false, false, &mut memo);
    return output;
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    println!("part 1 {}", part1(&input));
    println!("part 2 {}", part2(&input));
}
