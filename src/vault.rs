 
 pub enum AccountStatus{
    Active,
    Frozen(String),
    Closed,
}

pub struct Account{
  pub  owner : String,
  pub  balance : f64,
  pub  pin : Option<u32>,
  pub  status : Option<AccountStatus>,
}
 
 
 impl Account{
   pub fn new(owner:String, initial_deposit: f64) -> Self{
        println!("Account owner, {} : initial_deposit: {}", owner, initial_deposit);
        Self{
            owner,
            balance : initial_deposit,
            pin : None,
            status : Some(AccountStatus::Active),
        }
    }


    pub fn set_pin(& mut self, new_pin:u32){
        self.pin = Some(new_pin);
        println!("Account name {} : pin {} ", self.owner, new_pin);
       
    }

    pub fn deposit(& mut self, amount: f64){
        match & self.status{
           Some(AccountStatus::Active) => {
            self.balance += amount;
            println!("{} deposited {}, balance : {}", self.owner, amount, self.balance);
          }
          Some(AccountStatus::Frozen(reason)) => {
            println!("Your account {}, is frozen due to {}", self.owner, reason);
          }
          _=> println!("{} account is missing or closed", self.owner),

        }
    }

pub fn withdraw(& mut self, amount:f64){
    match & self.status{
        Some(AccountStatus::Active) =>{
            if  self.balance >= amount{
                self.balance -= amount;
                println!("{} withdrew {}, balance: {}", self.owner, amount, self.balance)
            }else{
                println!("{} account has insufficient funds", self.owner)
            }
        }
        Some(AccountStatus::Frozen(_)) => println!("{} Cannot withdraw due to frozen account", self.owner),
        _=> println!("Missing or frozen Account")

    }
}


pub fn close_account(& mut self, amount:f64){
    match &self.status{
        Some(AccountStatus::Closed) =>{
            println!("{} account is closed", self.owner)
        }
        _=> {
            self.balance = 0.0;
            self.status = Some(AccountStatus::Closed);
            println!("Hello {}, You account has been closed", self.owner);

        }
    }
}
}