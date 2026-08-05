use soroban_sdk::{
    contract, contracterror, contractimpl, panic_with_error,
    Address, BytesN, Env,
};

use crate::storage;

#[contracterror]
#[derive(Debug, PartialEq)]
pub enum IdentityVerifierError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    NotInitialized = 3,
    NotVerified = 4,
}

#[contract]
pub struct IdentityVerifier;

#[contractimpl]
impl IdentityVerifier {
    /// Initialization — must be called exactly once by the deployer.
    pub fn initialize(e: Env, admin: Address) {
        if storage::has_administrator(&e) {
            panic_with_error!(&e, IdentityVerifierError::AlreadyInitialized);
        }
        storage::write_administrator(&e, &admin);
    }

    /// Core verification — panics if the user is not verified.
    /// Called by the RWA token before transfers/mints/burns.
    pub fn verify_identity(e: Env, user_address: Address) {
        if !storage::is_identity_verified(&e, &user_address) {
            panic_with_error!(&e, IdentityVerifierError::NotVerified);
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
        Self::require_admin(&e, &admin);
        storage::write_identity_verified(&e, &user);
    }

    /// Admin: revoke a previously verified identity.
    pub fn revoke_verified(e: Env, admin: Address, user: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::remove_identity_verified(&e, &user);
    }

    /// Read-only: check whether an identity is verified.
    pub fn is_verified(e: Env, user: Address) -> bool {
        storage::is_identity_verified(&e, &user)
    }

    /// Admin: set recovery mapping (old -> new wallet).
    pub fn set_recovery(e: Env, admin: Address, old_account: Address, new_account: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_recovery(&e, &old_account, &new_account);
    }

    /// Admin: clear a recovery mapping.
    pub fn clear_recovery(e: Env, admin: Address, old_account: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::remove_recovery(&e, &old_account);
    }

    /// Read-only: query the recovery target.
    pub fn get_recovery(e: Env, old_account: Address) -> Option<Address> {
        storage::read_recovery(&e, &old_account)
    }

    /// SEP-49 upgrade
    pub fn upgrade(e: Env, admin: Address, wasm_hash: BytesN<32>) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        e.deployer().update_current_contract_wasm(wasm_hash);
    }

    /// Read-only: current administrator.
    pub fn get_admin(e: Env) -> Address {
        storage::read_administrator(&e)
    }

    /// Admin handover.
    pub fn transfer_admin(e: Env, admin: Address, new_admin: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_administrator(&e, &new_admin);
    }

    // ----- Internal -----

    fn require_admin(e: &Env, addr: &Address) {
        if !storage::has_administrator(e) {
            panic_with_error!(e, IdentityVerifierError::NotInitialized);
        }
        let stored = storage::read_administrator(e);
        if addr != &stored {
            panic_with_error!(e, IdentityVerifierError::Unauthorized);
        }
    }
}
