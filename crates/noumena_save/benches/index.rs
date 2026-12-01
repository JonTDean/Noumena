//! The save index: write and read a save holding 65,536 small chunks, the largest index v0.1
//! expects. The serialisation library was chosen by this benchmark (see ADR 0009).

use criterion::{Criterion, criterion_group, criterion_main};
use noumena_save::{SAVE_FORMAT_VERSION, SaveData, SaveHeader, SaveReader, write_save};

fn data() -> SaveData {
    let header = SaveHeader {
        format_version: SAVE_FORMAT_VERSION,
        game_version: "0.1.0".to_owned(),
        seed: 1,
        config: [4096, 4096, 64, 40, 40],
        materials: vec!["noumena.base:air".to_owned()],
        continent: vec![0; 1024],
        tick: 0,
        speed: 1,
        view: [0, 0, 0],
        awake: Vec::new(),
    };
    let chunks = (0..65_536i32)
        .map(|i| ([i % 128, (i / 128) % 128, i / 16_384], vec![7; 16]))
        .collect();
    SaveData { header, chunks }
}

fn index(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bench.noumena");
    let data = data();
    c.bench_function("write_65536_chunk_save", |b| {
        b.iter(|| write_save(&path, &data).unwrap())
    });
    write_save(&path, &data).unwrap();
    c.bench_function("open_65536_chunk_save", |b| {
        b.iter(|| SaveReader::open(&path).unwrap())
    });
}

criterion_group!(benches, index);
criterion_main!(benches);
