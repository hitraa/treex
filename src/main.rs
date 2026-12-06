use std::io::{self, BufWriter, Write};
use std::process;

use clap::Parser;

use treex::cli::Cli;
use treex::format::render;
use treex::tree::build_tree;

fn main() {
    let cli = Cli::parse();

    let (root, stats) = match build_tree(&cli) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    if let Err(err) = render(&root, stats, &cli, &mut writer) {
        if err.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    }
    let _ = writer.flush();
}
