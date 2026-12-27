use std::io::{self, BufRead};

use punto_linux::{convert_layout, Layout};

fn main() {
    println!("Punto Linux core prototype (RU ↔ EN)");
    println!("Enter a word; type :q to quit. Each line is converted both ways.");

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim() == ":q" {
            break;
        }
        println!("EN → RU: {}", convert_layout(&line, Layout::English));
        println!("RU → EN: {}", convert_layout(&line, Layout::Russian));
    }
}

