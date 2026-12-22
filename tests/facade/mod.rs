//! The `ucum` crate re-exports the workspace (spec/01 rule 7).

#[test]
fn the_library_is_at_the_root() {
    let shared = ucum::ucum().unwrap();
    assert!(shared.validate("mg/dL").is_ok());
    assert!(ucum::validate("mg/dL").is_ok());
}

#[cfg(feature = "fake")]
#[test]
fn the_fake_feature_adds_fake_data() {
    let mut fake = ucum::fake::Generator::seeded(1).unwrap();
    assert!(ucum::canonical(&fake.expression()).is_ok());
}

#[cfg(feature = "cli")]
#[test]
fn the_cli_feature_adds_the_command_line() {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = ucum::cli::run_from(["ucum", "canonical", "N"], &mut out, &mut err);
    assert_eq!(code, std::process::ExitCode::SUCCESS);
    assert_eq!(out, b"1000 g.m.s-2\n");
}
