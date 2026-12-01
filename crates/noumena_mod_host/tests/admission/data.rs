use super::{Package, PackageError};

#[test]
fn rejects_invalid_local_definitions() {
    let source = "[[definitions]]\nid = 'test.admission:leaf'\nkind = 'component'\n\
                  schema = { kind = 'plant', version = 1, max_bytes = 40 }\n";
    let package = Package::new("data = ['data.toml']");
    package.write("data.toml", source);
    assert!(package.load().is_ok());
    for data in [
        source.repeat(2),
        source.replace("test.admission", "test.other"),
        source.replace("max_bytes = 40", "max_bytes = 39"),
    ] {
        package.write("data.toml", &data);
        assert!(matches!(package.load(), Err(PackageError::Data(..))));
    }
}
