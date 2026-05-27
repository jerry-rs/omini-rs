use crate::extractors::auth::Claims;
use jsonwebtoken::TokenData;

const TOKEN_SECRET_KEY: &[u8] = b"token_secret_key";

pub(crate) fn encode(claims: &Claims) -> Result<String, jsonwebtoken::errors::Error> {
    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        claims,
        &jsonwebtoken::EncodingKey::from_secret(TOKEN_SECRET_KEY),
    )
}

pub(crate) fn decode(encode: &str) -> jsonwebtoken::errors::Result<TokenData<Claims>> {
    jsonwebtoken::decode::<Claims>(
        encode,
        &jsonwebtoken::DecodingKey::from_secret(TOKEN_SECRET_KEY),
        &jsonwebtoken::Validation::default(),
    )
}
