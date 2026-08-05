#![cfg(test)]

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Env};

use crate::contract::{IdentityVerifier, IdentityVerifierClient};

fn create_env() -> Env {
    let e = Env::default();
    e.mock_all_auths();
    e
}

fn create_verifier<'a>(e: &'a Env, admin: &'a Address) -> IdentityVerifierClient<'a> {
    let contract_id = e.register(IdentityVerifier, ());
    let client = IdentityVerifierClient::new(e, &contract_id);
    client.initialize(admin);
    client
}

#[test]
fn test_initialize() {
    let e = create_env();
    let admin = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    assert_eq!(client.get_admin(), admin);
    assert!(!client.is_verified(&Address::generate(&e)));
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn test_double_initialize() {
    let e = create_env();
    let admin = Address::generate(&e);
    let client = create_verifier(&e, &admin);
    let other = Address::generate(&e);
    client.initialize(&other);
}

#[test]
fn test_set_and_revoke_verified() {
    let e = create_env();
    let admin = Address::generate(&e);
    let user = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    // Not verified by default -> verify_identity panics
    assert!(!client.is_verified(&user));

    // Admin verifies
    client.set_verified(&admin, &user);
    assert!(client.is_verified(&user));

    // verify_identity succeeds once verified
    client.verify_identity(&user);

    // Admin revokes
    client.revoke_verified(&admin, &user);
    assert!(!client.is_verified(&user));
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_set_verified_unauthorized() {
    let e = create_env();
    let admin = Address::generate(&e);
    let attacker = Address::generate(&e);
    let user = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    // Attacker must NOT be able to mark user as verified
    client.set_verified(&attacker, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_revoke_verified_unauthorized() {
    let e = create_env();
    let admin = Address::generate(&e);
    let attacker = Address::generate(&e);
    let user = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    client.set_verified(&admin, &user);
    client.revoke_verified(&attacker, &user);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_set_recovery_unauthorized() {
    let e = create_env();
    let admin = Address::generate(&e);
    let attacker = Address::generate(&e);
    let old_account = Address::generate(&e);
    let new_account = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    client.set_recovery(&attacker, &old_account, &new_account);
}

#[test]
fn test_recovery_flow() {
    let e = create_env();
    let admin = Address::generate(&e);
    let old_account = Address::generate(&e);
    let new_account = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    assert_eq!(client.get_recovery(&old_account), None);
    assert_eq!(client.recovery_target(&old_account), None);

    client.set_recovery(&admin, &old_account, &new_account);
    assert_eq!(client.get_recovery(&old_account), Some(new_account.clone()));
    assert_eq!(client.recovery_target(&old_account), Some(new_account.clone()));

    client.clear_recovery(&admin, &old_account);
    assert_eq!(client.get_recovery(&old_account), None);
}

#[test]
fn test_transfer_admin() {
    let e = create_env();
    let admin = Address::generate(&e);
    let new_admin = Address::generate(&e);
    let user = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    client.transfer_admin(&admin, &new_admin);
    assert_eq!(client.get_admin(), new_admin);

    // New admin can verify
    client.set_verified(&new_admin, &user);
    assert!(client.is_verified(&user));
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_transfer_admin_unauthorized() {
    let e = create_env();
    let admin = Address::generate(&e);
    let attacker = Address::generate(&e);
    let client = create_verifier(&e, &admin);

    client.transfer_admin(&attacker, &Address::generate(&e));
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_use_before_initialize() {
    let e = create_env();
    let admin = Address::generate(&e);

    let contract_id = e.register(IdentityVerifier, ());
    let client = IdentityVerifierClient::new(&e, &contract_id);

    // Admin not initialized yet -> admin-gated ops must fail with NotInitialized
    client.set_verified(&admin, &Address::generate(&e));
}
