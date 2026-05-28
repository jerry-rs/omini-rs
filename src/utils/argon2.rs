use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier, Version};
use std::sync::LazyLock;

const ARGON2_SECRET_KEY: &[u8] = b"argon2_serret_key";

static DEFAULT_ARGON2: LazyLock<Argon2> = LazyLock::new(|| {
    Argon2::new_with_secret(
        ARGON2_SECRET_KEY,
        Algorithm::default(),
        Version::default(),
        Params::default(),
    )
    .unwrap_or_default()
});

pub(crate) fn hash_password(password: &[u8]) -> Result<String, argon2::password_hash::Error> {
    Ok(DEFAULT_ARGON2.hash_password(password)?.to_string())
}

pub(crate) fn verify_password(
    password: &[u8],
    hash_password: &str,
) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash_password)?;
    Ok(DEFAULT_ARGON2
        .verify_password(password, &parsed_hash)
        .is_ok())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn test_argon2_password_()  {
        let password = "admin";
        let h_password = hash_password(password.as_bytes()).unwrap();
        eprintln!("h_password: {}", h_password);
        eprintln!("jif: {}", jiff::Timestamp::now());
        assert_eq!(true,verify_password(password.as_bytes(), h_password.as_str()).unwrap());
    }
}
