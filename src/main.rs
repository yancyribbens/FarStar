use bitcoin_units::{FeeRate, Amount, Weight};
use bitcoin_coin_selection::{WeightedUtxo};
use bitcoin_coin_selection::select_coins;
use bitcoin_coin_selection::errors::SelectionError::*;

fn main() {
    let utxo_amt = Amount::from_sat_u32(314);
    let utxo = WeightedUtxo::new(utxo_amt, Weight::ZERO, FeeRate::ZERO, FeeRate::ZERO).unwrap();
    let pool = vec![utxo];

    let target = utxo_amt;
    let coins = select_coins(target, Amount::ZERO, Weight::ZERO, &pool);

    match coins {
        Ok((i, utxos)) => println!("solution found: {:?} in {} iterations", utxos, i),
        Err(InsufficentFunds) => println!("insufficent funds"),
        Err(IterationLimitReached) => {},
        Err(Overflow(_)) => println!("addition overflow"),
        Err(ProgramError) => println!("un-expected result"),
        Err(SolutionNotFound) => println!("solution not found"),
        Err(MaxWeightExceeded) => println!("max weight exceeded"),
    }
}
