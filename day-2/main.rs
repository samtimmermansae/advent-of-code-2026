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



fn main() -> Result<(), Box<dyn Error>>{
    let mut current: u32 = 0;
    let mut total: u32 = 0;

    let input: String = fs::read_to_string("input.txt")?;
   
   for c in input.trim().chars(){
    
    let  next = position(c);

    if next > current{
        total += next - current;
        current = next;
    }
    
    else if next < current{
        total += next + 6 - current;
        current = next;
    }
    else {
        total += 6;
        current = next;
    }
   }
   println!("{total}");
   Ok(())
}