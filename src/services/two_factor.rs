use std::time::{SystemTime, UNIX_EPOCH};

use rand::RngExt;
use totp_rs::{Algorithm, Builder, Secret, Totp};

const STEP_SECONDS: u64 = 30;
const RECOVERY_CODE_COUNT: usize = 8;
const RECOVERY_ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";

pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

/// Returns the matched time step so callers can reject a code that was already used.
pub fn verify(secret: &str, code: &str, last_used_step: Option<i64>) -> Option<i64> {
    let totp = totp(secret, "", None).ok()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let current = (now / STEP_SECONDS) as i64;

    (current - 1..=current + 1)
        .filter(|step| last_used_step.is_none_or(|last| *step > last))
        .find(|step| matches(&totp.generate(*step as u64 * STEP_SECONDS).to_string(), code.trim()))
}

pub fn matches(expected: &str, given: &str) -> bool {
    let (expected, given) = (expected.as_bytes(), given.as_bytes());

    expected.len() == given.len() && expected.iter().zip(given).fold(0, |diff, (a, b)| diff | (a ^ b)) == 0
}

pub fn qr_code_base64(secret: &str, email: &str) -> laravel::Result<String> {
    totp(secret, email, Some(laravel::config().app.name.clone()))?
        .to_qr_base64()
        // The library's error can quote the otpauth URL, which holds the secret...
        .map_err(|_| laravel::Error::msg("could not generate the two-factor QR code"))
}

pub fn generate_recovery_codes() -> Vec<String> {
    let mut rng = rand::rng();

    (0..RECOVERY_CODE_COUNT)
        .map(|_| {
            let mut chunk = || -> String {
                (0..5)
                    .map(|_| RECOVERY_ALPHABET[rng.random_range(0..RECOVERY_ALPHABET.len())] as char)
                    .collect()
            };
            format!("{}-{}", chunk(), chunk())
        })
        .collect()
}

fn totp(secret: &str, email: &str, issuer: Option<String>) -> laravel::Result<Totp> {
    Ok(Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_step_duration(STEP_SECONDS)
        .with_secret(Secret::try_from_base32(secret)?)
        .with_account_name(email)
        .with_issuer(issuer)
        .build()?)
}
