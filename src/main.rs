// use rayon::prelude::*;

// fn sum_of_squares(input: &[i32]) -> i32 {
//     input.par_iter()
//          .map(|i| i * i)
//          .sum()
// }


// fn main(){
//     let data = [1, 2, 3, 4, 5, 6, 7,8,9,10];
//     let result = sum_of_squares(&data);
//     println!("Sum of squares: {}", result);
// } 


#[derive(Clone)]
struct Position {
    size: f64,
    entry_price: f64,
}

#[derive(Clone)]
struct Account {
    wallet_balance: f64,
    positions: Vec<Position>,
}

fn calculate_account_risk(
    account: &Account,
    mark_price: f64,
) -> (f64, f64, bool) {

    let mut unrealized_pnl = 0.0;
    let mut maintenance_margin = 0.0;

    for pos in &account.positions {
        let notional = pos.size * mark_price;
        let upnl = (mark_price - pos.entry_price) * pos.size;

        unrealized_pnl += upnl;
        maintenance_margin += notional * 0.005; 
    }

    let equity = account.wallet_balance + unrealized_pnl;
    let liquidate = equity <= maintenance_margin;

    (equity, maintenance_margin, liquidate)
}

fn main() {
    const NUM_ACCOUNTS: usize = 1_000_000; 
    const POSITIONS_PER_ACCOUNT: usize = 10;

    let mark_price = 40_000.0;

    let mut accounts: Vec<Account> = Vec::with_capacity(NUM_ACCOUNTS);

    for _ in 0..NUM_ACCOUNTS {
        let mut positions = Vec::with_capacity(POSITIONS_PER_ACCOUNT);

        for _ in 0..POSITIONS_PER_ACCOUNT {
            positions.push(Position {
                size: 0.01,            
                entry_price: 42_000.0, 
            });
        }

        accounts.push(Account {
            wallet_balance: 500.0, 
            positions,
        });
    }

    let mut liquidation_count = 0;

    for account in &accounts {
        let (_equity, _mm, liquidate) =
            calculate_account_risk(account, mark_price);
        println!("{}",liquidate);
        if liquidate {
            liquidation_count += 1;
        }
    }

    println!(
        "Total accounts: {} | Liquidations: {}",
        NUM_ACCOUNTS, liquidation_count
    );


}
