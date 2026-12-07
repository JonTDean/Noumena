use super::PackageSet;

impl PackageSet {
    /// Admit replacement component bytes while retaining the world's assigned definition IDs
    /// and effective profiles (including settings imported from older save files).
    pub fn code_candidate(&self, mut selected: Self) -> Result<Self, String> {
        if !cfg!(debug_assertions) {
            return Err("reload requires a development build".into());
        }
        if self.package_order() != selected.package_order() {
            return Err(
                "reload changed package dependencies or membership; start a new session".into(),
            );
        }
        for old in self.packages() {
            let manifest = old.manifest();
            let new = selected
                .package(&manifest.id)
                .expect("identical package graph");
            for (path, bytes) in old.files() {
                if Some(path) != manifest.server.as_deref()
                    && Some(path) != manifest.client.as_deref()
                    && new.file(path) != Some(bytes)
                {
                    return Err(format!(
                        "reload changed {} file {path}; start a new session",
                        manifest.id
                    ));
                }
            }
            // The exact manifest comparison above covers file declarations, dependencies,
            // scheduling, version and state schema. The loader admits only declared bytes.
        }
        selected.registry = self.registry.clone();
        Ok(selected)
    }
}
