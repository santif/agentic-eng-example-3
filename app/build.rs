use serde_json::Value;
use std::{env, fs, path::PathBuf};

fn main() {
    // Ship only the editable inputs. Expected decisions stay outside the runtime.
    let source = "../kb/UC-001.cases.json";
    println!("cargo:rerun-if-changed={source}");
    let cases: Vec<Value> = serde_json::from_slice(&fs::read(source).unwrap()).unwrap();
    let mut inputs = serde_json::Map::new();
    for id in [
        "content-pipeline",
        "independent-work",
        "one-prerequisite-running",
        "no-agents",
        "workflow-complete",
    ] {
        let case = cases
            .iter()
            .find(|c| c["id"] == id)
            .expect("missing simulator example");
        assert!(case["input"].is_object());
        inputs.insert(id.to_owned(), case["input"].clone());
    }
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("inputs.json");
    fs::write(dest, serde_json::to_vec(&inputs).unwrap()).unwrap();
}
