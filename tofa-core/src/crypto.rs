//! Argon2id turns the passphrase into a key, AES-256-GCM seals the vault with it.

use crate::memory::leaving_no_trace;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm,
};
use argon2::{Algorithm, Argon2, Params, Version};
use rand::{rngs::SysRng, TryRng};
use thiserror::Error;
use zeroize::Zeroizing;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CryptoError {
    #[error("encryption failed")]
    Encrypt,
    #[error("wrong passphrase, or the vault file is damaged")]
    Decrypt,
    #[error("this file is not a tofa vault, or it is damaged")]
    InvalidFormat,
    #[error("this vault was written by a newer version of tofa: update tofa to open it")]
    TooRecent,
    #[error("key derivation failed: {0}")]
    Argon2(String),
}

/// The layouts a vault file may have.
///
/// A file keeps the layout it was read in, so that an older tofa on the same
/// machine can still open it. New vaults and new passphrases use the latest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    /// `[ salt 32 ][ nonce 12 ][ sealed ]`, written up to tofa 0.12. Nothing in
    /// the file says how its key was derived, so that can never change.
    Bare,
    /// `[ "TOFAVLT" ][ 2 ][ cost 12 ][ salt 32 ][ nonce 12 ][ sealed ]`.
    /// Changing any of these bytes changes the key or the nonce, so a header
    /// that was tampered with opens nothing.
    #[default]
    Versioned,
}

const MAGIC: &[u8] = b"TOFAVLT";
const VERSION: u8 = 2;
const COST_LEN: usize = 12;
const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;

/// What deriving a key costs: to us once, to an attacker at every guess.
#[derive(Clone, Copy)]
struct Cost {
    memory_kib: u32,
    passes: u32,
    lanes: u32,
}

impl Cost {
    const BARE: Self = Self {
        memory_kib: 32 * 1024,
        passes: 3,
        lanes: 1,
    };
    const VERSIONED: Self = Self {
        memory_kib: 64 * 1024,
        passes: 3,
        lanes: 1,
    };
    /// Anyone can write a header, and it is read before the passphrase is
    /// checked: past these bounds it only aims at exhausting the machine.
    const MAX: Self = Self {
        memory_kib: 1024 * 1024,
        passes: 32,
        lanes: 16,
    };

    fn to_bytes(self) -> [u8; COST_LEN] {
        let mut bytes = [0; COST_LEN];
        bytes[..4].copy_from_slice(&self.memory_kib.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.passes.to_le_bytes());
        bytes[8..].copy_from_slice(&self.lanes.to_le_bytes());
        bytes
    }

    fn from_bytes(bytes: &[u8]) -> Result<Self, CryptoError> {
        let number = |at: usize| {
            let field = bytes.get(at..at + 4).ok_or(CryptoError::InvalidFormat)?;
            Ok(u32::from_le_bytes(field.try_into().expect("four bytes")))
        };
        let cost = Self {
            memory_kib: number(0)?,
            passes: number(4)?,
            lanes: number(8)?,
        };
        let reasonable = cost.memory_kib <= Self::MAX.memory_kib
            && cost.passes <= Self::MAX.passes
            && cost.lanes <= Self::MAX.lanes;
        reasonable.then_some(cost).ok_or(CryptoError::InvalidFormat)
    }
}

fn derive_key(
    passphrase: &str,
    salt: &[u8],
    cost: Cost,
) -> Result<Zeroizing<[u8; 32]>, CryptoError> {
    let params = Params::new(cost.memory_kib, cost.passes, cost.lanes, Some(32))
        .map_err(|e| CryptoError::Argon2(e.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, key.as_mut())
        .map_err(|e| CryptoError::Argon2(e.to_string()))?;
    Ok(key)
}

fn random<const N: usize>() -> Result<[u8; N], CryptoError> {
    let mut bytes = [0; N];
    SysRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| CryptoError::Encrypt)?;
    Ok(bytes)
}

/// Seal `plaintext` with a passphrase, under a fresh salt and nonce.
pub fn encrypt(format: Format, passphrase: &str, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let salt: [u8; SALT_LEN] = random()?;
    let nonce: [u8; NONCE_LEN] = random()?;

    let mut out = Vec::new();
    let cost = match format {
        Format::Bare => Cost::BARE,
        Format::Versioned => {
            out.extend_from_slice(MAGIC);
            out.push(VERSION);
            out.extend_from_slice(&Cost::VERSIONED.to_bytes());
            Cost::VERSIONED
        }
    };
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);

    let sealed = leaving_no_trace(|| {
        let key = derive_key(passphrase, &salt, cost)?;
        Aes256Gcm::new((&*key).into())
            .encrypt((&nonce).into(), plaintext)
            .map_err(|_| CryptoError::Encrypt)
    })?;
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// Open what [`encrypt`] sealed, and tell which layout it had.
pub fn decrypt(passphrase: &str, blob: &[u8]) -> Result<(Zeroizing<Vec<u8>>, Format), CryptoError> {
    let (format, cost, rest) = match blob.strip_prefix(MAGIC) {
        Some([VERSION, rest @ ..]) => {
            let cost = Cost::from_bytes(rest)?;
            (Format::Versioned, cost, &rest[COST_LEN..])
        }
        Some(_) => return Err(CryptoError::TooRecent),
        None => (Format::Bare, Cost::BARE, blob),
    };
    if rest.len() < SALT_LEN + NONCE_LEN + TAG_LEN {
        return Err(CryptoError::InvalidFormat);
    }
    let (salt, rest) = rest.split_at(SALT_LEN);
    let (nonce, sealed) = rest.split_at(NONCE_LEN);
    let nonce = nonce.try_into().expect("twelve bytes");

    let plaintext = leaving_no_trace(|| {
        let key = derive_key(passphrase, salt, cost)?;
        Aes256Gcm::new((&*key).into())
            .decrypt(nonce, sealed)
            .map_err(|_| CryptoError::Decrypt)
    })?;
    Ok((Zeroizing::new(plaintext), format))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the calls that have just returned left on the stack.
    #[inline(never)]
    fn left_on_the_stack() -> Vec<u8> {
        let area = [std::mem::MaybeUninit::<u8>::uninit(); 32 * 1024];
        // SAFETY: whatever the bytes are, they are only read, and one by one.
        let read = |byte: &std::mem::MaybeUninit<u8>| unsafe { byte.as_ptr().read_volatile() };
        area.iter().map(read).collect()
    }

    fn key_of(passphrase: &str, blob: &[u8]) -> Zeroizing<[u8; 32]> {
        let salt = &blob[MAGIC.len() + 1 + COST_LEN..][..SALT_LEN];
        derive_key(passphrase, salt, Cost::VERSIONED).unwrap()
    }

    #[test]
    fn sealing_leaves_no_key_on_the_stack() {
        let blob = encrypt(Format::Versioned, "pass", b"data").unwrap();
        let left = left_on_the_stack();
        let key = key_of("pass", &blob);
        assert!(!left.windows(32).any(|bytes| bytes == *key));
    }

    #[test]
    fn opening_leaves_no_key_on_the_stack() {
        let seal = || encrypt(Format::Versioned, "pass", b"data").unwrap();
        let blob = std::thread::spawn(seal).join().unwrap();
        decrypt("pass", &blob).unwrap();
        let left = left_on_the_stack();
        let key = key_of("pass", &blob);
        assert!(!left.windows(32).any(|bytes| bytes == *key));
    }
}
