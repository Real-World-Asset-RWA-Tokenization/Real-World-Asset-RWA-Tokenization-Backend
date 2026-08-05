#![cfg(test)]

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{testutils::Ledger, vec, Address, Env, String, Symbol};

use crate::contract::{RwaToken, RwaTokenClient};
use compliance::{Compliance, ComplianceClient};
use dividend::{Dividend, DividendClient};
use identity_verifier::{IdentityVerifier, IdentityVerifierClient};
use investor_registry::{InvestorRegistry, InvestorRegistryClient};

struct FullStack<'a> {
    _env: &'a Env,
    admin: Address,
    token: RwaTokenClient<'a>,
    compliance: ComplianceClient<'a>,
    dividend: DividendClient<'a>,
    identity_verifier: IdentityVerifierClient<'a>,
    registry: InvestorRegistryClient<'a>,
}

fn setup<'a>(e: &'a Env) -> FullStack<'a> {
    e.mock_all_auths();
    e.ledger().set_sequence_number(1000);
    e.ledger().set_timestamp(1_700_000_000);

    let admin = Address::generate(e);

    let token_id = e.register(RwaToken, ());
    let compliance_id = e.register(Compliance, ());
    let idv_id = e.register(IdentityVerifier, ());
    let dividend_id = e.register(Dividend, ());
    let registry_id = e.register(InvestorRegistry, ());

    let token = RwaTokenClient::new(e, &token_id);
    let compliance = ComplianceClient::new(e, &compliance_id);
    let identity_verifier = IdentityVerifierClient::new(e, &idv_id);
    let dividend = DividendClient::new(e, &dividend_id);
    let registry = InvestorRegistryClient::new(e, &registry_id);

    // Initialize supporting contracts
    compliance.initialize(&admin, &Some(vec![e, String::from_str(e, "US")]), &None);
    identity_verifier.initialize(&admin);
    dividend.initialize(&admin, &token_id);
    registry.initialize(&admin);

    // Initialize token with all hooks wired up
    token.initialize(
        &admin,
        &String::from_str(e, "Real Estate Token"),
        &String::from_str(e, "RET"),
        &7,
        &String::from_str(e, "real_estate"),
        &String::from_str(e, "US"),
        &String::from_str(e, "commercial"),
        &Some(compliance_id),
        &Some(dividend_id),
        &None,
        &Some(idv_id),
        &None,
    );

    FullStack {
        _env: e,
        admin,
        token,
        compliance,
        dividend,
        identity_verifier,
        registry,
    }
}

/// Register + approve an investor across the whole stack (registry, compliance KYC,
/// jurisdiction, identity verification).
fn onboard(
    stack: &FullStack,
    investor: &Address,
    jurisdiction: &str,
) {
    stack.registry.register(
        &stack.admin,
        investor,
        &String::from_str(stack._env, jurisdiction),
        &true,
        &None,
    );
    stack.compliance.set_kyc_status(&stack.admin, investor, &2);
    stack.compliance.set_investor_jurisdiction(
        &stack.admin,
        investor,
        &String::from_str(stack._env, jurisdiction),
    );
    stack.compliance.set_accredited(&stack.admin, investor, &true);
    stack.identity_verifier.set_verified(&stack.admin, investor);
    stack.registry.update_kyc(
        &stack.admin,
        investor,
        &2,
        &String::from_str(stack._env, "sep12:provider:ref"),
    );
}

#[test]
fn test_full_kyc_transfer_lifecycle() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    onboard(&stack, &alice, "US");
    onboard(&stack, &bob, "US");

    // Mint passes identity + compliance KYC checks
    stack.token.mint(&alice, &1000, &stack.admin);
    assert_eq!(stack.token.balance(&alice), 1000);
    assert_eq!(stack.token.total_supply(), 1000);
    assert_eq!(stack.token.holder_count(), 1);

    // Transfer passes compliance transferred() hook (KYC, jurisdiction, limits)
    stack.token.transfer(&alice, &bob, &300);
    assert_eq!(stack.token.balance(&alice), 700);
    assert_eq!(stack.token.balance(&bob), 300);
    assert_eq!(stack.token.holder_count(), 2);

    // Compliance state is coherent
    assert_eq!(stack.compliance.kyc_status(&alice), 2);
    assert!(stack.compliance.is_accredited(&alice));
    assert!(stack.registry.is_investor(&alice));
    assert!(stack.registry.is_kyc_approved(&alice));
    assert!(stack.identity_verifier.is_verified(&alice));
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_mint_blocked_without_kyc() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    // Identity verified but KYC NOT approved in compliance -> compliance created() must reject
    stack.identity_verifier.set_verified(&stack.admin, &alice);
    stack.token.mint(&alice, &1000, &stack.admin);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_mint_blocked_without_identity() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    // KYC approved but identity NOT verified -> verify_identity must reject
    stack.compliance.set_kyc_status(&stack.admin, &alice, &2);
    stack.token.mint(&alice, &1000, &stack.admin);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_transfer_blocked_blacklisted() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    onboard(&stack, &alice, "US");
    onboard(&stack, &bob, "US");

    stack.token.mint(&alice, &1000, &stack.admin);
    stack.compliance.blacklist_add(&stack.admin, &bob);

    // Compliance transferred() must reject the blacklisted recipient (whole tx reverts)
    stack.token.transfer(&alice, &bob, &100);
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn test_transfer_blocked_jurisdiction() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    onboard(&stack, &alice, "US");
    // Bob is onboarded in EU, which is NOT in the allowed jurisdictions [US]
    onboard(&stack, &bob, "EU");

    stack.token.mint(&alice, &1000, &stack.admin);
    stack.token.transfer(&alice, &bob, &100);
}

#[test]
fn test_freeze_blocks_transfer() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    onboard(&stack, &alice, "US");
    onboard(&stack, &bob, "US");

    stack.token.mint(&alice, &1000, &stack.admin);

    // Partial freeze: 200 of alice's 1000 tokens frozen -> can only move 800
    stack.token.freeze_partial_tokens(&alice, &200, &stack.admin);
    assert_eq!(stack.token.get_frozen_tokens(&alice), 200);

    stack.token.transfer(&alice, &bob, &800);
    assert_eq!(stack.token.balance(&alice), 200);
    assert_eq!(stack.token.get_frozen_tokens(&alice), 200);
}

#[test]
#[should_panic(expected = "Error(Contract, #11)")]
fn test_transfer_exceeds_unfrozen_balance() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    onboard(&stack, &alice, "US");
    onboard(&stack, &bob, "US");

    stack.token.mint(&alice, &1000, &stack.admin);
    stack.token.freeze_partial_tokens(&alice, &900, &stack.admin);

    // Only 100 unfrozen; trying to move 500 must fail
    stack.token.transfer(&alice, &bob, &500);
}

#[test]
fn test_dividend_lifecycle() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    onboard(&stack, &alice, "US");
    onboard(&stack, &bob, "US");

    // Alice holds 750, Bob holds 250
    stack.token.mint(&alice, &1000, &stack.admin);
    stack.token.transfer(&alice, &bob, &250);

    // Deposit yield and snapshot
    stack.dividend.deposit_dividend(&stack.admin, &1000);
    let count = stack.dividend.snapshot(&stack.admin);
    assert_eq!(count, 2);

    // Distribute: dps = (1000 * 1e7) / 1000 = 1e7
    stack.dividend.distribute(&stack.admin);
    assert_eq!(stack.dividend.dist_per_share(), 10_000_000);
    assert_eq!(stack.dividend.total_distributed(), 1000);

    // Pending: alice 750, bob 250
    assert_eq!(stack.dividend.pending_dividend(&alice), 750);
    assert_eq!(stack.dividend.pending_dividend(&bob), 250);

    // Claim through the token's convenience wrapper
    let claimed_alice = stack.token.claim_dividend(&alice);
    assert_eq!(claimed_alice, 750);
    assert_eq!(stack.dividend.pending_dividend(&alice), 0);

    // Bob claims directly on the dividend contract
    let claimed_bob = stack.dividend.claim(&bob);
    assert_eq!(claimed_bob, 250);
    assert_eq!(stack.dividend.pending_dividend(&bob), 0);
}

#[test]
fn test_forced_transfer_and_recovery() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let new_wallet = Address::generate(&e);
    onboard(&stack, &alice, "US");
    onboard(&stack, &bob, "US");
    onboard(&stack, &new_wallet, "US");

    stack.token.mint(&alice, &1000, &stack.admin);

    // Forced transfer (court order / admin) bypasses KYC checks but still applies balances
    stack.token.forced_transfer(&alice, &bob, &400, &stack.admin);
    assert_eq!(stack.token.balance(&alice), 600);
    assert_eq!(stack.token.balance(&bob), 400);

    // Recovery: map old -> new wallet in identity verifier, then recover balance
    stack.identity_verifier.set_recovery(&stack.admin, &bob, &new_wallet);
    let recovered = stack.token.recover_balance(&bob, &new_wallet, &stack.admin);
    assert!(recovered);
    assert_eq!(stack.token.balance(&bob), 0);
    assert_eq!(stack.token.balance(&new_wallet), 400);
}

#[test]
fn test_rbac_operator_minting() {
    let e = Env::default();
    let stack = setup(&e);

    let alice = Address::generate(&e);
    let operator = Address::generate(&e);
    onboard(&stack, &alice, "US");

    // Grant an operator role; operator can mint without being the admin
    let admin_role = Symbol::new(&e, "ADMIN");
    stack.token.grant_role(&stack.admin, &operator, &admin_role);
    assert!(stack.token.has_role(&operator, &admin_role));

    stack.token.mint(&alice, &500, &operator);
    assert_eq!(stack.token.balance(&alice), 500);
}
