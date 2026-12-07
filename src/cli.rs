//! _argparse_ and cli-stuff.

use std::{env, io, process::exit};

use crate::{app, custom_live::live_calc};

#[derive(Debug)]
pub struct Config {
    pub debug: bool,
}

enum LiveCalcChoice {
    Rat,
    Custom,
}

// const MANIFEST: &str = include_str!(env!("CARGO_MANIFEST_PATH"));
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// # TODO:
/// - [ ] Make some flags overwrite values from `Config`
///   - (--verbose|-v)
pub fn run(cfg: &Config) -> io::Result<()> {
    let mut args = env::args();
    let arg_0 = args.next().expect("$0 is always defined (I think)");
    let help_msg = format!(
        "Usage: {arg_0} [OPTION]

Run an interactive calculate that evaluates answer while you type.

Options:
    -c, --custom    Choose the custom \"tui\" version
    -r, --rat       Explicitly choose the ratatui version (default)

    -h, --help      print this message and exit
    -v, --version   print the version and exit
"
    );

    let mut live_calc_choice = LiveCalcChoice::Rat;
    for a in args {
        match a.as_str() {
            "-c" | "--custom" => live_calc_choice = LiveCalcChoice::Custom,
            "-r" | "--rat" => live_calc_choice = LiveCalcChoice::Rat,
            "-h" | "--help" => {
                println!("{help_msg}");
                exit(0);
            }
            "-v" | "--version" => {
                println!("{VERSION}");
                exit(0);
            }
            _ => {
                eprintln!("Unknown argument: {a}");
                std::process::exit(101);
            }
        }
    }
    match live_calc_choice {
        LiveCalcChoice::Rat => {
            let rat = ratatui::run(|terminal| app::App::new().run(terminal))?;
            if cfg.debug {
                println!("{:?}", rat.tokens);
            }
        }
        LiveCalcChoice::Custom => live_calc()?,
    }

    Ok(())
}
