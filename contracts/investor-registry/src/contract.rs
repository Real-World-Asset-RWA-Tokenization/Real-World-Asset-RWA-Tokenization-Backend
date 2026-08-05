use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error,
    Address, Env, String, Vec,
};

use crate::storage;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvestorInfo {
    pub registered_at: u64,
    pub jurisdiction: String,
    pub accredited: bool,
    pub kyc_status: u32,
    pub kyc_provider_ref: String,
    pub metadata_uri: String,
}

#[contracterror]
#[derive(Debug, PartialEq)]
pub enum RegistryError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    AlreadyRegistered = 3,
    NotRegistered = 4,
    InvalidKycStatus = 5,
}

#[contract]
pub struct InvestorRegistry;

#[contractimpl]
impl InvestorRegistry {
    // ----- Initialization -----

    pub fn initialize(e: Env, admin: Address) {
        if storage::has_administrator(&e) {
            panic_with_error!(&e, RegistryError::AlreadyInitialized);
        }
        storage::write_administrator(&e, &admin);
    }

    // ----- Registration -----

    pub fn register(
        e: Env,
        admin: Address,
        investor: Address,
        jurisdiction: String,
        accredited: bool,
        metadata_uri: Option<String>,
    ) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        if storage::is_investor(&e, &investor) {
            panic_with_error!(&e, RegistryError::AlreadyRegistered);
        }

        let info = InvestorInfo {
            registered_at: e.ledger().timestamp(),
            jurisdiction,
            accredited,
            kyc_status: 0,
            kyc_provider_ref: String::from_str(&e, ""),
            metadata_uri: metadata_uri.unwrap_or(String::from_str(&e, "")),
        };

        let count = storage::read_investor_count(&e);
        storage::write_investor_index(&e, count, &investor);
        storage::write_investor_count(&e, count + 1);
        storage::write_investor(&e, &investor, &info);
    }

    pub fn update_kyc(
        e: Env,
        admin: Address,
        investor: Address,
        kyc_status: u32,
        provider_ref: String,
    ) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        if kyc_status > 3 {
            panic_with_error!(&e, RegistryError::InvalidKycStatus);
        }

        let mut info = Self::require_investor(&e, &investor);
        info.kyc_status = kyc_status;
        info.kyc_provider_ref = provider_ref;
        storage::write_investor(&e, &investor, &info);
    }

    pub fn update_investor(
        e: Env,
        admin: Address,
        investor: Address,
        jurisdiction: Option<String>,
        accredited: Option<bool>,
        metadata_uri: Option<String>,
    ) {
        admin.require_auth();
        Self::require_admin(&e, &admin);

        let mut info = Self::require_investor(&e, &investor);
        if let Some(j) = jurisdiction {
            info.jurisdiction = j;
        }
        if let Some(a) = accredited {
            info.accredited = a;
        }
        if let Some(uri) = metadata_uri {
            info.metadata_uri = uri;
        }
        storage::write_investor(&e, &investor, &info);
    }

    // ----- Queries -----

    pub fn get_investor(e: Env, investor: Address) -> Option<InvestorInfo> {
        storage::read_investor(&e, &investor)
    }

    pub fn is_investor(e: Env, investor: Address) -> bool {
        storage::is_investor(&e, &investor)
    }

    pub fn get_investor_count(e: Env) -> u32 {
        storage::read_investor_count(&e)
    }

    pub fn get_investors_by_page(e: Env, page: u32, page_size: u32) -> Vec<(Address, InvestorInfo)> {
        storage::read_investors_by_page(&e, page, page_size)
    }

    pub fn get_admin(e: Env) -> Address {
        storage::read_administrator(&e)
    }

    pub fn is_kyc_approved(e: Env, investor: Address) -> bool {
        if let Some(info) = storage::read_investor(&e, &investor) {
            info.kyc_status >= 2
        } else {
            false
        }
    }

    // ----- Admin -----

    pub fn transfer_admin(e: Env, admin: Address, new_admin: Address) {
        admin.require_auth();
        Self::require_admin(&e, &admin);
        storage::write_administrator(&e, &new_admin);
    }

    // ----- Internal -----

    fn require_admin(e: &Env, admin: &Address) {
        let stored = storage::read_administrator(e);
        if admin != &stored {
            panic_with_error!(e, RegistryError::Unauthorized);
        }
    }

    fn require_investor(e: &Env, addr: &Address) -> InvestorInfo {
        match storage::read_investor(e, addr) {
            Some(info) => info,
            None => panic_with_error!(e, RegistryError::NotRegistered),
        }
    }
}
