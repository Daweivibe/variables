use std::io;
fn main() {
  let mut words:Vec<String> = Vec::new();
  loop{
    let mut input: String = String::new();
    println!("Enter a word:"); 
    io::stdin().read_line(&mut input).expect("wrong input");
    if input.trim() == "quit" {
      break;
    } 
    words.push(input.trim().to_string());
    println!("You entered:");
    for word in &words{
      print!("{}", word);
    }
    }
  } 

