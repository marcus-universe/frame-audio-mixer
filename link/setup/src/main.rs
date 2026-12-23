//! The Windows setup of Frame Audio Link.
//!
//! One window for the whole life of the program: it installs the add-on,
//! chooses how many sound devices there are and what they are called, changes
//! that later, and removes everything again. `--uninstall` opens it with that
//! question, `--screenshot DIR` draws its pages for the documentation.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod plan;
mod text;
mod ui;
mod work;

use std::path::PathBuf;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let screenshots = args.iter().position(|arg| arg == "--screenshot").map(|at| PathBuf::from(args.get(at + 1).map_or(".", String::as_str)));
    if screenshots.is_none() {
        work::clean_temp();
        match work::hand_over() {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(err) => work::log(&format!("{err:#}")),
        }
    }
    let lang = text::Lang::detect(work::settings_dir().as_deref());
    ui::run(lang, args.iter().any(|arg| arg == "--uninstall"), screenshots)
}
