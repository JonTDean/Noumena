//! Protocol handshake, faction/co-op session identity, AGPL §13 source URL, and mod bundles.

use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use xxhash_rust::xxh3::xxh3_64;

/// Unique connected player identifier issued by the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u32);

/// Owning colony faction identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FactionId(pub u32);

/// Server multiplayer ownership policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactionMode {
    /// Each connected player runs their own separate colony faction in the shared world.
    #[default]
    SeparateColonies,
    /// Multiple players share control of one cooperative colony (`FactionId(1)`).
    CoopShared,
}

/// Content-hashed external mod package distributed from server to client during handshake.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModBundle {
    pub package_id: String,
    pub content_hash: u64,
    pub files: Vec<(String, Vec<u8>)>,
}

impl ModBundle {
    /// Builds a deterministic content-hashed bundle from relative `(path, bytes)` entries.
    #[must_use]
    pub fn from_files(package_id: String, mut files: Vec<(String, Vec<u8>)>) -> Self {
        files.sort_by(|a, b| a.0.cmp(&b.0));
        let mut acc = Vec::new();
        acc.extend_from_slice(package_id.as_bytes());
        for (rel, data) in &files {
            acc.extend_from_slice(rel.as_bytes());
            acc.push(0);
            acc.extend_from_slice(&(data.len() as u64).to_le_bytes());
            acc.extend_from_slice(data);
        }
        Self {
            package_id,
            content_hash: xxh3_64(&acc),
            files,
        }
    }

    /// Recomputes and checks the bundle's integrity hash before unpacking.
    #[must_use]
    pub fn verify_hash(&self) -> bool {
        let recomputed = Self::from_files(self.package_id.clone(), self.files.clone());
        recomputed.content_hash == self.content_hash
    }
}

/// Client's opening handshake frame.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandshakeHello {
    pub protocol_version: u32,
    pub player_name: String,
    pub resume_token: Option<u64>,
    pub known_mod_hashes: Vec<u64>,
}

/// Server's accepted handshake frame, advertising AGPL §13 `source_url` and missing mod bundles.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandshakeWelcome {
    pub protocol_version: u32,
    pub player_id: PlayerId,
    pub faction_id: FactionId,
    pub faction_mode: FactionMode,
    pub source_url: String,
    pub content_identity: u128,
    pub resume_token: u64,
    pub mod_bundles: Vec<ModBundle>,
}

/// Server's protocol/admission refusal frame.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandshakeReject {
    pub reason: String,
    pub server_protocol: u32,
    pub client_protocol: u32,
}

/// Safely unpacks a hash-verified [`ModBundle`] inside `cache_root`, rejecting path traversal.
pub fn unpack_mod_bundle(cache_root: &Path, bundle: &ModBundle) -> Result<PathBuf, String> {
    if !bundle.verify_hash() {
        return Err(format!(
            "mod bundle {} failed integrity hash",
            bundle.package_id
        ));
    }
    if bundle.package_id.is_empty()
        || !bundle
            .package_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(format!("invalid mod package id {:?}", bundle.package_id));
    }
    let dir = cache_root.join(format!(
        "{}-{:016x}",
        bundle.package_id, bundle.content_hash
    ));
    std::fs::create_dir_all(&dir).map_err(|e| format!("create mod cache dir: {e}"))?;
    for (rel, data) in &bundle.files {
        let rel_path = Path::new(rel);
        if rel_path.is_absolute()
            || rel_path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(format!("unsafe relative path {rel:?} in mod bundle"));
        }
        let target = dir.join(rel_path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create mod subdir: {e}"))?;
        }
        std::fs::write(&target, data).map_err(|e| format!("write mod file {rel}: {e}"))?;
    }
    Ok(dir)
}
