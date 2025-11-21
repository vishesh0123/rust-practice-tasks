// Task: BankAccount Struct with Ownership and Result Type Handling
//
// This task demonstrates:
// - Implementing different method types: mutable self, immutable self, and consuming self
// - Using Result<T, E> for error handling in methods
// - Ownership and moving values (consuming self methods)
// - State management with boolean flags
// - Validating operations based on object state
//
// Key Learning: Rust's ownership system ensures safety through method signatures. Methods that take `&self` don't consume the value, methods with `&mut self` can modify state, and methods with `self` consume the value. Result types provide explicit error handling instead of exceptions.

use std::ops::Not;

fn main() {
    let mut acc = BankAccount::new("565656556".to_string());
    acc.deposit(1000.0);
    match acc.withdraw(300.0) {
        Ok(final_bal) => {
            println!("withdraw success final bal {}", final_bal)
        }
        Err(err) => {
            println!("withdraw error {}", err)
        }
    }
    match acc.withdraw(2000.0) {
        Ok(final_bal) => {
            println!("withdraw success final bal {}", final_bal)
        }
        Err(err) => {
            println!("withdraw error {}", err)
        }
    }
    acc.print_account();
    let msg = acc.close();
    println!("{}", msg);

    // acc.print_account(); // should fail as acc moved when we called close
}

#[derive(Debug)]
struct BankAccount {
    account_number: String,
    balance: f64,
    is_active: bool,
}

impl BankAccount {
    fn new(account_number: String) -> Self {
        Self {
            account_number,
            balance: 0.0,
            is_active: true,
        }
    }
    fn deposit(&mut self, amount: f64) {
        if !self.is_active {
            panic!("Account is not active");
        }
        self.balance += amount
    }

    fn withdraw(&mut self, amount: f64) -> Result<f64, String> {
        if self.is_active.not() {
            return Err("Account inactive".to_string());
        }
        if self.balance < amount {
            return Err("Insufficient funds".to_string());
        }
        self.balance -= amount;
        Ok(self.balance)
    }
    fn get_balance(&self) -> f64 {
        self.balance
    }

    fn close(self) -> String {
        format!(
            "Account having account number {}. Balance {} is closed",
            self.account_number, self.balance
        )
    }

    fn print_account(&self) {
        println!("{:?}", self);
    }
}
