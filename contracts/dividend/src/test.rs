#![cfg(test)]

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{
    Address, Env,
};

use crate::contract::{Dividend, DividendClient};

fn create_env() -> Env {
    let e = Env::default();
    e.mock_all_auths();
    e
}

fn create_dividend<'a>(
    e: &'a Env,
    admin: &'a Address,
    rwa_token: &'a Address,
) -> DividendClient<'a> {
    let contract_id = e.register(Dividend, ());
    let client = DividendClient::new(e, &contract_id);
    client.initialize(admin, rwa_token);
    client
}

#[test]
fn test_initialize() {
    let e = create_env();
    let admin = Address::generate(&e);
    let token = Address::generate(&e);

    let client = create_dividend(&e, &admin, &token);

    assert_eq!(client.get_admin(), admin);
    assert_eq!(client.get_rwa_token(), token);
    assert_eq!(client.total_dividend_deposited(), 0);
    assert_eq!(client.total_snapshot(), 0);
}

#[test]
fn test_deposit_dividend() {
    let e = create_env();
    let admin = Address::generate(&e);
    let token = Address::generate(&e);
    let client = create_dividend(&e, &admin, &token);

    client.deposit_dividend(&admin, &5000);
    assert_eq!(client.total_dividend_deposited(), 5000);
    assert_eq!(client.total_undistributed(), 5000);
}

#[test]
fn test_claim_no_snapshot() {
    let e = create_env();
    let admin = Address::generate(&e);
    let token = Address::generate(&e);
    let client = create_dividend(&e, &admin, &token);

    client.deposit_dividend(&admin, &5000);

    let investor = Address::generate(&e);
    assert_eq!(client.pending_dividend(&investor), 0);
}

#[test]
fn test_deposit_multiple() {
    let e = create_env();
    let admin = Address::generate(&e);
    let token = Address::generate(&e);
    let client = create_dividend(&e, &admin, &token);

    client.deposit_dividend(&admin, &1000);
    client.deposit_dividend(&admin, &2000);
    assert_eq!(client.total_dividend_deposited(), 3000);
}

#[test]
fn test_queries() {
    let e = create_env();
    let admin = Address::generate(&e);
    let token = Address::generate(&e);
    let client = create_dividend(&e, &admin, &token);

    assert_eq!(client.total_dividend_deposited(), 0);
    assert_eq!(client.total_distributed(), 0);
    assert_eq!(client.total_undistributed(), 0);
    assert_eq!(client.dist_per_share(), 0);
    assert_eq!(client.snapshot_ledger(), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")]
fn test_deposit_without_token_configured() {
    let e = create_env();
    let admin = Address::generate(&e);

    // Register the dividend contract but never initialize it
    // (no RWA token configured), then try to deposit.
    let contract_id = e.register(Dividend, ());
    let client = DividendClient::new(&e, &contract_id);

    client.deposit_dividend(&admin, &5000);
}
