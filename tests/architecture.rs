use std::{path::Path, process::Command};

fn workspace() -> serde_json::Value {
    let metadata = Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
        .output()
        .unwrap();
    assert!(metadata.status.success());
    serde_json::from_slice(&metadata.stdout).unwrap()
}

#[test]
fn each_layer_is_a_library_beside_its_source_directory() {
    let graph = workspace();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for name in ["domain", "domain_service", "application", "infrastructure"] {
        let package = graph["packages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == name)
            .unwrap();
        let manifest = Path::new(package["manifest_path"].as_str().unwrap());
        assert_eq!(manifest, src.join(name).join("Cargo.toml"));
        let lib = package["targets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["kind"][0] == "lib" && t["name"] == name)
            .unwrap();
        let root = Path::new(lib["src_path"].as_str().unwrap());
        assert_eq!(
            root.canonicalize().unwrap(),
            src.join(format!("{name}.rs")).canonicalize().unwrap()
        );
    }
}

#[test]
fn dependencies_point_inward_on_every_target() {
    let graph = workspace();
    let packages = graph["packages"].as_array().unwrap();
    for (layer, allowed) in [
        ("domain", &[][..]),
        ("domain_service", &["domain"][..]),
        ("application", &["domain", "domain_service"][..]),
        ("infrastructure", &["application"][..]),
        ("auto-mosaic", &["application", "infrastructure"][..]),
    ] {
        let package = packages.iter().find(|p| p["name"] == layer).unwrap();
        for dep in package["dependencies"].as_array().unwrap() {
            let name = dep["name"].as_str().unwrap();
            if !dep["source"].is_null() {
                assert!(
                    matches!(layer, "infrastructure" | "auto-mosaic"),
                    "{layer} -> {name}"
                );
            } else {
                assert!(allowed.contains(&name), "{layer} -> {name}");
            }
        }
    }
}
