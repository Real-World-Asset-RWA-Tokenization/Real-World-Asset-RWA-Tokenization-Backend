use clap::{Args, Subcommand};

#[derive(Args)]
pub struct DividendArgs {
    #[command(subcommand)]
    pub action: DividendAction,

    /// RPC endpoint
    #[arg(long, default_value = "https://soroban-testnet.stellar.org")]
    pub rpc_url: String,

    /// Network passphrase
    #[arg(long, default_value = "Test SDF Network ; September 2015")]
    pub network_passphrase: String,
}

#[derive(Subcommand)]
pub enum DividendAction {
    /// Deposit dividend/yield
    Deposit {
        /// Dividend contract ID
        #[arg(long)]
        dividend_id: String,

        /// Admin account address
        #[arg(long)]
        admin: String,

        /// Amount to deposit
        #[arg(long)]
        amount: i128,
    },
    /// Take balance snapshot
    Snapshot {
        /// Dividend contract ID
        #[arg(long)]
        dividend_id: String,

        /// Admin account address
        #[arg(long)]
        admin: String,

        /// Token contract ID (for verification)
        #[arg(long)]
        token_id: Option<String>,
    },
    /// Distribute dividends to token holders
    Distribute {
        /// Dividend contract ID
        #[arg(long)]
        dividend_id: String,

        /// Admin account address
        #[arg(long)]
        admin: String,
    },
    /// Claim dividends as an investor
    Claim {
        /// Dividend contract ID
        #[arg(long)]
        dividend_id: String,

        /// Investor address
        #[arg(long)]
        investor: String,
    },
    /// Check pending dividend
    Pending {
        /// Dividend contract ID
        #[arg(long)]
        dividend_id: String,

        /// Investor address
        #[arg(long)]
        investor: String,
    },
}

pub fn execute(args: &DividendArgs) {
    match &args.action {
        DividendAction::Deposit { dividend_id, admin, amount } => {
            println!("💰 Deposit Dividend\n");
            println!("  Dividend Contract: {}", dividend_id);
            println!("  Admin: {}", admin);
            println!("  Amount: {}", amount);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", dividend_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- deposit_dividend \\");
            println!("    --admin {} \\", admin);
            println!("    --amount {}", amount);
        }
        DividendAction::Snapshot { dividend_id, admin, token_id } => {
            println!("📸 Take Balance Snapshot\n");
            println!("  Dividend Contract: {}", dividend_id);
            println!("  Admin: {}", admin);
            if let Some(token) = token_id {
                println!("  Token Contract: {}", token);
            }

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", dividend_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- snapshot \\");
            println!("    --admin {}", admin);
        }
        DividendAction::Distribute { dividend_id, admin } => {
            println!("📤 Distribute Dividends\n");
            println!("  Dividend Contract: {}", dividend_id);
            println!("  Admin: {}", admin);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", dividend_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- distribute \\");
            println!("    --admin {}", admin);
        }
        DividendAction::Claim { dividend_id, investor } => {
            println!("🤲 Claim Dividends\n");
            println!("  Dividend Contract: {}", dividend_id);
            println!("  Investor: {}", investor);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", dividend_id);
            println!("    --source {} \\", investor);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- claim \\");
            println!("    --investor {}", investor);
        }
        DividendAction::Pending { dividend_id, investor } => {
            println!("⏳ Check Pending Dividend\n");
            println!("  Dividend Contract: {}", dividend_id);
            println!("  Investor: {}", investor);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", dividend_id);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- pending_dividend \\");
            println!("    --investor {}", investor);
        }
    }
}
