use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Result},
};

fn main() -> Result<()> {
    let mut file_input = File::open("data/d1")?;
    let mut input = String::new();
    file_input.read_to_string(&mut input)?;
    let input = input.trim();

    #[allow(unused_assignments)]
    let mut ans: i32 = 0;
    let mut hm: HashMap<i32, i32> = HashMap::new();

    for line in input.split("\n") {
        let line = line.trim();
        let id: i32 = line.parse().unwrap();
        hm.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut v: Vec<(i32, i32)> = hm.iter().map(|e| (*e.1, *e.0)).collect();
    v.sort();
    // v.reverse();
    println!("{:?}", v);
    ans = v[0].1 * v[1].1 * v[2].1;

    println!("ans: {}", ans);
    Ok(())
}
