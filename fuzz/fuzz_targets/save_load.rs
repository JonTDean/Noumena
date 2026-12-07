#![no_main]

use libfuzzer_sys::fuzz_target;
use noumena_save::SaveReader;
use noumena_world::{base_materials, codec, from_save, from_save_indexed};

fuzz_target!(|data: &[u8]| {
    // Also mutate chunk payloads directly; save checksums otherwise reject most mutations
    // before the decompressor and palette decoder see them.
    let _ = codec::decode(data);
    let Ok(directory) = tempfile::tempdir() else {
        return;
    };
    let path = directory.path().join("fuzz.nsave");
    if std::fs::write(&path, data).is_err() {
        return;
    }
    if let Ok(mut reader) = SaveReader::open(&path) {
        let _ = from_save(&mut reader, &base_materials());
    }
    if let Ok(reader) = SaveReader::open(&path)
        && let Ok(mut loaded) = from_save_indexed(reader, &base_materials())
    {
        let coords: Vec<_> = loaded.store.modified().map(|(coord, _)| coord).collect();
        let _ = loaded.store.prepare_chunks(coords);
    }
});
