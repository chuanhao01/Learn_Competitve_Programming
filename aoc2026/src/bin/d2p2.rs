use std::{
    collections::HashMap, fs::File, io::{Read, Result}
};

fn main() -> Result<()> {
    let mut file_input = File::open("data/d2")?;
    let mut input = String::new();
    file_input.read_to_string(&mut input)?;

    // let input = "roygbvroygbvroygbv";
    let input = input.trim();
    // let input = format!("r{}", input.trim());
    println!("{:?}", input);

    // greedy selection
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        counts.entry(c).and_modify(|e| {*e += 1}).or_insert(1);
    }

    let mut new_order: Vec<char> = vec!['r'];
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let mut to_append = vec![c ; counts.get(&c).cloned().unwrap_or(0)];
        new_order.append(&mut to_append);
    }
    println!("{:?}", new_order);


    let mut ans = 0;
    let mut pos: HashMap<char, usize> = HashMap::new();
    for (i, c) in order.iter().enumerate(){
        pos.insert(c.clone(), i + 1);
    }
    let mut infront: HashMap<(char, char), usize> = HashMap::new();
    for i in 0..6 {
        for j in (i + 1)..6 {
            infront.insert((order[i].clone(), order[j].clone()), j - i);
        }
    }
    println!("{:?}", infront);

    let instructions: Vec<char> = new_order;
    for i in 0..(instructions.len() - 1){
        let from = instructions[i];
        let to = instructions[i + 1];
        if infront.contains_key(&(from, to)){
            // If the next one is infront of it
            ans += infront.get(&(from, to)).unwrap();
        } else {
            // We need to skip to the next one
            ans += 6 - pos.get(&from).unwrap() + pos.get(&to).unwrap();
        }
    }



    println!("ans: {}", ans);
    Ok(())
}
