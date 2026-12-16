//! Trusted release verification (Phase 02): signed release manifests.
//!
//! Trust model in one paragraph: the installer must never trust the
//! manifest it is verifying to supply its own trust anchor. Trusted
//! public keys come from the `Keyring` (embedded production roots —
//! intentionally EMPTY until the owner runs a key ceremony — plus an
//! optional developer trust file for local testing). A SHA-256 match
//! proves integrity only; authenticity requires a valid Ed25519
//! signature by a known, non-revoked key over the canonical payload.
//!
//! All cryptography is delegated to `ed25519-dalek` and `sha2`; this
//! module implements only manifest parsing/canonicalization/policy.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

/// Production root keys (key_id, 32-byte Ed25519 public key).
/// INTENTIONALLY EMPTY: no production root has been provisioned yet.
/// Official-channel installs remain BLOCKED until the project owner
/// generates a root key offline and populates this table in a release
/// build. Never add test keys here.
pub const PRODUCTION_ROOT_KEYS: &[(&str, [u8; 32])] = &[];

#[derive(Debug, Clone, PartialEq)]
pub struct TrustedKey {
    pub key_id: String,
    pub public_key: [u8; 32],
    pub revoked: bool,
}

#[derive(Debug, Default)]
pub struct Keyring {
    pub keys: Vec<TrustedKey>,
    /// Keys delegated by signed trust metadata (root-signed). Each is
    /// authorized only for release sequences inside its window.
    pub delegated: Vec<DelegatedKey>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DelegatedKey {
    pub key_id: String,
    pub public_key: [u8; 32],
    pub from_sequence: u64,
    pub until_sequence: u64,
}

impl Keyring {
    pub fn new(keys: Vec<TrustedKey>) -> Self {
        Keyring {
            keys,
            delegated: Vec::new(),
        }
    }

    pub fn resolve(&self, key_id: &str) -> Option<&TrustedKey> {
        self.keys.iter().find(|k| k.key_id == key_id)
    }

    pub fn configured(&self) -> bool {
        !self.keys.is_empty()
    }

    pub fn revoked_count(&self) -> usize {
        self.keys.iter().filter(|k| k.revoked).count()
    }
}

pub fn embedded_keyring() -> Keyring {
    Keyring::new(
        PRODUCTION_ROOT_KEYS
            .iter()
            .map(|(id, pk)| TrustedKey {
                key_id: id.to_string(),
                public_key: *pk,
                revoked: false,
            })
            .collect(),
    )
}

/// Developer/test-only trust file: `$QUAND_TRUST_ROOT_FILE`, one key per
/// line as `key_id:hex64` or `key_id:hex64:revoked`. This is NOT a
/// production mechanism (anyone who can set the env var on their own
/// machine can add trust anchors — which is precisely why production
/// trust must come from embedded roots in release builds).
pub fn dev_keyring_from_env() -> Keyring {
    let mut keys = Vec::new();
    if let Ok(path) = std::env::var("QUAND_TRUST_ROOT_FILE") {
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let mut it = line.split(':');
                let (Some(id), Some(hex)) = (it.next(), it.next()) else {
                    continue;
                };
                if let Ok(pk) = hex_decode_32(hex) {
                    keys.push(TrustedKey {
                        key_id: id.to_string(),
                        public_key: pk,
                        revoked: it.next().map(|s| s == "revoked").unwrap_or(false),
                    });
                }
            }
        }
    }
    Keyring::new(keys)
}

/// Effective ring for CLI operations: embedded production roots plus
/// the developer trust file (if configured).
pub fn effective_keyring() -> Keyring {
    let mut ring = embedded_keyring();
    ring.keys.extend(dev_keyring_from_env().keys);
    ring
}

pub const SUPPORTED_SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct SignedManifest {
    pub schema_version: u32,
    pub product: String,
    pub release_version: String,
    pub release_channel: String,
    pub release_sequence: u64,
    pub published_at: i64,
    pub expires_at: i64,
    pub minimum_bootstrap_version: String,
    pub platform: String,
    pub architecture: String,
    pub artifact_name: String,
    pub artifact_size: u64,
    pub artifact_sha256: String,
    pub artifact_url: String,
    pub key_id: String,
    pub signature_algorithm: String,
    pub signature: Vec<u8>,
}

const KNOWN_KEYS: &[&str] = &[
    "schema_version",
    "product",
    "release_version",
    "release_channel",
    "release_sequence",
    "published_at",
    "expires_at",
    "minimum_bootstrap_version",
    "platform",
    "architecture",
    "artifact_name",
    "artifact_size",
    "artifact_sha256",
    "artifact_url",
    "key_id",
    "signature_algorithm",
    "signature",
];

fn parse_u64(map: &std::collections::HashMap<&str, &str>, key: &str) -> Result<u64, String> {
    let v = map
        .get(key)
        .ok_or_else(|| format!("signed manifest missing field '{}'", key))?;
    v.parse::<u64>().map_err(|_| {
        format!(
            "signed manifest field '{}' is not a valid unsigned integer",
            key
        )
    })
}

fn parse_i64(map: &std::collections::HashMap<&str, &str>, key: &str) -> Result<i64, String> {
    let v = map
        .get(key)
        .ok_or_else(|| format!("signed manifest missing field '{}'", key))?;
    v.parse::<i64>()
        .map_err(|_| format!("signed manifest field '{}' is not a valid timestamp", key))
}

fn get<'a>(
    map: &std::collections::HashMap<&'a str, &'a str>,
    key: &str,
) -> Result<&'a str, String> {
    let v = map
        .get(key)
        .ok_or_else(|| format!("signed manifest missing field '{}'", key))?;
    if v.trim().is_empty() {
        return Err(format!("signed manifest field '{}' is empty", key));
    }
    Ok(v.trim())
}

/// Strict `key=value` manifest parser: duplicate keys, unknown keys,
/// and missing fields are all rejected.
pub fn parse_manifest(text: &str) -> Result<SignedManifest, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.len() > 1_048_576 {
        return Err("signed manifest exceeds maximum size (1 MiB)".to_string());
    }
    let mut map: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("malformed manifest line: '{}'", line));
        };
        let k = k.trim();
        if !KNOWN_KEYS.contains(&k) {
            return Err(format!("unknown manifest field '{}' (rejected)", k));
        }
        if map.insert(k, v).is_some() {
            return Err(format!("duplicate manifest field '{}'", k));
        }
    }
    let signature_hex = get(&map, "signature")?;
    let signature =
        hex_decode(signature_hex).map_err(|_| "manifest signature is not valid hex".to_string())?;
    if signature.len() != 64 {
        return Err(format!(
            "manifest signature must be 64 bytes, got {}",
            signature.len()
        ));
    }
    let artifact_sha256 = get(&map, "artifact_sha256")?.to_string();
    if artifact_sha256.len() != 64 || hex_decode(&artifact_sha256).is_err() {
        return Err("manifest artifact_sha256 is not a SHA-256 hex digest".to_string());
    }
    Ok(SignedManifest {
        schema_version: parse_u64(&map, "schema_version")? as u32,
        product: get(&map, "product")?.to_string(),
        release_version: get(&map, "release_version")?.to_string(),
        release_channel: get(&map, "release_channel")?.to_string(),
        release_sequence: parse_u64(&map, "release_sequence")?,
        published_at: parse_i64(&map, "published_at")?,
        expires_at: parse_i64(&map, "expires_at")?,
        minimum_bootstrap_version: get(&map, "minimum_bootstrap_version")?.to_string(),
        platform: get(&map, "platform")?.to_string(),
        architecture: get(&map, "architecture")?.to_string(),
        artifact_name: get(&map, "artifact_name")?.to_string(),
        artifact_size: parse_u64(&map, "artifact_size")?,
        artifact_sha256,
        artifact_url: get(&map, "artifact_url")?.to_string(),
        key_id: get(&map, "key_id")?.to_string(),
        signature_algorithm: get(&map, "signature_algorithm")?.to_string(),
        signature,
    })
}

/// Canonical signed payload: fixed field order, `name=value\n` lines,
/// excluding the signature itself. Deterministic regardless of the
/// order/spacing in the source file.
pub fn canonical_payload(m: &SignedManifest) -> Vec<u8> {
    let fields: Vec<(&str, String)> = vec![
        ("schema_version", m.schema_version.to_string()),
        ("product", m.product.clone()),
        ("release_version", m.release_version.clone()),
        ("release_channel", m.release_channel.clone()),
        ("release_sequence", m.release_sequence.to_string()),
        ("published_at", m.published_at.to_string()),
        ("expires_at", m.expires_at.to_string()),
        (
            "minimum_bootstrap_version",
            m.minimum_bootstrap_version.clone(),
        ),
        ("platform", m.platform.clone()),
        ("architecture", m.architecture.clone()),
        ("artifact_name", m.artifact_name.clone()),
        ("artifact_size", m.artifact_size.to_string()),
        ("artifact_sha256", m.artifact_sha256.clone()),
        ("artifact_url", m.artifact_url.clone()),
        ("key_id", m.key_id.clone()),
        ("signature_algorithm", m.signature_algorithm.clone()),
    ];
    let mut s = String::new();
    for (k, v) in fields {
        s.push_str(&format!("{}={}\n", k, v));
    }
    s.into_bytes()
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrustReport {
    pub integrity_verified: bool,
    pub signature_verified: bool,
    pub trusted_signer_verified: bool,
    pub release_policy_verified: bool,
    pub release_version: String,
    pub release_sequence: u64,
    pub key_id: String,
}

/// Full verification pipeline. `now_unix` and `min_sequence` are policy
/// inputs supplied by the caller (installer), never by the manifest.
pub fn verify(
    manifest_text: &str,
    artifact: &[u8],
    keyring: &Keyring,
    now_unix: i64,
    min_sequence: u64,
) -> Result<TrustReport, String> {
    let m = parse_manifest(manifest_text)?;
    if m.schema_version != SUPPORTED_SCHEMA {
        return Err(format!(
            "unsupported manifest schema_version {} (expected {})",
            m.schema_version, SUPPORTED_SCHEMA
        ));
    }
    if m.signature_algorithm != "ed25519" {
        return Err(format!(
            "unsupported signature_algorithm '{}' (only ed25519 is accepted)",
            m.signature_algorithm
        ));
    }
    // Resolve against direct (root) keys first, then delegated keys
    // (authorized only inside their signed sequence window).
    let delegated_hit = keyring.delegated.iter().find(|k| k.key_id == m.key_id);
    let owned_key;
    let key: &TrustedKey = match keyring.resolve(&m.key_id) {
        Some(k) => k,
        None => match delegated_hit {
            Some(d) => {
                if m.release_sequence < d.from_sequence || m.release_sequence > d.until_sequence {
                    return Err(format!(
                        "delegated key '{}' is not authorized for release_sequence {} (window {}..={})",
                        d.key_id, m.release_sequence, d.from_sequence, d.until_sequence
                    ));
                }
                owned_key = TrustedKey {
                    key_id: d.key_id.clone(),
                    public_key: d.public_key,
                    revoked: false,
                };
                &owned_key
            }
            None => {
                return Err(format!(
                    "unknown signing key '{}' (not in trust root)",
                    m.key_id
                ))
            }
        },
    };
    if key.revoked {
        return Err(format!("signing key '{}' has been revoked", m.key_id));
    }
    let verifying = VerifyingKey::from_bytes(&key.public_key)
        .map_err(|_| "trusted public key in keyring is malformed".to_string())?;
    let sig = Signature::from_bytes(
        m.signature
            .as_slice()
            .try_into()
            .map_err(|_| "malformed signature length".to_string())?,
    );
    verifying
        .verify(&canonical_payload(&m), &sig)
        .map_err(|_| "invalid signature over signed manifest".to_string())?;
    // Freshness / anti-rollback policy (signature is valid by now, so
    // these fields are authenticated).
    if now_unix > m.expires_at {
        return Err("signed manifest is expired".to_string());
    }
    if now_unix < m.published_at {
        return Err("signed manifest is not yet valid (check system clock)".to_string());
    }
    if m.release_sequence < min_sequence {
        return Err(format!(
            "downgrade/replay rejected: release_sequence {} below minimum {}",
            m.release_sequence, min_sequence
        ));
    }
    if artifact.len() as u64 != m.artifact_size {
        return Err(format!(
            "artifact size mismatch (manifest {}, actual {})",
            m.artifact_size,
            artifact.len()
        ));
    }
    let mut h = Sha256::new();
    h.update(artifact);
    let actual = format!("{:x}", h.finalize());
    if actual != m.artifact_sha256.to_lowercase() {
        return Err(format!(
            "artifact checksum mismatch (manifest {}, actual {})",
            m.artifact_sha256, actual
        ));
    }
    Ok(TrustReport {
        integrity_verified: true,
        signature_verified: true,
        trusted_signer_verified: true,
        release_policy_verified: true,
        release_version: m.release_version.clone(),
        release_sequence: m.release_sequence,
        key_id: m.key_id.clone(),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrustMetadata {
    pub schema_version: u32,
    pub metadata_version: u64,
    pub expires_at: i64,
    pub min_release_sequence: u64,
    pub root_key_id: String,
    pub keys: Vec<DelegatedKey>,
    pub signature: Vec<u8>,
}

const TRUST_META_KEYS: &[&str] = &[
    "schema_version",
    "metadata_version",
    "expires_at",
    "min_release_sequence",
    "key_id",
    "signature_algorithm",
    "signature",
];

pub fn parse_trust_metadata(text: &str) -> Result<TrustMetadata, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.len() > 1_048_576 {
        return Err("trust metadata exceeds maximum size (1 MiB)".to_string());
    }
    let mut single: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    let mut keys: Vec<DelegatedKey> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("malformed trust metadata line: '{}'", line));
        };
        let k = k.trim();
        let v = v.trim();
        if k == "key" {
            let mut it = v.split(':');
            let (Some(id), Some(hex), Some(from), Some(until)) =
                (it.next(), it.next(), it.next(), it.next())
            else {
                return Err(format!("malformed delegated key line: '{}'", v));
            };
            if keys.iter().any(|d: &DelegatedKey| d.key_id == id) {
                return Err(format!("duplicate delegated key '{}'", id));
            }
            let from_seq: u64 = from
                .parse()
                .map_err(|_| format!("delegated key '{}' has invalid from-sequence", id))?;
            let until_seq: u64 = if until == "inf" {
                u64::MAX
            } else {
                until
                    .parse()
                    .map_err(|_| format!("delegated key '{}' has invalid until-sequence", id))?
            };
            keys.push(DelegatedKey {
                key_id: id.to_string(),
                public_key: hex_decode_32(hex)
                    .map_err(|_| format!("delegated key '{}' has invalid public key", id))?,
                from_sequence: from_seq,
                until_sequence: until_seq,
            });
            continue;
        }
        if !TRUST_META_KEYS.contains(&k) {
            return Err(format!("unknown trust metadata field '{}' (rejected)", k));
        }
        if single.insert(k, v).is_some() {
            return Err(format!("duplicate trust metadata field '{}'", k));
        }
    }
    let signature = hex_decode(get(&single, "signature")?)
        .map_err(|_| "trust metadata signature is not valid hex".to_string())?;
    if signature.len() != 64 {
        return Err("trust metadata signature must be 64 bytes".to_string());
    }
    if get(&single, "signature_algorithm")? != "ed25519" {
        return Err("unsupported signature_algorithm in trust metadata (only ed25519)".to_string());
    }
    Ok(TrustMetadata {
        schema_version: parse_u64(&single, "schema_version")? as u32,
        metadata_version: parse_u64(&single, "metadata_version")?,
        expires_at: parse_i64(&single, "expires_at")?,
        min_release_sequence: parse_u64(&single, "min_release_sequence")?,
        root_key_id: get(&single, "key_id")?.to_string(),
        keys,
        signature,
    })
}

/// Canonical payload: fixed single fields, then `key=` lines sorted by key_id.
pub fn trust_metadata_payload(m: &TrustMetadata) -> Vec<u8> {
    let mut s = format!(
        "schema_version={}\nmetadata_version={}\nexpires_at={}\nmin_release_sequence={}\nkey_id={}\nsignature_algorithm=ed25519\n",
        m.schema_version, m.metadata_version, m.expires_at, m.min_release_sequence, m.root_key_id
    );
    let mut sorted = m.keys.clone();
    sorted.sort_by(|a, b| a.key_id.cmp(&b.key_id));
    for k in &sorted {
        let until = if k.until_sequence == u64::MAX {
            "inf".to_string()
        } else {
            k.until_sequence.to_string()
        };
        s.push_str(&format!(
            "key={}:{}:{}:{}\n",
            k.key_id,
            hex_encode(&k.public_key),
            k.from_sequence,
            until
        ));
    }
    s.into_bytes()
}

/// Verify signed trust metadata against the ROOT keyring only
/// (delegated keys may not sign metadata). Returns the policy.
pub fn verify_trust_metadata(
    text: &str,
    root_ring: &Keyring,
    now_unix: i64,
) -> Result<TrustMetadata, String> {
    let m = parse_trust_metadata(text)?;
    if m.schema_version != SUPPORTED_SCHEMA {
        return Err(format!(
            "unsupported trust metadata schema_version {}",
            m.schema_version
        ));
    }
    let key = root_ring
        .resolve(&m.root_key_id)
        .ok_or_else(|| format!("unknown root key '{}' in trust metadata", m.root_key_id))?;
    if key.revoked {
        return Err(format!("root key '{}' has been revoked", m.root_key_id));
    }
    let verifying = VerifyingKey::from_bytes(&key.public_key)
        .map_err(|_| "root public key in keyring is malformed".to_string())?;
    let sig = Signature::from_bytes(
        m.signature
            .as_slice()
            .try_into()
            .map_err(|_| "malformed trust metadata signature length".to_string())?,
    );
    verifying
        .verify(&trust_metadata_payload(&m), &sig)
        .map_err(|_| "invalid signature over trust metadata".to_string())?;
    if now_unix > m.expires_at {
        return Err("signed trust metadata is expired".to_string());
    }
    Ok(m)
}

/// Anti-rollback floor: the maximum of every authenticated/policy source.
/// A local env var alone is never the only source (see ANTI_ROLLBACK_POLICY).
pub fn effective_min_sequence(policy_min: u64, stored_highest: u64, env_min: u64) -> u64 {
    policy_min.max(stored_highest).max(env_min)
}

pub fn hex_decode_32(s: &str) -> Result<[u8; 32], String> {
    let b = hex_decode(s)?;
    b.as_slice()
        .try_into()
        .map_err(|_| "expected 32 bytes".to_string())
}

pub fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return Err("odd hex length".to_string());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    let val = |c: u8| -> Result<u8, String> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            b'A'..=b'F' => Ok(c - b'A' + 10),
            _ => Err("invalid hex character".to_string()),
        }
    };
    let mut i = 0;
    while i < bytes.len() {
        out.push((val(bytes[i])? << 4) | val(bytes[i + 1])?);
        i += 2;
    }
    Ok(out)
}

pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    const ARTIFACT: &[u8] = b"fake-quand-binary-artifact";

    fn test_key(seed: u8) -> (String, Keyring, SigningKey) {
        let sk = SigningKey::from_bytes(&[seed; 32]);
        let pk = sk.verifying_key().to_bytes();
        let id = format!("test-key-{}", seed);
        let ring = Keyring::new(vec![TrustedKey {
            key_id: id.clone(),
            public_key: pk,
            revoked: false,
        }]);
        (id, ring, sk)
    }

    fn signed_manifest(
        sk: &SigningKey,
        key_id: &str,
        mut tweak: impl FnMut(&mut SignedManifest),
    ) -> String {
        let mut h = Sha256::new();
        h.update(ARTIFACT);
        let mut m = SignedManifest {
            schema_version: 1,
            product: "quand-sdk".to_string(),
            release_version: "1.0.0".to_string(),
            release_channel: "stable".to_string(),
            release_sequence: 10,
            published_at: 1_000,
            expires_at: 2_000,
            minimum_bootstrap_version: "0.1.0".to_string(),
            platform: "windows".to_string(),
            architecture: "x86_64".to_string(),
            artifact_name: "quand.exe".to_string(),
            artifact_size: ARTIFACT.len() as u64,
            artifact_sha256: format!("{:x}", h.finalize()),
            artifact_url: "https://example.invalid/quand.exe".to_string(),
            key_id: key_id.to_string(),
            signature_algorithm: "ed25519".to_string(),
            signature: Vec::new(),
        };
        tweak(&mut m);
        use ed25519_dalek::Signer;
        let sig = sk.sign(&canonical_payload(&m));
        m.signature = sig.to_bytes().to_vec();
        let mut out = String::from_utf8_lossy(&canonical_payload(&m)).into_owned();
        out.push_str(&format!("signature={}\n", hex_encode(&m.signature)));
        out
    }

    #[test]
    fn valid_signature_and_artifact_passes() {
        let (id, ring, sk) = test_key(7);
        let text = signed_manifest(&sk, &id, |_| {});
        let r = verify(&text, ARTIFACT, &ring, 1_500, 0).unwrap();
        assert!(r.signature_verified && r.trusted_signer_verified);
        assert_eq!(r.release_version, "1.0.0");
    }

    #[test]
    fn tampered_manifest_rejected() {
        let (id, ring, sk) = test_key(7);
        let text = signed_manifest(&sk, &id, |_| {});
        let tampered = text.replace("release_version=1.0.0", "release_version=9.9.9");
        assert!(verify(&tampered, ARTIFACT, &ring, 1_500, 0)
            .unwrap_err()
            .contains("invalid signature"));
    }

    #[test]
    fn tampered_artifact_rejected() {
        let (id, ring, sk) = test_key(7);
        let text = signed_manifest(&sk, &id, |_| {});
        assert!(verify(&text, b"evil-binary", &ring, 1_500, 0)
            .unwrap_err()
            .contains("size mismatch"));
    }

    #[test]
    fn unknown_key_and_wrong_key_rejected() {
        let (id, _ring, sk) = test_key(7);
        let text = signed_manifest(&sk, &id, |_| {});
        let empty = Keyring::default();
        assert!(verify(&text, ARTIFACT, &empty, 1_500, 0)
            .unwrap_err()
            .contains("unknown signing key"));
        let (_, other_ring, _) = test_key(9);
        // same key_id presented by a different ring entry is impossible in
        // one ring; use a ring with the id but the wrong public key:
        let wrong = Keyring::new(vec![TrustedKey {
            key_id: id.clone(),
            public_key: test_key(9).2.verifying_key().to_bytes(),
            revoked: false,
        }]);
        let _ = other_ring;
        assert!(verify(&text, ARTIFACT, &wrong, 1_500, 0)
            .unwrap_err()
            .contains("invalid signature"));
    }

    #[test]
    fn expired_revoked_downgrade_and_schema_rejected() {
        let (id, mut ring, sk) = test_key(7);
        let text = signed_manifest(&sk, &id, |_| {});
        assert!(verify(&text, ARTIFACT, &ring, 9_999, 0)
            .unwrap_err()
            .contains("expired"));
        assert!(verify(&text, ARTIFACT, &ring, 500, 0)
            .unwrap_err()
            .contains("not yet valid"));
        assert!(verify(&text, ARTIFACT, &ring, 1_500, 11)
            .unwrap_err()
            .contains("downgrade"));
        ring.keys[0].revoked = true;
        assert!(verify(&text, ARTIFACT, &ring, 1_500, 0)
            .unwrap_err()
            .contains("revoked"));
        let text2 = signed_manifest(&sk, &id, |m| m.schema_version = 99);
        let (_, ring2, _) = test_key(7);
        assert!(verify(&text2, ARTIFACT, &ring2, 1_500, 0)
            .unwrap_err()
            .contains("unsupported manifest schema"));
    }

    #[test]
    fn malformed_inputs_rejected() {
        let (id, ring, sk) = test_key(7);
        let text = signed_manifest(&sk, &id, |_| {});
        // duplicate field
        let dup = format!("{}key_id={}\n", text, id);
        assert!(verify(&dup, ARTIFACT, &ring, 1_500, 0).is_err());
        // unknown field
        let unk = format!("{}bogus=1\n", text);
        assert!(verify(&unk, ARTIFACT, &ring, 1_500, 0).is_err());
        // bad algorithm (signed as-is, rejected on policy before sig check order)
        let rsa = signed_manifest(&sk, &id, |m| m.signature_algorithm = "rsa".to_string());
        assert!(verify(&rsa, ARTIFACT, &ring, 1_500, 0)
            .unwrap_err()
            .contains("unsupported signature_algorithm"));
        // truncated signature hex
        let bad = text.replace("signature=", "signature=abc");
        assert!(parse_manifest(&bad).is_err());
    }

    #[test]
    fn key_rotation_new_key_verifies() {
        let (id_new, mut ring, sk_new) = test_key(11);
        let (id_old, _, _) = test_key(3);
        ring.keys.push(TrustedKey {
            key_id: id_old.clone(),
            public_key: test_key(3).2.verifying_key().to_bytes(),
            revoked: true,
        });
        let text = signed_manifest(&sk_new, &id_new, |_| {});
        assert!(verify(&text, ARTIFACT, &ring, 1_500, 0).is_ok());
    }

    fn make_metadata(root_sk: &SigningKey, root_id: &str, delegated: Vec<DelegatedKey>) -> String {
        use ed25519_dalek::Signer;
        let mut m = TrustMetadata {
            schema_version: 1,
            metadata_version: 2,
            expires_at: 2_000,
            min_release_sequence: 3,
            root_key_id: root_id.to_string(),
            keys: delegated,
            signature: Vec::new(),
        };
        let sig = root_sk.sign(&trust_metadata_payload(&m));
        m.signature = sig.to_bytes().to_vec();
        let mut out = String::from_utf8_lossy(&trust_metadata_payload(&m)).into_owned();
        out.push_str(&format!("signature={}\n", hex_encode(&m.signature)));
        out
    }

    #[test]
    fn delegation_authorizes_release_key_within_window() {
        let (root_id, root_ring, root_sk) = test_key(7);
        let (rel_id, _, rel_sk) = test_key(11);
        let delegated = DelegatedKey {
            key_id: rel_id.clone(),
            public_key: rel_sk.verifying_key().to_bytes(),
            from_sequence: 5,
            until_sequence: 20,
        };
        let meta_text = make_metadata(&root_sk, &root_id, vec![delegated.clone()]);
        let policy = verify_trust_metadata(&meta_text, &root_ring, 1_500).unwrap();
        assert_eq!(policy.min_release_sequence, 3);
        assert_eq!(effective_min_sequence(policy.min_release_sequence, 0, 0), 3);
        assert_eq!(effective_min_sequence(3, 12, 0), 12);

        let mut ring = root_ring;
        ring.delegated = policy.keys.clone();
        // release manifest signed by the delegated key, sequence in window
        let text = signed_manifest(&rel_sk, &rel_id, |_| {});
        assert!(verify(&text, ARTIFACT, &ring, 1_500, 3).is_ok());
        // sequence above the delegated window is rejected
        let text_far = signed_manifest(&rel_sk, &rel_id, |m| m.release_sequence = 99);
        assert!(verify(&text_far, ARTIFACT, &ring, 1_500, 3)
            .unwrap_err()
            .contains("not authorized"));
        // tampered metadata (raise the floor after signing) is rejected
        let tampered = meta_text.replace("min_release_sequence=3", "min_release_sequence=100");
        let (_, root_ring2, _) = test_key(7);
        assert!(verify_trust_metadata(&tampered, &root_ring2, 1_500)
            .unwrap_err()
            .contains("invalid signature"));
        // expired metadata is rejected
        assert!(verify_trust_metadata(&meta_text, &root_ring2, 9_999)
            .unwrap_err()
            .contains("expired"));
    }

    #[test]
    fn embedded_production_ring_is_empty_until_ceremony() {
        assert!(!embedded_keyring().configured());
        assert_eq!(PRODUCTION_ROOT_KEYS.len(), 0);
    }
}
