//! Minimal command-line interface for the Impact Soundworks Shreddage 3 Stratus helper binary.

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
    "Impact Soundworks Shreddage 3 Stratus v1.4.11 - Windows helper\n\
     \n\
     USAGE:\n\
         impact-soundworks-shreddage-3-stratus-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Impact Soundworks Shreddage 3 Stratus\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Impact Soundworks Shreddage 3 Stratus and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
