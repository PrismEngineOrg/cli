mod commands;
mod config;
mod exec;
mod platforms;

use clap::{Parser, Subcommand};

use commands::build::{cmd_build, cmd_clean, cmd_run};
use commands::info::{cmd_docs, cmd_doctor, cmd_info};
use commands::init::cmd_init;
use commands::platform::{cmd_platform_add, cmd_platform_list, cmd_platform_remove};
use commands::update::cmd_update;

#[derive(Parser)]
#[command(
    name = "prism",
    version,
    about = "PrismEngine CLI for creating, configuring, and building multi-platform games",
    after_help = "PLATFORMS:\n  desktop, wii, 3ds, gamecube, nds, switch, wiiu, ios, android"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new PrismEngine game project
    Init {
        /// Arguments passed to init (e.g. <game_name> [--author <author>] [--platforms <p1,p2>])
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Build for a target platform or 'all'
    Build {
        /// Target platform (desktop, wii, 3ds, gamecube, nds, switch, wiiu, ios, android, all)
        platform: String,
    },
    /// Build and run on a target platform
    Run {
        /// Target platform
        #[arg(default_value = "desktop")]
        platform: String,
        /// Skip building before running
        #[arg(long)]
        no_build: bool,
    },
    /// Clean build and dist directories
    Clean {
        /// Target platform or 'all'
        target: Option<String>,
    },
    /// Manage installed platforms
    Platform {
        #[command(subcommand)]
        action: PlatformAction,
    },
    /// Show current project information
    Info,
    /// Check environment and installed tools
    Doctor,
    /// Open PrismEngine documentation
    Docs,
    /// Update PrismEngine CLI
    Update {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Print CLI version
    Version,
}

#[derive(Subcommand)]
enum PlatformAction {
    /// Add a platform to the project
    Add {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Remove a platform from the project
    #[command(alias = "rm")]
    Remove { platform: String },
    /// List supported and installed platforms
    List,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { args } => cmd_init(&args),
        Commands::Build { platform } => cmd_build(&platform),
        Commands::Run { platform, no_build } => cmd_run(&platform, no_build),
        Commands::Clean { target } => cmd_clean(target.as_deref()),
        Commands::Platform { action } => match action {
            PlatformAction::Add { args } => cmd_platform_add(&args),
            PlatformAction::Remove { platform } => cmd_platform_remove(&platform),
            PlatformAction::List => cmd_platform_list(),
        },
        Commands::Info => cmd_info(),
        Commands::Doctor => cmd_doctor(),
        Commands::Docs => cmd_docs(),
        Commands::Update { args } => cmd_update(&args),
        Commands::Version => println!("prism {}", env!("CARGO_PKG_VERSION")),
    }
}
