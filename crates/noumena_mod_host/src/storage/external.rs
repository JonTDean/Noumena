use super::{ComponentStore, table::charge_for};
use noumena_mod_sdk::{
    ComponentId, EntityId, FaultCode, HostError, HostResult,
    abi::{MAX_ENTITIES, MAX_PACKAGE_COMPONENT_BYTES, MAX_SESSION_COMPONENT_BYTES},
};

impl ComponentStore {
    /// Entities holding a generic component or an external record, counting each once.
    pub fn live_entity_count(&self) -> usize {
        self.entity_components.len() + self.external_only
    }

    /// Gives `entity` the generic `component`; an external record's entity, once it holds one,
    /// is counted by its components.
    pub(super) fn link(&mut self, entity: EntityId, component: ComponentId) {
        let components = self.entity_components.entry(entity).or_default();
        if components.is_empty() && self.external_records.contains_key(&entity) {
            self.external_only -= 1;
        }
        components.insert(component);
    }

    /// Takes the generic `component` from `entity`; its last one leaves only its external
    /// record, if it has one, to count it.
    pub(super) fn unlink(&mut self, entity: EntityId, component: ComponentId) {
        let Some(components) = self.entity_components.get_mut(&entity) else {
            return;
        };
        components.remove(&component);
        if components.is_empty() {
            self.entity_components.remove(&entity);
            self.external_only += usize::from(self.external_records.contains_key(&entity));
        }
    }

    /// Records `entity`'s external record without changing any quota.
    fn keep_external(&mut self, package: &str, entity: EntityId, payload_len: usize) {
        let record = (package.to_owned(), payload_len);
        let unseen = self.external_records.insert(entity, record).is_none();
        let bare = !self.entity_components.contains_key(&entity);
        self.external_only += usize::from(unseen && bare);
    }

    /// Forgets `entity`'s external record without changing any quota, returning it.
    pub(super) fn drop_external(&mut self, entity: EntityId) -> Option<(String, usize)> {
        let record = self.external_records.remove(&entity)?;
        let bare = !self.entity_components.contains_key(&entity);
        self.external_only -= usize::from(bare);
        Some(record)
    }

    pub fn is_live(&self, entity: EntityId) -> bool {
        self.entity_components.contains_key(&entity) || self.external_records.contains_key(&entity)
    }

    pub fn is_external(&self, entity: EntityId) -> bool {
        self.external_records.contains_key(&entity)
    }

    /// Account or update a native-backed record against shared entity and byte quotas.
    pub fn insert_external(
        &mut self,
        package: &str,
        entity: EntityId,
        payload_len: usize,
    ) -> HostResult<()> {
        let new_charge = charge_for(payload_len) as isize;
        let prev = self.external_records.get(&entity);
        if prev.is_some_and(|(old_pkg, _)| old_pkg != package) {
            return Err(HostError::new(
                FaultCode::InvalidTransition,
                "external entity package owner changed",
            ));
        }
        let old_charge = prev.map_or(0, |(_, len)| charge_for(*len) as isize);
        let diff = new_charge - old_charge;
        let new_live = if self.is_live(entity) {
            self.live_entity_count()
        } else {
            self.live_entity_count() + 1
        };
        if new_live > MAX_ENTITIES {
            return Err(HostError::new(FaultCode::Limit, "session entity limit"));
        }
        let pkg = (self.package_bytes(package) as isize + diff) as usize;
        let sess = (self.session_bytes as isize + diff) as usize;
        if pkg > MAX_PACKAGE_COMPONENT_BYTES || sess > MAX_SESSION_COMPONENT_BYTES {
            return Err(HostError::new(FaultCode::Limit, "component storage bytes"));
        }
        if entity.get() > self.last_id {
            self.last_id = entity.get();
        }
        self.keep_external(package, entity, payload_len);
        *self.package_bytes.entry(package.to_owned()).or_default() = pkg;
        self.session_bytes = sess;
        Ok(())
    }

    /// Accounts a record the engine holds natively, replacing any earlier accounting for it,
    /// and never refuses it: the native store is authoritative, so the quotas it fills bound
    /// only the writes mods make.
    pub fn account_external(&mut self, package: &str, entity: EntityId, payload_len: usize) {
        self.remove_external(entity);
        let charge = charge_for(payload_len);
        *self.package_bytes.entry(package.to_owned()).or_default() += charge;
        self.session_bytes += charge;
        self.last_id = self.last_id.max(entity.get());
        self.keep_external(package, entity, payload_len);
    }

    pub fn remove_external(&mut self, entity: EntityId) {
        if let Some((package, payload_len)) = self.drop_external(entity) {
            let charge = charge_for(payload_len);
            if let Some(used) = self.package_bytes.get_mut(&package) {
                *used = used.saturating_sub(charge);
                if *used == 0 {
                    self.package_bytes.remove(&package);
                }
            }
            self.session_bytes = self.session_bytes.saturating_sub(charge);
        }
    }

    pub(super) fn external_record(&self, entity: EntityId) -> Option<(&str, usize)> {
        self.external_records
            .get(&entity)
            .map(|(pkg, len)| (pkg.as_str(), *len))
    }
}
