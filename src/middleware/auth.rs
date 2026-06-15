use axum::extract::Request;
use axum::http::StatusCode;
use axum::{extract::State, middleware::Next, response::Response};
use axum_extra::extract::cookie::Cookie;
use jsonwebtoken::{DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
}

pub async fn auth_middleware(
    State((_pool, jwt_secret)): State<(PgPool, String)>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let get_token = |cookies: &str| {
        Cookie::split_parse(cookies)
            .filter_map(|cookie| {
                if let Ok(cookie) = cookie
                    && cookie.name() == "token"
                {
                    Some(cookie.value().to_string())
                } else {
                    None
                }
            })
            .next()
    };

    let token = request
        .headers()
        .get(axum::http::header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(get_token)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims = jsonwebtoken::decode::<Claims>(
        &token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)?
    .claims;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::UNAUTHORIZED)?;

    request
        .extensions_mut()
        .insert(AuthenticatedUser { user_id });

    Ok(next.run(request).await)
}
