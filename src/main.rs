use acronymy::{FatalError, consts::SOCKETS, db::get_db_pool, pages::HomePage};
use actix_web::{
    App, HttpResponse, HttpServer, Responder, get, http::header::ContentType, web::Data,
};
use askama::Template;
use log::error;
use sqlx::SqlitePool;
use std::sync::Arc;

#[get("/")]
async fn home(db: Data<SqlitePool>) -> impl Responder {
    let page = match HomePage::get(&db).await {
        Ok(p) => p,
        Err(e) => {
            error!("{e}");
            return HttpResponse::InternalServerError().finish();
        }
    };

    let rendered = match page.render() {
        Ok(r) => r,
        Err(e) => {
            error!("{e}");
            return HttpResponse::InternalServerError().finish();
        }
    };

    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(rendered)
}

#[actix_web::main]
async fn main() -> Result<(), FatalError> {
    init_logger();

    let pool = get_db_pool().await?;
    let pool = Data::new(pool);

    HttpServer::new(move || App::new().app_data(Data::clone(&pool)).service(home))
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
