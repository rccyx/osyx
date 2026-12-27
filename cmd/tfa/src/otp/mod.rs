mod error;

use data_encoding::BASE32_NOPAD;
use error::{
    Base32Snafu, ClockSnafu, DigestSnafu, EmptySnafu, KeySnafu,
    LengthSnafu,
};
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use snafu::{OptionExt, ResultExt, ensure};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

pub use error::Error;

#[cfg(test)]
#[path = "../../tests/unit/otp.rs"]
mod tests;

pub struct Secret {
    _bytes: Zeroizing<Vec<u8>>,
}

pub struct Code {
    pub digits: Zeroizing<String>,
    pub remaining: u64,
}

pub const PERIOD: u64 = 30;

const MAX_SECRET: usize = 4096;
const MODULUS: u32 = 1_000_000;

pub fn normalize(text: &str) -> Zeroizing<String> {
    let mut normalized =
        Zeroizing::new(String::with_capacity(text.len()));
    normalized.extend(
        text.chars()
            .filter(|ch| !ch.is_whitespace() && *ch != '-')
            .map(|ch| ch.to_ascii_uppercase()),
    );
    normalized
}

pub fn now() -> Result<u64, Error> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context(ClockSnafu)?;
    Ok(elapsed.as_secs())
}

impl Secret {
    // the decoder's error names the bad character, so it's dropped
    pub fn decode(text: &str) -> Result<Self, Error> {
        let normalized = normalize(text);
        ensure!(
            !normalized.is_empty() && normalized.len() <= MAX_SECRET,
            LengthSnafu
        );
        // apps print secrets with and without padding
        let unpadded = normalized.trim_end_matches('=');
        let bytes = BASE32_NOPAD
            .decode(unpadded.as_bytes())
            .ok()
            .context(Base32Snafu)?;
        let bytes = Zeroizing::new(bytes);
        ensure!(!bytes.is_empty(), EmptySnafu);
        Ok(Self { _bytes: bytes })
    }

    // RFC 6238 with the parameters every authenticator app assumes:
    // HMAC-SHA1, a 30 second step and 6 digits
    pub fn code(&self, time: u64) -> Result<Code, Error> {
        let mut mac = Hmac::<Sha1>::new_from_slice(&self._bytes)
            .context(KeySnafu)?;
        mac.update(&(time / PERIOD).to_be_bytes());
        let digest = mac.finalize().into_bytes();
        let value = _truncate(&digest).context(DigestSnafu)?;
        let digits = format!("{:06}", value % MODULUS);
        Ok(Code {
            digits: Zeroizing::new(digits),
            remaining: PERIOD.saturating_sub(time % PERIOD),
        })
    }
}

// RFC 4226 dynamic truncation: the last byte's low nibble picks four
// bytes, and the top bit is dropped so the value reads the same signed
// or unsigned
fn _truncate(digest: &[u8]) -> Option<u32> {
    let offset = usize::from(digest.last()? & 0x0f);
    let window = digest.get(offset..)?.first_chunk::<4>()?;
    Some(u32::from_be_bytes(*window) & 0x7fff_ffff)
}
