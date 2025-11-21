use rareskills_rust::BankAccount;

// Helper function shared across integration tests
pub fn setup_test_account(initial: f64) -> BankAccount {
    BankAccount::new(initial)
}

pub fn setup_multiple_accounts(count: usize, initial: f64) -> Vec<BankAccount> {
    (0..count).map(|_| BankAccount::new(initial)).collect()
}
