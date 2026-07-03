use clap::{Parser, Subcommand};

mod commands;
mod rpc;

#[derive(Parser)]
#[command(name = "rwa-cli")]
#[command(about = "Real-World Asset Tokenization CLI - Deploy and manage RWA tokens on Stellar/Soroban")]
#[command(version = "1.0.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Deploy RWA token contracts (token, compliance, registry, dividend)
    Deploy(commands::deploy::DeployArgs),

    /// Configure compliance settings
    Configure(commands::configure::ConfigureArgs),

    /// Manage investors
    Investor(commands::investor::InvestorArgs),

    /// Mint or burn RWA tokens
    Token(commands::mint::TokenArgs),

    /// Manage dividend distribution
    Dividend(commands::dividend::DividendArgs),

    /// Query contract state
    Query(commands::query::QueryArgs),
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Deploy(args) => commands::deploy::execute(args),
        Commands::Configure(args) => commands::configure::execute(args),
        Commands::Investor(args) => commands::investor::execute(args),
        Commands::Token(args) => commands::mint::execute(args),
        Commands::Dividend(args) => commands::dividend::execute(args),
        Commands::Query(args) => commands::query::execute(args),
    }
}
