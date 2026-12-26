// SPDX-License-Identifier: GPL-3.0-only

//! The password on its way to Steam: encrypted with a key that Steam hands out for this one sign-in.
//!
//! The scheme is RSA with the padding of PKCS #1 version 1.5, which is what Steam asks for. Nothing is ever decrypted here,
//! and no private key exists on this side.

use raul_store::{Private, StoreError};
use rsa::pkcs1v15::Pkcs1v15Encrypt;
use rsa::{BoxedUint, PublicKey};
use serde::Deserialize;

use crate::base64::encode;
use crate::service::unknown;

/// The key of Steam, in the numbers that it gives: hexadecimal, without a mark.
#[derive(Debug, Deserialize)]
pub struct Key {
    publickey_mod: String,
    publickey_exp: String,
    /// When the key was made. Steam wants to hear it again, to know which one it was.
    pub timestamp: String,
}

fn number(hexadecimal: &str) -> Option<BoxedUint> {
    let digits = hexadecimal.len() + hexadecimal.len() % 2;
    let bytes = hex::decode(format!("{hexadecimal:0>digits$}")).ok()?;
    let bits = u32::try_from(bytes.len() * 8).ok()?;
    BoxedUint::from_be_slice(&bytes, bits.next_multiple_of(64)).ok()
}

/// `password` as only the owner of `key` can read it.
pub fn encrypted(password: &Private, key: &Key) -> Result<String, StoreError> {
    let nonsense = || unknown("the question for a key", "a key that is none");
    let modulus = number(&key.publickey_mod).ok_or_else(nonsense)?;
    let exponent = number(&key.publickey_exp).ok_or_else(nonsense)?;
    let key = PublicKey::new(modulus, exponent).map_err(|_| nonsense())?;
    let hidden = key
        .encrypt(
            &mut getrandom::SysRng,
            Pkcs1v15Encrypt,
            password.expose().as_bytes(),
        )
        // The only reason is a password that is longer than the key.
        .map_err(|_| StoreError::WrongPassword)?;
    Ok(encode(&hidden))
}
