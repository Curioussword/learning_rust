//to learn methods

#[derive(Debug)]
struct Bank_Account {
    balance: f64,
    account_holder: String,
}

impl Bank_Account {
    fn new(account_name: String, initial_balance: f64) -> Self {  // Capital Self only here!
        Bank_Account {                                        
            account_holder: account_name,
            balance: initial_balance.max(0.0),  
        }
    }

    fn deposit(&mut self, amount: f64) {        
        if amount > 0.0 {
            self.balance += amount;             
        }
    }
}


fn main() {
    let account = Bank_Account::new("Alice".to_string(), 100.0);
    println!("print current balance: {:?}", account);
    let mut alice = Bank_Account::new("Alice".to_string(), 100.0);
    alice.deposit(100.0);

    println!("After deposit: {:?}", alice);

 
}