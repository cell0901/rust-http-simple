use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct Balance {
    pub available: u64,
    pub locked: u64
}

#[derive(Serialize,Deserialize)]
pub struct OnrampSchema {
    pub username: String,
    pub amount: u64
}

#[derive(Serialize,Deserialize)]
pub struct DepositSchema {
    pub username: String,
    pub asset: String,
    pub quantity: u64,
}

#[derive(Serialize,Deserialize)]
pub struct GetBalanceParam {
    pub asset: String
}

#[derive(Serialize,Deserialize)]
pub struct GetBalanceResponse {
   pub balance: u64 
}
