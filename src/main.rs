use acronymy::{
    FatalError, WordInvalidReason, check_word_validity,
    consts::{CSS_STYLES, MAX_DEFINITION_LEN, SOCKETS},
    db::get_db_pool,
    pages::{
        DefineFail, DefinedListPage, HomePage, ListPage, ListQuery, SearchPage, UndefinedListPage,
        WordPage,
    },
};
use actix_web::{
    App, HttpResponse, HttpServer, Responder, get,
    http::header::{self, ContentType},
    post,
    web::{Data, Form, Path, Query},
};
use askama::Template;
use log::error;
use serde::Deserialize;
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

#[derive(Deserialize)]
struct DefineForm {
    #[serde(rename = "d")]
    definition: String,
}

#[post("/form/define/{word}")]
async fn define(
    path: Path<String>,
    form: Form<DefineForm>,
    db: Data<SqlitePool>,
) -> impl Responder {
    if form.definition.len() > MAX_DEFINITION_LEN {
        return HttpResponse::PayloadTooLarge().finish();
    }

    let defined_word = path.to_lowercase();
    let definition = form.definition.trim().to_lowercase();
    let validity = check_word_validity(&defined_word, &definition, &db).await;

    if let Err(e) = validity {
        if matches!(e, WordInvalidReason::InternalError) {
            return HttpResponse::InternalServerError().finish();
        }

        let template = DefineFail {
            word: defined_word.clone(),
            definition: definition.clone(),
            reason: e.to_string(),
        };

        let body = match template.render() {
            Ok(b) => b,
            Err(e) => {
                error!("Error rendering definition failure template: {e}");
                return HttpResponse::InternalServerError().finish();
            }
        };

        return HttpResponse::BadRequest()
            .content_type(ContentType::html())
            .body(body);
    }

    if let Err(e) = sqlx::query("UPDATE dictionary SET definition = $1 WHERE word = $2;")
        .bind(&definition)
        .bind(&defined_word)
        .execute(&**db)
        .await
    {
        error!("Error trying to set definition to '{definition}' for '{defined_word}': {e}");
        return HttpResponse::InternalServerError().finish();
    }

    let redir_url = format!("/word/{}", *path);

    let body = format!(
        r#"That's a valid definition! Redirecting you to <a href="{redir_url}">the word page</a>..."#
    );

    HttpResponse::SeeOther()
        .content_type(ContentType::html())
        .insert_header((header::LOCATION, redir_url))
        .body(body)
}

#[derive(Deserialize)]
struct SearchParams {
    #[serde(rename = "q")]
    query: String,
    #[serde(default)]
    offset: u64,
}

#[get("/form/search")]
async fn search(query: Query<SearchParams>, db: Data<SqlitePool>) -> impl Responder {
    let template = unwrap_or_500!(SearchPage::get(&db, &query.query, query.offset).await);
    let string = unwrap_or_500!(template.render());

    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(string)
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
            .service(define)
            .service(search)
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
