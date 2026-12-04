use std::path::{Path, PathBuf};
use std::{env, fs};

/// Embeds every file under `stubs/<set>` and `skeleton/<set>` as `&[(relative_path, contents)]` constants...
fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let mut generated = String::new();

    for kind in ["stubs", "skeleton"] {
        for set in ["shared", "react", "vue", "svelte"] {
            let name = format!("{}_{}", kind, set).to_uppercase();
            let files = embed(&root.join(kind).join(set));
            generated.push_str(&format!("pub const {name}: &[(&str, &str)] = {files};\n"));
        }
    }

    fs::write(out.join("embedded.rs"), generated).unwrap();
}

fn embed(dir: &Path) -> String {
    println!("cargo:rerun-if-changed={}", dir.display());

    let mut files = Vec::new();
    if dir.is_dir() {
        collect(dir, &mut files);
    }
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
