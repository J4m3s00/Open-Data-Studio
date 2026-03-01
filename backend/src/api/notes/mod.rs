use actix_web::{web::ServiceConfig, Scope};

mod create;
mod delete;
mod get;
mod list;
mod update;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(
        Scope::new("notes")
            .service(create::post::handle)
            .service(list::get::handle)
            .service(get::get::handle)
            .service(update::patch::handle)
            .service(delete::delete::handle),
    );
}
