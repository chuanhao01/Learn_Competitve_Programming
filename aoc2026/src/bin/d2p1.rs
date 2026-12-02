use std::{
    collections::HashMap, fs::File, io::{Read, Result}
};

fn main() -> Result<()> {
    let mut file_input = File::open("data/d2")?;
    let mut input = String::new();
    file_input.read_to_string(&mut input)?;

    // let input = "obbvb";
    let input = format!("r{}", input.trim());
    println!("{:?}", input);

    let mut ans = 0;
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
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

    let instructions: Vec<char> = input.chars().collect();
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
