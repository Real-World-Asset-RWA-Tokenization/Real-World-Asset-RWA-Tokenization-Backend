use clap::{Args, Subcommand};

#[derive(Args)]
pub struct InvestorArgs {
    #[command(subcommand)]
    pub action: InvestorAction,

    /// RPC endpoint
    #[arg(long, default_value = "https://soroban-testnet.stellar.org")]
    pub rpc_url: String,

    /// Network passphrase
    #[arg(long, default_value = "Test SDF Network ; September 2015")]
    pub network_passphrase: String,
}

#[derive(Subcommand)]
pub enum InvestorAction {
    /// Register a new investor
    Register {
        /// Registry contract ID
        #[arg(long)]
        registry_id: String,

        /// Compliance contract ID
        #[arg(long)]
        compliance_id: Option<String>,

        /// Admin account address
        #[arg(long)]
        admin: String,

        /// Investor address to register
        #[arg(long)]
        investor: String,

        /// Investor jurisdiction
        #[arg(long)]
        jurisdiction: String,

        /// Whether investor is accredited
        #[arg(long)]
        accredited: bool,
    },
    /// Set KYC status for an investor
    Kyc {
        /// Contract ID (compliance or registry)
        #[arg(long)]
        contract_id: String,

        /// Admin account address
        #[arg(long)]
        admin: String,

        /// Investor address
        #[arg(long)]
        investor: String,

        /// KYC status (0=unknown, 1=pending, 2=approved, 3=rejected)
        #[arg(long)]
        status: u32,

        /// KYC provider reference (for registry)
        #[arg(long)]
        provider_ref: Option<String>,
    },
    /// Check investor status
    Status {
        /// Contract ID
        #[arg(long)]
        contract_id: String,

        /// Investor address
        #[arg(long)]
        investor: String,
    },
}

pub fn execute(args: &InvestorArgs) {
    match &args.action {
        InvestorAction::Register { registry_id, compliance_id, admin, investor, jurisdiction, accredited } => {
            println!("📝 Register Investor\n");
            println!("  Registry:     {}", registry_id);
            println!("  Admin:        {}", admin);
            println!("  Investor:     {}", investor);
            println!("  Jurisdiction: {}", jurisdiction);
            println!("  Accredited:   {}", accredited);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", registry_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- register \\");
            println!("    --admin {} \\", admin);
            println!("    --investor {} \\", investor);
            println!("    --jurisdiction \"{}\" \\", jurisdiction);
            println!("    --accredited {}", accredited);

            if let Some(compliance_id) = compliance_id {
                println!("\n  ℹ️  Also set KYC in compliance contract:");
                println!("  soroban contract invoke \\");
                println!("    --id {} \\", compliance_id);
                println!("    --source {} \\", admin);
                println!("    --rpc-url {} \\", args.rpc_url);
                println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
                println!("    -- set_kyc_status \\");
                println!("    --admin {} \\", admin);
                println!("    --investor {} \\", investor);
                println!("    --status 2");
            }
        }
        InvestorAction::Kyc { contract_id, admin, investor, status, provider_ref } => {
            let status_label = match status {
                0 => "Unknown",
                1 => "Pending",
                2 => "Approved",
                3 => "Rejected",
                _ => "Custom",
            };

            println!("🆔 KYC Update\n");
            println!("  Contract: {}", contract_id);
            println!("  Admin:    {}", admin);
            println!("  Investor: {}", investor);
            println!("  Status:   {} ({})", status, status_label);

            println!("\n  soroban contract invoke \\");
            println!("    --id {} \\", contract_id);
            println!("    --source {} \\", admin);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- set_kyc_status \\");
            println!("    --admin {} \\", admin);
            println!("    --investor {} \\", investor);
            println!("    --status {}", status);

            if let Some(ref_ref) = provider_ref {
                println!("\n  ℹ️  Also update registry KYC reference:");
                println!("  (use rwa-cli configure for registry updates)");
            }
        }
        InvestorAction::Status { contract_id, investor } => {
            println!("🔍 Investor Status\n");
            println!("  Contract: {}", contract_id);
            println!("  Investor: {}", investor);

            println!("\n  Query KYC Status:");
            println!("  soroban contract invoke \\");
            println!("    --id {} \\", contract_id);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- kyc_status \\");
            println!("    --investor {}", investor);

            println!("\n  Query Whitelist Status:");
            println!("  soroban contract invoke \\");
            println!("    --id {} \\", contract_id);
            println!("    --rpc-url {} \\", args.rpc_url);
            println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
            println!("    -- is_whitelisted \\");
            println!("    --investor {}", investor);
        }
    }
}
