use std::io::{self, Write};


pub fn read_line(prompt: &str) -> String{
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

pub fn read_choice(prompt: &str) -> bool{
    loop{
        let input = read_line(prompt);
        match input.to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please enter 'y' or 'n'."),
        }
    }
}

pub fn read_nq_choice() -> Option<bool>{
    let input = read_line("Enter 'n' to add a new item or 'q' to quit: ");
    match input.as_str(){
        "n" => Some(true),
        "q" => Some(false),
        _ => None
    }
}

pub fn read_number(prompt: &str) -> Option<u32>{
    let input = read_line(prompt);
    return input.parse().ok();
}