#![cfg(test)]

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{
    testutils::Ledger,
    Address, Env, String, Vec,
};

use crate::contract::{RwaToken, RwaTokenClient};

fn create_token<'a>(
    e: &'a Env,
    admin: &'a Address,
    name: &str,
    symbol: &str,
    decimals: u32,
    asset_type: &str,
    jurisdiction: &str,
    asset_class: &str,
) -> RwaTokenClient<'a> {
    let contract_id = e.register(RwaToken, ());
    let client = RwaTokenClient::new(e, &contract_id);

    client.initialize(
        admin,
        &String::from_str(e, name),
        &String::from_str(e, symbol),
        &decimals,
        &String::from_str(e, asset_type),
        &String::from_str(e, jurisdiction),
        &String::from_str(e, asset_class),
        &None, &None, &None, &None, &None,
    );
    client
}

#[test]
fn test_initialize() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_token(
        &e, &admin, "Real Estate Token", "RET", 7, "real_estate", "US", "commercial",
    );

    assert_eq!(client.name(), String::from_str(&e, "Real Estate Token"));
    assert_eq!(client.symbol(), String::from_str(&e, "RET"));
    assert_eq!(client.decimals(), 7);
    assert_eq!(client.get_asset_type(), Some(String::from_str(&e, "real_estate")));
    assert_eq!(client.get_jurisdiction(), Some(String::from_str(&e, "US")));
    assert_eq!(client.get_asset_class(), Some(String::from_str(&e, "commercial")));
    assert_eq!(client.get_admin(), admin);
}

#[test]
fn test_mint_and_balance() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&investor, &1000, &admin);
    assert_eq!(client.balance(&investor), 1000);
    assert_eq!(client.total_supply(), 1000);
}

#[test]
fn test_transfer() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&alice, &1000, &admin);
    client.transfer(&alice, &bob, &300);

    assert_eq!(client.balance(&alice), 700);
    assert_eq!(client.balance(&bob), 300);
}

#[test]
fn test_transfer_from() {
    let e = Env::default();
    e.mock_all_auths();
    e.ledger().set_sequence_number(100);

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let charlie = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&alice, &1000, &admin);
    client.approve(&alice, &charlie, &500, &200);
    assert_eq!(client.allowance(&alice, &charlie), 500);

    client.transfer_from(&charlie, &alice, &bob, &200);
    assert_eq!(client.balance(&alice), 800);
    assert_eq!(client.balance(&bob), 200);
    assert_eq!(client.allowance(&alice, &charlie), 300);
}

#[test]
fn test_burn() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&investor, &1000, &admin);
    client.burn(&investor, &400, &admin);

    assert_eq!(client.balance(&investor), 600);
    assert_eq!(client.total_supply(), 600);
}

#[test]
fn test_pause() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&alice, &1000, &admin);
    client.pause(&admin);

    assert!(client.is_paused_func());
}

#[test]
fn test_set_version() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    assert_eq!(client.version(), String::from_str(&e, "1.0.0"));
    client.set_version(&admin, &String::from_str(&e, "2.0.0"));
    assert_eq!(client.version(), String::from_str(&e, "2.0.0"));
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn test_transfer_when_paused() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&alice, &1000, &admin);
    client.pause(&admin);
    client.transfer(&alice, &bob, &100);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_unauthorized_mint() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let attacker = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&investor, &1000, &attacker);
}

#[test]
fn test_metadata_update() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_token(
        &e, &admin, "Original", "ORG", 7, "real_estate", "US", "commercial",
    );

    client.set_metadata(
        &admin,
        &Some(String::from_str(&e, "Updated Token")),
        &Some(String::from_str(&e, "UPD")),
        &Some(6),
        &None,
        &None,
        &None,
        &None,
    );

    assert_eq!(client.name(), String::from_str(&e, "Updated Token"));
    assert_eq!(client.symbol(), String::from_str(&e, "UPD"));
    assert_eq!(client.decimals(), 6);
}

#[test]
fn test_investor_queries() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let investor = Address::generate(&e);
    let client = create_token(&e, &admin, "Test", "TST", 7, "test", "US", "test");

    client.mint(&investor, &500, &admin);
    assert_eq!(client.total_supply(), 500);
    assert_eq!(client.balance(&investor), 500);
}

// ----- Property-based / invariant tests -----

fn invariant_check(e: &Env, client: &RwaTokenClient, addrs: &Vec<Address>) {
    let total_supply = client.total_supply();
    let holder_count: u32 = client.holder_count();

    // Verify total supply = sum of all balances
    let mut sum: i128 = 0;
    let mut non_zero_holders: u32 = 0;
    for i in 0..addrs.len() {
        let addr = addrs.get(i).unwrap();
        let bal = client.balance(&addr);
        sum += bal;
        if bal > 0 {
            non_zero_holders += 1;
        }
    }
    assert_eq!(
        total_supply, sum,
        "invariant: total_supply {} must equal sum of balances {}",
        total_supply, sum
    );

    // Verify holder count matches non-zero balance count
    assert_eq!(
        holder_count, non_zero_holders,
        "invariant: holder_count {} must equal non-zero balance count {}",
        holder_count, non_zero_holders
    );

    // Verify pagination covers all holders
    if holder_count > 0 {
        let page_size: u32 = 10;
        let pages = holder_count.div_ceil(page_size);
        let mut holders_seen: Vec<Address> = Vec::new(e);
        for page in 0..pages {
            let page_holders = client.holders(&page, &page_size);
            for i in 0..page_holders.len() {
                holders_seen.push_back(page_holders.get(i).unwrap());
            }
        }
        assert_eq!(
            holders_seen.len(),
            holder_count,
            "invariant: pagination must return all {} holders, got {}",
            holder_count,
            holders_seen.len()
        );

        // Verify each holder has balance > 0
        for i in 0..holders_seen.len() {
            let h = holders_seen.get(i).unwrap();
            assert!(
                client.balance(&h) > 0,
                "invariant: holder {:?} must have positive balance",
                h
            );
        }
    }
}

#[test]
fn fuzz_random_ops() {
    let e = Env::default();
    e.mock_all_auths();
    e.ledger().set_sequence_number(1);

    let admin = Address::generate(&e);
    let client = create_token(&e, &admin, "Fuzz", "FUZ", 7, "test", "US", "test");

    // Create 8 addresses stored in a Vec so we can clone them
    let mut addrs: Vec<Address> = Vec::new(&e);
    for _ in 0..8 {
        addrs.push_back(Address::generate(&e));
    }

    let addr_list: Vec<Address> = addrs.clone();

    // Phase 1: mint amounts proportional to index
    for i in 0..addr_list.len() {
        let addr = addr_list.get(i).unwrap();
        let amount: i128 = ((i + 1) as i128) * 100_000;
        client.mint(&addr, &amount, &admin);
        invariant_check(&e, &client, &addr_list);
    }

    // Phase 2: deterministic "pseudo-random" transfers using a simple LCG
    let mut seed: u64 = 42;
    for _ in 0..20 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let len = addr_list.len();
        let from_idx = (seed as u32) % len;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let to_idx = (seed as u32) % len;
        if from_idx == to_idx {
            continue;
        }
        let from = addr_list.get(from_idx).unwrap();
        let to = addr_list.get(to_idx).unwrap();
        let bal = client.balance(&from);
        if bal > 0 {
            let transfer_amt = if bal > 1 {
                (bal / 2).max(1)
            } else {
                1
            };
            client.transfer(&from, &to, &transfer_amt);
            invariant_check(&e, &client, &addr_list);
        }
    }

    // Phase 3: random burns
    for i in 0..addr_list.len() {
        let addr = addr_list.get(i).unwrap();
        let bal = client.balance(&addr);
        if bal > 0 {
            let burn_amt = if bal > 1 { bal / 3 } else { bal };
            client.burn(&addr, &burn_amt, &admin);
            invariant_check(&e, &client, &addr_list);
        }
    }

    // Phase 4: transfer_from operations
    let spender = Address::generate(&e);
    let mut all_addrs = addr_list.clone();
    for i in 0..addr_list.len() {
        let addr = addr_list.get(i).unwrap();
        let bal = client.balance(&addr);
        if bal > 10 {
            let approve_amt = bal / 2;
            client.approve(&addr, &spender, &approve_amt, &200);
        }
    }
    for i in 0..addr_list.len() {
        let addr = addr_list.get(i).unwrap();
        let bal = client.balance(&addr);
        let allowance = client.allowance(&addr, &spender);
        if allowance > 0 && bal > 0 {
            let transfer_amt = allowance.min(bal / 3).max(1);
            let dest = Address::generate(&e);
            client.transfer_from(&spender, &addr, &dest, &transfer_amt);
            all_addrs.push_back(dest);
        }
    }

    // Final invariant: total_supply >= 0, all balances >= 0, holder_count consistent
    invariant_check(&e, &client, &all_addrs);
}

#[test]
fn fuzz_holder_edge_cases() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let client = create_token(&e, &admin, "Edge", "EDG", 7, "test", "US", "test");

    // Mint to self
    client.mint(&admin, &500, &admin);
    assert_eq!(client.holder_count(), 1);
    assert_eq!(client.balance(&admin), 500);

    // Burn all from self -> should remove from holder list
    client.burn(&admin, &500, &admin);
    assert_eq!(client.holder_count(), 0);
    assert_eq!(client.total_supply(), 0);

    // Re-mint to self -> should re-add to holder list
    client.mint(&admin, &100, &admin);
    assert_eq!(client.holder_count(), 1);

    // Transfer full balance to new address
    let bob = Address::generate(&e);
    client.transfer(&admin, &bob, &100);
    assert_eq!(client.holder_count(), 1);
    assert_eq!(client.balance(&bob), 100);
    assert_eq!(client.balance(&admin), 0);

    let holders = client.holders(&0, &10);
    assert_eq!(holders.len(), 1);
    assert_eq!(holders.get(0).unwrap(), bob);
}

#[test]
fn fuzz_multi_transfer_roundtrip() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);
    let client = create_token(&e, &admin, "RT", "RT", 7, "test", "US", "test");

    // Round-trip: alice -> bob -> alice
    client.mint(&alice, &1000, &admin);
    assert_eq!(client.holder_count(), 1);

    client.transfer(&alice, &bob, &1000);
    assert_eq!(client.holder_count(), 1);
    assert_eq!(client.balance(&alice), 0);
    assert_eq!(client.balance(&bob), 1000);

    client.transfer(&bob, &alice, &1000);
    assert_eq!(client.holder_count(), 1);
    assert_eq!(client.balance(&alice), 1000);
    assert_eq!(client.balance(&bob), 0);

    // Alice transfers to multiple recipients
    let charlie = Address::generate(&e);
    let dave = Address::generate(&e);
    client.transfer(&alice, &charlie, &300);
    client.transfer(&alice, &dave, &300);
    assert_eq!(client.holder_count(), 3);
    assert_eq!(client.balance(&alice), 400);
    assert_eq!(client.balance(&charlie), 300);
    assert_eq!(client.balance(&dave), 300);

    // Verify holders via pagination
    let holders = client.holders(&0, &10);
    assert_eq!(holders.len(), 3);
    let mut found_alice = false;
    let mut found_charlie = false;
    let mut found_dave = false;
    for i in 0..holders.len() {
        let h = holders.get(i).unwrap();
        if h == alice { found_alice = true; }
        if h == charlie { found_charlie = true; }
        if h == dave { found_dave = true; }
    }
    assert!(found_alice);
    assert!(found_charlie);
    assert!(found_dave);
}
