
mod user;
mod balance;
use std::{collections::HashMap, sync::Mutex};
use std::{ env};

use actix_web::body::{MessageBody};
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::error::ErrorUnauthorized;
use actix_web::http::header;
use actix_web::{Error, HttpMessage, get};
use actix_web::middleware::{Next, from_fn};
use actix_web::{App, HttpResponse, HttpServer, Responder, post, web::{ self, Json}};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use crate::balance::{Balance, DepositSchema, GetBalanceParam, GetBalanceResponse, OnrampSchema};
use crate::user::{JwtPayload, SigninResponse, Signupresponse, User, UserSignup};

// POST /signup
// POST /signin
// POST /balance/onramp {username,amount} // via bank (dummy) (USDC)
// POST /balance/deposit {username, asset:"SOL", qty} // via something wallets using address
// GET /balance?asset=sol

#[derive(Debug)]
struct Users {
    users: Mutex<HashMap<String, User>>  // Key is username
}

#[derive(Debug)]
struct UserBalances{
    // (username, Asset), balances
    user_balances: Mutex<HashMap<(String,String), Balance>>// we should use u32,u32 for user name and
    // asset since hashing them is fast and reduces heap allocation unlike inthis case
    // for faster and reduce latency we can use Dashmap(it doesnt locks the whole haspmap)
}

// ServiceResponse is type - HttpRequest + payload/body 
async fn auth_middleware(req:ServiceRequest, next: Next<impl MessageBody>) -> Result<ServiceResponse<impl MessageBody>, Error>{

        if let Some(jwt_token) = req.headers().get(header::AUTHORIZATION) && let Ok(token) = jwt_token.to_str() {

            let secret = env::var("jwtsecret").expect("jwtsecret must be set");
            let decoded = decode::<JwtPayload>(token, &DecodingKey::from_secret(secret.as_bytes()), &Validation::new(jsonwebtoken::Algorithm::HS256));
            if let Ok(val) = decoded { // if jwt is verfied then set the username in req and call
                // return next function. else throw Error
                req.extensions_mut().insert(val.claims.username);
                     return  next.call(req).await
            }
        return  Err(ErrorUnauthorized("Wrong auth token sent"))
    }
    Err(ErrorUnauthorized("No auth token sent"))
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
    println!("users {:?}", *user);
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
// Json under the hood converts the incmoing json to rust struct
async fn onramp(username:web::ReqData<String>, body: Json<OnrampSchema>, data: web::Data<UserBalances>) -> impl Responder{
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
async fn deposit(username: web::ReqData<String>, body: Json<DepositSchema>, data: web::Data<UserBalances>) -> impl Responder{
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
async fn get_balance(username:web::ReqData<String>, param: web::Query<GetBalanceParam>, data: web::Data<UserBalances>) -> impl Responder{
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

#[actix_web::main] // this executre the main function in actix web runtime or tokio runtime
async fn main() -> std::io::Result<()> {
    // Load the .env file ONCE for the entire application
    dotenvy::dotenv().expect("no .env exist");

    let temp  = web::Data::new(Users {
        users: Mutex::new(HashMap::new()), // we dont need to do Arc since web::Data already does
        // internally
    });

    let balances= web::Data::new(UserBalances {
        user_balances: Mutex::new(HashMap::new()), // we dont need to do Arc since web::Data already does
        // internally
    });

    let server = HttpServer::new(move|| {
    App::new()
        .app_data(temp.clone())
        .app_data(balances.clone())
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
