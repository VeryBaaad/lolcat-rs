mod cli;
mod printer;
mod rainbow;

use clap::Parser;
use std::fs::File;
use std::io::{self, BufRead, IsTerminal, Write};

fn main() {
    let args = cli::Args::parse();

    if args.spread < 0.1 {
        eprintln!("error: The argument '--spread <SPREAD>' requires a value >= 0.1");
        std::process::exit(1);
    }
    if args.speed < 0.1 {
        eprintln!("error: The argument '--speed <SPEED>' requires a value >= 0.1");
        std::process::exit(1);
    }

    let use_color = args.force || io::stdout().is_terminal();

    let files: Vec<String> = if args.files.is_empty() {
        vec!["-".to_string()]
    } else {
        args.files.clone()
    };

    if !use_color {
        for file in files {
            if file == "-" {
                let stdin = io::stdin();
                let mut stdout = io::stdout();
                let _ = io::copy(&mut stdin.lock(), &mut stdout);
            } else {
                match File::open(&file) {
                    Ok(mut f) => {
                        let mut stdout = io::stdout();
                        let _ = io::copy(&mut f, &mut stdout);
                    }
                    Err(e) => {
                        eprintln!("lolcat: {}: {}", file, e);
                        std::process::exit(1);
                    }
                }
            }
        }
        return;
    }

    let mut initial_os = args.seed as f64;
    if args.seed == 0 {
        initial_os = rand::random::<u8>() as f64;
    }

    let printer = printer::Printer::new(&args);

    if args.animate {
        let _ = io::stdout().write_all(b"\x1b[?25l");
    }

    let mut line_index = 0;
    let mut stdout = io::stdout().lock();

    for file in files {
        let mut reader: Box<dyn BufRead> = if file == "-" {
            Box::new(io::BufReader::new(io::stdin()))
        } else {
            match File::open(&file) {
                Ok(f) => Box::new(io::BufReader::new(f)),
                Err(e) => {
                    eprintln!("lolcat: {}: {}", file, e);
                    std::process::exit(1);
                }
            }
        };

        let mut line = String::new();
        loop {
            line.clear();
            let bytes_read = match reader.read_line(&mut line) {
                Ok(n) => n,
                Err(e) => {
                    eprintln!("lolcat: read error: {}", e);
                    std::process::exit(1);
                }
            };
            if bytes_read == 0 {
                break;
            }

            let chomped = line.ends_with('\n');
            if chomped {
                line.pop();
                if line.ends_with('\r') {
                    line.pop();
                }
            } else {
                if line.ends_with('\r') {
                    line.pop();
                }
            }

            let os = initial_os + line_index as f64;
            printer.process(&line, &args, os, chomped, &mut stdout);
            line_index += 1;
        }
    }

    drop(stdout);

    if args.animate && io::stdout().is_terminal() {
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x1b[m\x1b[?25h\x1b[?1;5;2004l");
    }
}
