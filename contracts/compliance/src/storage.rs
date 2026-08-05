use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{symbol_short, Address, Bytes, BytesN, Env, Map, String, Symbol, Vec};

use crate::contract::ComplianceHook;

pub const ADMIN: Symbol = symbol_short!("ADMIN");
pub const PAUSED: Symbol = symbol_short!("PAUSED");
pub const DEFAULT_LIMIT: Symbol = symbol_short!("DFLTLIMT");
pub const JURISDICTIONS: Symbol = symbol_short!("JURISDIC");

/// Domain-separated storage key: SHA256(domain_label || address_bytes)
fn domain_key(e: &Env, domain: &[u8], addr: &Address) -> BytesN<32> {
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

pub fn read_kyc_status(e: &Env, addr: &Address) -> u32 {
    let key = domain_key(e, b"compliance.kyc", addr);
    e.storage().persistent().get(&key).unwrap_or(0)
}

pub fn write_kyc_status(e: &Env, addr: &Address, status: u32) {
    let key = domain_key(e, b"compliance.kyc", addr);
    e.storage().persistent().set(&key, &status);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn is_whitelisted(e: &Env, addr: &Address) -> bool {
    let key = domain_key(e, b"compliance.wl", addr);
    e.storage().persistent().has(&key)
}

pub fn whitelist_add(e: &Env, addr: &Address) {
    let key = domain_key(e, b"compliance.wl", addr);
    e.storage().persistent().set(&key, &true);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn whitelist_remove(e: &Env, addr: &Address) {
    let key = domain_key(e, b"compliance.wl", addr);
    e.storage().persistent().remove(&key);
}

pub fn is_blacklisted(e: &Env, addr: &Address) -> bool {
    let key = domain_key(e, b"compliance.bl", addr);
    e.storage().persistent().has(&key)
}

pub fn blacklist_add(e: &Env, addr: &Address) {
    let key = domain_key(e, b"compliance.bl", addr);
    e.storage().persistent().set(&key, &true);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn blacklist_remove(e: &Env, addr: &Address) {
    let key = domain_key(e, b"compliance.bl", addr);
    e.storage().persistent().remove(&key);
}

pub fn read_transfer_limit(e: &Env, addr: &Address) -> i128 {
    let key = domain_key(e, b"compliance.limit", addr);
    e.storage().persistent().get(&key).unwrap_or(0)
}

pub fn write_transfer_limit(e: &Env, addr: &Address, limit: i128) {
    let key = domain_key(e, b"compliance.limit", addr);
    if limit == 0 {
        e.storage().persistent().remove(&key);
    } else {
        e.storage().persistent().set(&key, &limit);
        e.storage().persistent().extend_ttl(&key, 1000, 5000);
    }
}

pub fn read_default_limit(e: &Env) -> i128 {
    e.storage().instance().get(&DEFAULT_LIMIT).unwrap_or(0)
}

pub fn write_default_limit(e: &Env, limit: i128) {
    e.storage().instance().set(&DEFAULT_LIMIT, &limit);
}

pub fn read_allowed_jurisdictions(e: &Env) -> Vec<String> {
    e.storage().instance().get(&JURISDICTIONS).unwrap_or(Vec::new(e))
}

pub fn write_allowed_jurisdictions(e: &Env, jurisdictions: &Vec<String>) {
    e.storage().instance().set(&JURISDICTIONS, jurisdictions);
}

pub fn read_investor_jurisdiction(e: &Env, addr: &Address) -> Option<String> {
    let key = domain_key(e, b"compliance.jur", addr);
    e.storage().persistent().get(&key)
}

pub fn write_investor_jurisdiction(e: &Env, addr: &Address, jurisdiction: &String) {
    let key = domain_key(e, b"compliance.jur", addr);
    e.storage().persistent().set(&key, jurisdiction);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn read_is_accredited(e: &Env, addr: &Address) -> bool {
    let key = domain_key(e, b"compliance.acc", addr);
    e.storage().persistent().get(&key).unwrap_or(false)
}

pub fn write_is_accredited(e: &Env, addr: &Address, accredited: bool) {
    let key = domain_key(e, b"compliance.acc", addr);
    e.storage().persistent().set(&key, &accredited);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn read_paused(e: &Env) -> bool {
    e.storage().instance().get(&PAUSED).unwrap_or(false)
}

pub fn write_paused(e: &Env, paused: bool) {
    e.storage().instance().set(&PAUSED, &paused);
}

// ----- RBAC -----

pub fn grant_role(e: &Env, addr: &Address, role: &Symbol) {
    let mut key = Bytes::new(e);
    key.append(&Bytes::from_slice(e, b"comp_role_"));
    key.append(&addr.to_xdr(e));
    key.append(&role.to_xdr(e));
    let hash = e.crypto().sha256(&key);
    let hash_key = BytesN::from_array(e, &hash.to_array());
    e.storage().instance().set(&hash_key, &true);
}

pub fn revoke_role(e: &Env, addr: &Address, role: &Symbol) {
    let mut key = Bytes::new(e);
    key.append(&Bytes::from_slice(e, b"comp_role_"));
    key.append(&addr.to_xdr(e));
    key.append(&role.to_xdr(e));
    let hash = e.crypto().sha256(&key);
    let hash_key = BytesN::from_array(e, &hash.to_array());
    e.storage().instance().remove(&hash_key);
}

pub fn has_role(e: &Env, addr: &Address, role: &Symbol) -> bool {
    let mut key = Bytes::new(e);
    key.append(&Bytes::from_slice(e, b"comp_role_"));
    key.append(&addr.to_xdr(e));
    key.append(&role.to_xdr(e));
    let hash = e.crypto().sha256(&key);
    let hash_key = BytesN::from_array(e, &hash.to_array());
    e.storage().instance().get(&hash_key).unwrap_or(false)
}

// ----- Module Management (SEP-0057) -----

const MODULE_MAP: Symbol = symbol_short!("MODULES");

fn read_module_map(e: &Env) -> Map<ComplianceHook, Vec<Address>> {
    e.storage().instance().get(&MODULE_MAP).unwrap_or(Map::new(e))
}

fn write_module_map(e: &Env, map: &Map<ComplianceHook, Vec<Address>>) {
    e.storage().instance().set(&MODULE_MAP, map);
}

pub fn add_module(e: &Env, hook: &ComplianceHook, module: &Address) {
    let mut map = read_module_map(e);
    let mut modules = map.get(hook.clone()).unwrap_or(Vec::new(e));
    // Check if already registered
    for i in 0..modules.len() {
        if modules.get(i).unwrap() == *module {
            return;
        }
    }
    modules.push_back(module.clone());
    map.set(hook.clone(), modules);
    write_module_map(e, &map);
}

pub fn remove_module(e: &Env, hook: &ComplianceHook, module: &Address) {
    let mut map = read_module_map(e);
    let modules = map.get(hook.clone()).unwrap_or(Vec::new(e));
    let mut new_modules: Vec<Address> = Vec::new(e);
    for i in 0..modules.len() {
        let m = modules.get(i).unwrap();
        if m != *module {
            new_modules.push_back(m);
        }
    }
    if new_modules.is_empty() {
        map.remove(hook.clone());
    } else {
        map.set(hook.clone(), new_modules);
    }
    write_module_map(e, &map);
}

pub fn read_modules(e: &Env, hook: &ComplianceHook) -> Vec<Address> {
    let map = read_module_map(e);
    map.get(hook.clone()).unwrap_or(Vec::new(e))
}

pub fn has_module(e: &Env, hook: &ComplianceHook, module: &Address) -> bool {
    let modules = read_modules(e, hook);
    for i in 0..modules.len() {
        if modules.get(i).unwrap() == *module {
            return true;
        }
    }
    false
}
