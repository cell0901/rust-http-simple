use serde::{Deserialize, Serialize};

pub struct Balances {
    pub available: u64,
    pub locked: u64
}

#[derive(Serialize,Deserialize)]
pub struct OnrampSchema {
    pub username: String,
    pub amount: u64
}


