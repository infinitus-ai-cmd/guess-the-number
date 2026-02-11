use rand::RngExt;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!();
    println!("  ♾️  INFINITUS PRESENTS");
    println!("  ========================");
    println!("  🎯 GUESS THE NUMBER 🎯");
    println!("  ========================");
    println!();
    println!("  I'm thinking of a number between 1 and 100.");
    println!("  Can you guess it?");
    println!();

    let secret = rand::rng().random_range(1..=100);
    let mut attempts = 0;

    loop {
        print!("  Your guess: ");
        io::Write::flush(&mut io::stdout()).unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");

        let guess: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("  ⚠️  Please enter a valid number!\n");
                continue;
            }
        };

        attempts += 1;

        match guess.cmp(&secret) {
            Ordering::Less => println!("  📉 Too low! Try higher.\n"),
            Ordering::Greater => println!("  📈 Too high! Try lower.\n"),
            Ordering::Equal => {
                println!();
                println!("  🎉 CORRECT! The number was {}!", secret);
                println!("  You got it in {} attempt{}!",
                    attempts,
                    if attempts == 1 { "" } else { "s" }
                );
                println!();

                let rating = match attempts {
                    1 => "🏆 Impossible! Are you psychic?!",
                    2..=4 => "🌟 Outstanding! You're a natural.",
                    5..=7 => "👏 Well done! Solid guessing.",
                    8..=10 => "👍 Not bad! Room for improvement.",
                    _ => "😅 Got there in the end!",
                };
                println!("  Rating: {}", rating);
                println!();
                break;
            }
        }
    }
}
