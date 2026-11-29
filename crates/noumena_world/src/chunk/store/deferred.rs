//! Owned, fallible saved-payload resolution. Merely holding or hashing a chunk does no IO.
use super::{ChunkEntry, ChunkStore};
use crate::chunk::tiles_hash;
use crate::{Chunk, ChunkCoord, CodecError, WorldGen, codec};
use noumena_save::SaveReader;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug)]
pub struct SavedChunk {
    reader: Arc<Mutex<SaveReader>>,
    coord: [i32; 3],
    pub(super) expected_hash: u64,
    material_count: usize,
    encoded: OnceLock<Result<Vec<u8>, CodecError>>,
}

impl SavedChunk {
    fn new(
        reader: Arc<Mutex<SaveReader>>,
        coord: [i32; 3],
        expected_hash: u64,
        material_count: usize,
    ) -> Self {
        Self {
            reader,
            coord,
            expected_hash,
            material_count,
            encoded: OnceLock::new(),
        }
    }

    pub(crate) fn bytes(&self) -> Result<&[u8], CodecError> {
        self.encoded
            .get_or_init(|| {
                let mut reader = self
                    .reader
                    .lock()
                    .map_err(|_| CodecError::Saved("save reader lock failed".into()))?;
                let bytes = reader
                    .chunk(self.coord)
                    .map_err(|e| CodecError::Saved(e.to_string()))?
                    .ok_or_else(|| CodecError::Saved("indexed chunk is missing".into()))?;
                let tiles = codec::decode(&bytes).map_err(|error| {
                    CodecError::Saved(format!("chunk {:?}: {error}", self.coord))
                })?;
                if tiles
                    .iter()
                    .any(|tile| usize::from(tile.material().0) >= self.material_count)
                {
                    return Err(CodecError::Saved(
                        "chunk uses an unknown material index".into(),
                    ));
                }
                if tiles_hash(&tiles) != self.expected_hash {
                    return Err(CodecError::Saved(format!(
                        "chunk {:?} fails its logical hash",
                        self.coord
                    )));
                }
                Ok(bytes)
            })
            .as_ref()
            .map(Vec::as_slice)
            .map_err(Clone::clone)
    }

    pub(super) fn memory_bytes(&self) -> usize {
        size_of::<Self>()
            + self
                .encoded
                .get()
                .and_then(|v| v.as_ref().ok())
                .map_or(0, Vec::capacity)
    }
}

impl ChunkStore {
    pub(crate) fn attach_reader(&mut self, reader: SaveReader) {
        self.source = Some(Arc::new(Mutex::new(reader)));
    }

    pub(crate) fn insert_deferred(&mut self, coord: ChunkCoord, hash: u64, materials: usize) {
        let source = self
            .source
            .as_ref()
            .expect("attach a save reader before indexing chunks")
            .clone();
        let chunk = Chunk::Deferred(Arc::new(SavedChunk::new(
            source,
            coord.0.to_array(),
            hash,
            materials,
        )));
        let mut entry = ChunkEntry::new(chunk, self.tick);
        entry.modified = true;
        entry.hash.set(hash).expect("new entry has no cached hash");
        self.entries.insert(coord, entry);
        self.pending += 1;
        self.dirty.mark(coord, u16::MAX);
    }

    /// Deferred representations, including a cached failed payload, still awaiting admission.
    pub fn pending_chunks(&self) -> usize {
        self.pending
    }

    /// Raw compressed replacements that have never successfully decoded. Iteration performs no IO.
    pub fn unchecked_compressed(&self) -> &BTreeSet<ChunkCoord> {
        &self.unchecked
    }

    /// Checks only intersecting, externally supplied compressed bytes. Successful validation
    /// retains the compressed representation until an actual terrain read needs its tiles.
    pub fn validate_compressed(
        &mut self,
        required: &BTreeSet<ChunkCoord>,
    ) -> Result<(), (ChunkCoord, CodecError)> {
        let coords: Vec<_> = self.unchecked.intersection(required).copied().collect();
        for c in coords {
            self.entries[&c].chunk.to_tiles().map_err(|e| (c, e))?;
            self.unchecked.remove(&c);
        }
        Ok(())
    }

    /// Verify all external bytes before hashing. Indexed commitments stay cold.
    pub fn validate_hash_inputs(&mut self) -> Result<(), String> {
        if self.unchecked.is_empty() {
            return Ok(());
        }
        self.check_external(&self.unchecked.clone())
    }

    /// Admit all representations required by a multi-chunk read or edit before it starts.
    pub fn prepare_readable_chunks(
        &mut self,
        coords: impl IntoIterator<Item = ChunkCoord>,
    ) -> Result<(), String> {
        if self.unchecked.is_empty() {
            return self.prepare_chunks(coords).map_err(|e| e.to_string());
        }
        let needed = coords.into_iter().collect();
        self.check_external(&needed)?;
        self.prepare_chunks(needed).map_err(|e| e.to_string())
    }

    fn check_external(&mut self, coords: &BTreeSet<ChunkCoord>) -> Result<(), String> {
        self.validate_compressed(coords)
            .map_err(|(c, e)| format!("chunk {c:?}: {e}"))
    }

    /// Actual indexed payload read attempts on the owned source file.
    pub fn payload_reads(&self) -> usize {
        self.source.as_ref().map_or(0, |reader| {
            reader
                .lock()
                .expect("exclusive saved reader")
                .payload_reads()
        })
    }

    /// Validates required deferred chunks before callers start mutating simulation state.
    /// Already resident and absent pristine chunks do no IO here.
    pub fn prepare_chunks(
        &mut self,
        coords: impl IntoIterator<Item = ChunkCoord>,
    ) -> Result<(), CodecError> {
        if self.pending == 0 {
            return Ok(());
        }
        for coord in coords {
            let Some(entry) = self.entries.get_mut(&coord) else {
                continue;
            };
            if let Chunk::Deferred(saved) = &entry.chunk {
                let bytes = saved.bytes()?.to_vec();
                entry.chunk = Chunk::Compressed(bytes);
                self.pending -= 1;
            }
        }
        Ok(())
    }

    /// Fallible access for view streaming and other requests that can encounter cold IO.
    pub fn try_chunk(
        &mut self,
        generator: &WorldGen,
        coord: ChunkCoord,
    ) -> Result<&Chunk, CodecError> {
        Ok(&self.try_readable(generator, coord)?.chunk)
    }

    pub(super) fn try_readable(
        &mut self,
        generator: &WorldGen,
        coord: ChunkCoord,
    ) -> Result<&mut ChunkEntry, CodecError> {
        self.prepare_chunks([coord])?;
        if self.unchecked.contains(&coord) {
            let entry = self
                .entries
                .get_mut(&coord)
                .expect("unchecked replacement exists");
            entry.chunk = entry.chunk.decompressed()?;
            self.unchecked.remove(&coord);
        }
        let entry = self.metadata(generator, coord);
        if matches!(entry.chunk, Chunk::Compressed(_)) {
            entry.chunk = entry.chunk.decompressed()?;
        }
        Ok(entry)
    }

    pub(in crate::chunk) fn is_deferred(&self, coord: ChunkCoord) -> bool {
        self.entries
            .get(&coord)
            .is_some_and(|entry| matches!(entry.chunk, Chunk::Deferred(_)))
    }
}
