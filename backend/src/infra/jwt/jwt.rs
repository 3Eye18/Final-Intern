use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

// --- Token Claims ---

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

// --- JWT Configuration ---

fn get_jwt_secret() -> Result<String> {
    std::env::var("JWT_SECRET")
        .map_err(|_| anyhow!("JWT_SECRET environment variable must be set"))
}

fn get_jwt_issuer() -> String {
    std::env::var("JWT_ISSUER").unwrap_or_else(|_| "mini-lms-backend".to_string())
}

fn get_jwt_audience() -> String {
    std::env::var("JWT_AUDIENCE").unwrap_or_else(|_| "mini-lms".to_string())
}

fn get_encoding_key() -> Result<EncodingKey> {
    let secret = get_jwt_secret()?;
    Ok(EncodingKey::from_secret(secret.as_bytes()))
}

fn get_decoding_key() -> Result<DecodingKey> {
    let secret = get_jwt_secret()?;
    Ok(DecodingKey::from_secret(secret.as_bytes()))
}

// --- Token Generation ---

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

// --- Token Validation ---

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
