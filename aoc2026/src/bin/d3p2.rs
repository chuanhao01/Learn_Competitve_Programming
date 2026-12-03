use std::{
    collections::{HashMap, HashSet},
    fs::File,
    hash::Hash,
    io::{Read, Result},
};

fn main() -> Result<()> {
    let mut file_input = File::open("data/d3")?;
    let mut input = String::new();
    file_input.read_to_string(&mut input)?;
    let input = "#######
#######
#######
#######
#######
#######
#######
";
    let input = input.trim();
    let mut ans = 0;
    // Just BFS

    // BFS with hashmap for fast look ups
    // let mut row: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    // let mut col: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let mut seen: HashSet<(
        (usize, usize),
        (usize, usize),
        (usize, usize),
        (usize, usize),
    )> = HashSet::new();
    let mut map: Vec<Vec<char>> = vec![];
    for (i, line) in input.split("\n").enumerate() {
        map.push(vec![]);
        for (j, c) in line.chars().enumerate() {
            map[i].push(c);
        }
    }

    let N: usize = map.len();
    let M: usize = map[0].len();

    // Should be O(N^4), or like O(N^2) check O(N^2) potential cords
    for i in 0..N {
        for j in 0..M {
            if map[i][j] == '#' {
                // Only need to check right and down, won't recount
                for dx in 1..(N - i) {
                    for dy in 1..(M - 1) {
                        let x = i + dx;
                        let y = j + dy;
                        if map[x][y] == '#' {
                            // Calc and check the other sides
                            let x1 = (x as i32) - (dy as i32);
                            let y1 = y + dx;
                            let x2 = (i as i32) - (dy as i32);
                            let y2 = j + dx;
                            if 0 <= x1 && 0 <= x2 && y1 < M && y2 < M {
                                if map[x1 as usize][y1] == '#' && map[x2 as usize][y2] == '#' {
                                    ans += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("ans: {}", seen.len());
    Ok(())
}
