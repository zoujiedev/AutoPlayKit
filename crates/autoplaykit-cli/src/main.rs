use clap::{Parser, Subcommand};
use tracing::info;

#[derive(Debug, Parser)]
#[command(name = "autoplaykit")]
#[command(about = "Automation SDK tooling for game workflows")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    InspectWindow {
        #[arg(long)]
        title: String,
    },
    CaptureWindow {
        #[arg(long)]
        title: String,
    },
    RunTask {
        #[arg(long)]
        adapter: String,
        #[arg(long)]
        task: String,
    },
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    info!(?cli.command, "received command");

    match cli.command {
        Command::InspectWindow { title } => {
            println!("inspect-window is not implemented yet: title={title}");
        }
        Command::CaptureWindow { title } => {
            println!("capture-window is not implemented yet: title={title}");
        }
        Command::RunTask { adapter, task } => {
            println!("run-task is not implemented yet: adapter={adapter}, task={task}");
        }
    }
}
