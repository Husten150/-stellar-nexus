#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Env
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotAuthorized = 1,
    ReleaseTimeNotReached = 2,
    AlreadyReleased = 3,
    InvalidAmount = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EscrowInfo {
    pub depositor: Address,
    pub token: Address,
    pub amount: i128,
    pub beneficiary: Address,
    pub admin: Address,
    pub release_time: u64,
    pub is_released: bool,
}

// Data keys for contract state
#[contracttype]
pub enum DataKey {
    EscrowCounter,
    Escrow(u32),
}

#[contract]
pub struct LiquidityEscrowContract;

#[contractimpl]
impl LiquidityEscrowContract {
    /// Deposits tokens into the escrow and creates a new escrow record.
    pub fn deposit(
        env: Env,
        depositor: Address,
        token: Address,
        amount: i128,
        beneficiary: Address,
        admin: Address,
        release_time: u64,
    ) -> Result<u32, Error> {
        depositor.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        // Transfer token from depositor to this contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&depositor, &env.current_contract_address(), &amount);

        // Get the next escrow ID
        let mut counter: u32 = env.storage().instance().get(&DataKey::EscrowCounter).unwrap_or(0);
        let escrow_id = counter;
        counter += 1;
        env.storage().instance().set(&DataKey::EscrowCounter, &counter);

        // Save escrow info
        let info = EscrowInfo {
            depositor,
            token,
            amount,
            beneficiary,
            admin,
            release_time,
            is_released: false,
        };
        env.storage().persistent().set(&DataKey::Escrow(escrow_id), &info);

        Ok(escrow_id)
    }

    /// Releases the funds to the beneficiary.
    /// Can be called by anyone if the `release_time` has elapsed.
    /// Can be called by the `admin` at any time.
    pub fn release(env: Env, escrow_id: u32) -> Result<(), Error> {
        let mut info: EscrowInfo = env.storage().persistent().get(&DataKey::Escrow(escrow_id)).unwrap();

        if info.is_released {
            return Err(Error::AlreadyReleased);
        }

        let current_time = env.ledger().timestamp();

        // Check conditions
        if current_time < info.release_time {
            // If time hasn't passed, only admin can release it
            info.admin.require_auth();
        }

        // Mark as released to prevent re-entrancy / double spends
        info.is_released = true;
        env.storage().persistent().set(&DataKey::Escrow(escrow_id), &info);

        // Transfer funds to beneficiary
        let token_client = token::Client::new(&env, &info.token);
        token_client.transfer(&env.current_contract_address(), &info.beneficiary, &info.amount);

        Ok(())
    }

    /// Get details of an escrow
    pub fn get_escrow(env: Env, escrow_id: u32) -> Option<EscrowInfo> {
        env.storage().persistent().get(&DataKey::Escrow(escrow_id))
    }
}

mod test;
