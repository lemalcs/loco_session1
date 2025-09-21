#![allow(clippy::missing_errors_doc)]
#![allow(clippy::unnecessary_struct_initialization)]
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;
use axum_session::{Session, SessionNullPool};


pub async fn get_session(session: Session<SessionNullPool>) -> Result<Response> {
    println!("{:#?}", session);
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("mysessions")
        .add("/", get(get_session))
}
