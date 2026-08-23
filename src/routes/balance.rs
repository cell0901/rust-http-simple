use actix_web::{HttpResponse, Responder, get, post, web::{self, Json}};

use crate::{UserBalances, types::{Balance, DepositSchema, GetBalanceParam, GetBalanceResponse, OnrampSchema}};

#[post("/balance/onramp")]
// Json under the hood converts the incmoing json to rust struct
pub async fn onramp(username:web::ReqData<String>, body: Json<OnrampSchema>, data: web::Data<UserBalances>) -> impl Responder{
    // TODO: add auth middleware
   let mut balances = data.user_balances.lock().unwrap();

    if let Some(val) = balances.get_mut(&(username.clone().into_inner(), "USDC".to_string())) { // get mutes gets mutable ref to value referencing
        // to this key
        val.available += body.amount;
        println!("after onramp {:?}", *balances);
        return HttpResponse::Ok().body("Onramp successfull");
    }
    // means this is the fisrst time onramp of this user
    balances.insert((username.into_inner(), "USDC".to_string()), Balance { available: body.amount, _locked: 0 });
    println!("after onramp {:?}", *balances);
    drop(balances);
    HttpResponse::Ok().body("Onramp successfull")
}

#[post("/balance/deposit")] 
pub async fn deposit(username: web::ReqData<String>, body: Json<DepositSchema>, data: web::Data<UserBalances>) -> impl Responder{
    // impl logic of user sending asset to that address and increase the balance here after
   let mut balances = data.user_balances.lock().unwrap();

    if let Some(val) = balances.get_mut(&(username.clone().into_inner(), body.asset.clone())) {
        val.available += body.quantity;
        println!("after deposit {:?}", *balances);
        return HttpResponse::Ok().body("Deposit successfull");
    }
    balances.insert((username.into_inner(), body.asset.clone()), Balance { available: body.quantity, _locked: 0 });
    println!("after deposit {:?}", *balances);
    drop(balances);
    HttpResponse::Ok().body("Deposit successfull")
}

#[get("/balance")]
pub async fn get_balance(username:web::ReqData<String>, param: web::Query<GetBalanceParam>, data: web::Data<UserBalances>) -> impl Responder{
   let balances = data.user_balances.lock().unwrap();
    let res:GetBalanceResponse;
    // .clone() cause Query actually owns the string. and String dont have Copy trait
    if let Some(val) = balances.get(&(username.into_inner(), param.asset.clone())) {
        res = GetBalanceResponse {
            balance: val.available
        };
        return  HttpResponse::Ok().json(res)
    }
        res = GetBalanceResponse {
            balance: 0
        };
      HttpResponse::Ok().json(res)
}

