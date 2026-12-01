use noumena_mod_host::package::{PackageError, PackageSet};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

struct Fixtures(TempDir);
impl Fixtures {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn package(&self, root: &str, id: &str, fields: &str) -> PathBuf {
        let path = self.0.path().join(root);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("package.toml"),
            format!("id = '{id}'\nversion = '1.2.3'\napi = {{ major = 0, minor = 1 }}\n{fields}"),
        )
        .unwrap();
        path
    }
}

#[test]
fn validates_dependencies_and_rejects_duplicate_package_ids() {
    let f = Fixtures::new();
    let dep = f.package("one", "test.dep", "");
    for (fields, accepted) in [
        ("dependencies = { 'test.dep' = '~1.2' }", true),
        ("dependencies = { 'test.dep' = '>=2' }", false),
        ("dependencies = { 'test.missing' = '*' }", false),
        ("dependencies = { 'test.mod' = '*' }", false),
    ] {
        let path = f.package("two", "test.mod", fields);
        let result = PackageSet::load(&[path, dep.clone()]);
        if accepted {
            assert_eq!(result.unwrap().package_order(), ["test.dep", "test.mod"]);
        } else {
            assert!(
                matches!(result, Err(PackageError::Dependency(..))),
                "{fields}: {result:?}"
            );
        }
    }
    let cycle_a = f.package("a", "test.a", "dependencies = { 'test.b' = '*' }");
    let cycle_b = f.package("b", "test.b", "dependencies = { 'test.a' = '*' }");
    assert!(matches!(
        PackageSet::load(&[cycle_a, cycle_b]),
        Err(PackageError::Dependency(..))
    ));
    let duplicate = f.package("duplicate", "test.dep", "");
    assert!(matches!(
        PackageSet::load(&[dep, duplicate]),
        Err(PackageError::Manifest(..))
    ));
}

#[test]
fn orders_phases_edges_ties_and_transitive_replacements_deterministically() {
    let f = Fixtures::new();
    let base = f.package(
        "base",
        "test.base",
        "systems = [\n\
        { id = 'test.base:root', phase = 'plants', after = ['test.a:work'] },\n\
        { id = 'test.base:done', phase = 'animals', after = ['test.base:root'] },\n\
        { id = 'test.base:follow', phase = 'plants', after = ['test.base:root'] }]",
    );
    let priority = f.package(
        "priority",
        "test.a",
        "systems = [{ id = 'test.a:work', phase = 'plants' }]",
    );
    let tied = f.package(
        "tied",
        "test.a.sub",
        "systems = [{ id = 'test.a.sub:work', phase = 'plants' }]",
    );
    let rep = f.package(
        "rep",
        "test.rep",
        "dependencies = { 'test.base' = '^1.0' }\n\
        systems = [{ id = 'test.rep:root', phase = 'plants', replaces = ['test.base:root'] }]",
    );
    let second = f.package(
        "second",
        "test.second",
        "dependencies = { 'test.rep' = '^1.0' }\n\
        systems = [{ id = 'test.second:root', phase = 'plants', replaces = ['test.rep:root'] }]",
    );
    let paths = [second, base, rep, tied, priority];
    let first = PackageSet::load(&paths).unwrap();
    let reversed: Vec<_> = paths.into_iter().rev().collect();
    let reordered = PackageSet::load(&reversed).unwrap();
    assert_eq!(
        first.systems(),
        [
            "test.a:work",
            "test.a.sub:work",
            "test.second:root",
            "test.base:follow",
            "test.base:done"
        ]
    );
    assert_eq!(first.systems(), reordered.systems());
    assert_eq!(
        first.replacement("test.base:root"),
        Some("test.second:root")
    );
    assert_eq!(first.replacement("test.rep:root"), Some("test.second:root"));
    assert_eq!(first.replacement("test.base:done"), None);
    assert_eq!(first.package_order(), reordered.package_order());
}

#[test]
fn rejects_ambiguous_unauthorized_or_cross_phase_replacement() {
    let f = Fixtures::new();
    let base = f.package(
        "base",
        "test.base",
        "systems = [{ id = 'test.base:run', phase = 'plants' }]",
    );
    for (dependencies, phase, target) in [
        ("", "plants", "run"),
        ("dependencies = { 'test.base' = '*' }\n", "animals", "run"),
        (
            "dependencies = { 'test.base' = '*' }\n",
            "plants",
            "missing",
        ),
    ] {
        let path = f.package("mod", "test.mod", &format!("{dependencies}systems = [{{ id = 'test.mod:rep', phase = '{phase}', replaces = ['test.base:{target}'] }}]"));
        let result = PackageSet::load(&[base.clone(), path]);
        assert!(
            matches!(result, Err(PackageError::System(..))),
            "{result:?}"
        );
    }
    let paths = ["test.first", "test.second"].map(|id| f.package(id, id, &format!("dependencies = {{ 'test.base' = '*' }}\nsystems = [{{ id = '{id}:rep', phase = 'plants', replaces = ['test.base:run'] }}]")));
    let result = PackageSet::load(&[base, paths[0].clone(), paths[1].clone()]);
    assert!(
        matches!(result, Err(PackageError::System(..))),
        "{result:?}"
    );
}

#[test]
fn rejects_duplicate_foreign_unknown_and_cyclic_systems() {
    let f = Fixtures::new();
    for systems in [
        "{ id = 'test.other:run', phase = 'plants' }",
        "{ id = 'test.mod:run', phase = 'plants' }, { id = 'test.mod:run', phase = 'plants' }",
        "{ id = 'test.mod:run', phase = 'plants', before = ['test.mod:unknown'] }",
        "{ id = 'test.mod:one', phase = 'plants', after = ['test.mod:two'] }, { id = 'test.mod:two', phase = 'plants', after = ['test.mod:one'] }",
        "{ id = 'test.mod:one', phase = 'plants', after = ['test.mod:two'] }, { id = 'test.mod:two', phase = 'animals' }",
    ] {
        let path = f.package("mod", "test.mod", &format!("systems = [{systems}]"));
        let result = PackageSet::load(&[path]);
        assert!(
            matches!(result, Err(PackageError::System(..))),
            "{result:?}"
        );
    }
}

#[test]
fn enforces_session_system_limit_across_packages() {
    let f = Fixtures::new();
    let files = |count| {
        (0..2)
            .map(|p| {
                let id = format!("test.p{p}");
                let systems: Vec<_> = (0..count + p)
                    .map(|n| format!("{{ id = '{id}:s{n}', phase = 'plants' }}"))
                    .collect();
                f.package(&id, &id, &format!("systems = [{}]", systems.join(",")))
            })
            .collect::<Vec<_>>()
    };
    let boundary = files(63);
    let extra = f.package(
        "extra",
        "test.extra",
        "systems = [{ id = 'test.extra:s', phase = 'liquids' }]",
    );
    assert_eq!(
        PackageSet::load(&[boundary[0].clone(), boundary[1].clone(), extra])
            .unwrap()
            .systems()
            .len(),
        128
    );
    assert!(matches!(
        PackageSet::load(&files(64)),
        Err(PackageError::Limit(..))
    ));
}
