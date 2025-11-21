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
