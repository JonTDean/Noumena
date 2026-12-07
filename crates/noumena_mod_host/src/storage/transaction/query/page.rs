//! A single bounded, derived wire page for repeated unfiltered reads. The authoritative
//! store owns the records. A same-width overwrite patches its cell. Membership/width changes
//! invalidate the page. Staged reads always use the transaction merge.
use noumena_mod_sdk::{Batch, ComponentId, EntityId, Query, abi::Record};
use std::sync::RwLock;

#[derive(Debug)]
struct Page {
    query: Query,
    version: u32,
    result: Batch,
    /// Ordered payload starts; the preceding 12 bytes are the record's ID and length.
    offsets: Vec<(EntityId, usize)>,
}

#[derive(Debug, Default)]
pub(crate) struct PageCache(RwLock<Option<Page>>);

impl Clone for PageCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PageCache {
    pub(super) fn get(&self, query: Query, version: u32) -> Option<Batch> {
        let guard = self.0.read().expect("page cache");
        guard
            .as_ref()
            .filter(|p| p.query == query && p.version == version)
            .map(|p| p.result.clone())
    }
    pub(super) fn keep(&self, query: Query, version: u32, result: &Batch, rows: &[Record<'_>]) {
        // At most 64 KiB of wire bytes and MAX_RECORDS offset pairs per session.
        if result.bytes.len() > 64 * 1024 || rows.len() < 64 {
            return;
        }
        let mut start = 16;
        let offsets = rows
            .iter()
            .map(|row| {
                let payload = start + 12;
                start = payload + row.payload.len();
                (row.entity, payload)
            })
            .collect();
        *self.0.write().expect("page cache") = Some(Page {
            query,
            version,
            result: result.clone(),
            offsets,
        });
    }

    pub(crate) fn change(&mut self, component: ComponentId, id: EntityId, value: Option<&[u8]>) {
        let slot = self.0.get_mut().expect("page cache");
        let Some(page) = slot.as_mut().filter(|p| p.query.component == component) else {
            return;
        };
        if let Some(bytes) = value
            && let Ok(i) = page
                .offsets
                .binary_search_by_key(&id, |(entity, _)| *entity)
        {
            let start = page.offsets[i].1;
            let end = page
                .offsets
                .get(i + 1)
                .map_or(page.result.bytes.len(), |(_, next)| next - 12);
            if end - start == bytes.len() {
                page.result.bytes[start..end].copy_from_slice(bytes);
                return;
            }
        }
        *slot = None;
    }
}
