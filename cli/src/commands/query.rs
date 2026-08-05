use clap::{Args, Subcommand};

use crate::rpc::SorobanRpc;

#[derive(Args)]
pub struct QueryArgs {
    #[command(subcommand)]
    pub action: QueryAction,

    /// RPC endpoint
    #[arg(long, default_value = "https://soroban-testnet.stellar.org")]
    pub rpc_url: String,

    /// Network passphrase
    #[arg(long, default_value = "Test SDF Network ; September 2015")]
    pub network_passphrase: String,
}

#[derive(Subcommand)]
#[allow(clippy::enum_variant_names)]
pub enum QueryAction {
    /// Query token metadata
    TokenInfo {
        /// Token contract ID
        #[arg(long)]
        token_id: String,
    },
    /// Query compliance settings
    ComplianceInfo {
        /// Compliance contract ID
        #[arg(long)]
        compliance_id: String,
    },
    /// Query dividend status
    DividendInfo {
        /// Dividend contract ID
        #[arg(long)]
        dividend_id: String,
    },
    /// Query investor registry
    RegistryInfo {
        /// Registry contract ID
        #[arg(long)]
        registry_id: String,
    },
}

fn query_scalar(rpc: &SorobanRpc, contract_id: &str, function: &str) -> String {
    match rpc.query(contract_id, function, &[]) {
        Ok(val) => format!("{}", val),
        Err(e) => format!("Error: {}", e),
    }
}

pub fn execute(args: &QueryArgs) {
    let rpc = SorobanRpc::new(&args.rpc_url, &args.network_passphrase);

    match &args.action {
        QueryAction::TokenInfo { token_id } => {
            println!("📄 Token Information");
            println!("  Contract: {}", token_id);

            match rpc.get_latest_ledger() {
                Ok(ledger) => {
                    println!("  Ledger:   {}", ledger["sequence"]);
                }
                Err(e) => println!("  RPC:      {}", e),
            }

            println!();
            for func in &["name", "symbol", "decimals", "total_supply", "get_admin", "is_paused_func"] {
                println!("  {} = {}", func, query_scalar(&rpc, token_id, func));
            }
        }
        QueryAction::ComplianceInfo { compliance_id } => {
            println!("🛡️  Compliance Information");
            println!("  Contract: {}", compliance_id);

            println!();
            println!("  is_paused = {}", query_scalar(&rpc, compliance_id, "is_paused"));
            println!();
            println!("  get_allowed_jurisdictions = {}", query_scalar(&rpc, compliance_id, "get_allowed_jurisdictions"));
        }
        QueryAction::DividendInfo { dividend_id } => {
            println!("💰 Dividend Information");
            println!("  Contract: {}", dividend_id);

            println!();
            for func in &["total_dividend_deposited", "total_distributed", "total_undistributed", "dist_per_share", "total_snapshot", "snapshot_ledger"] {
                println!("  {} = {}", func, query_scalar(&rpc, dividend_id, func));
            }
        }
        QueryAction::RegistryInfo { registry_id } => {
            println!("📋 Registry Information");
            println!("  Contract: {}", registry_id);

            println!();
            for func in &["get_investor_count", "get_admin"] {
                println!("  {} = {}", func, query_scalar(&rpc, registry_id, func));
            }
        }
    }
}
