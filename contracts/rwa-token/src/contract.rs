use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, contractevent, panic_with_error,
    Address, BytesN, Env, IntoVal, String, Symbol, Val, Vec,
};

use crate::storage;

#[contracterror]
#[derive(Debug, PartialEq)]
pub enum RwaTokenError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    InsufficientBalance = 3,
    InsufficientAllowance = 4,
    ComplianceCheckFailed = 5,
    ContractPaused = 6,
    ZeroAmount = 7,
    SelfTransfer = 8,
    InvalidLiveUntil = 9,
    AddressFrozen = 10,
    InsufficientUnfrozenBalance = 11,
    IdentityVerificationFailed = 12,
    RecoveryNotConfigured = 13,
    ExceedsFrozenAmount = 14,
}

// --- T-REX Types (SEP-0057) ---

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

// --- T-REX Events (SEP-0057) ---

#[contractevent]
#[derive(Clone)]
pub struct TransferEvent {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone)]
pub struct MintEvent {
    #[topic]
    pub to: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone)]
pub struct BurnEvent {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone)]
pub struct RecoverySuccessEvent {
    #[topic]
    pub old_account: Address,
    #[topic]
    pub new_account: Address,
}

#[contractevent]
#[derive(Clone)]
pub struct AddressFrozenEvent {
    #[topic]
    pub user_address: Address,
    #[topic]
    pub is_frozen: bool,
}

#[contractevent]
#[derive(Clone)]
pub struct TokensFrozenEvent {
    #[topic]
    pub user_address: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone)]
pub struct TokensUnfrozenEvent {
    #[topic]
    pub user_address: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone)]
pub struct ComplianceSetEvent {
    #[topic]
    pub compliance: Address,
}

#[contractevent]
#[derive(Clone)]
pub struct IdentityVerifierSetEvent {
    #[topic]
    pub identity_verifier: Address,
}

#[contract]
pub struct RwaToken;

#[contractimpl]
impl RwaToken {
    // ----- Initialization -----

    pub fn initialize(
        e: Env,
        admin: Address,
        name: String,
        symbol: String,
        decimals: u32,
        asset_type: String,
        jurisdiction: String,
        asset_class: String,
        compliance: Option<Address>,
        dividend: Option<Address>,
        metadata_uri: Option<String>,
        identity_verifier: Option<Address>,
        onchain_id: Option<Address>,
    ) {
        if storage::has_administrator(&e) {
            panic_with_error!(&e, RwaTokenError::AlreadyInitialized);
        }

        storage::write_administrator(&e, &admin);
        storage::write_name(&e, &name);
        storage::write_symbol(&e, &symbol);
        storage::write_decimals(&e, decimals);
        storage::write_asset_type(&e, &asset_type);
        storage::write_jurisdiction(&e, &jurisdiction);
        storage::write_asset_class(&e, &asset_class);

        if let Some(c) = compliance {
            storage::write_compliance(&e, &c);
        }
        if let Some(d) = dividend {
            storage::write_dividend(&e, &d);
        }
        if let Some(uri) = metadata_uri {
            storage::write_metadata_uri(&e, &uri);
        }
        if let Some(iv) = identity_verifier {
            storage::write_identity_verifier(&e, &iv);
        }
        if let Some(oid) = onchain_id {
            storage::write_onchain_id(&e, &oid);
        }
    }

    // ----- SEP-41 Token Interface -----

    pub fn name(e: Env) -> String {
        storage::read_name(&e)
    }

    pub fn symbol(e: Env) -> String {
        storage::read_symbol(&e)
    }

    pub fn decimals(e: Env) -> u32 {
        storage::read_decimals(&e)
    }

    pub fn balance(e: Env, id: Address) -> i128 {
        storage::read_balance(&e, &id)
    }

    pub fn total_supply(e: Env) -> i128 {
        storage::read_total_supply(&e)
    }

    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        Self::validate_transfer(&e, &from, &to, amount);

        let (from_old, to_old) = Self::apply_transfer(&e, &from, &to, amount);

        if let Some(compliance) = storage::read_compliance(&e) {
            let from_snap = AccountSnapshot {
                address: from.clone(),
                balance: from_old,
                frozen: storage::read_frozen_tokens(&e, &from),
            };
            let to_snap = AccountSnapshot {
                address: to.clone(),
                balance: to_old,
                frozen: storage::read_frozen_tokens(&e, &to),
            };
            Self::call_compliance_transferred(&e, &compliance, from_snap, to_snap, amount, TransferKind::Standard);
        }

        TransferEvent { from, to, amount }.publish(&e);
    }

    pub fn transfer_from(e: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        Self::validate_transfer(&e, &from, &to, amount);

        let (allowance, live_until) = storage::read_allowance(&e, &from, &spender);
        if e.ledger().sequence() > live_until {
            panic_with_error!(&e, RwaTokenError::InsufficientAllowance);
        }
        if allowance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientAllowance);
        }

        let (from_old, to_old) = Self::apply_transfer(&e, &from, &to, amount);
        storage::write_allowance(&e, &from, &spender, allowance - amount, live_until);

        if let Some(compliance) = storage::read_compliance(&e) {
            let from_snap = AccountSnapshot {
                address: from.clone(),
                balance: from_old,
                frozen: storage::read_frozen_tokens(&e, &from),
            };
            let to_snap = AccountSnapshot {
                address: to.clone(),
                balance: to_old,
                frozen: storage::read_frozen_tokens(&e, &to),
            };
            Self::call_compliance_transferred(&e, &compliance, from_snap, to_snap, amount, TransferKind::Delegated(spender));
        }

        TransferEvent { from, to, amount }.publish(&e);
    }

    pub fn approve(e: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        from.require_auth();
        if live_until_ledger <= e.ledger().sequence() {
            panic_with_error!(&e, RwaTokenError::InvalidLiveUntil);
        }
        storage::write_allowance(&e, &from, &spender, amount, live_until_ledger);
    }

    pub fn allowance(e: Env, from: Address, spender: Address) -> i128 {
        let (allowance, live_until) = storage::read_allowance(&e, &from, &spender);
        if e.ledger().sequence() > live_until {
            return 0;
        }
        allowance
    }

    // ----- T-REX Core Functions (SEP-0057) -----

    pub fn mint(e: Env, to: Address, amount: i128, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }

        if storage::is_address_frozen(&e, &to) {
            panic_with_error!(&e, RwaTokenError::AddressFrozen);
        }

        Self::verify_identity(&e, &to);

        let total_supply = storage::read_total_supply(&e);
        storage::write_total_supply(&e, total_supply + amount);

        let to_old = storage::read_balance(&e, &to);
        let to_new = to_old + amount;
        storage::write_balance(&e, &to, to_new);
        storage::track_balance_change(&e, &to, to_old, to_new);

        if let Some(compliance) = storage::read_compliance(&e) {
            let to_snap = AccountSnapshot {
                address: to.clone(),
                balance: to_old,
                frozen: storage::read_frozen_tokens(&e, &to),
            };
            Self::call_compliance_created(&e, &compliance, to_snap, amount);
        }

        MintEvent { to, amount }.publish(&e);
    }

    pub fn burn(e: Env, user_address: Address, amount: i128, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }

        let from_balance = storage::read_balance(&e, &user_address);
        if from_balance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientBalance);
        }

        let from_frozen = storage::read_frozen_tokens(&e, &user_address);
        if from_balance - from_frozen < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientUnfrozenBalance);
        }

        let from_new = from_balance - amount;
        storage::write_balance(&e, &user_address, from_new);
        storage::track_balance_change(&e, &user_address, from_balance, from_new);

        let total_supply = storage::read_total_supply(&e);
        storage::write_total_supply(&e, total_supply - amount);

        if let Some(compliance) = storage::read_compliance(&e) {
            let from_snap = AccountSnapshot {
                address: user_address.clone(),
                balance: from_balance,
                frozen: from_frozen,
            };
            Self::call_compliance_destroyed(&e, &compliance, from_snap, amount);
        }

        BurnEvent { from: user_address, amount }.publish(&e);
    }

    pub fn forced_transfer(e: Env, from: Address, to: Address, amount: i128, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }
        if from == to {
            panic_with_error!(&e, RwaTokenError::SelfTransfer);
        }

        let from_balance = storage::read_balance(&e, &from);
        if from_balance < amount {
            panic_with_error!(&e, RwaTokenError::InsufficientBalance);
        }

        let (from_old, to_old) = Self::apply_transfer(&e, &from, &to, amount);

        if let Some(compliance) = storage::read_compliance(&e) {
            let from_snap = AccountSnapshot {
                address: from.clone(),
                balance: from_old,
                frozen: storage::read_frozen_tokens(&e, &from),
            };
            let to_snap = AccountSnapshot {
                address: to.clone(),
                balance: to_old,
                frozen: storage::read_frozen_tokens(&e, &to),
            };
            Self::call_compliance_transferred(&e, &compliance, from_snap, to_snap, amount, TransferKind::Forced);
        }

        TransferEvent { from, to, amount }.publish(&e);
    }

    pub fn recover_balance(e: Env, old_account: Address, new_account: Address, operator: Address) -> bool {
        operator.require_auth();
        Self::require_admin(&e, &operator);

        let amount = storage::read_balance(&e, &old_account);
        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::InsufficientBalance);
        }

        let identity_addr = storage::read_identity_verifier(&e)
            .expect("identity verifier not configured");

        let target: Option<Address> = e.invoke_contract(
            &identity_addr,
            &Symbol::new(&e, "recovery_target"),
            Vec::from_array(&e, [old_account.to_val()]),
        );
        let target_addr = match target {
            Some(a) => a,
            None => panic_with_error!(&e, RwaTokenError::RecoveryNotConfigured),
        };
        if target_addr != new_account {
            panic_with_error!(&e, RwaTokenError::RecoveryNotConfigured);
        }

        let (from_old, to_old) = Self::apply_transfer(&e, &old_account, &new_account, amount);

        if let Some(compliance) = storage::read_compliance(&e) {
            let from_snap = AccountSnapshot {
                address: old_account.clone(),
                balance: from_old,
                frozen: 0,
            };
            let to_snap = AccountSnapshot {
                address: new_account.clone(),
                balance: to_old,
                frozen: 0,
            };
            Self::call_compliance_transferred(&e, &compliance, from_snap, to_snap, amount, TransferKind::Forced);
        }

        TransferEvent {
            from: old_account.clone(),
            to: new_account.clone(),
            amount,
        }.publish(&e);
        RecoverySuccessEvent {
            old_account,
            new_account,
        }.publish(&e);

        true
    }

    // ----- Freezing (SEP-0057) -----

    pub fn set_address_frozen(e: Env, user_address: Address, freeze: bool, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);
        storage::set_address_frozen(&e, &user_address, freeze);
        AddressFrozenEvent {
            user_address,
            is_frozen: freeze,
        }.publish(&e);
    }

    pub fn is_frozen(e: Env, user_address: Address) -> bool {
        storage::is_address_frozen(&e, &user_address)
    }

    pub fn freeze_partial_tokens(e: Env, user_address: Address, amount: i128, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }

        let balance = storage::read_balance(&e, &user_address);
        let current_frozen = storage::read_frozen_tokens(&e, &user_address);
        if current_frozen + amount > balance {
            panic_with_error!(&e, RwaTokenError::ExceedsFrozenAmount);
        }

        storage::freeze_partial_tokens(&e, &user_address, amount);
        TokensFrozenEvent {
            user_address,
            amount,
        }.publish(&e);
    }

    pub fn unfreeze_partial_tokens(e: Env, user_address: Address, amount: i128, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);

        if amount <= 0 {
            panic_with_error!(&e, RwaTokenError::ZeroAmount);
        }

        storage::unfreeze_partial_tokens(&e, &user_address, amount);
        TokensUnfrozenEvent {
            user_address,
            amount,
        }.publish(&e);
    }

    pub fn get_frozen_tokens(e: Env, user_address: Address) -> i128 {
        storage::read_frozen_tokens(&e, &user_address)
    }

    // ----- Metadata (SEP-0057) -----

    pub fn version(e: Env) -> String {
        storage::read_version(&e)
    }

    pub fn onchain_id(e: Env) -> Address {
        storage::read_onchain_id(&e)
            .expect("onchain_id not set")
    }

    pub fn set_onchain_id(e: Env, id: Address, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);
        storage::write_onchain_id(&e, &id);
    }

    // ----- Compliance & Identity (SEP-0057) -----

    pub fn set_compliance(e: Env, compliance: Address, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);
        storage::write_compliance(&e, &compliance);
        ComplianceSetEvent { compliance }.publish(&e);
    }

    pub fn compliance(e: Env) -> Address {
        storage::read_compliance(&e)
            .expect("compliance not configured")
    }

    pub fn set_identity_verifier(e: Env, identity_verifier: Address, operator: Address) {
        operator.require_auth();
        Self::require_admin(&e, &operator);
        storage::write_identity_verifier(&e, &identity_verifier);
        IdentityVerifierSetEvent { identity_verifier }.publish(&e);
    }

    pub fn identity_verifier(e: Env) -> Address {
        storage::read_identity_verifier(&e)
            .expect("identity verifier not configured")
    }

    // ----- Pausable (SEP-0057) -----

    pub fn pause(e: Env, caller: Address) {
        caller.require_auth();
        Self::require_admin(&e, &caller);
        storage::set_paused(&e, true);
    }

    pub fn unpause(e: Env, caller: Address) {
        caller.require_auth();
        Self::require_admin(&e, &caller);
        storage::set_paused(&e, false);
    }

    pub fn is_paused_func(e: Env) -> bool {
        storage::is_paused(&e)
    }

    // ----- Legacy / RWA Extensions -----

    pub fn set_dividend(e: Env, admin: Address, dividend: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_dividend(&e, &dividend);
    }

    pub fn set_metadata(
        e: Env,
        admin: Address,
        name: Option<String>,
        symbol: Option<String>,
        decimals: Option<u32>,
        asset_type: Option<String>,
        jurisdiction: Option<String>,
        asset_class: Option<String>,
        metadata_uri: Option<String>,
    ) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        if let Some(n) = name { storage::write_name(&e, &n); }
        if let Some(s) = symbol { storage::write_symbol(&e, &s); }
        if let Some(d) = decimals { storage::write_decimals(&e, d); }
        if let Some(t) = asset_type { storage::write_asset_type(&e, &t); }
        if let Some(j) = jurisdiction { storage::write_jurisdiction(&e, &j); }
        if let Some(c) = asset_class { storage::write_asset_class(&e, &c); }
        if let Some(u) = metadata_uri { storage::write_metadata_uri(&e, &u); }
    }

    pub fn get_asset_type(e: Env) -> Option<String> {
        storage::read_asset_type(&e)
    }

    pub fn get_jurisdiction(e: Env) -> Option<String> {
        storage::read_jurisdiction(&e)
    }

    pub fn get_asset_class(e: Env) -> Option<String> {
        storage::read_asset_class(&e)
    }

    pub fn get_metadata_uri(e: Env) -> Option<String> {
        storage::read_metadata_uri(&e)
    }

    pub fn get_admin(e: Env) -> Address {
        storage::read_administrator(&e)
    }

    pub fn get_compliance(e: Env) -> Option<Address> {
        storage::read_compliance(&e)
    }

    pub fn get_dividend(e: Env) -> Option<Address> {
        storage::read_dividend(&e)
    }

    pub fn get_identity_verifier(e: Env) -> Option<Address> {
        storage::read_identity_verifier(&e)
    }

    // ----- Holder Query -----

    pub fn holder_count(e: Env) -> u32 {
        storage::read_holder_count(&e)
    }

    pub fn holders(e: Env, page: u32, page_size: u32) -> Vec<Address> {
        storage::read_holders(&e, page, page_size)
    }

    // ----- Dividend Interaction -----

    pub fn claim_dividend(e: Env, investor: Address) -> i128 {
        investor.require_auth();
        let dividend_addr = storage::read_dividend(&e)
            .expect("dividend contract not configured");
        Self::call_dividend_claim(&e, &dividend_addr, &investor)
    }

    pub fn pending_dividend_func(e: Env, investor: Address) -> i128 {
        let dividend_addr = storage::read_dividend(&e)
            .expect("dividend contract not configured");
        Self::call_dividend_pending(&e, &dividend_addr, &investor)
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

    pub fn has_role(e: Env, user: Address, role: Symbol) -> bool {
        storage::has_role(&e, &user, &role)
    }

    // ----- Internal Helpers -----

    fn validate_transfer(e: &Env, from: &Address, to: &Address, amount: i128) {
        if amount <= 0 {
            panic_with_error!(e, RwaTokenError::ZeroAmount);
        }
        if from == to {
            panic_with_error!(e, RwaTokenError::SelfTransfer);
        }
        if storage::is_paused(e) {
            panic_with_error!(e, RwaTokenError::ContractPaused);
        }
        if storage::is_address_frozen(e, from) || storage::is_address_frozen(e, to) {
            panic_with_error!(e, RwaTokenError::AddressFrozen);
        }

        Self::verify_identity(e, from);
        Self::verify_identity(e, to);
    }

    fn apply_transfer(e: &Env, from: &Address, to: &Address, amount: i128) -> (i128, i128) {
        let from_balance = storage::read_balance(e, from);
        if from_balance < amount {
            panic_with_error!(e, RwaTokenError::InsufficientBalance);
        }

        let from_frozen = storage::read_frozen_tokens(e, from);
        if from_balance - from_frozen < amount {
            panic_with_error!(e, RwaTokenError::InsufficientUnfrozenBalance);
        }

        let new_from = from_balance - amount;
        storage::write_balance(e, from, new_from);
        storage::track_balance_change(e, from, from_balance, new_from);

        let to_balance = storage::read_balance(e, to);
        let new_to = to_balance + amount;
        storage::write_balance(e, to, new_to);
        storage::track_balance_change(e, to, to_balance, new_to);

        (from_balance, to_balance)
    }

    fn verify_identity(e: &Env, addr: &Address) {
        if let Some(verifier) = storage::read_identity_verifier(e) {
            e.invoke_contract::<()>(
                &verifier,
                &Symbol::new(e, "verify_identity"),
                Vec::from_array(e, [addr.to_val()]),
            );
        }
    }

    fn call_compliance_transferred(
        e: &Env, compliance: &Address,
        from: AccountSnapshot, to: AccountSnapshot,
        amount: i128, kind: TransferKind,
    ) {
        let self_addr = e.current_contract_address();
        let args: Vec<Val> = Vec::from_array(e, [
            from.into_val(e),
            to.into_val(e),
            amount.into_val(e),
            kind.into_val(e),
            self_addr.into_val(e),
        ]);
        e.invoke_contract::<()>(compliance, &Symbol::new(e, "transferred"), args);
    }

    fn call_compliance_created(e: &Env, compliance: &Address, to: AccountSnapshot, amount: i128) {
        let self_addr = e.current_contract_address();
        let args: Vec<Val> = Vec::from_array(e, [
            to.into_val(e),
            amount.into_val(e),
            self_addr.into_val(e),
        ]);
        e.invoke_contract::<()>(compliance, &Symbol::new(e, "created"), args);
    }

    fn call_compliance_destroyed(e: &Env, compliance: &Address, from: AccountSnapshot, amount: i128) {
        let self_addr = e.current_contract_address();
        let args: Vec<Val> = Vec::from_array(e, [
            from.into_val(e),
            amount.into_val(e),
            self_addr.into_val(e),
        ]);
        e.invoke_contract::<()>(compliance, &Symbol::new(e, "destroyed"), args);
    }

    fn require_admin(e: &Env, addr: &Address) {
        let stored_admin = storage::read_administrator(e);
        let admin_role = Symbol::new(e, "ADMIN");
        if addr != &stored_admin && !storage::has_role(e, addr, &admin_role) {
            panic_with_error!(e, RwaTokenError::Unauthorized);
        }
    }

    fn require_role(e: &Env, addr: &Address, role: &Symbol) {
        let stored_admin = storage::read_administrator(e);
        if addr != &stored_admin && !storage::has_role(e, addr, role) {
            panic_with_error!(e, RwaTokenError::Unauthorized);
        }
    }

    fn call_dividend_claim(e: &Env, contract: &Address, investor: &Address) -> i128 {
        let symbol = Symbol::new(e, "claim");
        let args: Vec<Val> = Vec::from_array(e, [investor.to_val()]);
        e.invoke_contract(contract, &symbol, args)
    }

    fn call_dividend_pending(e: &Env, contract: &Address, investor: &Address) -> i128 {
        let symbol = Symbol::new(e, "pending_dividend");
        let args: Vec<Val> = Vec::from_array(e, [investor.to_val()]);
        e.invoke_contract(contract, &symbol, args)
    }
}
