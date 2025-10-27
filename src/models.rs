use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct ServerInfo {
    pub base_url: String,
}

impl ServerInfo {
    pub fn new(domain: String, port: Option<u16>) -> Self {
        let url = match port {
            Some(port) => format!("{domain}:{port}"),
            None => domain,
        };
        ServerInfo { base_url: url }
    }
}

type LinksMap = HashMap<LinkAction, Link>;

pub struct LinkBuilder {
    pub map: LinksMap,
}

impl LinkBuilder {
    pub fn new() -> Self {
        LinkBuilder {
            map: HashMap::new(),
        }
    }
    pub fn list(mut self) -> Self {
        self.map.insert(
            LinkAction::List,
            Link {
                path: "/books".to_string(),
                method: "GET".to_string(),
            },
        );
        self
    }

    pub fn delete(mut self) -> Self {
        self.map.insert(
            LinkAction::Delete,
            Link {
                path: "/books/{id}".to_string(),
                method: "DELETE".to_string(),
            },
        );
        self
    }

    pub fn create(mut self) -> Self {
        self.map.insert(
            LinkAction::Create,
            Link {
                path: "/books".to_string(),
                method: "POST".to_string(),
            },
        );
        self
    }
}

#[derive(Serialize, Deserialize)]
pub struct Link {
    pub path: String,
    pub method: String,
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum LinkAction {
    Create,
    Delete,
    List,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Book {
    pub id: usize,
    pub title: String,
    pub author: String,
}

pub type Database = Arc<Mutex<Vec<Book>>>;
