// SPDX-License-Identifier: GPL-3.0-only

//! The `nvdev-mcp` binary: the lab as an MCP server on standard input and output.

#![forbid(unsafe_code)]

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, ValueEnum};
use nvdev_lab::policy::Destination;
use nvdev_lab::{Lab, LabConfig};
use nvdev_mcp::LabServer;
use rmcp::ServiceExt;

/// The development lab as an MCP server on standard input and output.
#[derive(Debug, Parser)]
#[command(name = "nvdev-mcp", version, about, long_about = None)]
struct Cli {
    /// The folder of the lab store. It must be outside every git repository.
    /// Default: the variable `RAUL_LAB_STORE`, then `$XDG_STATE_HOME/raul-lab`.
    #[arg(long, value_name = "DIR")]
    store: Option<PathBuf>,
    /// The engine program to drive. Default: the variable `RAUL_LAB_ENGINE`.
    #[arg(long, value_name = "FILE")]
    engine: Option<PathBuf>,
    /// Where tool results go. `local` is only for a development session on this machine.
    #[arg(long, value_enum, default_value_t = Target::Remote)]
    destination: Target,
}

/// Where tool results go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Target {
    /// To a model or a service off this machine: only shareable results.
    Remote,
    /// To a development session on this machine.
    Local,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = LabConfig::from_settings(cli.store, cli.engine, |key| std::env::var_os(key))?;
    let destination = match cli.destination {
        Target::Remote => Destination::Remote,
        Target::Local => Destination::LocalSession,
    };
    let server = LabServer::new(Lab::open(config)?, destination);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let running = server.serve(rmcp::transport::stdio()).await?;
            running.waiting().await?;
            Ok(())
        })
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn the_command_definition_is_consistent_and_defaults_to_remote() {
        Cli::command().debug_assert();
        let cli = Cli::try_parse_from(["nvdev-mcp"]).unwrap();
        assert_eq!(cli.destination, Target::Remote);
        let cli = Cli::try_parse_from(["nvdev-mcp", "--destination", "local"]).unwrap();
        assert_eq!(cli.destination, Target::Local);
    }
}
