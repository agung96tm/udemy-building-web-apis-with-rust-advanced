use rocket_db_pools::{Database};

mod models;
mod schema;
mod repositories;
mod rocket_routes;

#[derive(Database)]
#[database("postgres")]
struct DbCoon(rocket_db_pools::diesel::PgPool);


#[rocket::main]
async fn main() {
    let _ = rocket::build()
        .mount("/", rocket::routes![
            rocket_routes::rustaceans::list_rustaceans,
            rocket_routes::rustaceans::view_rustacean,
            rocket_routes::rustaceans::create_rustacean,
            rocket_routes::rustaceans::update_rustacean,
            rocket_routes::rustaceans::delete_rustacean,
        ])
        .attach(DbCoon::init())
        .launch()
        .await;
}
