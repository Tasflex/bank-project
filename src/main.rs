
mod vault;
use vault::{Account, AccountStatus};


fn main(){
    let mut vault = Vec::new();

    let peter_account = Account::new(String::from("Peter"), 67888.90);


    vault.push(Account{
        owner : String::from("Paul Lumumba"),
        balance : 7890.90,
        pin : Some(9098),
        status : Some(AccountStatus::Active),
    });

    vault.push(Account{
        owner : String::from("Nelson Mandela"),
        balance : 8909.90,
        pin : Some(9089),
        status : Some(AccountStatus::Frozen(String::from("Lost Card"))),
    });

    for account in & mut vault{
        account.deposit(200000.898);
        account.withdraw (9098.90)
    }

    println!("Our vault has {} accounts!", vault.len());
}

