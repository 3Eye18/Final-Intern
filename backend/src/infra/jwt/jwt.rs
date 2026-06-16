use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// Claims embedded in the JWT — identifies the user and token metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub email: String,
    pub token_type: String,
    pub exp: usize,
    pub iat: usize,
    pub aud: String,
    pub iss: String,
}

/// Reads the JWT signing secret from the `JWT_SECRET` env var.
fn get_jwt_secret() -> Result<String> {
    std::env::var("JWT_SECRET")
        .map_err(|_| anyhow!("JWT_SECRET environment variable must be set"))
}

/// Reads the JWT issuer from `JWT_ISSUER` env var (defaults to "mini-lms-backend").
fn get_jwt_issuer() -> String {
    std::env::var("JWT_ISSUER").unwrap_or_else(|_| "mini-lms-backend".to_string())
}

/// Reads the JWT audience from `JWT_AUDIENCE` env var (defaults to "mini-lms").
fn get_jwt_audience() -> String {
    std::env::var("JWT_AUDIENCE").unwrap_or_else(|_| "mini-lms".to_string())
}

/// Builds an HS256 encoding key from the secret.
fn get_encoding_key() -> Result<EncodingKey> {
    let secret = get_jwt_secret()?;
    Ok(EncodingKey::from_secret(secret.as_bytes()))
}

/// Builds an HS256 decoding key from the secret.
fn get_decoding_key() -> Result<DecodingKey> {
    let secret = get_jwt_secret()?;
    Ok(DecodingKey::from_secret(secret.as_bytes()))
}

/// Generates a JWT for a user with a 24-hour expiration, HS256 signing.
pub fn generate_token(user_id: &str, username: &str, email: &str) -> Result<String> {
    let now = Utc::now();
    let expiration = now + Duration::hours(24);
    let issuer = get_jwt_issuer();
    let audience = get_jwt_audience();

    let claims = Claims {
        sub: user_id.to_string(),
        username: username.to_string(),
        email: email.to_string(),
        token_type: "access".to_string(),
        exp: expiration.timestamp() as usize,
        iat: now.timestamp() as usize,
        aud: audience,
        iss: issuer,
    };

    let key = get_encoding_key()?;
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &key,
    )?;

    Ok(token)
}

/// Validates a JWT string and returns its claims if valid.
pub fn validate_token(token: &str) -> Result<Claims> {
    let decoding_key = get_decoding_key()?;

    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    validation.set_audience(&[&get_jwt_audience()]);
    validation.set_issuer(&[&get_jwt_issuer()]);

    let token_data = decode::<Claims>(token, &decoding_key, &validation)
        .map_err(|e| anyhow!("Failed to validate JWT token: {}", e))?;

    Ok(token_data.claims)
}
