use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{symbol_short, Address, Env, Symbol, Vec};

use crate::contract::InvestorInfo;

const ADMIN: Symbol = symbol_short!("ADMIN");
const INVESTOR_COUNT: Symbol = symbol_short!("INVCOUNT");

pub fn has_administrator(e: &Env) -> bool {
    e.storage().instance().has(&ADMIN)
}

pub fn read_administrator(e: &Env) -> Address {
    e.storage().instance().get(&ADMIN).unwrap()
}

pub fn write_administrator(e: &Env, id: &Address) {
    e.storage().instance().set(&ADMIN, id);
}

pub fn read_investor_count(e: &Env) -> u32 {
    e.storage().instance().get(&INVESTOR_COUNT).unwrap_or(0)
}

pub fn write_investor_count(e: &Env, count: u32) {
    e.storage().instance().set(&INVESTOR_COUNT, &count);
}

pub fn read_investor(e: &Env, addr: &Address) -> Option<InvestorInfo> {
    let key = get_investor_key(e, addr);
    e.storage().persistent().get(&key)
}

pub fn write_investor(e: &Env, addr: &Address, info: &InvestorInfo) {
    let key = get_investor_key(e, addr);
    e.storage().persistent().set(&key, info);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn is_investor(e: &Env, addr: &Address) -> bool {
    let key = get_investor_key(e, addr);
    e.storage().persistent().has(&key)
}

pub fn read_investors_by_page(e: &Env, page: u32, page_size: u32) -> Vec<(Address, InvestorInfo)> {
    let start = page * page_size;
    let end = start + page_size;
    let count = read_investor_count(e);

    let mut result: Vec<(Address, InvestorInfo)> = Vec::new(e);
    for i in start..end.min(count) {
        let key = get_index_key(e, i);
        if let Some(addr) = e.storage().temporary().get::<_, Address>(&key) {
            if let Some(info) = read_investor(e, &addr) {
                result.push_back((addr, info));
            }
        }
    }
    result
}

pub fn write_investor_index(e: &Env, index: u32, addr: &Address) {
    let key = get_index_key(e, index);
    e.storage().temporary().set(&key, addr);
    e.storage().temporary().extend_ttl(&key, 1000, 5000);
}

fn get_investor_key(e: &Env, addr: &Address) -> soroban_sdk::BytesN<32> {
    let bytes = addr.to_xdr(e);
    let hash = e.crypto().sha256(&bytes);
    soroban_sdk::BytesN::from_array(e, &hash.to_array())
}

fn get_index_key(e: &Env, index: u32) -> soroban_sdk::BytesN<36> {
    let mut arr = [0u8; 36];
    arr[..4].copy_from_slice(b"idx_");
    arr[4..8].copy_from_slice(&index.to_be_bytes());
    soroban_sdk::BytesN::from_array(e, &arr)
}
