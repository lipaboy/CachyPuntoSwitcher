use std::io::{self, BufRead, Read, Write};
use std::process::{Command, Stdio};

use punto_linux::{convert_by_script, convert_layout, Layout};

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("switch-clipboard") {
        if let Err(error) = switch_clipboard() {
            eprintln!("punto-linux: {error}");
            std::process::exit(1);
        }
        return;
    }

    println!("Punto Linux core prototype (RU ↔ EN)");
    println!("Enter text; type :q to quit. Each line is converted both ways.");
    println!("For clipboard mode, run: punto-linux switch-clipboard");

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim() == ":q" {
            break;
        }
        println!("EN → RU: {}", convert_layout(&line, Layout::English));
        println!("RU → EN: {}", convert_layout(&line, Layout::Russian));
    }
}

fn switch_clipboard() -> Result<(), Box<dyn std::error::Error>> {
    let mut child = Command::new("wl-paste")
        .arg("--no-newline")
        .stdout(Stdio::piped())
        .spawn()?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .expect("piped stdout")
        .read_to_end(&mut bytes)?;
    let status = child.wait()?;
    if !status.success() {
        return Err("wl-paste could not read the Wayland clipboard".into());
    }

    let text = String::from_utf8(bytes)?;
    let converted = convert_by_script(&text).ok_or("clipboard has no Latin or Cyrillic letters")?;
    let mut child = Command::new("wl-copy").stdin(Stdio::piped()).spawn()?;
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(converted.as_bytes())?;
    if !child.wait()?.success() {
        return Err("wl-copy could not write the Wayland clipboard".into());
    }
    Ok(())
}
