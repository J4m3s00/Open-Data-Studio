use actix_web::{Scope, web::ServiceConfig};

mod forgot_password;
mod login;
mod logout;
mod me;
mod protected_test;
mod refresh;
mod register;
mod reset_password;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(
        Scope::new("auth")
            .service(login::post::handle)
            // .wrap(login_rate_limiter())
            .service(logout::post::handle)
            .service(me::get::handle)
            .service(protected_test::get::handle)
            .service(refresh::post::handle)
            // .wrap(refresh_rate_limiter())
            .service(register::post::handle)
            // .wrap(register_rate_limiter())
            .service(forgot_password::post::handle)
            // .wrap(register_rate_limiter()) // Use same rate limit as register
            .service(reset_password::post::handle), // .wrap(login_rate_limiter()), // Use same rate limit as login
    );
}
