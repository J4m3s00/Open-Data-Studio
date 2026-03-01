use std::{env, fs};

use lazy_static::lazy_static;

#[derive(Clone, Debug, PartialEq)]
pub enum Environment {
    Development,
    Production,
}

impl Environment {
    pub fn is_development(&self) -> bool {
        *self == Environment::Development
    }

    pub fn is_production(&self) -> bool {
        *self == Environment::Production
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub environment: Environment,
    pub server_port: u16,

    pub postgres_host: String,
    pub postgres_port: u16,
    pub postgres_user: String,
    pub postgres_password: String,
    pub postgres_db: String,

    pub jwt_private_key_pem_path: String,
    pub jwt_public_key_pem_path: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub access_token_ttl_min: u32,
    pub refresh_token_ttl_days: u32,
    pub refresh_token_hash_secret: String,
    pub cookie_domain: String,
    pub frontend_origin: String,

    // Email configuration
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    pub smtp_password: String,
    pub smtp_from_email: String,
    pub smtp_from_name: String,
}

lazy_static! {
    pub static ref CONFIG: Config = Config {
        environment: match get_env("ENVIRONMENT").as_deref() {
            Some("production") | Some("prod") => Environment::Production,
            _ => Environment::Development,
        },
        server_port: get_env("SERVER_PORT")
            .unwrap_or("3000".to_string())
            .parse()
            .unwrap_or(3000),
        postgres_host: get_env("POSTGRES_HOST").unwrap_or("localhost".to_string()),
        postgres_port: get_env("POSTGRES_PORT")
            .unwrap_or("5432".to_string())
            .parse()
            .expect("POSTGRES_PORT cannot be parsed"),
        postgres_user: get_env("POSTGRES_USER").unwrap_or("postgres".to_string()),
        postgres_password: get_env("POSTGRES_PASSWORD").unwrap_or("1234".to_string()),
        postgres_db: get_env("POSTGRES_DB").unwrap_or("database".to_string()),
        jwt_private_key_pem_path: get_env("JWT_PRIVATE_KEY_PEM_PATH")
            .unwrap_or("./keys/private.pem".to_string()),
        jwt_public_key_pem_path: get_env("JWT_PUBLIC_KEY_PEM_PATH")
            .unwrap_or("./keys/public.pem".to_string()),
        jwt_issuer: get_env("JWT_ISSUER").unwrap_or("https://auth.example.com".to_string()),
        jwt_audience: get_env("JWT_AUDIENCE").unwrap_or("my-api".to_string()),
        access_token_ttl_min: get_env("ACCESS_TOKEN_TTL_MIN")
            .unwrap_or("15".to_string())
            .parse()
            .expect("ACCESS_TOKEN_EXP_MIN cannot be parsed"),
        refresh_token_ttl_days: get_env("REFRESH_TOKEN_TTL_DAYS")
            .unwrap_or("30".to_string())
            .parse()
            .expect("REFRESH_TOKEN_TTL_DAYS cannot be parsed"),
        refresh_token_hash_secret: get_env("REFRESH_TOKEN_HASH_SECRET")
            .unwrap_or("some-long-secret".to_string()),
        cookie_domain: get_env("COOKIE_DOMAIN").unwrap_or("localhost".to_string()),
        frontend_origin: get_env("FRONTEND_ORIGIN").unwrap_or("http://localhost:3000".to_string()),

        smtp_host: get_env("SMTP_HOST").unwrap_or("smtp.gmail.com".to_string()),
        smtp_port: get_env("SMTP_PORT")
            .unwrap_or("465".to_string())
            .parse()
            .expect("SMTP_PORT cannot be parsed"),
        smtp_username: get_env("SMTP_USERNAME").expect("SMTP_USERNAME is required"),
        smtp_password: get_env("SMTP_PASSWORD").expect("SMTP_PASSWORD is required"),
        smtp_from_email: get_env("SMTP_FROM_EMAIL").unwrap_or_else(
            || get_env("SMTP_USERNAME").expect("SMTP_FROM_EMAIL or SMTP_USERNAME is required")
        ),
        smtp_from_name: get_env("SMTP_FROM_NAME").unwrap_or("No Reply".to_string()),
    };
}

fn get_env(key: &str) -> Option<String> {
    if let Ok(path) = env::var(format!("{key}_FILE")) {
        if let Ok(content) = fs::read_to_string(path) {
            return Some(content);
        }
    }
    return env::var(key).ok();
}
