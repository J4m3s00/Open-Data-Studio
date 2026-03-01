use actix_web::ResponseError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Actix Web error: {0}")]
    ActixWeb(#[from] actix_web::Error),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Authentication error {0}")]
    AuthenticationError(String),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Not found")]
    NotFound,
}

impl ResponseError for Error {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            Error::Io(_) => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            Error::ActixWeb(_) => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            Error::Database(_) => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            Error::AuthenticationError(_) => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            Error::Unauthorized => actix_web::http::StatusCode::UNAUTHORIZED,
            Error::NotFound => actix_web::http::StatusCode::NOT_FOUND,
        }
    }
}

impl From<argon2::password_hash::Error> for Error {
    fn from(err: argon2::password_hash::Error) -> Self {
        Error::AuthenticationError(err.to_string())
    }
}
