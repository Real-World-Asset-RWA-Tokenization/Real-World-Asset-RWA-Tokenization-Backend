use soroban_sdk::{
    contract, contracterror, contractimpl, panic_with_error,
    Address, Env, Symbol, Val, Vec,
};

use crate::storage;

#[contracterror]
#[derive(Debug, PartialEq)]
pub enum DividendError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    NoDividendAvailable = 3,
    NotTokenHolder = 4,
    ZeroAmount = 5,
    SnapshotNotTaken = 6,
    NoTokenConfigured = 7,
    NothingToClaim = 8,
}

#[contract]
pub struct Dividend;

#[contractimpl]
impl Dividend {
    // ----- Initialization -----

    pub fn initialize(e: Env, admin: Address, rwa_token: Address) {
        if storage::has_administrator(&e) {
            panic_with_error!(&e, DividendError::AlreadyInitialized);
        }
        storage::write_administrator(&e, &admin);
        storage::write_rwa_token(&e, &rwa_token);
    }

    // ----- Dividend Deposit -----

    pub fn deposit_dividend(e: Env, admin: Address, amount: i128) {
        admin.require_auth();
        Self::require_token_configured(&e);
        Self::require_admin(&e, &admin);

        if amount <= 0 {
            panic_with_error!(&e, DividendError::ZeroAmount);
        }

        let total = storage::read_total_dividend(&e);
        storage::write_total_dividend(&e, total + amount);
    }

    // ----- Snapshot -----
    // Queries the RWA token for all current holders and records their balances.

    pub fn snapshot(e: Env, admin: Address) -> u32 {
        admin.require_auth();
        Self::require_token_configured(&e);
        Self::require_admin(&e, &admin);

        let rwa_token = storage::read_rwa_token(&e);
        let holder_count: u32 = e.invoke_contract(
            &rwa_token,
            &Symbol::new(&e, "holder_count"),
            Vec::new(&e),
        );

        if holder_count == 0 {
            panic_with_error!(&e, DividendError::NotTokenHolder);
        }

        let total_supply: i128 = e.invoke_contract(
            &rwa_token,
            &Symbol::new(&e, "total_supply"),
            Vec::new(&e),
        );

        // Iterate over holders in batches and record their balances
        let page_size: u32 = 100;
        let mut pages = holder_count.div_ceil(page_size);
        if pages == 0 {
            pages = 1;
        }

        for page in 0..pages {
            let holders: Vec<Address> = e.invoke_contract(
                &rwa_token,
                &Symbol::new(&e, "holders"),
                Vec::from_array(&e, [Val::from(page), Val::from(page_size)]),
            );

            for i in 0..holders.len() {
                let holder = holders.get(i).unwrap();
                let balance: i128 = e.invoke_contract(
                    &rwa_token,
                    &Symbol::new(&e, "balance"),
                    Vec::from_array(&e, [holder.to_val()]),
                );
                if balance > 0 {
                    storage::write_balance_snapshot(&e, &holder, balance);
                }
            }
        }

        let current_ledger = e.ledger().sequence();
        storage::write_total_snapshot(&e, total_supply);
        storage::write_snapshot_count(&e, holder_count);
        storage::write_snapshot_ledger(&e, current_ledger);

        holder_count
    }

    // ----- Distribution -----

    pub fn distribute(e: Env, admin: Address) {
        admin.require_auth();
        Self::require_token_configured(&e);
        Self::require_admin(&e, &admin);

        let total_snapshot = storage::read_total_snapshot(&e);
        if total_snapshot <= 0 {
            panic_with_error!(&e, DividendError::SnapshotNotTaken);
        }

        let total_dividend = storage::read_total_dividend(&e);
        let total_distributed = storage::read_total_distributed(&e);
        let available = total_dividend - total_distributed;

        if available <= 0 {
            panic_with_error!(&e, DividendError::NoDividendAvailable);
        }

        // DPS = available / total_snapshot_shares, in 1e7 fixed-point (matching 7-decimal tokens)
        let dist_per_share = (available * 10_000_000) / total_snapshot;
        let current_dps = storage::read_dist_per_share(&e);
        storage::write_dist_per_share(&e, current_dps + dist_per_share);
        storage::write_total_distributed(&e, total_dividend);
    }

    // ----- Claim -----

    pub fn claim(e: Env, investor: Address) -> i128 {
        investor.require_auth();

        let pending = storage::read_pending_dividend(&e, &investor);
        if pending <= 0 {
            panic_with_error!(&e, DividendError::NothingToClaim);
        }

        let claimed = storage::read_claimed(&e, &investor);
        storage::write_claimed(&e, &investor, claimed + pending);

        pending
    }

    // ----- Queries -----

    pub fn pending_dividend(e: Env, investor: Address) -> i128 {
        storage::read_pending_dividend(&e, &investor)
    }

    pub fn total_dividend_deposited(e: Env) -> i128 {
        storage::read_total_dividend(&e)
    }

    pub fn total_distributed(e: Env) -> i128 {
        storage::read_total_distributed(&e)
    }

    pub fn total_undistributed(e: Env) -> i128 {
        storage::read_total_dividend(&e) - storage::read_total_distributed(&e)
    }

    pub fn dist_per_share(e: Env) -> i128 {
        storage::read_dist_per_share(&e)
    }

    pub fn snapshot_ledger(e: Env) -> u32 {
        storage::read_snapshot_ledger(&e)
    }

    pub fn total_snapshot(e: Env) -> i128 {
        storage::read_total_snapshot(&e)
    }

    pub fn snapshot_count(e: Env) -> u32 {
        storage::read_snapshot_count(&e)
    }

    pub fn get_admin(e: Env) -> Address {
        storage::read_administrator(&e)
    }

    pub fn get_rwa_token(e: Env) -> Address {
        storage::read_rwa_token(&e)
    }

    // ----- Admin -----

    pub fn transfer_admin(e: Env, admin: Address, new_admin: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_administrator(&e, &new_admin);
    }

    // ----- Internal -----

    fn require_admin(e: &Env, admin: &Address) {
        let stored = storage::read_administrator(e);
        if admin != &stored {
            panic_with_error!(e, DividendError::Unauthorized);
        }
    }

    fn require_token_configured(e: &Env) {
        if !storage::has_rwa_token(e) {
            panic_with_error!(e, DividendError::NoTokenConfigured);
        }
    }
}
