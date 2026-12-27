use clap::Parser;
use std::process::ExitCode;

mod browser;
mod engine;

#[derive(Parser)]
#[command(version, about = "Docker operator console for Linux")]
struct Args {
    #[arg(long, env = "DOCKER_HOST", default_value = DEFAULT_ENDPOINT)]
    host: String,
}

const DEFAULT_ENDPOINT: &str = "unix:///var/run/docker.sock";

fn main() -> ExitCode {
    let Err(error) = run(Args::parse()) else {
        return ExitCode::SUCCESS;
    };
    eprintln!(
        "dkr: {}",
        tui::escape_control(&tui::error_chain(&error))
    );
    ExitCode::FAILURE
}

#[tokio::main]
async fn run(args: Args) -> Result<(), browser::Error> {
    let engine = engine::Engine::connect(args.host).await?;
    browser::run(engine).await
}
