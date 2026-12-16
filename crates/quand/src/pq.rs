//! ML-KEM-768 (FIPS 203) via the RustCrypto `ml-kem` crate.
//! No cryptographic algorithm is implemented in this module; only hex
//! encoding of byte strings produced/consumed by the library.
//! Library security warning (docs.rs, ml-kem 0.3.8): the implementation
//! "has never been independently audited". Treat as experimental.

use ml_kem::{
    array::Array,
    kem::{Decapsulate, Encapsulate, Kem, KeyInit},
    DecapsulationKey768, EncapsulationKey768, KeyExport, MlKem768,
};

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return Err("invalid hex length".to_string());
    }
    let bs = s.as_bytes();
    let mut out = Vec::with_capacity(s.len() / 2);
    let val = |c: u8| -> Result<u8, String> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            b'A'..=b'F' => Ok(c - b'A' + 10),
            _ => Err("invalid hex character".to_string()),
        }
    };
    let mut i = 0;
    while i < bs.len() {
        out.push((val(bs[i])? << 4) | val(bs[i + 1])?);
        i += 2;
    }
    Ok(out)
}

/// Returns "pk_hex:sk_hex" (ML-KEM-768 encapsulation key / decapsulation seed).
pub fn kem_keygen() -> Result<String, String> {
    let (dk, ek) = MlKem768::generate_keypair();
    Ok(format!(
        "{}:{}",
        hex_encode(&ek.to_bytes()),
        hex_encode(&dk.to_bytes())
    ))
}

/// Returns "ct_hex:shared_secret_hex".
pub fn kem_encap(pk_hex: &str) -> Result<String, String> {
    let pk_bytes = hex_decode(pk_hex)?;
    let pk_arr = Array::try_from_iter(pk_bytes.iter().copied())
        .map_err(|_| "invalid ML-KEM encapsulation key length".to_string())?;
    let ek = EncapsulationKey768::new(&pk_arr)
        .map_err(|_| "invalid ML-KEM encapsulation key".to_string())?;
    let (ct, shared) = ek.encapsulate();
    Ok(format!(
        "{}:{}",
        hex_encode(ct.as_slice()),
        hex_encode(shared.as_slice())
    ))
}

/// Returns shared secret hex. Wrong keys/ciphertexts yield an unrelated
/// shared key (ML-KEM implicit rejection), by design of the algorithm.
pub fn kem_decap(sk_hex: &str, ct_hex: &str) -> Result<String, String> {
    let sk_bytes = hex_decode(sk_hex)?;
    let seed = Array::try_from_iter(sk_bytes.iter().copied())
        .map_err(|_| "invalid ML-KEM decapsulation seed length".to_string())?;
    let dk = DecapsulationKey768::new(&seed);
    let ct_bytes = hex_decode(ct_hex)?;
    let ct = Array::try_from_iter(ct_bytes.iter().copied())
        .map_err(|_| "invalid ML-KEM ciphertext length".to_string())?;
    let shared = dk.decapsulate(&ct);
    Ok(hex_encode(shared.as_slice()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kem_roundtrip_and_wrong_key() {
        let keys = kem_keygen().expect("keygen");
        let mut parts = keys.split(':');
        let pk = parts.next().unwrap();
        let sk = parts.next().unwrap();
        let enc = kem_encap(pk).expect("encap");
        let mut p2 = enc.split(':');
        let ct = p2.next().unwrap();
        let k_send = p2.next().unwrap();
        let k_recv = kem_decap(sk, ct).expect("decap");
        assert_eq!(k_send, k_recv);
        let keys2 = kem_keygen().expect("keygen2");
        let sk2 = keys2.rsplit(':').next().unwrap();
        let k_wrong = kem_decap(sk2, ct).expect("wrong-key decap");
        assert_ne!(k_send, k_wrong);
    }
}
