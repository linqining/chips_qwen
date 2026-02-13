use axum::{
    async_trait,
    extract::{FromRequestParts},
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user id
    pub exp: usize,  // expiration time
    pub role: String, // user role
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthToken {
    pub token: String,
}

pub struct UserId(pub String);

#[async_trait]
impl<S> FromRequestParts<S> for UserId
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract the token from the Authorization header
        if let Some(auth_header) = parts.headers.get(axum::http::header::AUTHORIZATION) {
            if let Ok(auth_str) = auth_header.to_str() {
                // Bearer TOKEN
                if auth_str.starts_with("Bearer ") {
                    let token = &auth_str[7..];

                    // Verify and decode the token
                    let decoded = match decode_token(token) {
                        Ok(claims) => claims,
                        Err(_) => return Err(StatusCode::UNAUTHORIZED),
                    };

                    return Ok(UserId(decoded.sub));
                }
            }
        }

        Err(StatusCode::UNAUTHORIZED)
    }
}

pub fn generate_token(user_id: &str, role: &str) -> Result<String, Box<dyn std::error::Error>> {
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "secret_key".to_string());
    
    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(24))
        .expect("Valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: user_id.to_owned(),
        exp: expiration,
        role: role.to_owned(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )?;

    Ok(token)
}

pub fn decode_token(token: &str) -> Result<Claims, ()> {
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "secret_key".to_string());

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    );

    match token_data {
        Ok(data) => Ok(data.claims),
        Err(_) => Err(()),
    }
}

pub fn verify_role(claims: &Claims, required_role: &str) -> bool {
    // For simplicity, we'll allow admin to access everything
    claims.role == "admin" || claims.role == required_role
}