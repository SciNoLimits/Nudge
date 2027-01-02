use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=specs");
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest = Path::new(&out_dir).join("bundled_specs.rs");

    let mut entries: Vec<_> = fs::read_dir("specs")
        .expect("missing specs/ directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |ext| ext == "spec"))
        .collect();
    entries.sort();

    let mut code = String::from("pub const BUNDLED_SPECS: &[(&str, &str)] = &[\n");
    for path in entries {
        let abs = fs::canonicalize(&path).unwrap();
        println!("cargo:rerun-if-changed={}", abs.display());
        let name = path.file_name().unwrap().to_string_lossy();
        code.push_str(&format!("    ({:?}, include_str!({:?})),\n", name, abs.display()));
    }
    code.push_str("];\n");

    fs::write(dest, code).unwrap();
}
