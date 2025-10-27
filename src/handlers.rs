use std::{collections::HashMap, convert::Infallible};

use serde::{Deserialize, Serialize};
use warp::reply::{self};

use crate::models::{Book, Database, Link, LinkAction, LinkBuilder, ServerInfo};

#[derive(Clone)]
pub struct ServerContext {
    pub server_info: ServerInfo,
    pub database: Database,
}

type LinksMap = HashMap<LinkAction, Link>;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resource<T> {
    base_url: String,
    links: LinksMap,
    resource: Option<T>,
}

impl<T> Resource<T> {
    fn new(server_info: ServerInfo, links: LinksMap, resource: Option<T>) -> Self {
        Resource {
            base_url: server_info.base_url,
            links,
            resource,
        }
    }
}

pub async fn root_handler(context: ServerContext) -> Result<impl warp::Reply, Infallible> {
    let links = LinkBuilder::new().create().list().map;
    let root: Resource<()> = Resource::new(context.server_info, links, None);
    Ok(reply::json(&root))
}

#[derive(Serialize, Deserialize)]
pub struct CreateRequestBody {
    title: String,
    author: String,
}

pub async fn create_handler(
    body: CreateRequestBody,
    context: ServerContext,
) -> Result<impl warp::Reply, Infallible> {
    let mut db = context.database.lock().unwrap();
    let book = Book {
        id: db.len() + 1,
        title: body.title,
        author: body.author,
    };
    db.push(book.clone());
    let body = warp::reply::json(&book);
    Ok(warp::reply::with_status(
        body,
        warp::http::StatusCode::CREATED,
    ))
}

#[derive(Serialize, Deserialize)]
struct ListResponse {
    ids: Vec<usize>,
}

pub async fn list_handler(context: ServerContext) -> Result<impl warp::Reply, Infallible> {
    let vec = context.database.lock().unwrap();
    let vec: Vec<usize> = vec.clone().into_iter().map(|b| b.id).collect();

    let builder = LinkBuilder::new().create();
    let builder = if vec.is_empty() {
        builder.delete()
    } else {
        builder
    };
    let list = ListResponse { ids: vec };
    let resource = Resource::new(context.server_info, builder.map, Some(list));
    Ok(warp::reply::json(&resource))
}

pub async fn delete_handler(
    id: usize,
    context: ServerContext,
) -> Result<impl warp::Reply, Infallible> {
    let mut vec = context.database.lock().unwrap();
    let mut index = 0;
    for (i, v) in vec.iter().enumerate() {
        if v.id == id {
            index = i;
        }
    }
    vec.remove(index);
    Ok(warp::http::StatusCode::NO_CONTENT)
}
