use soroban_sdk::xdr::ToXdr;
use soroban_sdk::{Address, Bytes, BytesN, Env};

fn domain_hash(e: &Env, domain: &[u8], addr: &Address) -> BytesN<32> {
    let addr_bytes = addr.to_xdr(e);
    let mut buf = Bytes::new(e);
    buf.append(&Bytes::from_slice(e, domain));
    buf.append(&addr_bytes);
    let hash = e.crypto().sha256(&buf);
    BytesN::from_array(e, &hash.to_array())
}

pub fn write_identity_verified(e: &Env, addr: &Address) {
    let key = domain_hash(e, b"idv_verified", addr);
    e.storage().persistent().set(&key, &true);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn is_identity_verified(e: &Env, addr: &Address) -> bool {
    let key = domain_hash(e, b"idv_verified", addr);
    e.storage().persistent().get(&key).unwrap_or(false)
}

pub fn write_recovery(e: &Env, old_account: &Address, new_account: &Address) {
    let key = domain_hash(e, b"idv_recovery", old_account);
    e.storage().persistent().set(&key, new_account);
    e.storage().persistent().extend_ttl(&key, 1000, 5000);
}

pub fn read_recovery(e: &Env, old_account: &Address) -> Option<Address> {
    let key = domain_hash(e, b"idv_recovery", old_account);
    e.storage().persistent().get(&key)
}
