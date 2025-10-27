use std::convert::Infallible;
use std::sync::Arc;
use std::sync::Mutex;

use handlers::CreateRequestBody;
use handlers::ServerContext;
use handlers::delete_handler;
use handlers::{create_handler, list_handler, root_handler};
use models::ServerInfo;
use warp::Filter;

mod handlers;
mod models;

fn root_route(
    context: ServerContext,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path::end()
        .and(warp::get())
        .and(with_context(context))
        .and_then(root_handler)
}

fn create_route(
    context: ServerContext,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("books")
        .and(warp::post())
        .and(warp::body::json::<CreateRequestBody>())
        .and(with_context(context))
        .and_then(create_handler)
}

fn list_route(
    context: ServerContext,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("books")
        .and(warp::get())
        .and(with_context(context))
        .and_then(list_handler)
}

fn delete_route(
    context: ServerContext,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("books" / usize)
        .and(warp::delete())
        .and(with_context(context))
        .and_then(delete_handler)
}

fn with_context(
    context: ServerContext,
) -> impl Filter<Extract = (ServerContext,), Error = Infallible> + Clone {
    warp::any().map(move || context.clone())
}

#[tokio::main]
async fn main() {
    let port: u16 = 3030;
    let server_info = ServerInfo::new("http://localhost".to_string(), Some(port));

    let database = Arc::new(Mutex::new(Vec::new()));
    let context = ServerContext {
        server_info,
        database,
    };
    let root = root_route(context.clone());
    let create = create_route(context.clone());
    let list = list_route(context.clone());
    let delete = delete_route(context.clone());

    let routes = root.or(create).or(list).or(delete);
    warp::serve(routes).run(([127, 0, 0, 1], port)).await;
}
