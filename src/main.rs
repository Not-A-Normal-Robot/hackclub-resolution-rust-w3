use acronymy::{FatalError, consts::SOCKETS, db::get_db_pool};
use actix_web::{App, HttpResponse, HttpServer, Responder, get};

#[get("/")]
async fn home() -> impl Responder {
    HttpResponse::Ok().body("TODO")
}

#[actix_web::main]
async fn main() -> Result<(), FatalError> {
    init_logger();

    let pool = get_db_pool().await?;

    HttpServer::new(|| App::new().service(home))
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
