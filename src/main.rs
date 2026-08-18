
mod user;
mod balance;
use std::{collections::HashMap, sync::Mutex};
use std::env;

use actix_web::{App, HttpResponse, HttpServer, Responder, body, post, web::{ self, Data, Json}};
use jsonwebtoken::{EncodingKey, Header, encode};
use crate::balance::{Balances, OnrampSchema};
use crate::user::{JwtPayload, SigninResponse, Signupresponse, User, UserSignup};

// POST /signup
// POST /signin
// POST /balance/onramp {username,amount} // via bank (dummy)
// POST /balance/deposit {userid,asset:"SOL", qty} // via something wallets using address

// GET /balance/USD 
// GET /balance?asset=sol



#[derive(Debug)]
struct Users {
    users: Mutex<HashMap<String, User>>  // Key is username
}

struct UserBalances{
    // (username, Asset), balances
    user_balances: HashMap<(String,String), Balances>// we should use u32,u32 for user name and
    // asset since hashing them is fast and reduces heap allocation unlike inthis case
    // for faster and reduce latency we can use Dashmap(it doesnt locks the whole haspmap)
}

#[post("/signup")]
// a new task for every request that came
async fn signup(body: Json<UserSignup>, data: web::Data<Users>) -> impl Responder {  // return type should soomething that implements Responder
    println!("{}", body.username);
    println!("{}", body.password);

    let mut user = data.users.lock().unwrap(); // this will panic if this data doesnt not exist
    
    // check if user already exist 
    if let Some(_val) = user.get(&body.username){ // means user already exist
       return HttpResponse::BadRequest().body("username already exist")
    }
    user.insert(body.username.clone(), User{username: body.username.clone(), password: body.password.clone()});
    println!("after signup users {:?}", *user);
    drop(user); // so other threads can modify this
    
    let response = Signupresponse {
        body: "signed up successfully".to_string()
    };
    HttpResponse::Ok().json(response)
}

#[post("/signin")]
async fn signin(body: Json<UserSignup>, data: web::Data<Users>) -> impl Responder{
    let users = data.users.lock().unwrap();
    let user = users.get(&body.username);
    match user {
        Some(val)=>{
            if body.username == val.username && body.password == val.password {
                dotenvy::dotenv().expect("no .env exist");

                let payload = JwtPayload {
                    username: body.username.clone(),
                    exp: 1787181960
                };
                let secret = env::var("jwtsecret").expect("jwtsecret must be set");

                let token = encode(&Header::default(), &payload, &EncodingKey::from_secret(secret.as_bytes())).unwrap();

                let reponse = SigninResponse{
                    token
                };
                HttpResponse::Ok().json(reponse)
            } else {
                HttpResponse::BadRequest().body("wrong password please try again")
            }
        } ,
        None => HttpResponse::BadRequest().body("no user exist please signup")
    } 
}

#[post("/balance/onramp")]
async fn onramp(body:Json<OnrampSchema>) -> impl Responder{

}

#[actix_web::main] // this executre the main function in actix web runtime or tokio runtime
async fn main() -> std::io::Result<()> {
    let temp  = web::Data::new(Users {
        users: Mutex::new(HashMap::new()), // we dont need to do Arc since web::Data already does
        // internally
    });

    HttpServer::new(move|| {
        App::new()
            .app_data(temp.clone())
            .service(signin)
            .service(signup) // app::service for macros routed endpoint #[get("/")]
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await // spawns worker thread same as no. of cores in ur machine
}
