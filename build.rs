use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    fs::write(out.join("stubs.rs"), embed(&root.join("stubs"))).unwrap();
    fs::write(out.join("skeleton.rs"), embed(&root.join("skeleton"))).unwrap();
}

/// Generates a `&[(relative_path, contents)]` slice literal for every file under `dir`...
fn embed(dir: &Path) -> String {
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut files = Vec::new();
    collect(dir, &mut files);
    files.sort();

    let entries: String = files
        .iter()
        .map(|file| {
            let relative = file
                .strip_prefix(dir)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            format!(
                "    ({relative:?}, include_str!({:?})),\n",
                file.display().to_string()
            )
        })
        .collect();

    format!("&[\n{entries}]")
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        println!("cargo:rerun-if-changed={}", path.display());

        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}
