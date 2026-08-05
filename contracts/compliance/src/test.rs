#![cfg(test)]

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{
    vec, Address, Env, String,
};

use crate::contract::{Compliance, ComplianceClient};

fn create_compliance<'a>(e: &'a Env, admin: &'a Address) -> ComplianceClient<'a> {
    let contract_id = e.register(Compliance, ());
    let client = ComplianceClient::new(e, &contract_id);

    let us = String::from_str(e, "US");
    let eu = String::from_str(e, "EU");
    let jurisdictions = vec![e, us, eu];

    client.initialize(admin, &Some(jurisdictions), &Some(1_000_000i128));
    client
}

#[test]
fn test_initialize() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    let jurisdictions = client.get_allowed_jurisdictions();
    assert_eq!(jurisdictions.len(), 2);
    assert_eq!(jurisdictions.get(0).unwrap(), String::from_str(&e, "US"));
}

#[test]
fn test_kyc_management() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    assert_eq!(client.kyc_status(&investor), 0);

    client.set_kyc_status(&admin, &investor, &2);
    assert_eq!(client.kyc_status(&investor), 2);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")]
fn test_set_kyc_status_invalid() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    client.set_kyc_status(&admin, &investor, &4);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")]
fn test_kyc_bulk_update_invalid() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let inv1 = Address::generate(&e);
    let inv2 = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    let investors = vec![&e, inv1.clone(), inv2.clone()];
    let statuses = vec![&e, 2u32, 99u32];

    client.kyc_bulk_update(&admin, &investors, &statuses);
}

#[test]
fn test_whitelist() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    assert!(!client.is_whitelisted(&investor));

    client.whitelist_add(&admin, &investor);
    assert!(client.is_whitelisted(&investor));

    client.whitelist_remove(&admin, &investor);
    assert!(!client.is_whitelisted(&investor));
}

#[test]
fn test_blacklist() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    assert!(!client.is_blacklisted(&investor));

    client.blacklist_add(&admin, &investor);
    assert!(client.is_blacklisted(&investor));

    client.blacklist_remove(&admin, &investor);
    assert!(!client.is_blacklisted(&investor));
}

#[test]
fn test_transfer_limits() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    client.set_transfer_limit(&admin, &investor, &500_000);
    assert_eq!(client.get_transfer_limit(&investor), 500_000);
}

#[test]
fn test_check_transfer_approved() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    client.set_kyc_status(&admin, &alice, &2);
    client.set_kyc_status(&admin, &bob, &2);

    client.check_transfer(&alice, &bob, &1000);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_check_transfer_no_kyc() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    client.set_kyc_status(&admin, &bob, &2);
    client.check_transfer(&alice, &bob, &1000);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_check_transfer_blacklisted() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    client.set_kyc_status(&admin, &alice, &2);
    client.set_kyc_status(&admin, &bob, &2);
    client.blacklist_add(&admin, &alice);

    client.check_transfer(&alice, &bob, &1000);
}

#[test]
fn test_accredited_investor() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    assert!(!client.is_accredited(&investor));

    client.set_accredited(&admin, &investor, &true);
    assert!(client.is_accredited(&investor));
}

#[test]
fn test_bulk_kyc_update() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let inv1 = Address::generate(&e);
    let inv2 = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    let investors = vec![&e, inv1.clone(), inv2.clone()];
    let statuses = vec![&e, 2u32, 2u32];

    client.kyc_bulk_update(&admin, &investors, &statuses);

    assert_eq!(client.kyc_status(&inv1), 2);
    assert_eq!(client.kyc_status(&inv2), 2);
}

#[test]
fn test_investor_jurisdiction() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    assert_eq!(client.get_investor_jurisdiction(&investor), None);

    client.set_investor_jurisdiction(&admin, &investor, &String::from_str(&e, "US"));
    assert_eq!(
        client.get_investor_jurisdiction(&investor),
        Some(String::from_str(&e, "US"))
    );
}

#[test]
fn test_pause() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    assert!(!client.is_paused());
    client.set_paused(&admin, &true);
    assert!(client.is_paused());
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")]
fn test_check_transfer_when_paused() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_compliance(&e, &admin);

    client.set_kyc_status(&admin, &alice, &2);
    client.set_kyc_status(&admin, &bob, &2);
    client.set_paused(&admin, &true);

    client.check_transfer(&alice, &bob, &1000);
}
