use bitcoin::{FeeRate, Amount, Weight};
use bitcoin_coin_selection::WeightedUtxo;
use bitcoin_coin_selection::select_coins;

#[derive(Debug)]
pub struct Utxo {
    pub value: Amount,
    pub satisfaction_weight: Weight,
}

impl WeightedUtxo for Utxo {
    fn satisfaction_weight(&self) -> Weight { self.satisfaction_weight }
    fn value(&self) -> Amount { self.value }
}

fn main() {
    let value = Amount::from_sat(314);
    let satisfaction_weight = Weight::ZERO;

    let utxo = Utxo { value, satisfaction_weight };
    let pool = vec![utxo];

    let target = value;
    let coins = select_coins(target, Amount::ZERO, FeeRate::ZERO, FeeRate::ZERO, &pool);

    if let Some(result) = coins {
        println!("result found: {:?}", result);
    }
}
