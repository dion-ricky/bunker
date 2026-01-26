use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Bunker {
    pub id: Option<i32>,
    pub date_created: Option<String>,
    pub date_modified: Option<String>,
    pub deleted: Option<bool>,
    pub title: String,
    pub subtitle: Option<String>,
    pub payload: String,
}

#[derive(Serialize, Deserialize)]
pub struct UnsealRequest {
    pub master_key: String,
}