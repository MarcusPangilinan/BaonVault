#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    Address,
    Env,
    Symbol,
};

#[contract]
pub struct BaonVault;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Parent,
    Student,
    Allowance,
    Spent,
    Category,
}

#[contractimpl]
impl BaonVault {

    // Initialize vault
    pub fn init(
        env: Env,
        parent: Address,
        student: Address,
        allowance: i128,
        category: Symbol,
    ) {
        parent.require_auth();

        env.storage().instance().set(&DataKey::Parent, &parent);
        env.storage().instance().set(&DataKey::Student, &student);
        env.storage().instance().set(&DataKey::Allowance, &allowance);
        env.storage().instance().set(&DataKey::Spent, &0i128);
        env.storage().instance().set(&DataKey::Category, &category);
    }

    // Spend allowance
    pub fn spend(
        env: Env,
        student: Address,
        amount: i128,
    ) {
        student.require_auth();

        let saved_student: Address = env
            .storage()
            .instance()
            .get(&DataKey::Student)
            .unwrap();

        if student != saved_student {
            panic!("unauthorized");
        }

        let allowance: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Allowance)
            .unwrap();

        let spent: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Spent)
            .unwrap();

        let total = spent + amount;

        if total > allowance {
            panic!("insufficient allowance");
        }

        env.storage()
            .instance()
            .set(&DataKey::Spent, &total);
    }

    // Remaining allowance
    pub fn remaining(env: Env) -> i128 {
        let allowance: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Allowance)
            .unwrap();

        let spent: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Spent)
            .unwrap();

        allowance - spent
    }

    // View category
    pub fn category(env: Env) -> Symbol {
        env.storage()
            .instance()
            .get(&DataKey::Category)
            .unwrap()
    }
}