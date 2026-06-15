use axum::{Extension, Json, extract::State};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;

use crate::errors::AppError;
use crate::middleware::auth::AuthenticatedUser;
use crate::models::User;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub login: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

pub async fn login(
    State((pool, jwt_secret)): State<(PgPool, String)>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<serde_json::Value>), AppError> {
    let user = User::find_by_login(&pool, &req.login)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

    let mut user = match user {
        Some(u) => u,
        None => return Err(AppError::Unauthorized("Invalid email or password".into())),
    };

    if !user.verify_password(&req.password) {
        return Err(AppError::Unauthorized("Invalid email or password".into()));
    }

    const EXPIRE_DURATION: time::Duration = time::Duration::weeks(1);

    let now = time::UtcDateTime::now();
    let claims = Claims {
        sub: user.id.to_string(),
        exp: (now + EXPIRE_DURATION).unix_timestamp() as usize,
        iat: now.unix_timestamp() as usize,
    };

    let token = jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

    let cookie = Cookie::build(("token", token))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(EXPIRE_DURATION)
        .build();

    user.hide_password();

    Ok((jar.add(cookie), Json(json!(user))))
}

pub async fn me(
    State((pool, _)): State<(PgPool, String)>,
    Extension(auth_user): Extension<AuthenticatedUser>,
) -> Result<Json<serde_json::Value>, AppError> {
    let user = User::find_by_id(&pool, auth_user.user_id)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

    let mut user = user.ok_or_else(|| AppError::NotFound("User not found".into()))?;
    user.hide_password();

    Ok(Json(json!(user)))
}
