use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Write};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use punto_linux::{convert_by_script, convert_layout, Layout};

const PORTAL_HELPER: &str = include_str!("../scripts/portal_selection.py");

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("switch-clipboard") => {
            if let Err(error) = switch_clipboard() {
                eprintln!("punto-linux: {error}");
                std::process::exit(1);
            }
            return;
        }
        Some("switch-selection") => {
            match switch_selection() {
                Ok(()) => {
                    record_diagnostic("completed");
                    notify("Selected text converted.");
                }
                Err(error) => {
                    let message = error.to_string();
                    record_diagnostic(&format!("error: {message}"));
                    eprintln!("punto-linux: {message}");
                    notify(&message);
                    std::process::exit(1);
                }
            }
            return;
        }
        _ => {}
    }

    println!("Punto Linux core prototype (RU ↔ EN)");
    println!("Enter text; type :q to quit. Each line is converted both ways.");
    println!("For clipboard mode, run: punto-linux switch-clipboard");
    println!("For direct selection replacement, run: punto-linux switch-selection");

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim() == ":q" {
            break;
        }
        println!("EN → RU: {}", convert_layout(&line, Layout::English));
        println!("RU → EN: {}", convert_layout(&line, Layout::Russian));
    }
}

fn switch_selection() -> Result<(), Box<dyn std::error::Error>> {
    let mut child = Command::new("python3")
        .arg("-c")
        .arg(PORTAL_HELPER)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut size = [0; 8];
    if let Err(error) = stdout.read_exact(&mut size) {
        let mut detail = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_string(&mut detail);
        }
        let _ = child.wait();
        if detail.trim().is_empty() {
            return Err(error.into());
        }
        return Err(detail.trim().to_owned().into());
    }
    let size = u64::from_be_bytes(size);
    if size == 0 {
        drop(child.stdin.take());
        let _ = child.wait();
        return Err("no selected text was copied".into());
    }
    if size > 16 * 1024 * 1024 {
        let _ = child.kill();
        return Err("selected text is larger than 16 MiB".into());
    }
    let mut selected = vec![0; size as usize];
    stdout.read_exact(&mut selected)?;
    let selected = String::from_utf8(selected)?;
    let converted =
        convert_by_script(&selected).ok_or("selection has no Latin or Cyrillic letters")?;

    let mut stdin = child.stdin.take().expect("piped stdin");
    stdin.write_all(&(converted.len() as u64).to_be_bytes())?;
    stdin.write_all(converted.as_bytes())?;
    drop(stdin);
    if !child.wait()?.success() {
        return Err("KDE did not accept the direct keyboard input".into());
    }
    Ok(())
}

fn notify(message: &str) {
    let _ = Command::new("notify-send")
        .arg("Punto Linux")
        .arg(message)
        .status();
}

fn record_diagnostic(message: &str) {
    let state_home = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".local/state"))
        });
    let Some(state_home) = state_home else {
        return;
    };
    let directory = state_home.join("punto-linux");
    if fs::create_dir_all(&directory).is_err() {
        return;
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    if let Ok(mut log) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join("last-run.log"))
    {
        let _ = writeln!(log, "{timestamp} {message}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(
                directory.join("last-run.log"),
                fs::Permissions::from_mode(0o600),
            );
            let _ = fs::set_permissions(&directory, fs::Permissions::from_mode(0o700));
        }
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
