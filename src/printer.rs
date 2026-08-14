use crate::cli::Args;
use crate::rainbow::{rainbow, rgb_to_256};
use regex::Regex;
use std::io::Write;

pub struct Printer {
    ansi_re: Regex,
    csi_strip_re: Regex,
    truecolor: bool,
}

impl Printer {
    pub fn new(opts: &Args) -> Self {
        let ansi_re =
            Regex::new(r"(?s)((?:\x1b(?:[ -\/]+.|[\]PX^_][^\a\x1b]*|\[[0-?]*.|.))*)(.?)").unwrap();
        let csi_strip_re = Regex::new(r"\x1b\[[0-?]*[@JKPX]").unwrap();

        let truecolor = opts.truecolor || crate::rainbow::is_truecolor_env();

        Self {
            ansi_re,
            csi_strip_re,
            truecolor,
        }
    }

    pub fn process<W: Write>(
        &self,
        str: &str,
        opts: &Args,
        os: f64,
        chomped: bool,
        stdout: &mut W,
    ) {
        let s = str.replace('\t', "        ");

        if opts.animate {
            self.println_ani(&s, opts, os, chomped, stdout);
        } else {
            self.println_plain_locked(&s, opts, os, stdout);
            if chomped {
                let _ = stdout.write_all(b"\n");
            }
        }
    }

    fn println_plain_locked<W: Write>(&self, str: &str, opts: &Args, os: f64, stdout: &mut W) {
        for (i, cap) in self.ansi_re.captures_iter(str).enumerate() {
            let escapes = cap.get(1).map_or("", |m| m.as_str());
            let c = cap.get(2).map_or("", |m| m.as_str());

            if !c.is_empty() {
                let idx = os + (i as f64 / opts.spread);
                let (r, g, b) = rainbow(opts.freq, idx);

                if !escapes.is_empty() {
                    let _ = stdout.write_all(escapes.as_bytes());
                }

                if self.truecolor {
                    if opts.invert {
                        let _ = write!(stdout, "\x1b[48;2;{};{};{}m", r, g, b);
                    } else {
                        let _ = write!(stdout, "\x1b[38;2;{};{};{}m", r, g, b);
                    }
                } else {
                    let c_idx = rgb_to_256(r, g, b);
                    if opts.invert {
                        let _ = write!(stdout, "\x1b[48;5;{}m", c_idx);
                    } else {
                        let _ = write!(stdout, "\x1b[38;5;{}m", c_idx);
                    }
                }
                let _ = stdout.write_all(c.as_bytes());
                if opts.invert {
                    let _ = stdout.write_all(b"\x1b[49m");
                } else {
                    let _ = stdout.write_all(b"\x1b[39m");
                }
            } else if !escapes.is_empty() {
                let _ = stdout.write_all(escapes.as_bytes());
            }
        }
    }

    fn println_ani<W: Write>(
        &self,
        str: &str,
        opts: &Args,
        base_os: f64,
        chomped: bool,
        stdout: &mut W,
    ) {
        if str.is_empty() {
            if chomped {
                let _ = stdout.write_all(b"\n");
            }
            return;
        }

        let _ = stdout.write_all(b"\x1b7");
        let _ = stdout.flush();

        let mut current_os = base_os;
        let mut current_str = str.to_string();

        for _ in 0..opts.duration {
            let _ = stdout.write_all(b"\x1b8");
            current_os += opts.spread;
            self.println_plain_locked(&current_str, opts, current_os, stdout);
            let _ = stdout.flush();

            let next_str = self.csi_strip_re.replace_all(&current_str, "");
            current_str = next_str.into_owned();

            std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / opts.speed));
        }

        if chomped {
            let _ = stdout.write_all(b"\n");
        }
    }
}
