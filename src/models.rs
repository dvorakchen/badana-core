mod user;
pub use user::User;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ModelError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

pub type Result<T, E = ModelError> = std::result::Result<T, E>;
