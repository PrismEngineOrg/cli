mod commands;
mod config;
mod exec;

use std::env;
use std::process::exit;

use commands::build::{cmd_build, cmd_clean, cmd_run};
use commands::info::{cmd_docs, cmd_doctor, cmd_info};
use commands::init::cmd_init;
use commands::platform::{cmd_platform_add, cmd_platform_list, cmd_platform_remove};
use commands::update::cmd_update;

fn print_help() {
    println!(
        "PrismEngine CLI (prism) v0.1.0\n\n\
         USAGE:\n\
           prism init <game_name> [--author <author>] [--platforms <p1,p2>]\n\
           prism build <platform|all>\n\
           prism run [desktop] [--no-build]\n\
           prism clean [platform|all]\n\
           prism platform add <platform> [--url <git_url>]\n\
           prism platform remove <platform>\n\
           prism platform list\n\
           prism info\n\
           prism doctor\n\
           prism docs\n\
           prism update [--version <tag>] [--list] [-y|--yes]\n\
           prism version\n\n\
         PLATFORMS:\n\
           desktop, wii, 3ds, gamecube, nds, switch, wiiu, ios, android"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return;
    }

    match args[0].as_str() {
        "init" => cmd_init(&args[1..]),
        "build" if args.len() >= 2 => cmd_build(&args[1]),
        "run" => cmd_run(&args[1..]),
        "clean" => cmd_clean(args.get(1).map(|s| s.as_str())),
        "platform" if args.len() >= 3 && args[1] == "add" => cmd_platform_add(&args[2..]),
        "platform" if args.len() >= 3 && (args[1] == "remove" || args[1] == "rm") => {
            cmd_platform_remove(&args[2])
        }
        "platform" if args.len() >= 2 && args[1] == "list" => cmd_platform_list(),
        "info" => cmd_info(),
        "doctor" => cmd_doctor(),
        "docs" => cmd_docs(),
        "update" => cmd_update(&args[1..]),
        "version" | "--version" | "-V" => println!("prism 0.1.0"),
        _ => {
            print_help();
            exit(1);
        }
    }
}
