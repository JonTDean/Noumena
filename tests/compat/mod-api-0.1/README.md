# Frozen moss-hare component and save

Noumena 0.3.0 source `4f68202f121060d86da0dd3d3ae4ed28b3017301` produced these bytes on Linux x86-64 with Rust 1.100.1. The component implements the server world of `noumena:api@0.1.0`. The package depends on the shipped base (`noumena.base` 0.3.0) and registers the moss-hare animal rule. The producing host used the default native base. The format-3 save contains the world from seed 42 after four ticks, including package fingerprints and the rule's persistent state. Keep these original bytes for compatibility checks.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `Cargo.lock` | 8,152 | `bb75c25bd3a87147b48c57f428b2d6b3a201975b3cfa2dbc2db926141cb60378` |
| `moss-hare.save` | 1,575,526 | `9465d7f71ad074fcec1f60730a59eb91362993a4f1e80df15dfb553a7398744a` |
| `package/creature.toml` | 221 | `7d6f7b234a0a415154157ccd6e489bc76f54ca9054db083f31f3dd1cff8bd537` |
| `package/package.toml` | 267 | `b63cbec312a743e605ea700d468c818f1161edff0f005ab1207d7ef3b0c3eb54` |
| `package/rule.wasm` | 70,854 | `0a9826e9c2143dcd8422f78f2eb9dc200ae302e267584841a59221579653a830` |

## Replay with a candidate host

Run from the repository root with the candidate executables on PATH.

```sh
fixture=tests/compat/mod-api-0.1
noumena-mod test "$fixture/package"
noumena-server --mod "$fixture/package" --load "$fixture/moss-hare.save" --ticks 8 --unlimited
```

The producing host reported `tick=4 hash=be40580112b1fdc6` at the save point. Resume and an uninterrupted run both reported `tick=8 hash=763ac327fd58479e`. The CLI's tick limit is the target world tick.

## Rebuild the original

Use a checkout of the producing revision, its pinned toolchain, the wasm32-unknown-unknown target and the frozen Cargo.lock above. Set `fixture` to the **absolute** path of this fixture in the checkout containing these artifacts. Build the original tools and guest as follows.

```sh
cargo build --locked --release -p noumena_mod_cli -p noumena_server
build_dir=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
work=$(mktemp -d)
cli="$build_dir/release/noumena-mod"
server="$build_dir/release/noumena-server"
"$cli" new "$work/moss-hare"
cp -R content/examples/moss-hare/. "$work/moss-hare/"
cp "$fixture/Cargo.lock" "$work/moss-hare/Cargo.lock"
"$cli" build "$work/moss-hare"
"$cli" package "$work/moss-hare" --output "$work/moss-hare.tar"
"$server" --mod "$work/moss-hare" --seed 42 --ticks 4 --unlimited --save-on-exit "$work/moss-hare.save"
cmp "$work/moss-hare/rule.wasm" "$fixture/package/rule.wasm"
cmp "$work/moss-hare.save" "$fixture/moss-hare.save"
```

The package archive from the producing CLI has SHA-256 `d359b7827cf6a003acba354e175f045e46f8224b7e116b9a07b6c73741605ccb`. The archive contains only the manifest, creature definition and compiled rule.
