use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    let menu_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("database/data/menus");
    println!("cargo::rerun-if-changed={}", menu_dir.display());

    let mut menu_files = fs::read_dir(&menu_dir)
        .unwrap_or_else(|error| panic!("Could not read {}: {error}", menu_dir.display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|error| panic!("Could not read an entry in {}: {error}", menu_dir.display()))
                .path()
        })
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .collect::<Vec<_>>();
    menu_files.sort();

    assert!(
        !menu_files.is_empty(),
        "No menu JSON files found in {}",
        menu_dir.display()
    );

    let mut generated = String::from("pub const MENU_DATA_FILES: &[(&str, &str)] = &[\n");
    for path in menu_files {
        let filename = path
            .file_name()
            .expect("A menu data path should have a filename")
            .to_string_lossy();
        let absolute_path = path
            .canonicalize()
            .unwrap_or_else(|error| panic!("Could not resolve {}: {error}", path.display()));
        writeln!(
            generated,
            "    ({filename:?}, include_str!({:?})),",
            absolute_path.to_string_lossy()
        )
        .expect("Writing generated menu file references should succeed");
    }
    generated.push_str("];\n");

    let output_path = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo should provide an output directory"))
        .join("menu_data_files.rs");
    fs::write(&output_path, generated)
        .unwrap_or_else(|error| panic!("Could not write {}: {error}", output_path.display()));
}
