use clap::Parser;
use insightron::cli::CliArgs;
use insightron::runner::run_cli;

fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();
    run_cli(args)
}
