use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{symbol_short, Address, Bytes, BytesN, Env, String, Symbol, Vec};

const ADMIN: Symbol = symbol_short!("ADMIN");
const COMPLIANCE: Symbol = symbol_short!("COMPLNC");
const DIVIDEND: Symbol = symbol_short!("DIVIDND");
const ID_VERIFIER: Symbol = symbol_short!("IDVERIF");
const PAUSED: Symbol = symbol_short!("PAUSED");
const TOTAL_SUPPLY: Symbol = symbol_short!("TOTSUPPL");
const NAME: Symbol = symbol_short!("NAME");
const SYMBOL: Symbol = symbol_short!("SYMBOL");
const DECIMALS: Symbol = symbol_short!("DECIMAL");
const ASSET_TYPE: Symbol = symbol_short!("ASSETTP");
const JURISDICTION: Symbol = symbol_short!("JURISDC");
const ASSET_CLASS: Symbol = symbol_short!("ASSCLASS");
const METADATA_URI: Symbol = symbol_short!("METADURI");
const HOLDER_COUNT: Symbol = symbol_short!("HOLDCNT");
const ONCHAIN_ID: Symbol = symbol_short!("ONCHNID");
const VERSION_KEY: Symbol = symbol_short!("VERSION");

fn domain_hash(e: &Env, domain: &[u8], addr: &Address) -> BytesN<32> {
    let addr_bytes = addr.to_xdr(e);
    let mut buf = Bytes::new(e);
    buf.append(&Bytes::from_slice(e, domain));
    buf.append(&addr_bytes);
    let hash = e.crypto().sha256(&buf);
    BytesN::from_array(e, &hash.to_array())
}

pub fn has_administrator(e: &Env) -> bool {
    e.storage().instance().has(&ADMIN)
}

pub fn read_administrator(e: &Env) -> Address {
    e.storage().instance().get(&ADMIN).unwrap()
}

pub fn write_administrator(e: &Env, id: &Address) {
    e.storage().instance().set(&ADMIN, id);
}

pub fn read_compliance(e: &Env) -> Option<Address> {
    e.storage().instance().get(&COMPLIANCE)
}

pub fn write_compliance(e: &Env, id: &Address) {
    e.storage().instance().set(&COMPLIANCE, id);
}

pub fn read_identity_verifier(e: &Env) -> Option<Address> {
    e.storage().instance().get(&ID_VERIFIER)
}

pub fn write_identity_verifier(e: &Env, id: &Address) {
    e.storage().instance().set(&ID_VERIFIER, id);
}

pub fn read_dividend(e: &Env) -> Option<Address> {
    e.storage().instance().get(&DIVIDEND)
}

pub fn write_dividend(e: &Env, id: &Address) {
    e.storage().instance().set(&DIVIDEND, id);
}

pub fn is_paused(e: &Env) -> bool {
    e.storage().instance().get(&PAUSED).unwrap_or(false)
}

pub fn set_paused(e: &Env, paused: bool) {
    e.storage().instance().set(&PAUSED, &paused);
}

pub fn read_total_supply(e: &Env) -> i128 {
    e.storage().instance().get(&TOTAL_SUPPLY).unwrap_or(0)
}

pub fn write_total_supply(e: &Env, amount: i128) {
    e.storage().instance().set(&TOTAL_SUPPLY, &amount);
}

pub fn read_balance(e: &Env, addr: &Address) -> i128 {
    e.storage().persistent().get(addr).unwrap_or(0)
}

pub fn write_balance(e: &Env, addr: &Address, amount: i128) {
    e.storage().persistent().set(addr, &amount);
    e.storage().persistent().extend_ttl(addr, 1000, 5000);
}

fn allowance_key(e: &Env, from: &Address, spender: &Address) -> BytesN<32> {
    let from_bytes = from.to_xdr(e);
    let spender_bytes = spender.to_xdr(e);
    let mut combined = Bytes::new(e);
    combined.append(&from_bytes);
    combined.append(&spender_bytes);
    let hash = e.crypto().sha256(&combined);
    BytesN::from_array(e, &hash.to_array())
}

pub fn read_allowance(e: &Env, from: &Address, spender: &Address) -> (i128, u32) {
    let key = allowance_key(e, from, spender);
    let val: Option<Vec<i128>> = e.storage().temporary().get(&key);
    match val {
        Some(v) if v.len() >= 2 => (v.get(0).unwrap_or(0), v.get(1).unwrap_or(0) as u32),
        _ => (0, 0),
    }
}

pub fn write_allowance(e: &Env, from: &Address, spender: &Address, amount: i128, live_until: u32) {
    let key = allowance_key(e, from, spender);
    if amount == 0 {
        e.storage().temporary().remove(&key);
    } else {
        let val = Vec::from_array(e, [amount, i128::from(live_until)]);
        e.storage().temporary().set(&key, &val);
        e.storage().temporary().extend_ttl(&key, 1000, 5000);
    }
}

pub fn read_name(e: &Env) -> String {
    e.storage().instance().get(&NAME).unwrap_or(String::from_str(e, "RWA Token"))
}

pub fn write_name(e: &Env, name: &String) {
    e.storage().instance().set(&NAME, name);
}

pub fn read_symbol(e: &Env) -> String {
    e.storage().instance().get(&SYMBOL).unwrap_or(String::from_str(e, "RWA"))
}

pub fn write_symbol(e: &Env, symbol: &String) {
    e.storage().instance().set(&SYMBOL, symbol);
}

pub fn read_decimals(e: &Env) -> u32 {
    e.storage().instance().get(&DECIMALS).unwrap_or(7)
}

pub fn write_decimals(e: &Env, decimals: u32) {
    e.storage().instance().set(&DECIMALS, &decimals);
}

pub fn read_asset_type(e: &Env) -> Option<String> {
    e.storage().instance().get(&ASSET_TYPE)
}

pub fn write_asset_type(e: &Env, asset_type: &String) {
    e.storage().instance().set(&ASSET_TYPE, asset_type);
}

pub fn read_jurisdiction(e: &Env) -> Option<String> {
    e.storage().instance().get(&JURISDICTION)
}

pub fn write_jurisdiction(e: &Env, jurisdiction: &String) {
    e.storage().instance().set(&JURISDICTION, jurisdiction);
}

pub fn read_asset_class(e: &Env) -> Option<String> {
    e.storage().instance().get(&ASSET_CLASS)
}

pub fn write_asset_class(e: &Env, asset_class: &String) {
    e.storage().instance().set(&ASSET_CLASS, asset_class);
}

pub fn read_metadata_uri(e: &Env) -> Option<String> {
    e.storage().instance().get(&METADATA_URI)
}

pub fn write_metadata_uri(e: &Env, uri: &String) {
    e.storage().instance().set(&METADATA_URI, uri);
}

pub fn read_onchain_id(e: &Env) -> Option<Address> {
    e.storage().instance().get(&ONCHAIN_ID)
}

pub fn write_onchain_id(e: &Env, id: &Address) {
    e.storage().instance().set(&ONCHAIN_ID, id);
}

pub fn read_version(e: &Env) -> String {
    e.storage().instance().get(&VERSION_KEY).unwrap_or(String::from_str(e, "0.3.0"))
}

pub fn write_version(e: &Env, v: &String) {
    e.storage().instance().set(&VERSION_KEY, v);
}

// ----- Freezing (SEP-0057 / T-REX) -----

pub fn is_address_frozen(e: &Env, addr: &Address) -> bool {
    let key = domain_hash(e, b"rwa_frozen", addr);
    e.storage().persistent().get(&key).unwrap_or(false)
}

pub fn set_address_frozen(e: &Env, addr: &Address, frozen: bool) {
    let key = domain_hash(e, b"rwa_frozen", addr);
    if frozen {
        e.storage().persistent().set(&key, &true);
        e.storage().persistent().extend_ttl(&key, 1000, 5000);
    } else {
        e.storage().persistent().remove(&key);
    }
}

pub fn read_frozen_tokens(e: &Env, addr: &Address) -> i128 {
    let key = domain_hash(e, b"rwa_frozen_amt", addr);
    e.storage().persistent().get(&key).unwrap_or(0)
}

pub fn write_frozen_tokens(e: &Env, addr: &Address, amount: i128) {
    let key = domain_hash(e, b"rwa_frozen_amt", addr);
    if amount == 0 {
        e.storage().persistent().remove(&key);
    } else {
        e.storage().persistent().set(&key, &amount);
        e.storage().persistent().extend_ttl(&key, 1000, 5000);
    }
}

pub fn freeze_partial_tokens(e: &Env, addr: &Address, amount: i128) {
    let current = read_frozen_tokens(e, addr);
    write_frozen_tokens(e, addr, current + amount);
}

pub fn unfreeze_partial_tokens(e: &Env, addr: &Address, amount: i128) {
    let current = read_frozen_tokens(e, addr);
    let new = if amount >= current { 0 } else { current - amount };
    write_frozen_tokens(e, addr, new);
}

// ----- Holder Tracking -----

pub fn read_holder_count(e: &Env) -> u32 {
    e.storage().instance().get(&HOLDER_COUNT).unwrap_or(0)
}

fn write_holder_count(e: &Env, count: u32) {
    e.storage().instance().set(&HOLDER_COUNT, &count);
}

fn holder_index_key(e: &Env, addr: &Address) -> BytesN<32> {
    domain_hash(e, b"rwa_holder_index", addr)
}

fn holder_addr_key(e: &Env, index: u32) -> BytesN<32> {
    let mut buf = Bytes::new(e);
    buf.append(&Bytes::from_slice(e, b"rwa_holder_"));
    buf.append(&Bytes::from_slice(e, &index.to_be_bytes()));
    let hash = e.crypto().sha256(&buf);
    BytesN::from_array(e, &hash.to_array())
}

pub fn is_holder(e: &Env, addr: &Address) -> bool {
    e.storage().persistent().has(&holder_index_key(e, addr))
}

pub fn add_holder(e: &Env, addr: &Address) {
    if is_holder(e, addr) {
        return;
    }
    let count = read_holder_count(e);
    let index_key = holder_index_key(e, addr);
    e.storage().persistent().set(&index_key, &count);
    e.storage().persistent().extend_ttl(&index_key, 1000, 5000);

    let addr_key = holder_addr_key(e, count);
    e.storage().temporary().set(&addr_key, addr);
    e.storage().temporary().extend_ttl(&addr_key, 1000, 5000);

    write_holder_count(e, count + 1);
}

pub fn remove_holder(e: &Env, addr: &Address) {
    if !is_holder(e, addr) {
        return;
    }
    let count = read_holder_count(e);
    if count == 0 {
        return;
    }

    let index_key = holder_index_key(e, addr);
    let idx: u32 = e.storage().persistent().get(&index_key).unwrap_or(0);
    e.storage().persistent().remove(&index_key);

    let last_idx = count - 1;
    if idx != last_idx {
        let last_addr_key = holder_addr_key(e, last_idx);
        let last_addr: Address = e.storage().temporary().get(&last_addr_key).unwrap();
        e.storage().temporary().remove(&last_addr_key);

        let addr_key = holder_addr_key(e, idx);
        e.storage().temporary().set(&addr_key, &last_addr);
        e.storage().temporary().extend_ttl(&addr_key, 1000, 5000);

        let last_index_key = holder_index_key(e, &last_addr);
        e.storage().persistent().set(&last_index_key, &idx);
        e.storage().persistent().extend_ttl(&last_index_key, 1000, 5000);
    } else {
        let addr_key = holder_addr_key(e, idx);
        e.storage().temporary().remove(&addr_key);
    }

    write_holder_count(e, count - 1);
}

pub fn track_balance_change(e: &Env, addr: &Address, old_balance: i128, new_balance: i128) {
    if old_balance == 0 && new_balance > 0 {
        add_holder(e, addr);
    } else if old_balance > 0 && new_balance == 0 {
        remove_holder(e, addr);
    }
}

// ----- RBAC -----

pub fn has_role(e: &Env, addr: &Address, role: &Symbol) -> bool {
    let mut key = Bytes::new(e);
    key.append(&Bytes::from_slice(e, b"rwa_role_"));
    key.append(&addr.to_xdr(e));
    key.append(&role.to_xdr(e));
    let hash = e.crypto().sha256(&key);
    let hash_key = BytesN::from_array(e, &hash.to_array());
    e.storage().instance().get(&hash_key).unwrap_or(false)
}

pub fn grant_role(e: &Env, addr: &Address, role: &Symbol) {
    let mut key = Bytes::new(e);
    key.append(&Bytes::from_slice(e, b"rwa_role_"));
    key.append(&addr.to_xdr(e));
    key.append(&role.to_xdr(e));
    let hash = e.crypto().sha256(&key);
    let hash_key = BytesN::from_array(e, &hash.to_array());
    e.storage().instance().set(&hash_key, &true);
}

pub fn revoke_role(e: &Env, addr: &Address, role: &Symbol) {
    let mut key = Bytes::new(e);
    key.append(&Bytes::from_slice(e, b"rwa_role_"));
    key.append(&addr.to_xdr(e));
    key.append(&role.to_xdr(e));
    let hash = e.crypto().sha256(&key);
    let hash_key = BytesN::from_array(e, &hash.to_array());
    e.storage().instance().remove(&hash_key);
}

pub fn read_holders(e: &Env, page: u32, page_size: u32) -> Vec<Address> {
    let count = read_holder_count(e);
    let start = page * page_size;
    let end = (start + page_size).min(count);
    let mut result: Vec<Address> = Vec::new(e);
    for i in start..end {
        let key = holder_addr_key(e, i);
        if let Some(addr) = e.storage().temporary().get::<_, Address>(&key) {
            result.push_back(addr);
        }
    }
    result
}
