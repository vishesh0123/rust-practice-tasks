pub struct BankAccount {
    balance: f64,
}

impl BankAccount {
    pub fn new(initial_balance: f64) -> Self {
        if initial_balance < 0.0 {
            panic!("Initial balance cannot be negative!");
        }
        Self {
            balance: initial_balance,
        }
    }

    pub fn deposit(&mut self, amount: f64) {
        if amount <= 0.0 {
            panic!("Deposit amount must be positive!");
        }
        self.balance += amount;
    }

    pub fn withdraw(&mut self, amount: f64) -> Result<(), String> {
        if amount <= 0.0 {
            return Err("Withdrawal amount must be positive".to_string());
        }
        if amount > self.balance {
            return Err(format!(
                "Insufficient funds: balance is {}, tried to withdraw {}",
                self.balance, amount
            ));
        }
        self.balance -= amount;
        Ok(())
    }

    pub fn balance(&self) -> f64 {
        self.balance
    }

    fn validate_amount(amount: f64) -> bool {
        amount > 0.0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_private_validate_amount() {
        assert!(BankAccount::validate_amount(10.0));
        assert!(!BankAccount::validate_amount(0.0));
        assert!(!BankAccount::validate_amount(-5.0));
    }

    #[test]
    #[should_panic]
    fn test_new_negative_balance_panics() {
        BankAccount::new(-100.0);
    }

    #[test]
    #[should_panic(expected = "Initial balance cannot be negative")]
    fn test_new_negative_with_message() {
        BankAccount::new(-50.0);
    }

    #[test]
    #[should_panic(expected = "Deposit amount must be positive")]
    fn test_deposit_zero_panics() {
        let mut account = BankAccount::new(100.0);
        account.deposit(0.0);
    }

    #[test]
    fn test_withdraw_success() -> Result<(), String> {
        let mut account = BankAccount::new(100.0);
        account.withdraw(50.0)?;
        assert_eq!(account.balance(), 50.0);
        Ok(())
    }

    #[test]
    fn test_withdraw_insufficient_funds() {
        let mut account = BankAccount::new(50.0);
        let result = account.withdraw(100.0);
        assert!(result.is_err());
        assert_eq!(account.balance(), 50.0); // Balance unchanged
    }

    #[test]
    fn test_multiple_operations() -> Result<(), String> {
        let mut account = BankAccount::new(100.0);
        account.deposit(50.0);
        account.withdraw(30.0)?;
        account.withdraw(20.0)?;
        assert_eq!(account.balance(), 100.0);
        Ok(())
    }

    #[test]
    #[ignore] // Add this so it doesn't fail by default
    fn test_intentional_failure() {
        let account = BankAccount::new(100.0);
        assert_eq!(
            account.balance(),
            200.0,
            "Balance mismatch: expected 200 but got {}",
            account.balance()
        );
    }
}
