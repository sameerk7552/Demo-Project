#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env,
};

#[contracttype]
#[derive(Clone)]
pub struct Deposit {
    pub depositor: Address,
    pub counterparty: Address,
    pub amount: i128,
    pub status: Status,
    pub depositor_approved: bool,
    pub counterparty_approved: bool,
    pub deadline: u64,
    pub arbiter: Option<Address>,
}

#[contracttype]
#[derive(Clone, PartialEq, Eq)]
pub enum Status {
    Pending,
    Funded,
    Completed,
    Refunded,
}

#[contracttype]
pub enum DataKey {
    Deposit(u64),
    DepositCount,
}

#[contract]
pub struct SecurityDepositContract;

#[contractimpl]
impl SecurityDepositContract {

    // 📌 Create deposit
    pub fn create_deposit(
        env: Env,
        depositor: Address,
        counterparty: Address,
        amount: i128,
        deadline: u64,
        arbiter: Option<Address>,
    ) -> u64 {
        depositor.require_auth();

        if amount <= 0 {
            panic!("Invalid amount");
        }

        let mut count: u64 = env
            .storage()
            .persistent()
            .get(&DataKey::DepositCount)
            .unwrap_or(0);

        count += 1;

        let deposit = Deposit {
            depositor: depositor.clone(),
            counterparty,
            amount,
            status: Status::Pending,
            depositor_approved: false,
            counterparty_approved: false,
            deadline,
            arbiter,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Deposit(count), &deposit);

        env.storage()
            .persistent()
            .set(&DataKey::DepositCount, &count);

        count
    }

    // 💰 Fund
    pub fn fund(env: Env, depositor: Address, deposit_id: u64) {
        depositor.require_auth();

        let mut deposit: Deposit = Self::get_deposit(&env, deposit_id);

        if depositor != deposit.depositor {
            panic!("Only depositor");
        }

        if deposit.status != Status::Pending {
            panic!("Invalid state");
        }

        deposit.status = Status::Funded;

        env.storage()
            .persistent()
            .set(&DataKey::Deposit(deposit_id), &deposit);
    }

    // ✅ Approve
    pub fn approve(env: Env, caller: Address, deposit_id: u64) {
        caller.require_auth();

        let mut deposit: Deposit = Self::get_deposit(&env, deposit_id);

        if deposit.status != Status::Funded {
            panic!("Not funded");
        }

        if caller == deposit.depositor {
            deposit.depositor_approved = true;
        } else if caller == deposit.counterparty {
            deposit.counterparty_approved = true;
        } else {
            panic!("Not participant");
        }

        env.storage()
            .persistent()
            .set(&DataKey::Deposit(deposit_id), &deposit);
    }

    // 🚀 Release
    pub fn release(env: Env, deposit_id: u64) {
        let mut deposit: Deposit = Self::get_deposit(&env, deposit_id);

        if deposit.status != Status::Funded {
            panic!("Invalid state");
        }

        if !(deposit.depositor_approved && deposit.counterparty_approved) {
            panic!("Approvals missing");
        }

        deposit.status = Status::Completed;

        env.storage()
            .persistent()
            .set(&DataKey::Deposit(deposit_id), &deposit);
    }

    // ⏳ Refund
    pub fn refund(env: Env, depositor: Address, deposit_id: u64) {
        depositor.require_auth();

        let mut deposit: Deposit = Self::get_deposit(&env, deposit_id);

        if deposit.status != Status::Funded {
            panic!("Invalid state");
        }

        if depositor != deposit.depositor {
            panic!("Only depositor");
        }

        let now = env.ledger().timestamp();

        if now < deposit.deadline {
            panic!("Too early");
        }

        deposit.status = Status::Refunded;

        env.storage()
            .persistent()
            .set(&DataKey::Deposit(deposit_id), &deposit);
    }

    // ⚖️ Resolve (optional arbiter)
    pub fn resolve_dispute(env: Env, arbiter: Address, deposit_id: u64, winner: Address) {
        arbiter.require_auth();

        let mut deposit: Deposit = Self::get_deposit(&env, deposit_id);

        match &deposit.arbiter {
            Some(a) if *a == arbiter => {}
            _ => panic!("Unauthorized"),
        }

        if deposit.status != Status::Funded {
            panic!("Invalid state");
        }

        if winner != deposit.depositor && winner != deposit.counterparty {
            panic!("Invalid winner");
        }

        deposit.status = Status::Completed;

        env.storage()
            .persistent()
            .set(&DataKey::Deposit(deposit_id), &deposit);
    }

    // 🔍 Get
    pub fn get(env: Env, deposit_id: u64) -> Deposit {
        Self::get_deposit(&env, deposit_id)
    }

    // 🔢 Count
    pub fn count(env: Env) -> u64 {
        env.storage()
            .persistent()
            .get(&DataKey::DepositCount)
            .unwrap_or(0)
    }

    // 🔧 Helper
    fn get_deposit(env: &Env, deposit_id: u64) -> Deposit {
        env.storage()
            .persistent()
            .get(&DataKey::Deposit(deposit_id))
            .unwrap_or_else(|| panic!("Not found"))
    }
}