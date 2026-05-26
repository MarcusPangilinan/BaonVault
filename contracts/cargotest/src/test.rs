#![cfg(test)]

use soroban_sdk::{
    testutils::Address as _,
    symbol_short,
    Address,
    Env,
};

use crate::{BaonVault, BaonVaultClient};

#[test]
fn test_happy_path() {
    let env = Env::default();

    let contract_id = env.register(BaonVault, ());
    let client = BaonVaultClient::new(&env, &contract_id);

    let parent = Address::generate(&env);
    let student = Address::generate(&env);

    client.init(
        &parent,
        &student,
        &1000,
        &symbol_short!("food"),
    );

    client.spend(&student, &300);

    assert_eq!(client.remaining(), 700);
}

#[test]
#[should_panic(expected = "insufficient allowance")]
fn test_overspend() {
    let env = Env::default();

    let contract_id = env.register(BaonVault, ());
    let client = BaonVaultClient::new(&env, &contract_id);

    let parent = Address::generate(&env);
    let student = Address::generate(&env);

    client.init(
        &parent,
        &student,
        &500,
        &symbol_short!("food"),
    );

    client.spend(&student, &1000);
}

#[test]
fn test_state_verification() {
    let env = Env::default();

    let contract_id = env.register(BaonVault, ());
    let client = BaonVaultClient::new(&env, &contract_id);

    let parent = Address::generate(&env);
    let student = Address::generate(&env);

    client.init(
        &parent,
        &student,
        &800,
        &symbol_short!("trans"),
    );

    client.spend(&student, &200);

    assert_eq!(client.remaining(), 600);
}

#[test]
#[should_panic(expected = "unauthorized")]
fn test_wrong_student() {
    let env = Env::default();

    let contract_id = env.register(BaonVault, ());
    let client = BaonVaultClient::new(&env, &contract_id);

    let parent = Address::generate(&env);
    let student = Address::generate(&env);
    let fake_student = Address::generate(&env);

    client.init(
        &parent,
        &student,
        &1000,
        &symbol_short!("food"),
    );

    client.spend(&fake_student, &100);
}

#[test]
fn test_category_storage() {
    let env = Env::default();

    let contract_id = env.register(BaonVault, ());
    let client = BaonVaultClient::new(&env, &contract_id);

    let parent = Address::generate(&env);
    let student = Address::generate(&env);

    client.init(
        &parent,
        &student,
        &1000,
        &symbol_short!("food"),
    );

    assert_eq!(
        client.category(),
        symbol_short!("food")
    );
}