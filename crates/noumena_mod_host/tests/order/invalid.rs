use super::{Fixtures, PackageError, PackageSet};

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
        let path = f.package(
            "mod",
            "test.mod",
            &format!(
                "{dependencies}systems = [{{ id = 'test.mod:rep', phase = '{phase}', replaces = ['test.base:{target}'] }}]"
            ),
        );
        let result = PackageSet::load(&[base.clone(), path]);
        assert!(
            matches!(result, Err(PackageError::System(..))),
            "{result:?}"
        );
    }
    let paths = ["test.first", "test.second"].map(|id| {
        f.package(
            id,
            id,
            &format!(
                "dependencies = {{ 'test.base' = '*' }}\nsystems = [{{ id = '{id}:rep', phase = 'plants', replaces = ['test.base:run'] }}]"
            ),
        )
    });
    let result = PackageSet::load(&[base.clone(), paths[0].clone(), paths[1].clone()]);
    assert!(
        matches!(result, Err(PackageError::System(..))),
        "{result:?}"
    );
    let self_replaced = f.package(
        "self_replaced",
        "test.self",
        "dependencies = { 'test.base' = '*' }\nsystems = [{ id = 'test.self:rep', phase = 'plants', after = ['test.base:run'], replaces = ['test.base:run'] }]",
    );
    assert!(matches!(
        PackageSet::load(&[base, self_replaced]),
        Err(PackageError::System(..))
    ));
}

#[test]
fn rejects_duplicate_foreign_unknown_and_cyclic_systems() {
    let f = Fixtures::new();
    for systems in [
        "{ id = 'test.other:run', phase = 'plants' }",
        "{ id = 'test.mod:run', phase = 'plants' }, { id = 'test.mod:run', phase = 'plants' }",
        "{ id = 'test.mod:run', phase = 'plants', before = ['test.mod:unknown'] }",
        "{ id = 'test.mod:one', phase = 'plants', after = ['test.mod:one'] }",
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
