use rareskills_rust::BankAccount;
mod common;

#[test]
fn test_bank_account_workflow() {
    let mut account = BankAccount::new(1000.0);

    account.deposit(500.0);
    assert_eq!(account.balance(), 1500.0);

    account.withdraw(300.0).unwrap();
    assert_eq!(account.balance(), 1200.0);
}

#[test]
fn test_multiple_accounts() {
    let mut account1 = BankAccount::new(100.0);
    let mut account2 = BankAccount::new(200.0);

    account1.deposit(50.0);
    account2.deposit(100.0);

    assert_eq!(account1.balance(), 150.0);
    assert_eq!(account2.balance(), 300.0);
}

#[test]
fn test_transaction_failure_recovery() {
    let mut account = BankAccount::new(100.0);

    // Try to withdraw too much
    let result = account.withdraw(200.0);
    assert!(result.is_err());

    // Account state should be unchanged
    assert_eq!(account.balance(), 100.0);

    // Should be able to do valid withdrawal after failed one
    account
        .withdraw(50.0)
        .expect("Valid withdrawal should succeed");
    assert_eq!(account.balance(), 50.0);
}
