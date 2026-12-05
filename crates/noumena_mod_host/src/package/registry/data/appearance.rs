use crate::package::PackageSet;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    pub quad: Vec<Quad>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quad {
    pub bounds: [f32; 4],
    pub rgba: [u8; 4],
    pub depleted_top: Option<f32>,
    pub resting_bottom: Option<f32>,
}

impl PackageSet {
    /// Geometry keyed by public stable-name rank, including for a restored registry.
    pub fn appearance_catalog(&self) -> Result<BTreeMap<u32, Appearance>, String> {
        let mut catalog = BTreeMap::new();
        for (index, name) in self.registry().names().enumerate() {
            let id = index as u32;
            let Some(bytes) = self.appearance_asset(id) else {
                continue;
            };
            if catalog.len() >= 4096 || bytes.len() > 16 << 10 {
                return Err(format!("appearance catalog or asset exceeds limit: {name}"));
            }
            let geometry: Appearance =
                toml::from_slice(bytes).map_err(|e| format!("appearance {name}: {e}"))?;
            if !(1..=16).contains(&geometry.quad.len()) || !geometry.quad.iter().all(Quad::valid) {
                return Err(format!("invalid appearance geometry: {name}"));
            }
            catalog.insert(self.registry().public_ids[index], geometry);
        }
        Ok(catalog)
    }
}

impl Quad {
    fn valid(&self) -> bool {
        let [left, top, right, bottom] = self.bounds;
        self.bounds
            .into_iter()
            .chain(self.depleted_top)
            .chain(self.resting_bottom)
            .all(|n| (0.0..=1.0).contains(&n))
            && left < right
            && top < bottom
            && self.depleted_top != Some(bottom)
            && self.resting_bottom != Some(top)
    }
}
