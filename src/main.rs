use acronymy::{FatalError, consts::SOCKETS, db::get_db_pool};
use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use std::sync::Arc;

#[get("/")]
async fn home() -> impl Responder {
    HttpResponse::Ok().body("TODO")
}

#[actix_web::main]
async fn main() -> Result<(), FatalError> {
    init_logger();

    let pool = get_db_pool().await?;
    let pool = Arc::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(Arc::clone(&pool)))
            .service(home)
    })
    .bind(SOCKETS.as_slice())?
    .run()
    .await?;

    Ok(())
}

fn init_logger() {
    let _ = env_logger::Builder::new()
        .filter_level(log::LevelFilter::Info)
        .format_timestamp_millis()
        .parse_default_env()
        .try_init();
}
