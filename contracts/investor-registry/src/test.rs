#![cfg(test)]

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{testutils::Ledger, Address, Env, String, Vec};

use crate::contract::{InvestorRegistry, InvestorRegistryClient};

fn create_registry<'a>(e: &'a Env, admin: &'a Address) -> InvestorRegistryClient<'a> {
    let contract_id = e.register(InvestorRegistry, ());
    let client = InvestorRegistryClient::new(e, &contract_id);
    client.initialize(admin);
    client
}

fn register_investor(
    client: &InvestorRegistryClient,
    admin: &Address,
    investor: &Address,
    jurisdiction: &str,
    accredited: bool,
) {
    client.register(
        admin,
        investor,
        &String::from_str(&client.env, jurisdiction),
        &accredited,
        &None,
    );
}

#[test]
fn test_initialize() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_registry(&e, &admin);

    assert_eq!(client.get_admin(), admin);
    assert_eq!(client.get_investor_count(), 0);
}

#[test]
fn test_register_investor() {
    let e = Env::default();
    e.mock_all_auths();
    e.ledger().set_timestamp(1000);

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &investor, "US", true);

    assert!(client.is_investor(&investor));

    let info = client.get_investor(&investor).unwrap();
    assert_eq!(info.jurisdiction, String::from_str(&e, "US"));
    assert!(info.accredited);
    assert_eq!(info.kyc_status, 0);
    assert_eq!(info.registered_at, 1000);
}

#[test]
fn test_update_kyc() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &investor, "US", true);

    client.update_kyc(
        &admin,
        &investor,
        &2,
        &String::from_str(&e, "sep12:provider:ref123"),
    );

    let info = client.get_investor(&investor).unwrap();
    assert_eq!(info.kyc_status, 2);
    assert_eq!(
        info.kyc_provider_ref,
        String::from_str(&e, "sep12:provider:ref123")
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #5)")]
fn test_update_kyc_invalid_status() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &investor, "US", true);

    client.update_kyc(
        &admin,
        &investor,
        &99,
        &String::from_str(&e, "ref"),
    );
}

#[test]
fn test_update_investor() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &investor, "US", false);

    client.update_investor(
        &admin,
        &investor,
        &Some(String::from_str(&e, "EU")),
        &Some(true),
        &None,
    );

    let info = client.get_investor(&investor).unwrap();
    assert_eq!(info.jurisdiction, String::from_str(&e, "EU"));
    assert!(info.accredited);
}

#[test]
fn test_kyc_approved() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &investor, "US", true);
    assert!(!client.is_kyc_approved(&investor));

    client.update_kyc(&admin, &investor, &2, &String::from_str(&e, "ref"));
    assert!(client.is_kyc_approved(&investor));
}

#[test]
fn test_pagination() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_registry(&e, &admin);

    let mut addresses: Vec<Address> = Vec::new(&e);
    for _ in 0..5 {
        addresses.push_back(Address::generate(&e));
    }

    for inv in addresses.iter() {
        register_investor(&client, &admin, &inv, "US", true);
    }

    assert_eq!(client.get_investor_count(), 5);

    let page1 = client.get_investors_by_page(&0, &3);
    assert_eq!(page1.len(), 3);

    let page2 = client.get_investors_by_page(&1, &3);
    assert_eq!(page2.len(), 2);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_duplicate_registration() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &investor, "US", true);
    register_investor(&client, &admin, &investor, "US", true);
}

#[test]
fn test_self_register() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_registry(&e, &admin);

    register_investor(&client, &admin, &admin, "US", true);
    assert!(client.is_investor(&admin));
}
