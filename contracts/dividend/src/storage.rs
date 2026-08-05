use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{symbol_short, Address, Bytes, BytesN, Env, Symbol};

const ADMIN: Symbol = symbol_short!("ADMIN");
const RWA_TOKEN: Symbol = symbol_short!("RWATOKEN");
const TOTAL_DIVIDEND: Symbol = symbol_short!("TOTDIV");
const DISTRIBUTED: Symbol = symbol_short!("DISTRIB");
const DIST_PER_SHARE: Symbol = symbol_short!("DISTPSHR");
const TOTAL_SNAPSHOT: Symbol = symbol_short!("TOTSNAP");
const SNAPSHOT_LEDGER: Symbol = symbol_short!("SNAPLED");
const SNAPSHOT_COUNT: Symbol = symbol_short!("SNAPCT");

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

pub fn has_rwa_token(e: &Env) -> bool {
    e.storage().instance().has(&RWA_TOKEN)
}

pub fn read_rwa_token(e: &Env) -> Address {
    e.storage().instance().get(&RWA_TOKEN).unwrap()
}

pub fn write_rwa_token(e: &Env, id: &Address) {
    e.storage().instance().set(&RWA_TOKEN, id);
}

pub fn read_total_dividend(e: &Env) -> i128 {
    e.storage().instance().get(&TOTAL_DIVIDEND).unwrap_or(0)
}

pub fn write_total_dividend(e: &Env, amount: i128) {
    e.storage().instance().set(&TOTAL_DIVIDEND, &amount);
}

pub fn read_total_distributed(e: &Env) -> i128 {
    e.storage().instance().get(&DISTRIBUTED).unwrap_or(0)
}

pub fn write_total_distributed(e: &Env, amount: i128) {
    e.storage().instance().set(&DISTRIBUTED, &amount);
}

pub fn read_dist_per_share(e: &Env) -> i128 {
    e.storage().instance().get(&DIST_PER_SHARE).unwrap_or(0)
}

pub fn write_dist_per_share(e: &Env, amount: i128) {
    e.storage().instance().set(&DIST_PER_SHARE, &amount);
}

pub fn read_total_snapshot(e: &Env) -> i128 {
    e.storage().instance().get(&TOTAL_SNAPSHOT).unwrap_or(0)
}

pub fn write_total_snapshot(e: &Env, amount: i128) {
    e.storage().instance().set(&TOTAL_SNAPSHOT, &amount);
}

pub fn read_snapshot_ledger(e: &Env) -> u32 {
    e.storage().instance().get(&SNAPSHOT_LEDGER).unwrap_or(0)
}

pub fn write_snapshot_ledger(e: &Env, ledger: u32) {
    e.storage().instance().set(&SNAPSHOT_LEDGER, &ledger);
}

pub fn read_snapshot_count(e: &Env) -> u32 {
    e.storage().instance().get(&SNAPSHOT_COUNT).unwrap_or(0)
}

pub fn write_snapshot_count(e: &Env, count: u32) {
    e.storage().instance().set(&SNAPSHOT_COUNT, &count);
}

/// Per-address snapshot balance stored temporarily (valid during distribution window)
pub fn write_balance_snapshot(e: &Env, addr: &Address, balance: i128) {
    let key = domain_hash(e, b"dividend_snapshot", addr);
    e.storage().temporary().set(&key, &balance);
    e.storage().temporary().extend_ttl(&key, 1000, 5000);
}

pub fn read_balance_snapshot(e: &Env, addr: &Address) -> i128 {
    let key = domain_hash(e, b"dividend_snapshot", addr);
    e.storage().temporary().get(&key).unwrap_or(0)
}

/// Per-address cumulative claimed amount, persisted indefinitely
pub fn write_claimed(e: &Env, addr: &Address, amount: i128) {
    let key = domain_hash(e, b"dividend_claimed", addr);
    e.storage().persistent().set(&key, &amount);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn read_claimed(e: &Env, addr: &Address) -> i128 {
    let key = domain_hash(e, b"dividend_claimed", addr);
    e.storage().persistent().get(&key).unwrap_or(0)
}

pub fn read_pending_dividend(e: &Env, addr: &Address) -> i128 {
    let snapshot_balance = read_balance_snapshot(e, addr);
    let dist_per_share = read_dist_per_share(e);
    let claimed = read_claimed(e, addr);

    if snapshot_balance == 0 {
        return 0;
    }

    let total_owed = (snapshot_balance * dist_per_share) / 10_000_000;
    let pending = total_owed - claimed;
    if pending < 0 { 0 } else { pending }
}
