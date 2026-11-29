use super::EcologyState;
use noumena_core::StateHasher;

impl EcologyState {
    pub(in crate::ecology) fn write_hash(&self, h: &mut StateHasher) {
        self.herd.write_hash(h);
        h.write_u64(self.last_id);
        h.write_u64(u64::from(self.habitat.is_some()));
        if let Some(b) = self.habitat {
            for v in [b.min.x, b.min.y, b.max.x, b.max.y] {
                h.write_bytes(&v.to_le_bytes());
            }
        }
        h.write_u64(self.plants.len() as u64);
        for (&id, p) in &self.plants {
            h.write_u64(id);
            h.write_bytes(&[p.species as u8]);
            for v in p.position.to_array() {
                h.write_bytes(&v.to_le_bytes());
            }
            h.write_u64(p.biomass.into());
            h.write_u64(p.age_ticks.into());
            h.write_u64(p.growth_remainder.into());
            h.write_u64(p.last_accounted);
            h.write_u64(p.next_update);
        }
    }
}
