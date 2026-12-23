//! Every published crate carries its license texts (they go with every copy).

use std::fs;
use std::path::Path;

#[test]
fn every_crate_has_the_license_texts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let texts = [
        "LICENSE.md",
        "LICENSE-APACHE",
        "LICENSE-MIT",
        "LICENSES/apache-2.0/index.md",
        "LICENSES/bsd-3-clause/index.md",
        "LICENSES/gpl-2.0-only/index.md",
        "LICENSES/gpl-3.0-only/index.md",
        "LICENSES/mit/index.md",
    ];
    for member in ["ucum-core", "ucum-cli", "ucum-fake"] {
        for text in texts {
            let ours = fs::read(root.join(text)).unwrap();
            let theirs = fs::read(root.join(member).join(text))
                .unwrap_or_else(|e| panic!("{member}/{text}: {e}"));
            assert!(ours == theirs, "{member}/{text} differs from {text}");
        }
    }
}
