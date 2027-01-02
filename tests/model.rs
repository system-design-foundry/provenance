use sdf_provenance::{builder::*, library};

#[test]
fn deterministic_module_and_generic_specializations_are_checked() {
    let a = library();
    let b = library();
    assert_eq!(a.draft, b.draft);
    a.draft
        .check_instances([
            FunctionInstance::new(a.make_token.id, vec![Type::String]),
            FunctionInstance::new(
                a.derive_token.id,
                vec![Type::String, Type::Integer(IntegerType::U64)],
            ),
        ])
        .unwrap();
}

#[test]
fn independent_consumer_can_import_the_library() {
    let l = library();
    let root = ProgramBuilder::new(ModuleKey::new("consumer", "1")).finish();
    let linked = Linker::new(root).import(l.draft).link().unwrap();
    assert!(linked.remap(&l.text_location.id).is_some());
    linked.check().unwrap();
}

#[test]
fn packaged_library_has_a_closed_versioned_header_and_requires_exact_acquisition() {
    use sdf_provenance::builder::libraries::*;
    use sdf_provenance::{library_key, packaged_library};
    let library = packaged_library();
    assert_eq!(library, packaged_library());
    let checked = Linker::new_library(library)
        .link()
        .unwrap()
        .check()
        .unwrap();
    let interface = checked.library_context().interface(&library_key()).unwrap();
    assert_eq!(interface.exports.len(), 10);
    let descriptor = LibraryDescriptor::from_interface(interface);
    let decoded = LibraryDescriptor::from_json(&descriptor.to_json().unwrap()).unwrap();
    decoded.verify_source(&checked).unwrap();
    assert!(DescriptorSet::new().admit([library_key()]).is_err());
    assert!(DescriptorSet::new()
        .insert(decoded.clone())
        .admit([LibraryKey::new("sdf.provenance", "unknown")])
        .is_err());
    let headers = DescriptorSet::new()
        .insert(decoded)
        .admit([library_key()])
        .unwrap();
    let location = ExportId::new(library_key(), ["Location"]);
    assert!(headers.resolve(&location).is_some());
    assert!(headers.resolve_member(&location, "bytes").is_some());
    assert!(headers
        .resolve(&ExportId::new(library_key(), ["private_scanner"]))
        .is_none());
}
