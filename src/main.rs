use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "crusch")]
#[command(about = "Cron + Rust + Scheduler: Imutável e determinístico.", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start Ratatui
    Tui,

    /// Run a task immediately
    Run { name: String },

    /// Get details about all tasks (./crusch.exe tasks) or Get details about a specific task (./crusch.exe tasks backup)
    Tasks {
        name: Option<String>,
        #[arg(short, long)]
        on: Option<bool>,
    },

    /// Get logs from a task, with the option to wait for changes
    Logs { task: String, wait: Option<bool> },

    /// Install as service
    Install,

    /// Uninstall service
    Uninstall,
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Tui) => {
            println!("STARTING_TUI");
        }
        Some(Commands::Run { name }) => {
            println!("RUN_TASK");
        }
        Some(Commands::Tasks { name, on }) => {
            println!("GET_TASK");
        }
        Some(Commands::Logs { task, wait }) => {
            println!("GET_TASK_LOGS");
        }
        Some(Commands::Install) => {
            println!("INSTALLING_SERVICE");
        }
        Some(Commands::Uninstall) => {
            println!("REMOVING_SERVICE");
        }
        None => {
            // Default run is to open ratatui
            println!("DEFAULT_MODE_TUI");
        }
    }
}
