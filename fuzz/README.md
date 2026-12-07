# Save loader fuzzing

Run `cargo +nightly fuzz run save_load -- -max_total_time=60 -max_len=65536` from this directory,
or `moon run root:fuzz` from the workspace. This is a manual check, outside ordinary CI.
The target feeds actual bytes into the save reader, world decoder and chunk codec; parse errors are expected,
while panics, sanitizer failures and hangs are failures. Keep discovered crash inputs for regression
coverage. Generated corpus and artifacts are ignored by Git.

Run `cargo run --example seed_corpus` here first to seed the corpus with a small valid saved world,
so mutation reaches past header validation into the indexed chunk payloads. The initial 64 KiB input bound limits ordinary smoke runs;
raise it explicitly for larger corpus investigations.
