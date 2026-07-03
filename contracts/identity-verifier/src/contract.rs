use soroban_sdk::{
    contract, contractimpl,
    Address, BytesN, Env,
};

use crate::storage;

#[contract]
pub struct IdentityVerifier;

#[contractimpl]
impl IdentityVerifier {
    /// Core verification — panics if the user is not verified.
    /// Called by the RWA token before transfers/mints/burns.
    pub fn verify_identity(e: Env, user_address: Address) {
        if !storage::is_identity_verified(&e, &user_address) {
            panic!("identity not verified");
        }
    }

    /// Returns the recovery target for an old account, or None.
    /// Called by the RWA token during `recover_balance`.
    pub fn recovery_target(e: Env, old_account: Address) -> Option<Address> {
        storage::read_recovery(&e, &old_account)
    }

    /// Admin: register an identity as verified.
    pub fn set_verified(e: Env, admin: Address, user: Address) {
        admin.require_auth();
        storage::write_identity_verified(&e, &user);
    }

    /// SEP-49 upgrade
    pub fn upgrade(e: Env, admin: Address, wasm_hash: BytesN<32>) {
        admin.require_auth();
        e.deployer().update_current_contract_wasm(wasm_hash);
    }

    /// Admin: set recovery mapping (old -> new wallet).
    pub fn set_recovery(e: Env, admin: Address, old_account: Address, new_account: Address) {
        admin.require_auth();
        storage::write_recovery(&e, &old_account, &new_account);
    }
}
