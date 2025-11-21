use rareskills_rust::BankAccount;

mod common;

#[test]
fn test_with_helper() {
    let mut account = common::setup_test_account(500.0);
    account.deposit(100.0);
    assert_eq!(account.balance(), 600.0);
}

#[test]
fn test_multiple_accounts_helper() {
    let accounts = common::setup_multiple_accounts(3, 100.0);
    assert_eq!(accounts.len(), 3);
    assert!(accounts.iter().all(|a| a.balance() == 100.0));
}
