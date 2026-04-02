use acronymy::{
    FatalError,
    consts::{CSS_STYLES, SOCKETS},
    db::get_db_pool,
    pages::{DefinedListPage, HomePage, ListPage, ListQuery, UndefinedListPage, WordPage},
};
use actix_web::{
    App, HttpResponse, HttpServer, Responder, get,
    http::header::ContentType,
    post,
    web::{Data, Path, Query},
};
use askama::Template;
use sqlx::SqlitePool;

/// # Usage
///
/// ```
/// # use actix_web::{web::Data, Responder};
/// # use sqlx::SqlitePool;
///
/// async fn endpoint(db: Data<SqlitePool>) -> impl Responder {
///     template_respond!(acronymy::pages::HomePage, db)
/// }
/// ```
macro_rules! template_respond {
    ($template:ty, $db:expr) => {{
        let page =
            unwrap_or_500!(<$template as ::acronymy::pages::FetchableTemplate>::get(&$db).await);
        let rendered = unwrap_or_500!(page.render());

        ::actix_web::HttpResponse::Ok()
            .content_type(::actix_web::http::header::ContentType::html())
            .body(rendered)
    }};
}

/// Unwrap or branch and return an HTTP 500.
macro_rules! unwrap_or_500 {
    ($unwrappable:expr) => {
        match $unwrappable {
            Ok(p) => p,
            Err(e) => {
                ::log::error!("{e}");
                return ::actix_web::HttpResponse::InternalServerError().finish();
            }
        }
    };
}

#[::actix_web::get("/")]
async fn home(db: ::actix_web::web::Data<::sqlx::SqlitePool>) -> impl ::actix_web::Responder {
    template_respond!(HomePage, db)
}

#[get("/style.css")]
async fn css() -> impl Responder {
    HttpResponse::Ok().content_type("text/css").body(CSS_STYLES)
}

#[get("/list")]
async fn list(query: Query<ListQuery>, db: Data<SqlitePool>) -> impl Responder {
    let page = unwrap_or_500!(ListPage::get(&db, query.0.offset).await);
    let rendered = unwrap_or_500!(page.render());

    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(rendered)
}

#[get("/list/defined")]
async fn defined_list(query: Query<ListQuery>, db: Data<SqlitePool>) -> impl Responder {
    let page = unwrap_or_500!(DefinedListPage::get(&db, query.0.offset).await);
    let rendered = unwrap_or_500!(page.render());

    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(rendered)
}

#[get("/list/undefined")]
async fn undefined_list(query: Query<ListQuery>, db: Data<SqlitePool>) -> impl Responder {
    let page = unwrap_or_500!(UndefinedListPage::get(&db, query.0.offset).await);
    let rendered = unwrap_or_500!(page.render());

    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(rendered)
}

#[get("/word/{word}")]
async fn word(path: Path<String>, db: Data<SqlitePool>) -> impl Responder {
    let page = unwrap_or_500!(WordPage::get(&db, &path).await);

    let rendered = unwrap_or_500!(page.render());

    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(rendered)
}

#[actix_web::main]
async fn main() -> Result<(), FatalError> {
    init_logger();

    let pool = get_db_pool().await?;
    let pool = Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(Data::clone(&pool))
            .service(home)
            .service(list)
            .service(undefined_list)
            .service(defined_list)
            .service(css)
            .service(word)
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
