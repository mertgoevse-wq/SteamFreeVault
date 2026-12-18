mod aurora_commands;
mod cli;
mod commands;
mod output;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;
use crate::output::print_error;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            print_error(json, 3, &format!("failed to start async runtime: {err}"));
            return ExitCode::from(3);
        }
    };

    match runtime.block_on(commands::run(cli)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let code = err.exit_code();
            print_error(json, code, &err.to_string());
            ExitCode::from(code)
        }
    }
}
