use super::*;
#[test]
fn format_three_refuses_excess_counts_before_reading_missing_elements() {
    use noumena_save::{SaveError, ecology::v3, mods, write_session};
    let mut terrain = sample();
    terrain.header.format_version = 3;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad-count.nsave");
    let hashes: Vec<_> = terrain.chunks.iter().map(|(c, _)| (*c, 1)).collect();
    write_session(
        &path,
        &terrain,
        &[],
        Some(&hashes),
        &v3::EcologyData::default(),
        &mods::Envelope::default(),
    )
    .unwrap();
    let original = fs::read(&path).unwrap();
    let mut at = 12;
    for _ in 0..2 {
        at += 12 + u32::from_le_bytes(original[at..at + 4].try_into().unwrap()) as usize;
    }
    let mods_at = at + 12 + u32::from_le_bytes(original[at..at + 4].try_into().unwrap()) as usize;
    let plants = postcard::to_allocvec(&(
        v3::Config::default(),
        None::<([i32; 2], [i32; 2])>,
        false,
        1_000_001usize,
    ))
    .unwrap();
    for (offset, payload, label) in [
        (at, plants, "plants"),
        (mods_at, vec![65], "packages"),
        (
            mods_at,
            postcard::to_allocvec(&(0usize, 0usize, 129usize)).unwrap(),
            "systems",
        ),
        (
            mods_at,
            postcard::to_allocvec(&(0usize, 0usize, 0usize, 0u64, 2_097_153usize)).unwrap(),
            "rows",
        ),
    ] {
        let old_len = u32::from_le_bytes(original[offset..offset + 4].try_into().unwrap()) as usize;
        let mut bad = original[..offset].to_vec();
        bad.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bad.extend_from_slice(&xxhash_rust::xxh3::xxh3_64(&payload).to_le_bytes());
        bad.extend_from_slice(&payload);
        bad.extend_from_slice(&original[offset + 12 + old_len..]);
        fs::write(&path, bad).unwrap();
        let err = SaveReader::open(&path).unwrap_err();
        assert!(
            matches!(err, SaveError::Corrupt(ref s) if s.contains(label) && s.contains("limit")),
            "{err}"
        );
    }
}
