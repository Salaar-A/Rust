use std::io;

fn main() {
    println!("Guess the nummber!");
    println!("Please input you're number");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read the line");
    
        println!("The guess Value is {guess}");
}
