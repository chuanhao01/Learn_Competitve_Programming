use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Result},
};

fn main() -> Result<()> {
    let mut file_input = File::open("data/d3")?;
    let mut input = String::new();
    file_input.read_to_string(&mut input)?;
    let input = input.trim();
    #[allow(unused_variables)]
    let ans = 0;
    // Just BFS

    // BFS with hashmap for fast look ups
    // let mut row: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    // let mut col: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    #[allow(clippy::type_complexity)]
    let mut seen: HashSet<(
        (usize, usize),
        (usize, usize),
        (usize, usize),
        (usize, usize),
    )> = HashSet::new();
    let mut map: Vec<Vec<char>> = vec![];
    for (i, line) in input.split("\n").enumerate() {
        map.push(vec![]);
        for c in line.chars() {
            map[i].push(c);
        }
    }

    #[allow(non_snake_case)]
    let N: usize = map.len();
    #[allow(non_snake_case)]
    let M: usize = map[0].len();

    // Should be O(N^3) or O(N^2M)
    for i in 0..N {
        for j in 0..M {
            if map[i][j] == '#' {
                // Only need to check right and down, won't recount
                for x in (i + 1)..N {
                    // Found right marker
                    if map[x][j] == '#' {
                        // Check down and other corner
                        let dx = x - i;
                        let y = j + dx;
                        if y < M && map[x][y] == '#' && map[i][y] == '#' {
                            seen.insert(((i, j), (x, j), (x, y), (i, y)));
                        }
                    }
                }
            }
        }
    }

    println!("ans: {}", seen.len());
    Ok(())
}
