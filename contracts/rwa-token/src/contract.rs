use soroban_sdk::{
    contract, contracterror, contractimpl, panic_with_error,
    Address, Env, IntoVal, String, Symbol, Val, Vec,
};

use crate::storage;

#[contracterror]
#[derive(Debug, PartialEq)]
pub enum RwaTokenError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    InsufficientBalance = 3,
    InsufficientAllowance = 4,
    ComplianceCheckFailed = 5,
    ContractPaused = 6,
    ZeroAmount = 7,
    SelfTransfer = 8,
    InvalidLiveUntil = 9,
}

#[contract]
pub struct RwaToken;

#[contractimpl]
impl RwaToken {
    // ----- Initialization -----

    pub fn initialize(
        e: Env,
        admin: Address,
        name: String,
        symbol: String,
        decimals: u32,
        asset_type: String,
        jurisdiction: String,
        asset_class: String,
        compliance: Option<Address>,
        dividend: Option<Address>,
        metadata_uri: Option<String>,
    ) {
        if storage::has_administrator(&e) {
            panic_with_error!(&e, RwaTokenError::AlreadyInitialized);
        }

        storage::write_administrator(&e, &admin);
        storage::write_name(&e, &name);
        storage::write_symbol(&e, &symbol);
        storage::write_decimals(&e, decimals);
        storage::write_asset_type(&e, &asset_type);
        storage::write_jurisdiction(&e, &jurisdiction);
        storage::write_asset_class(&e, &asset_class);

        if let Some(c) = compliance {
            storage::write_compliance(&e, &c);
        }
        if let Some(d) = dividend {
            storage::write_dividend(&e, &d);
        }
        if let Some(uri) = metadata_uri {
            storage::write_metadata_uri(&e, &uri);
        }
    }

    // ----- SEP-41 Token Interface -----

    pub fn name(e: Env) -> String {
        storage::read_name(&e)
    }

    pub fn symbol(e: Env) -> String {
        storage::read_symbol(&e)
    }

    pub fn decimals(e: Env) -> u32 {
        storage::read_decimals(&e)
    }

    pub fn balance(e: Env, id: Address) -> i128 {
        storage::read_balance(&e, &id)
    }

    pub fn total_supply(e: Env) -> i128 {
        storage::read_total_supply(&e)
    }

    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }
        if from == to {
            panic_with_error!(&e, RwaTokenError::SelfTransfer);
        }
        Self::require_not_paused(&e);
        Self::compliance_check(&e, &from, &to, amount);

        let from_balance = storage::read_balance(&e, &from);
        if from_balance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientBalance);
        }

        let new_from = from_balance - amount;
        storage::write_balance(&e, &from, new_from);
        storage::track_balance_change(&e, &from, from_balance, new_from);

        let to_balance = storage::read_balance(&e, &to);
        let new_to = to_balance + amount;
        storage::write_balance(&e, &to, new_to);
        storage::track_balance_change(&e, &to, to_balance, new_to);
    }

    pub fn transfer_from(e: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }
        Self::require_not_paused(&e);
        Self::compliance_check(&e, &from, &to, amount);

        let (allowance, live_until) = storage::read_allowance(&e, &from, &spender);
        if e.ledger().sequence() > live_until {
            panic_with_error!(&e, RwaTokenError::InsufficientAllowance);
        }
        if allowance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientAllowance);
        }

        let from_balance = storage::read_balance(&e, &from);
        if from_balance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientBalance);
        }

        let new_from = from_balance - amount;
        storage::write_balance(&e, &from, new_from);
        storage::track_balance_change(&e, &from, from_balance, new_from);

        let to_balance = storage::read_balance(&e, &to);
        let new_to = to_balance + amount;
        storage::write_balance(&e, &to, new_to);
        storage::track_balance_change(&e, &to, to_balance, new_to);

        let new_allowance = allowance - amount;
        storage::write_allowance(&e, &from, &spender, new_allowance, live_until);
    }

    pub fn approve(e: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        from.require_auth();

        if live_until_ledger <= e.ledger().sequence() {
            panic_with_error!(&e, RwaTokenError::InvalidLiveUntil);
        }

        storage::write_allowance(&e, &from, &spender, amount, live_until_ledger);
    }

    pub fn allowance(e: Env, from: Address, spender: Address) -> i128 {
        let (allowance, live_until) = storage::read_allowance(&e, &from, &spender);
        if e.ledger().sequence() > live_until {
            return 0;
        }
        allowance
    }

    // ----- RWA Extensions -----

    pub fn mint(e: Env, admin: Address, to: Address, amount: i128) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        Self::require_not_paused(&e);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }

        let total_supply = storage::read_total_supply(&e);
        storage::write_total_supply(&e, total_supply + amount);

        let old_balance = storage::read_balance(&e, &to);
        let new_balance = old_balance + amount;
        storage::write_balance(&e, &to, new_balance);
        storage::track_balance_change(&e, &to, old_balance, new_balance);
    }

    pub fn burn(e: Env, admin: Address, from: Address, amount: i128) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        Self::require_not_paused(&e);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }

        let from_balance = storage::read_balance(&e, &from);
        if from_balance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientBalance);
        }

        let new_balance = from_balance - amount;
        storage::write_balance(&e, &from, new_balance);
        storage::track_balance_change(&e, &from, from_balance, new_balance);

        let total_supply = storage::read_total_supply(&e);
        storage::write_total_supply(&e, total_supply - amount);
    }

    pub fn set_compliance(e: Env, admin: Address, compliance: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_compliance(&e, &compliance);
    }

    pub fn set_dividend(e: Env, admin: Address, dividend: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_dividend(&e, &dividend);
    }

    pub fn set_paused(e: Env, admin: Address, paused: bool) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::set_paused(&e, paused);
    }

    pub fn set_metadata(
        e: Env,
        admin: Address,
        name: Option<String>,
        symbol: Option<String>,
        decimals: Option<u32>,
        asset_type: Option<String>,
        jurisdiction: Option<String>,
        asset_class: Option<String>,
        metadata_uri: Option<String>,
    ) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        if let Some(n) = name {
            storage::write_name(&e, &n);
        }
        if let Some(s) = symbol {
            storage::write_symbol(&e, &s);
        }
        if let Some(d) = decimals {
            storage::write_decimals(&e, d);
        }
        if let Some(t) = asset_type {
            storage::write_asset_type(&e, &t);
        }
        if let Some(j) = jurisdiction {
            storage::write_jurisdiction(&e, &j);
        }
        if let Some(c) = asset_class {
            storage::write_asset_class(&e, &c);
        }
        if let Some(u) = metadata_uri {
            storage::write_metadata_uri(&e, &u);
        }
    }

    pub fn get_asset_type(e: Env) -> Option<String> {
        storage::read_asset_type(&e)
    }

    pub fn get_jurisdiction(e: Env) -> Option<String> {
        storage::read_jurisdiction(&e)
    }

    pub fn get_asset_class(e: Env) -> Option<String> {
        storage::read_asset_class(&e)
    }

    pub fn get_metadata_uri(e: Env) -> Option<String> {
        storage::read_metadata_uri(&e)
    }

    pub fn get_admin(e: Env) -> Address {
        storage::read_administrator(&e)
    }

    pub fn get_compliance(e: Env) -> Option<Address> {
        storage::read_compliance(&e)
    }

    pub fn get_dividend(e: Env) -> Option<Address> {
        storage::read_dividend(&e)
    }

    pub fn is_paused_func(e: Env) -> bool {
        storage::is_paused(&e)
    }

    // ----- Holder Query -----

    pub fn holder_count(e: Env) -> u32 {
        storage::read_holder_count(&e)
    }

    pub fn holders(e: Env, page: u32, page_size: u32) -> Vec<Address> {
        storage::read_holders(&e, page, page_size)
    }

    // ----- Dividend Interaction -----

    pub fn claim_dividend(e: Env, investor: Address) -> i128 {
        investor.require_auth();
        let dividend_addr = storage::read_dividend(&e)
            .expect("dividend contract not configured");
        Self::call_dividend_claim(&e, &dividend_addr, &investor)
    }

    pub fn pending_dividend_func(e: Env, investor: Address) -> i128 {
        let dividend_addr = storage::read_dividend(&e)
            .expect("dividend contract not configured");
        Self::call_dividend_pending(&e, &dividend_addr, &investor)
    }

    // ----- Internal Helpers -----

    fn require_admin(e: &Env, admin: &Address) {
        let stored_admin = storage::read_administrator(e);
        if admin != &stored_admin {
            panic_with_error!(e, RwaTokenError::Unauthorized);
        }
    }

    fn require_not_paused(e: &Env) {
        if storage::is_paused(e) {
            panic_with_error!(e, RwaTokenError::ContractPaused);
        }
    }

    fn compliance_check(e: &Env, from: &Address, to: &Address, amount: i128) {
        if let Some(compliance_addr) = storage::read_compliance(e) {
            let symbol = Symbol::new(e, "check_transfer");
            let args: Vec<Val> = Vec::from_array(e, [
                from.to_val(),
                to.to_val(),
                amount.into_val(e),
            ]);
            e.invoke_contract::<()>(&compliance_addr, &symbol, args);
        }
    }

    fn call_dividend_claim(e: &Env, contract: &Address, investor: &Address) -> i128 {
        let symbol = Symbol::new(e, "claim");
        let args: Vec<Val> = Vec::from_array(e, [investor.to_val()]);
        e.invoke_contract(contract, &symbol, args)
    }

    fn call_dividend_pending(e: &Env, contract: &Address, investor: &Address) -> i128 {
        let symbol = Symbol::new(e, "pending_dividend");
        let args: Vec<Val> = Vec::from_array(e, [investor.to_val()]);
        e.invoke_contract(contract, &symbol, args)
    }
}
