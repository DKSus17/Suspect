// SPDX-License-Identifier: GPL-3.0-or-later
//! Offline signing companion. The seed is received only through a private pipe.
use ed25519_dalek::{Signer, SigningKey, Signature, VerifyingKey};
use std::io::{self, Read, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let op = args.next().ok_or("missing operation")?;
    let mut pipe = io::stdin().lock().take(1_048_576 + 96);
    let mut seed = [0u8;32];
    pipe.read_exact(&mut seed)?;
    let mut out = io::stdout().lock();
    if op == "verify" {
        let public = VerifyingKey::from_bytes(&seed)?;
        let mut sig = [0u8;64];
        pipe.read_exact(&mut sig)?;
        let mut msg = Vec::new();
        pipe.read_to_end(&mut msg)?;
        public.verify_strict(&msg, &Signature::from_bytes(&sig))?;
        return Ok(());
    }
    let key = SigningKey::from_bytes(&seed);
    seed.fill(0);
    match op.as_str() {
        "public" => out.write_all(key.verifying_key().as_bytes())?,
        "sign" => {
            let mut msg = Vec::new();
            pipe.read_to_end(&mut msg)?;
            if msg.is_empty() || msg.len() > 1_048_576 {return Err("invalid length".into())}
            let signature = key.sign(&msg);
            key.verifying_key().verify_strict(&msg, &signature)?;
            out.write_all(&signature.to_bytes())?;
        }
        _ => return Err("unsupported operation".into()),
    }
    Ok(())
}
