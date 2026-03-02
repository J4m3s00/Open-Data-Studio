use actix_web::web::ServiceConfig;

mod auth;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.configure(auth::configure);
}
