use clap::Args;

#[derive(Args)]
pub struct ConfigureArgs {
    /// Contract ID of the deployed RWA token
    #[arg(long)]
    pub token_id: String,

    /// Contract ID of the compliance contract
    #[arg(long)]
    pub compliance_id: Option<String>,

    /// Contract ID of the dividend contract
    #[arg(long)]
    pub dividend_id: Option<String>,

    /// Contract ID of the investor registry
    #[arg(long)]
    pub registry_id: Option<String>,

    /// Allowed jurisdictions (comma-separated)
    #[arg(long)]
    pub jurisdictions: Option<String>,

    /// Default transfer limit
    #[arg(long)]
    pub default_limit: Option<i128>,

    /// Admin account address
    #[arg(long)]
    pub admin: String,

    /// RPC endpoint
    #[arg(long, default_value = "https://soroban-testnet.stellar.org")]
    pub rpc_url: String,

    /// Network passphrase
    #[arg(long, default_value = "Test SDF Network ; September 2015")]
    pub network_passphrase: String,
}

pub fn execute(args: &ConfigureArgs) {
    println!("🔧 Configure RWA Token Contracts\n");

    println!("Token Contract ID: {}", args.token_id);
    println!("Admin: {}", args.admin);

    if let Some(compliance) = &args.compliance_id {
        println!("\n🔗 Link Compliance Contract:");
        println!("  soroban contract invoke \\");
        println!("    --id {} \\", args.token_id);
        println!("    --source {} \\", args.admin);
        println!("    --rpc-url {} \\", args.rpc_url);
        println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
        println!("    -- set_compliance \\");
        println!("    --admin {} \\", args.admin);
        println!("    --compliance {}", compliance);
    }

    if let Some(dividend) = &args.dividend_id {
        println!("\n🔗 Link Dividend Contract:");
        println!("  soroban contract invoke \\");
        println!("    --id {} \\", args.token_id);
        println!("    --source {} \\", args.admin);
        println!("    --rpc-url {} \\", args.rpc_url);
        println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
        println!("    -- set_dividend \\");
        println!("    --admin {} \\", args.admin);
        println!("    --dividend {}", dividend);
    }

    if let Some(jurisdictions) = &args.jurisdictions {
        println!("\n🌍 Configure Jurisdictions:");
        let jurs: Vec<&str> = jurisdictions.split(',').collect();
        println!("  soroban contract invoke \\");
        println!("    --id {} \\", args.compliance_id.as_deref().unwrap_or("<compliance_id>"));
        println!("    --source {} \\", args.admin);
        println!("    --rpc-url {} \\", args.rpc_url);
        println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
        println!("    -- set_allowed_jurisdictions \\");
        for j in &jurs {
            println!("    --jurisdictions \"{}\" \\", j.trim());
        }
        println!("    --admin {}", args.admin);
    }

    if let Some(limit) = args.default_limit {
        println!("\n💰 Set Default Transfer Limit: {}", limit);
        println!("  soroban contract invoke \\");
        println!("    --id {} \\", args.compliance_id.as_deref().unwrap_or("<compliance_id>"));
        println!("    --source {} \\", args.admin);
        println!("    --rpc-url {} \\", args.rpc_url);
        println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
        println!("    -- set_default_transfer_limit \\");
        println!("    --admin {} \\", args.admin);
        println!("    --limit {}", limit);
    }

    if let Some(registry) = &args.registry_id {
        println!("\n📋 Initialize Investor Registry:");
        println!("  soroban contract invoke \\");
        println!("    --id {} \\", registry);
        println!("    --source {} \\", args.admin);
        println!("    --rpc-url {} \\", args.rpc_url);
        println!("    --network-passphrase \"{}\" \\", args.network_passphrase);
        println!("    -- initialize \\");
        println!("    --admin {}", args.admin);
    }
}
