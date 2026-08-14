use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about = "The rainbow road to cat", long_about = None)]
pub struct Args {
    #[arg(short = 'p', long, default_value = "3.0")]
    pub spread: f64,

    #[arg(short = 'F', long, default_value = "0.1")]
    pub freq: f64,

    #[arg(short = 'S', long, default_value = "0")]
    pub seed: i32,

    #[arg(short = 'a', long)]
    pub animate: bool,

    #[arg(short = 'd', long, default_value = "12")]
    pub duration: u32,

    #[arg(short = 's', long, default_value = "20.0")]
    pub speed: f64,

    #[arg(short = 'i', long)]
    pub invert: bool,

    #[arg(short = 't', long)]
    pub truecolor: bool,

    #[arg(short = 'f', long)]
    pub force: bool,

    #[arg(name = "FILE")]
    pub files: Vec<String>,
}
