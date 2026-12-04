use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

// `STUBS_*`: files the kit writes, keyed by their path inside an application.
// `SKELETON_*`: the untouched versions of the files it replaces, from `laravel new --rust`
// (and, for Vue and Svelte, from the conversion scripts in `scripts/`).
include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

pub const SUPPORTED_VERSION: &str = "0.2";

const INSTALLED_MARKER: &str =
    "database/migrations/2026_12_04_000000_add_two_factor_columns_to_users_table.rs";

const SKELETON_MIGRATIONS: &[&str] = &[
    "0001_01_01_000000_create_users_table.rs",
    "0001_01_01_000001_create_cache_table.rs",
    "0001_01_01_000002_create_jobs_table.rs",
];

const DEPENDENCIES: &[(&str, &str)] = &[
    (
        "qrcode",
        r#"qrcode = { version = "0.15", default-features = false, features = ["std", "svg"] }"#,
    ),
    (
        "totp-rs",
        r#"totp-rs = { version = "6", features = ["gen_secret", "otpauth"] }"#,
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frontend {
    React,
    Vue,
    Svelte,
}

impl Frontend {
    pub const ALL: [Frontend; 3] = [Frontend::React, Frontend::Vue, Frontend::Svelte];

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|frontend| frontend.name() == name.to_lowercase())
    }

    pub fn name(self) -> &'static str {
        match self {
            Frontend::React => "react",
            Frontend::Vue => "vue",
            Frontend::Svelte => "svelte",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Frontend::React => "React",
            Frontend::Vue => "Vue",
            Frontend::Svelte => "Svelte",
        }
    }

    /// The Inertia adapter an application using this frontend depends on.
    fn adapter(self) -> &'static str {
        match self {
            Frontend::React => "@inertiajs/react",
            Frontend::Vue => "@inertiajs/vue3",
            Frontend::Svelte => "@inertiajs/svelte",
        }
    }

    fn stubs(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Frontend::React => STUBS_REACT,
            Frontend::Vue => STUBS_VUE,
            Frontend::Svelte => STUBS_SVELTE,
        }
    }

    fn skeleton(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Frontend::React => SKELETON_REACT,
            Frontend::Vue => SKELETON_VUE,
            Frontend::Svelte => SKELETON_SVELTE,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AppState {
    /// A fresh `laravel new --rust` application.
    Fresh,
    /// An application with its own changes to files the kit replaces.
    Existing,
    /// An application that already has the starter kit.
    AlreadyInstalled,
}

#[derive(Debug)]
pub struct Plan {
    pub state: AppState,
    pub frontend: Frontend,
    /// Files with changes of their own that installing would overwrite.
    pub conflicts: Vec<&'static str>,
    /// Migrations the application added beyond the skeleton's.
    pub extra_migrations: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub written: Vec<&'static str>,
    pub updated: Vec<&'static str>,
    pub backup: Option<PathBuf>,
}

pub fn plan(app: &Path, requested: Option<Frontend>) -> Result<Plan, String> {
    let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap_or_default();

    if dependency_line(&manifest, "laravel-rust").is_none() || !app.join("src/app.rs").is_file() {
        return Err(format!(
            "{} isn't a Laravel for Rust application. Run this from a directory created by `laravel new --rust`.",
            app.display()
        ));
    }

    let mut warnings = Vec::new();
    let detected = detect_frontends(app);

    let frontend = match (requested, detected.as_slice()) {
        (Some(frontend), _) => {
            if !detected.contains(&frontend) {
                warnings.push(format!(
                    "package.json doesn't depend on {}, but installing the {} pages as requested.",
                    frontend.adapter(),
                    frontend.label()
                ));
            }
            frontend
        }
        (None, [frontend]) => *frontend,
        (None, []) => {
            return Err(
                "Couldn't find an Inertia frontend in package.json. The kit supports React (@inertiajs/react), Vue (@inertiajs/vue3), and Svelte (@inertiajs/svelte). Pass --frontend to choose one."
                    .to_owned(),
            );
        }
        (None, several) => {
            let names: Vec<&str> = several.iter().map(|frontend| frontend.adapter()).collect();
            return Err(format!(
                "package.json depends on more than one Inertia frontend ({}). Pass --frontend react, vue, or svelte to choose one.",
                names.join(", ")
            ));
        }
    };

    match laravel_rust_version(&manifest) {
        Some(version) if version.starts_with(SUPPORTED_VERSION) => {}
        Some(version) => warnings.push(format!(
            "This kit targets laravel-rust {SUPPORTED_VERSION}, but the application uses {version}. Check the result builds before relying on it."
        )),
        None => warnings.push(format!(
            "Couldn't read the laravel-rust version. This kit targets laravel-rust {SUPPORTED_VERSION}."
        )),
    }

    if has_uncommitted_changes(app) {
        warnings.push(
            "The git working tree has uncommitted changes. Commit them first so you can review what the installer changes."
                .to_owned(),
        );
    }

    let conflicts = conflicts(app, frontend);
    let extra_migrations = extra_migrations(app);

    let state = if app.join(INSTALLED_MARKER).exists() {
        AppState::AlreadyInstalled
    } else if conflicts.is_empty() && extra_migrations.is_empty() {
        AppState::Fresh
    } else {
        AppState::Existing
    };

    Ok(Plan {
        state,
        frontend,
        conflicts,
        extra_migrations,
        warnings,
    })
}

pub fn apply(app: &Path, plan: &Plan) -> Result<Report, String> {
    let mut report = Report::default();

    if !plan.conflicts.is_empty() {
        report.backup =
            Some(back_up(app, &plan.conflicts).map_err(|e| format!("backup failed: {e}"))?);
    }

    for (path, contents) in stubs(plan.frontend) {
        let target = app.join(path);

        if fs::read_to_string(&target).is_ok_and(|current| same(&current, contents)) {
            continue;
        }

        write(&target, contents).map_err(|e| format!("{path}: {e}"))?;
        report.written.push(path);
    }

    if patch(app, "src/lib.rs", register_actions_module)? {
        report.updated.push("src/lib.rs");
    }

    if patch(app, "Cargo.toml", add_dependencies)? {
        report.updated.push("Cargo.toml");
    }

    Ok(report)
}

/// Every file the kit writes for `frontend`: the shared backend, then that frontend's pages.
pub fn stubs(frontend: Frontend) -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    STUBS_SHARED.iter().chain(frontend.stubs())
}

fn skeleton(frontend: Frontend) -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    SKELETON_SHARED.iter().chain(frontend.skeleton())
}

fn detect_frontends(app: &Path) -> Vec<Frontend> {
    let package = fs::read_to_string(app.join("package.json")).unwrap_or_default();

    Frontend::ALL
        .into_iter()
        .filter(|frontend| package.contains(&format!("\"{}\"", frontend.adapter())))
        .collect()
}

fn conflicts(app: &Path, frontend: Frontend) -> Vec<&'static str> {
    stubs(frontend)
        .filter(|(path, stub)| {
            let Ok(current) = fs::read_to_string(app.join(path)) else {
                return false;
            };

            let pristine = skeleton(frontend).find(|(original, _)| original == path);

            !same(&current, stub) && !pristine.is_some_and(|(_, original)| same(&current, original))
        })
        .map(|(path, _)| *path)
        .collect()
}

fn extra_migrations(app: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(app.join("database/migrations")) else {
        return Vec::new();
    };

    let installed = Path::new(INSTALLED_MARKER).file_name().unwrap();

    let mut extra: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name())
        .filter(|name| name != installed)
        .filter_map(|name| name.into_string().ok())
        .filter(|name| {
            name.ends_with(".rs")
                && name != "mod.rs"
                && !SKELETON_MIGRATIONS.contains(&name.as_str())
        })
        .collect();

    extra.sort();
    extra
}

fn back_up(app: &Path, files: &[&str]) -> io::Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let backup = app.join(".starter-kit-backup").join(stamp.to_string());

    for file in files {
        let target = backup.join(file);
        fs::create_dir_all(target.parent().unwrap())?;
        fs::copy(app.join(file), target)?;
    }

    Ok(backup)
}

fn patch(
    app: &Path,
    file: &str,
    change: fn(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    let path = app.join(file);
    let current = fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;

    let Some(updated) = change(&current).map_err(|e| format!("{file}: {e}"))? else {
        return Ok(false);
    };

    fs::write(&path, updated).map_err(|e| format!("{file}: {e}"))?;

    Ok(true)
}

fn register_actions_module(lib: &str) -> Result<Option<String>, String> {
    if lib.lines().any(|line| line.trim() == "pub mod actions;") {
        return Ok(None);
    }

    Ok(Some(format!("pub mod actions;\n{lib}")))
}

fn add_dependencies(manifest: &str) -> Result<Option<String>, String> {
    let missing: Vec<&str> = DEPENDENCIES
        .iter()
        .filter(|(name, _)| dependency_line(manifest, name).is_none())
        .map(|(_, line)| *line)
        .collect();

    if missing.is_empty() {
        return Ok(None);
    }

    let header = manifest
        .lines()
        .position(|line| line.trim() == "[dependencies]")
        .ok_or("no [dependencies] table")?;

    let mut lines: Vec<&str> = manifest.lines().collect();
    lines.splice(header + 1..header + 1, missing);

    Ok(Some(lines.join("\n") + "\n"))
}

fn dependency_line<'a>(manifest: &'a str, name: &str) -> Option<&'a str> {
    manifest.lines().find(|line| {
        line.trim_start()
            .strip_prefix(name)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    })
}

fn laravel_rust_version(manifest: &str) -> Option<&str> {
    let line = dependency_line(manifest, "laravel-rust")?;
    let value = line.split_once('=')?.1.trim();

    let quoted = match value.strip_prefix('{') {
        Some(table) => table.split_once("version")?.1.split_once('=')?.1.trim(),
        None => value,
    };

    quoted.strip_prefix('"')?.split('"').next()
}

fn has_uncommitted_changes(app: &Path) -> bool {
    Command::new("git")
        .args(["status", "--porcelain", "--", "."])
        .current_dir(app)
        .output()
        .is_ok_and(|output| output.status.success() && !output.stdout.is_empty())
}

fn write(path: &Path, contents: &str) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, contents)
}

fn same(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n").trim_end() == b.replace("\r\n", "\n").trim_end()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_laravel_rust_version() {
        let table = r#"laravel-rust = { version = "0.2", features = ["database-postgres"] }"#;
        let plain = r#"laravel-rust = "0.3.1""#;
        let git = r#"laravel-rust = { git = "https://example.com/laravel-rust" }"#;

        assert_eq!(laravel_rust_version(table), Some("0.2"));
        assert_eq!(laravel_rust_version(plain), Some("0.3.1"));
        assert_eq!(laravel_rust_version(git), None);
    }

    #[test]
    fn dependency_names_must_match_exactly() {
        let manifest = "[dependencies]\nlaravel-rust-extra = \"1\"\n";

        assert!(dependency_line(manifest, "laravel-rust").is_none());
        assert!(dependency_line(manifest, "laravel-rust-extra").is_some());
    }

    #[test]
    fn adds_missing_dependencies_once() {
        let manifest = "[package]\nname = \"app\"\n\n[dependencies]\nserde = \"1\"\n";

        let updated = add_dependencies(manifest).unwrap().unwrap();

        assert!(updated.contains("[dependencies]\nqrcode = {"));
        assert!(updated.contains("\ntotp-rs = {"));
        assert!(updated.contains("serde = \"1\""));
        assert_eq!(add_dependencies(&updated).unwrap(), None);
    }

    #[test]
    fn keeps_dependencies_the_app_already_has() {
        let manifest = "[dependencies]\ntotp-rs = \"5\"\n";

        let updated = add_dependencies(manifest).unwrap().unwrap();

        assert!(updated.contains("totp-rs = \"5\""));
        assert_eq!(updated.matches("totp-rs").count(), 1);
        assert!(updated.contains("qrcode = {"));
    }

    #[test]
    fn requires_a_dependencies_table() {
        assert!(add_dependencies("[package]\nname = \"app\"\n").is_err());
    }

    #[test]
    fn registers_the_actions_module_once() {
        let lib = "mod app;\npub mod config;\n";

        let updated = register_actions_module(lib).unwrap().unwrap();

        assert!(updated.starts_with("pub mod actions;\nmod app;"));
        assert_eq!(register_actions_module(&updated).unwrap(), None);
    }

    #[test]
    fn compares_files_ignoring_line_endings() {
        assert!(same("a\r\nb\r\n", "a\nb"));
        assert!(!same("a\nb", "a\nc"));
    }

    #[test]
    fn every_skeleton_file_is_replaced_by_a_stub() {
        for frontend in Frontend::ALL {
            for (path, _) in skeleton(frontend) {
                assert!(
                    stubs(frontend).any(|(stub, _)| stub == path),
                    "{path} has no {} stub",
                    frontend.name()
                );
            }
        }
    }

    #[test]
    fn every_frontend_has_the_same_pages() {
        let pages = |frontend: Frontend| -> Vec<String> {
            let mut pages: Vec<String> = frontend
                .stubs()
                .iter()
                .filter_map(|(path, _)| path.strip_prefix("resources/js/pages/"))
                .map(|path| {
                    path.rsplit_once('.')
                        .map_or(path, |(stem, _)| stem)
                        .to_owned()
                })
                .collect();
            pages.sort();
            pages
        };

        for frontend in [Frontend::Vue, Frontend::Svelte] {
            assert_eq!(
                pages(frontend),
                pages(Frontend::React),
                "{} pages",
                frontend.name()
            );
        }
    }

    #[test]
    fn parses_frontend_names() {
        assert_eq!(Frontend::parse("vue"), Some(Frontend::Vue));
        assert_eq!(Frontend::parse("Svelte"), Some(Frontend::Svelte));
        assert_eq!(Frontend::parse("angular"), None);
    }
}
