use std::sync::mpsc::Sender;

use actix_web::{HttpResponse, Responder, body, get, post, web::{self, Json}};
use futures::channel::oneshot;

use crate::{BalanceActions, UserBalances, routes::user, types::{Balance, BalanceResponse, DepositSchema, GetBalanceParam, GetBalanceResponse, OnrampSchema}};

#[post("/balance/onramp")]
// Json under the hood converts the incmoing json to rust struct
pub async fn onramp(username:web::ReqData<String>, body: Json<OnrampSchema>, data: web::Data<Sender<BalanceActions>>) -> impl Responder{
    let (tx,rx) = oneshot::channel();
    
    data.send(BalanceActions::Onramp { username: username.into_inner(), amount: body.amount, resp:tx});
        
    match rx.await {
        Ok(BalanceResponse::Success) => HttpResponse::Ok().body("Onramp successfull"),
        Ok(BalanceResponse::Fail) => HttpResponse::BadRequest().body("Onramp Failed"),
        Err(_) => HttpResponse::InternalServerError().body("worker error")
    }
}

#[post("/balance/deposit")] 
pub async fn deposit(username: web::ReqData<String>, body: Json<DepositSchema>, data: web::Data<Sender<BalanceActions>>) -> impl Responder{
    // impl logic of user sending asset to that address and increase the balance here after
    let (tx,rx) = oneshot::channel();

    data.send(BalanceActions::Deposit { username: username.into_inner(), asset: body.asset.clone(), quantity: body.quantity, resp:tx });
    
    match rx.await {
        Ok(BalanceResponse::Success) => HttpResponse::Ok().body("Deposit successfull"),
        Ok(BalanceResponse::Fail) => HttpResponse::BadRequest().body("Deposit Failed"),
        Err(_) => HttpResponse::InternalServerError().body("worker error") // if onshot fails
    }
}

#[get("/balance")]
pub async fn get_balance(username:web::ReqData<String>, param: web::Query<GetBalanceParam>, data: web::Data<Sender<BalanceActions>>) -> impl Responder{
    let (tx,rx) = oneshot::channel();


    data.send(BalanceActions::GetBalance { username: username.into_inner(), asset: param.asset.clone(), resp: tx});
    // .clone() cause Query actually owns the string. and String dont have Copy trait
    
    match rx.await {
        Ok(val) => HttpResponse::Ok().json(val),
        Err(_) => HttpResponse::InternalServerError().body("worker error")
    }
}

