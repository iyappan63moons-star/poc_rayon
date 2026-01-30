use criterion::{criterion_group, criterion_main, Criterion};
use rayon::prelude::*;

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

fn calculate_account_risk(account: &Account, mark_price: f64) -> bool {
    let mut unrealized_pnl = 0.0;
    let mut maintenance_margin = 0.0;

    for pos in &account.positions {
        let notional = pos.size * mark_price;
        let upnl = (mark_price - pos.entry_price) * pos.size;

        unrealized_pnl += upnl;
        maintenance_margin += notional * 0.005;
    }

    let equity = account.wallet_balance + unrealized_pnl;
    equity <= maintenance_margin
}

fn benchmark_risk(c: &mut Criterion) {
    const NUM_ACCOUNTS: usize = 1_000_000;
    const POSITIONS_PER_ACCOUNT: usize = 10;
    let mark_price = 40_000.0;

    let accounts: Vec<Account> = (0..NUM_ACCOUNTS)
        .map(|_| Account {
            wallet_balance: 500.0,
            positions: vec![
                Position {
                    size: 0.01,
                    entry_price: 42_000.0,
                };
                POSITIONS_PER_ACCOUNT
            ],
        })
        .collect();

    c.bench_function("account_risk_1M", |b| {
        b.iter(|| {
            let mut count = 0;
            for account in &accounts {
                if calculate_account_risk(account, mark_price) {
                    count += 1;
                }
            }
            count
        });
    });
}

fn benchmark_risk_parallel(c: &mut Criterion) {
    const NUM_ACCOUNTS: usize = 1_000_000;
    const POSITIONS_PER_ACCOUNT: usize = 10;
    let mark_price = 40_000.0;

    let accounts: Vec<Account> = (0..NUM_ACCOUNTS)
        .map(|_| Account {
            wallet_balance: 500.0,
            positions: vec![
                Position {
                    size: 0.01,
                    entry_price: 42_000.0,
                };
                POSITIONS_PER_ACCOUNT
            ],
        })
        .collect();

    c.bench_function("account_risk_1M_rayon", |b| {
        b.iter(|| {
            accounts
                .par_iter()
                .filter(|account| calculate_account_risk(account, mark_price))
                .count()
        });
    });
}


// criterion_group!(benches, benchmark_risk); 
criterion_group!(benches, benchmark_risk_parallel); 
criterion_main!(benches);
