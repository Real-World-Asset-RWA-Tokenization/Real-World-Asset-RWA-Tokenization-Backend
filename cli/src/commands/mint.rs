use clap::{Args, Subcommand};

#[derive(Args)]
pub struct TokenArgs {
    #[command(subcommand)]
    pub action: TokenAction,

    /// RPC endpoint
    #[arg(long, default_value = "https://soroban-testnet.stellar.org")]
    pub rpc_url: String,

    /// Network passphrase
    #[arg(long, default_value = "Test SDF Network ; September 2015")]
    pub network_passphrase: String,
}

#[derive(Subcommand)]
pub enum TokenAction {
    /// Mint new tokens
    Mint {
        /// Token contract ID
        #[arg(long)]
        token_id: String,

        /// Admin account address
        #[arg(long)]
        admin: String,

        /// Recipient address
        #[arg(long)]
        to: String,

        /// Amount to mint (in smallest units)
        #[arg(long)]
        amount: i128,
    },
    /// Burn tokens
    Burn {
        /// Token contract ID
        #[arg(long)]
        token_id: String,

        /// Admin account address
        #[arg(long)]
        admin: String,

        /// Address to burn from
        #[arg(long)]
        from: String,

        /// Amount to burn
        #[arg(long)]
        amount: i128,
    },
    /// Transfer tokens
    Transfer {
        /// Token contract ID
        #[arg(long)]
        token_id: String,

        /// Sender address
        #[arg(long)]
        from: String,

        /// Recipient address
        #[arg(long)]
        to: String,

        /// Amount to transfer
        #[arg(long)]
        amount: i128,
    },
    /// Get balance
    Balance {
        /// Token contract ID
        #[arg(long)]
        token_id: String,

        /// Address to check
        #[arg(long)]
        address: String,
    },
    /// Get total supply
    TotalSupply {
        /// Token contract ID
        #[arg(long)]
        token_id: String,
    },
}

pub fn execute(args: &TokenArgs) {
    match &args.action {
        TokenAction::Mint { token_id, admin, to, amount } => {
            println!("🪙 Mint Tokens\n");
            println!("  Token:  {}", token_id);
            println!("  Admin:  {}", admin);
            println!("  To:     {}", to);
            println!("  Amount: {}", amount);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", token_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- mint \\");
            println!("    --admin {} \\", admin);
            println!("    --to {} \\", to);
            println!("    --amount {}", amount);
        }
        TokenAction::Burn { token_id, admin, from, amount } => {
            println!("🔥 Burn Tokens\n");
            println!("  Token:  {}", token_id);
            println!("  Admin:  {}", admin);
            println!("  From:   {}", from);
            println!("  Amount: {}", amount);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", token_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- burn \\");
            println!("    --admin {} \\", admin);
            println!("    --from {} \\", from);
            println!("    --amount {}", amount);
        }
        TokenAction::Transfer { token_id, from, to, amount } => {
            println!("↗️  Transfer Tokens\n");
            println!("  Token:  {}", token_id);
            println!("  From:   {}", from);
            println!("  To:     {}", to);
            println!("  Amount: {}", amount);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", token_id);
            println!("    --source {} \\", from);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- transfer \\");
            println!("    --from {} \\", from);
            println!("    --to {} \\", to);
            println!("    --amount {}", amount);
        }
        TokenAction::Balance { token_id, address } => {
            println!("💳 Check Balance\n");
            println!("  Token:   {}", token_id);
            println!("  Address: {}", address);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", token_id);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- balance \\");
            println!("    --id {}", address);
        }
        TokenAction::TotalSupply { token_id } => {
            println!("📊 Total Supply\n");
            println!("  Token: {}", token_id);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", token_id);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- total_supply");
        }
    }
}
