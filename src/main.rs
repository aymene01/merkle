use clap::{Subcommand, Parser};

#[derive(Parser)]
#[command(name = "merkle", version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate playbook syntax
    Validate { path: String },
    /// Preview changes (Dry-run)
    Plan { path: String },
    /// Apply config to servers
    Apply { path: String },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate { path } => {
            println!("Validating playbook syntax: {}", path);
        }
        Commands::Plan { path } => {
            println!("Planning playbook: {}", path);
        }
        Commands::Apply { path } => {
            println!("Applying playbook: {}", path);
        }
    }
}