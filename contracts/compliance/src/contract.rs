use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error,
    Address, BytesN, Env, IntoVal, String, Symbol, Val, Vec,
};

use crate::storage;

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct AccountSnapshot {
    pub address: Address,
    pub balance: i128,
    pub frozen: i128,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum TransferKind {
    Standard,
    Delegated(Address),
    Forced,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum ComplianceHook {
    Transferred,
    Created,
    Destroyed,
}

#[contracterror]
#[derive(Debug, PartialEq)]
pub enum ComplianceError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    KycNotApproved = 3,
    Blacklisted = 4,
    TransferLimitExceeded = 5,
    JurisdictionNotAllowed = 6,
    ContractPaused = 7,
    SelfTransfer = 8,
    AlreadyWhitelisted = 9,
    NotWhitelisted = 10,
    InvalidKycStatus = 11,
}

#[contract]
pub struct Compliance;

#[contractimpl]
impl Compliance {
    // ----- Initialization -----

    pub fn initialize(
        e: Env,
        admin: Address,
        allowed_jurisdictions: Option<Vec<String>>,
        default_transfer_limit: Option<i128>,
    ) {
        if storage::has_administrator(&e) {
            panic_with_error!(&e, ComplianceError::AlreadyInitialized);
        }

        storage::write_administrator(&e, &admin);

        if let Some(jurisdictions) = allowed_jurisdictions {
            storage::write_allowed_jurisdictions(&e, &jurisdictions);
        }

        if let Some(limit) = default_transfer_limit {
            storage::write_default_limit(&e, limit);
        }
    }

    // ----- KYC Management -----

    pub fn set_kyc_status(e: Env, admin: Address, investor: Address, status: u32) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        Self::validate_kyc_status(&e, status);

        storage::write_kyc_status(&e, &investor, status);
    }

    pub fn kyc_status(e: Env, investor: Address) -> u32 {
        storage::read_kyc_status(&e, &investor)
    }

    pub fn kyc_bulk_update(e: Env, admin: Address, investors: Vec<Address>, statuses: Vec<u32>) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        let len = investors.len().min(statuses.len());
        for i in 0..len {
            let investor = investors.get(i).unwrap();
            let status = statuses.get(i).unwrap();
            Self::validate_kyc_status(&e, status);
            storage::write_kyc_status(&e, &investor, status);
        }
    }

    // ----- Whitelist Management -----

    pub fn whitelist_add(e: Env, admin: Address, investor: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        if storage::is_whitelisted(&e, &investor) {
            panic_with_error!(&e, ComplianceError::AlreadyWhitelisted);
        }

        storage::whitelist_add(&e, &investor);
    }

    pub fn whitelist_remove(e: Env, admin: Address, investor: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        if !storage::is_whitelisted(&e, &investor) {
            panic_with_error!(&e, ComplianceError::NotWhitelisted);
        }

        storage::whitelist_remove(&e, &investor);
    }

    pub fn is_whitelisted(e: Env, investor: Address) -> bool {
        storage::is_whitelisted(&e, &investor)
    }

    // ----- Blacklist Management -----

    pub fn blacklist_add(e: Env, admin: Address, investor: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        storage::blacklist_add(&e, &investor);
    }

    pub fn blacklist_remove(e: Env, admin: Address, investor: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        storage::blacklist_remove(&e, &investor);
    }

    pub fn is_blacklisted(e: Env, investor: Address) -> bool {
        storage::is_blacklisted(&e, &investor)
    }

    // ----- Transfer Limits -----

    pub fn set_transfer_limit(e: Env, admin: Address, investor: Address, limit: i128) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        storage::write_transfer_limit(&e, &investor, limit);
    }

    pub fn get_transfer_limit(e: Env, investor: Address) -> i128 {
        let limit = storage::read_transfer_limit(&e, &investor);
        if limit == 0 {
            storage::read_default_limit(&e)
        } else {
            limit
        }
    }

    pub fn set_default_transfer_limit(e: Env, admin: Address, limit: i128) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_default_limit(&e, limit);
    }

    // ----- Jurisdiction Management -----

    pub fn set_allowed_jurisdictions(e: Env, admin: Address, jurisdictions: Vec<String>) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_allowed_jurisdictions(&e, &jurisdictions);
    }

    pub fn get_allowed_jurisdictions(e: Env) -> Vec<String> {
        storage::read_allowed_jurisdictions(&e)
    }

    pub fn set_investor_jurisdiction(e: Env, admin: Address, investor: Address, jurisdiction: String) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_investor_jurisdiction(&e, &investor, &jurisdiction);
    }

    pub fn get_investor_jurisdiction(e: Env, investor: Address) -> Option<String> {
        storage::read_investor_jurisdiction(&e, &investor)
    }

    // ----- Accredited Investor -----

    pub fn set_accredited(e: Env, admin: Address, investor: Address, accredited: bool) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_is_accredited(&e, &investor, accredited);
    }

    pub fn is_accredited(e: Env, investor: Address) -> bool {
        storage::read_is_accredited(&e, &investor)
    }

    // ----- Compliance Check (called by RWA Token) -----

    pub fn check_transfer(e: Env, from: Address, to: Address, amount: i128) {
        if storage::read_paused(&e) {
            panic_with_error!(&e, ComplianceError::ContractPaused);
        }

        if from == to {
            panic_with_error!(&e, ComplianceError::SelfTransfer);
        }

        if storage::is_blacklisted(&e, &from) || storage::is_blacklisted(&e, &to) {
            panic_with_error!(&e, ComplianceError::Blacklisted);
        }

        let from_kyc = storage::read_kyc_status(&e, &from);
        let to_kyc = storage::read_kyc_status(&e, &to);

        if from_kyc < 2 {
            panic_with_error!(&e, ComplianceError::KycNotApproved);
        }
        if to_kyc < 2 {
            panic_with_error!(&e, ComplianceError::KycNotApproved);
        }

        let limit = Self::get_transfer_limit(e.clone(), from.clone());
        if limit > 0 && amount > limit {
            panic_with_error!(&e, ComplianceError::TransferLimitExceeded);
        }

        let allowed_jurisdictions = storage::read_allowed_jurisdictions(&e);
        if !allowed_jurisdictions.is_empty() {
            let from_jurisdiction = storage::read_investor_jurisdiction(&e, &from);
            let to_jurisdiction = storage::read_investor_jurisdiction(&e, &to);

            if let Some(ref f_jur) = from_jurisdiction {
                if !allowed_jurisdictions.contains(f_jur) {
                    panic_with_error!(&e, ComplianceError::JurisdictionNotAllowed);
                }
            }
            if let Some(ref t_jur) = to_jurisdiction {
                if !allowed_jurisdictions.contains(t_jur) {
                    panic_with_error!(&e, ComplianceError::JurisdictionNotAllowed);
                }
            }
        }
    }

    // ----- Pause -----

    pub fn set_paused(e: Env, admin: Address, paused: bool) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_paused(&e, paused);
    }

    pub fn is_paused(e: Env) -> bool {
        storage::read_paused(&e)
    }

    // ----- T-REX Hook Module Management (SEP-0057) -----

    pub fn add_module_to(e: Env, hook: ComplianceHook, module: Address, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);
        storage::add_module(&e, &hook, &module);
    }

    pub fn remove_module_from(e: Env, hook: ComplianceHook, module: Address, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);
        storage::remove_module(&e, &hook, &module);
    }

    pub fn get_modules_for_hook(e: Env, hook: ComplianceHook) -> Vec<Address> {
        storage::read_modules(&e, &hook)
    }

    pub fn is_module_registered(e: Env, hook: ComplianceHook, module: Address) -> bool {
        storage::has_module(&e, &hook, &module)
    }

    // ----- T-REX Operation Hooks (SEP-0057) -----
    // Called by the RWA token after balance changes are applied.
    // Panic to reject the operation (reverting the whole transaction).

    pub fn transferred(
        e: Env,
        from: AccountSnapshot,
        to: AccountSnapshot,
        amount: i128,
        kind: TransferKind,
        token: Address,
    ) {
        // Require that the caller is the token contract itself
        token.require_auth();

        if storage::read_paused(&e) {
            panic_with_error!(&e, ComplianceError::ContractPaused);
        }

        // Check blacklist
        if storage::is_blacklisted(&e, &from.address) || storage::is_blacklisted(&e, &to.address) {
            panic_with_error!(&e, ComplianceError::Blacklisted);
        }

        // Check KYC (skip for Forced transfers — court orders, recovery)
        if kind != TransferKind::Forced {
            let from_kyc = storage::read_kyc_status(&e, &from.address);
            let to_kyc = storage::read_kyc_status(&e, &to.address);
            if from_kyc < 2 {
                panic_with_error!(&e, ComplianceError::KycNotApproved);
            }
            if to_kyc < 2 {
                panic_with_error!(&e, ComplianceError::KycNotApproved);
            }
        }

        // Check transfer limit
        let limit = storage::read_transfer_limit(&e, &from.address);
        let effective_limit = if limit == 0 {
            storage::read_default_limit(&e)
        } else {
            limit
        };
        if effective_limit > 0 && amount > effective_limit {
            panic_with_error!(&e, ComplianceError::TransferLimitExceeded);
        }

        // Check jurisdiction
        let allowed = storage::read_allowed_jurisdictions(&e);
        if !allowed.is_empty() {
            let from_jur = storage::read_investor_jurisdiction(&e, &from.address);
            let to_jur = storage::read_investor_jurisdiction(&e, &to.address);
            if let Some(ref j) = from_jur {
                if !allowed.contains(j) {
                    panic_with_error!(&e, ComplianceError::JurisdictionNotAllowed);
                }
            }
            if let Some(ref j) = to_jur {
                if !allowed.contains(j) {
                    panic_with_error!(&e, ComplianceError::JurisdictionNotAllowed);
                }
            }
        }

        // Forward to registered modules
        let modules = storage::read_modules(&e, &ComplianceHook::Transferred);
        for i in 0..modules.len() {
            let module = modules.get(i).unwrap();
            let args: Vec<Val> = Vec::from_array(&e, [
                from.clone().into_val(&e),
                to.clone().into_val(&e),
                amount.into_val(&e),
                kind.clone().into_val(&e),
                token.clone().into_val(&e),
            ]);
            e.invoke_contract::<()>(&module, &Symbol::new(&e, "transferred"), args);
        }
    }

    pub fn created(
        e: Env,
        to: AccountSnapshot,
        amount: i128,
        token: Address,
    ) {
        token.require_auth();

        if storage::is_blacklisted(&e, &to.address) {
            panic_with_error!(&e, ComplianceError::Blacklisted);
        }

        let kyc = storage::read_kyc_status(&e, &to.address);
        if kyc < 2 {
            panic_with_error!(&e, ComplianceError::KycNotApproved);
        }

        let modules = storage::read_modules(&e, &ComplianceHook::Created);
        for i in 0..modules.len() {
            let module = modules.get(i).unwrap();
            let args: Vec<Val> = Vec::from_array(&e, [
                to.clone().into_val(&e),
                amount.into_val(&e),
                token.clone().into_val(&e),
            ]);
            e.invoke_contract::<()>(&module, &Symbol::new(&e, "created"), args);
        }
    }

    pub fn destroyed(
        e: Env,
        from: AccountSnapshot,
        amount: i128,
        token: Address,
    ) {
        token.require_auth();

        let modules = storage::read_modules(&e, &ComplianceHook::Destroyed);
        for i in 0..modules.len() {
            let module = modules.get(i).unwrap();
            let args: Vec<Val> = Vec::from_array(&e, [
                from.clone().into_val(&e),
                amount.into_val(&e),
                token.clone().into_val(&e),
            ]);
            e.invoke_contract::<()>(&module, &Symbol::new(&e, "destroyed"), args);
        }
    }

    // ----- Admin -----

    pub fn transfer_admin(e: Env, admin: Address, new_admin: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_administrator(&e, &new_admin);
    }

    // ----- SEP-49 Upgrade -----

    pub fn upgrade(e: Env, admin: Address, wasm_hash: BytesN<32>) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        e.deployer().update_current_contract_wasm(wasm_hash);
    }

    // ----- RBAC -----

    pub fn grant_role(e: Env, admin: Address, user: Address, role: Symbol) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::grant_role(&e, &user, &role);
    }

    pub fn revoke_role(e: Env, admin: Address, user: Address, role: Symbol) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::revoke_role(&e, &user, &role);
    }

    pub fn has_role_func(e: Env, user: Address, role: Symbol) -> bool {
        storage::has_role(&e, &user, &role)
    }

    // ----- Internal -----

    fn require_admin(e: &Env, addr: &Address) {
        let stored = storage::read_administrator(e);
        let admin_role = Symbol::new(e, "ADMIN");
        if addr != &stored && !storage::has_role(e, addr, &admin_role) {
            panic_with_error!(e, ComplianceError::Unauthorized);
        }
    }

    fn validate_kyc_status(e: &Env, status: u32) {
        if status > 3 {
            panic_with_error!(e, ComplianceError::InvalidKycStatus);
        }
    }
}
