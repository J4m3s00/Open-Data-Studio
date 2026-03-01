use actix_web::web::ServiceConfig;

mod auth;
mod notes;

pub fn configure(cfg: &mut ServiceConfig) {
    // cfg.service(Scope::new("api").configure(auth::configure));
    cfg.configure(auth::configure);
    cfg.configure(notes::configure);
}
