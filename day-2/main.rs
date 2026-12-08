use std::fs;
use std::error::Error;

fn position(c: char) -> u32
{   
    match c {
        'r' => 0 as u32,
        'o' => 1 as u32,
        'y' => 2 as u32,
        'g' => 3 as u32,
        'b' => 4 as u32,
        'v' => 5 as u32,
        _ => panic!("Invalid character: {}", c)
    }
}

fn distance(current: u32, next: u32 ) -> u32 {
    
    
    if next > current{
       next - current
    }
    
    else if next < current{
        next + 6 - current
    }
    else {
        6
    }
}

fn next_color(current: u32, &counts: &[u32; 6]) -> usize {
    let mut position = current as usize;
    
    while counts[position] == 0 {
        position = (position + 5) % 6;
    }

    position
}

fn main() -> Result<(), Box<dyn Error>>{
    let mut current: u32 = 0;
    let mut total: u32 = 0;
    
    let mut current2: u32 = 0;
    let mut total2: u32 = 0;
    
    let mut counts = [0; 6];

    let input: String = fs::read_to_string("input.txt")?;
   
   for c in input.trim().chars(){
    
    let  next = position(c);
    counts[next as usize] += 1;

    total += distance(current, next);
    current = next;
    
   }
   println!("{total}");


   for _ in 0..input.trim().len(){
    let color = next_color(current2, &counts);

    total2 += distance(current2, color as u32);
    counts[color] -= 1;

    current2 = color as u32;

   }

   println!("{total2}");
   Ok(())
}