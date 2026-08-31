pub mod types;
pub mod routes;

use std::sync::mpsc;
use std::thread::{self };
use std::{collections::HashMap, sync::Mutex};

use actix_web::middleware::{ from_fn};
use actix_web::{App,  HttpServer,  web::{ self}};
use futures::channel::oneshot;

use crate::routes::{auth_middleware, deposit, get_balance, onramp};
use crate::routes::user::{signin, signup};
use crate::types::{Balance, BalanceResponse, GetBalanceResponse, User };

#[derive(Debug)]
struct Users {
    users: Mutex<HashMap<String, User>>  // Key is username
}

enum BalanceActions { // using enum packets for diff route channel updates the balances
    Onramp {
        username: String,
        amount: u64,
        resp: oneshot::Sender<BalanceResponse>
    },
    Deposit {
        username: String,
        asset: String,
        quantity: u64,
        resp: oneshot::Sender<BalanceResponse>
    },
    GetBalance {
       username: String,
       asset: String,
        resp: oneshot::Sender<GetBalanceResponse>
    }
}

#[derive(Debug)]
struct UserBalances{
    // (username, Asset), balances
    user_balances: HashMap<(String,String), Balance> // we should use u32,u32 for user name and
    // asset since hashing them is fast and reduces heap allocation unlike inthis case
    // for faster and reduce latency we can use Dashmap(it doesnt locks the whole hashmap)
}


#[actix_web::main] // this executre the main function in actix web runtime or tokio runtime
async fn main() -> std::io::Result<()> {
    // Load the .env file ONCE for the entire application
    dotenvy::dotenv().expect("no .env exist");

    let (tx,rx)  = mpsc::channel::<BalanceActions>();

    let temp  = web::Data::new(Users {
        users: Mutex::new(HashMap::new()), // we dont need to do Arc since web::Data already does
        // internally
    });

    let transmitter = web::Data::new(tx); // defining app state that needs to be shared across
    // routes thread. which is tx

    thread::spawn (move || { // seperate thread as balances channel 
        let mut balances = UserBalances {
            user_balances: HashMap::new(), // we dont need to do Arc since web::Data already does
            // internally
        };    
        
        while let Ok(message)= rx.recv() { // only one recv which is onwed by this thread
            match message {
                BalanceActions::Onramp { username, amount, resp} =>  {
                if let Some(val) = balances.user_balances.get_mut(&(username.clone(), "USDC".to_string())) {
                    val.available += amount;
                    resp.send(BalanceResponse::Success);
                } else {
                    balances.user_balances.insert((username, "USDC".to_string()), Balance { available: amount, _locked: 0 });
                    println!("after onramp {:?}", balances.user_balances);
                    resp.send(BalanceResponse::Success);         
                }
                },
                BalanceActions::Deposit { username, asset, quantity, resp} =>  {
                    if let Some(val) = balances.user_balances.get_mut(&(username.clone(), asset.clone())) {
                        val.available += quantity;
                        println!("after deposit {:?}", balances.user_balances);
                        resp.send(BalanceResponse::Success);
                    } else {
                        balances.user_balances.insert(
                        (username, asset), Balance { available: quantity, _locked: 0 });
                        println!("after deposit {:?}", balances.user_balances);
                        resp.send(BalanceResponse::Success);
                    }
                },
                BalanceActions::GetBalance { username, asset, resp} => {
                    let res: GetBalanceResponse;
                    if let Some(val) = balances.user_balances.get(&(username, asset)) {
                        res = GetBalanceResponse {
                            balance: val.available
                        };
                        resp.send(res);
                    } else {
                        res = GetBalanceResponse {
                            balance: 0
                        };
                        resp.send(res);
                    }
                }
            }
        }
            
    });
    

    let server = HttpServer::new(move|| {
    App::new()
        .app_data(temp.clone())
        .app_data(transmitter.clone())
        // 1. Register public routes FIRST
        .service(signin)
        .service(signup) 
        // 2. Register the protected scope LAST
        .service(
            web::scope("")
            .wrap(from_fn(auth_middleware))
            .service(onramp)
            .service(deposit)
            .service(get_balance)
        )
})
    .bind(("127.0.0.1", 8080))?
    .run();
    println!("listening on localhost:8080");
    server.await //spawns worker thread same as no. of cores in ur machine
    
}
