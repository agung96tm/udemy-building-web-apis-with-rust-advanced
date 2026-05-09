use rocket::http::Status;
use rocket::response::status::{Custom, NoContent};
use rocket::serde::json::{json, Json, Value};
use rocket_db_pools::Connection;
use crate::DbCoon;
use crate::models::{NewRustacean, UpdateRustacean};
use crate::repositories::RustaceanRepository;

#[rocket::get("/rustaceans")]
pub async fn list_rustaceans(mut db: Connection<DbCoon>) -> Result<Value, Custom<Value>>{
    RustaceanRepository::find_all(&mut db, 100).await
        .map(|rustaceans| json!(rustaceans))
        .map_err(|_| Custom(Status::InternalServerError, json!("Error")))
}

#[rocket::get("/rustaceans/<id>")]
pub async fn view_rustacean(mut db: Connection<DbCoon>, id: i32) -> Result<Value, Custom<Value>>{
    RustaceanRepository::find(&mut db, id).await
        .map(|rustacean| json!(rustacean))
        .map_err(|_| Custom(Status::InternalServerError, json!("Error")))
}

#[rocket::post("/rustaceans", format="json", data = "<new_rustacean>")]
pub async fn create_rustacean(mut db: Connection<DbCoon>, new_rustacean: Json<NewRustacean>) -> Result<Custom<Value>, Custom<Value>>{
    RustaceanRepository::create(&mut db, new_rustacean.into_inner()).await
        .map(|rustacean| Custom(Status::Created, json!(rustacean)))
        .map_err(|_| Custom(Status::InternalServerError, json!("Error")))
}

#[rocket::put("/rustaceans/<id>", format="json", data = "<rustacean>")]
pub async fn update_rustacean(mut db: Connection<DbCoon>, id: i32, rustacean: Json<UpdateRustacean>) -> Result<Value, Custom<Value>>{
    RustaceanRepository::update(&mut db, id, rustacean.into_inner()).await
        .map(|rustaceans| json!(rustaceans))
        .map_err(|_| Custom(Status::InternalServerError, json!("Error")))
}

#[rocket::delete("/rustaceans/<id>")]
pub async fn delete_rustacean(mut db: Connection<DbCoon>, id: i32) -> Result<NoContent, Custom<Value>>{
    RustaceanRepository::delete(&mut db, id).await
        .map(|_| NoContent)
        .map_err(|_| Custom(Status::InternalServerError, json!("Error")))
}