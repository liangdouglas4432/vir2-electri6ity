//! Minimal command-line interface for the Vir2 Electri6Ity helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Vir2 Electri6Ity v4.2.26 - Windows helper\n\
     \n\
     USAGE:\n\
         vir2-electri6ity-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Vir2 Electri6Ity\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Vir2 Electri6Ity and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
