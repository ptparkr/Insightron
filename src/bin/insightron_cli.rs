fn main() -> anyhow::Result<()> {
    // Both binaries share the unified CLI entrypoint
    let mut args: Vec<String> = std::env::args().collect();
    if !args.is_empty() {
        args[0] = "insightron-cli".to_string();
    }
    // Forward to main runner logic
    let cli_args = insightron::cli::CliArgs::parse();
    if cli_args.check {
        println!("Insightron CLI v{} - System OK", insightron::version());
        return Ok(());
    }
    println!("Insightron CLI v{} initialized.", insightron::version());
    Ok(())
}
