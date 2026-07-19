use std::collections::VecDeque;

use clap::{ArgMatches, parser::ValuesRef};

use crate::cli::build_cli;

mod cli;
mod client;

fn main() {
    let matches = build_cli().get_matches();

    match matches.subcommand() {
        Some(("start", sub_matches)) => {
            handle_start(sub_matches);
        }
        _ => {
            println!("Usage: downget <start|stop> [options]");
            eprintln!("{}", cli::build_cli().render_usage());
        }
    }
}

fn handle_start(sub_matches: &ArgMatches) {
    let proxy = sub_matches.get_one::<String>("proxy");
    let silent = sub_matches.get_flag("silent");
    let urls: Vec<&String> = sub_matches
        .get_many::<String>("urls")
        .expect("urls required")
        .collect();
    let outputs: Vec<&String> = sub_matches
        .get_many::<String>("output_files")
        .unwrap()
        .collect();
    todo!(); // start downloading
}
