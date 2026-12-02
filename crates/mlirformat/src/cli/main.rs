mod bc;
mod tblgen;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static JEMALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[derive(Parser)]
#[command(name = "mlirformat", version, about = "MLIR text ⇄ IR ⇄ typed Rust ops")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Tblgen(tblgen::Args),
    /// MLIR text ⇄ bytecode (`.mlirbc`)
    Bc(bc::Args),
}

fn main() -> ExitCode {
    let done = match Cli::parse().command {
        Command::Tblgen(args) => args.run(),
        Command::Bc(args) => args.run(),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
