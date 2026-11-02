use std::error::Error;
use std::io;
use std::process::ExitCode;

use clap::Parser;

mod cli;
mod commands;
mod error;
mod output;
mod parse;
mod query;

use cli::{Cli, Command};
use commands::Outcome;
use error::MddError;
use query::Options;

fn main() -> ExitCode {
    #[cfg(unix)]
    // SAFETY: restoring the default SIGPIPE disposition before any threads start.
    #[allow(unsafe_code)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let Cli {
        command,
        format,
        strict,
        all_files,
    } = Cli::parse();
    let opts = Options { strict, all_files };

    let format = output::resolve_format(format);

    let stdout = io::stdout();
    let mut out = stdout.lock();
    let out = &mut out;
    let result = match command {
        Command::Toc(args) => commands::toc::run(&args, format, opts, out),
        Command::Sec(args) => commands::sec::run(&args, format, opts, out),
        Command::At(args) => commands::at::run(&args, format, opts, out),
        Command::Map(args) => commands::map::run(&args, format, opts, out),
        Command::Find(args) => commands::find::run(&args, format, opts, out),
        Command::Fm(args) => commands::fm::run(&args, format, opts, out),
        Command::Links(args) => commands::links::run(&args, format, opts, out),
        Command::Agg(args) => commands::agg::run(&args, format, opts, out),
        Command::Parts(args) => commands::parts::run(&args, format, opts, out),
        Command::Stats(args) => commands::stats::run(&args, format, opts, out),
    };

    match result {
        Ok(Outcome::Found) => ExitCode::SUCCESS,
        Ok(Outcome::NothingFound(detail)) => {
            eprintln!("mdd: no match: {detail}");
            ExitCode::from(1)
        }
        Ok(Outcome::BrokenLinks) => ExitCode::from(1),
        Err(err) => {
            report(&err);
            ExitCode::from(2)
        }
    }
}

/// Prints `mdd: error[<code>]: <message>` and one `  caused by: <source>` line per source.
fn report(err: &MddError) {
    eprintln!("mdd: error[{}]: {err}", err.code());
    let mut source = err.source();
    while let Some(cause) = source {
        eprintln!("  caused by: {cause}");
        source = cause.source();
    }
}
