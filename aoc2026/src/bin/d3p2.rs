use std::{
    fs::File,
    io::{Read, Result},
    println,
};

fn main() -> Result<()> {
    let mut file_input = File::open("data/d3")?;
    let mut input = String::new();
    file_input.read_to_string(&mut input)?;
    let input = input.trim();
    let mut ans = 0;
    // Just BFS

    // BFS with hashmap for fast look ups
    // let mut row: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    // let mut col: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let mut map: Vec<Vec<char>> = vec![];
    for (i, line) in input.split("\n").enumerate() {
        let line = line.trim();
        map.push(vec![]);
        for c in line.chars() {
            map[i].push(c);
        }
    }

    #[allow(non_snake_case)]
    let N: usize = map.len();
    #[allow(non_snake_case)]
    let M: usize = map[0].len();
    println!("N: {}, M:{}", N, M);

    // Should be O(N^4), or like O(N^2) check O(N^2) potential cords
    for i in 0..N {
        for j in 0..M {
            if map[i][j] == '#' {
                // Only need to check right and down, won't recount
                for dx in 1..(M - j) {
                    for dy in 0..(N - i) {
                        let y = i + dy;
                        let x = j + dx;
                        if y < N && x < M && map[y][x] == '#' {
                            // Calc and check the other sides
                            let x1 = (x as i32) - (dy as i32);
                            let y1 = y + dx;
                            let x2 = (j as i32) - (dy as i32);
                            let y2 = i + dx;
                            // println!("({}, {}), ({}, {})", x1, y1, x2, y2);
                            if 0 <= x1
                                && 0 <= x2
                                && y1 < N
                                && y2 < N
                                && map[y1][x1 as usize] == '#'
                                && map[y2][x2 as usize] == '#'
                            {
                                ans += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("ans: {}", ans);
    Ok(())
}
