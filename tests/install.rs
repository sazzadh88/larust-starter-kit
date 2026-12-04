use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs};

const MARKER: &str =
    "database/migrations/2026_12_04_000000_add_two_factor_columns_to_users_table.rs";

/// A fresh `laravel new --rust` application, reduced to the files the installer reads.
fn fresh_app() -> PathBuf {
    fresh_app_with("react")
}

/// A fresh application converted to `frontend` (react, vue, or svelte).
fn fresh_app_with(frontend: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    let app = env::temp_dir().join(format!(
        "larust-starter-kit-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));

    let _ = fs::remove_dir_all(&app);

    let kit = Path::new(env!("CARGO_MANIFEST_DIR"));
    copy_dir(&kit.join("tests/fixtures/app"), &app);
    copy_dir(&kit.join("skeleton/shared"), &app);
    copy_dir(&kit.join("skeleton").join(frontend), &app);
    fs::rename(app.join("Cargo.toml.fixture"), app.join("Cargo.toml")).unwrap();

    let adapter = match frontend {
        "vue" => "@inertiajs/vue3",
        "svelte" => "@inertiajs/svelte",
        _ => "@inertiajs/react",
    };
    let package = read(&app, "package.json").replace("@inertiajs/react", adapter);
    fs::write(app.join("package.json"), package).unwrap();

    app
}

fn install(app: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_larust-starter-kit"))
        .arg("install")
        .arg(app)
        .args(extra)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read(app: &Path, path: &str) -> String {
    fs::read_to_string(app.join(path)).unwrap()
}

/// The files the kit should write for `frontend`: the shared stubs plus that frontend's.
fn stubs(frontend: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();

    for set in ["shared", frontend] {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("stubs")
            .join(set);
        collect(&root, &root, &mut files);
    }

    files
}

fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();

        if path.is_dir() {
            collect(root, &path, files);
        } else {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            files.push((relative, fs::read_to_string(&path).unwrap()));
        }
    }
}

fn copy_dir(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());

        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            fs::create_dir_all(to).unwrap();
            fs::copy(&path, &target).unwrap();
        }
    }
}

#[test]
fn installs_into_a_fresh_application() {
    let app = fresh_app();

    let output = install(&app, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Fresh Laravel for Rust application detected (React)."));

    for (path, contents) in stubs("react") {
        assert_eq!(read(&app, &path), contents, "{path} wasn't installed");
    }

    assert!(!app.join(".starter-kit-backup").exists());
}

#[test]
fn registers_the_actions_module_and_dependencies() {
    let app = fresh_app();

    assert!(install(&app, &[]).status.success());

    let lib = read(&app, "src/lib.rs");
    assert!(lib.starts_with("pub mod actions;\nmod app;"));

    let manifest = read(&app, "Cargo.toml");
    assert!(
        manifest.contains(r#"totp-rs = { version = "6", features = ["gen_secret", "otpauth"] }"#)
    );
    assert!(manifest.contains(
        r#"qrcode = { version = "0.15", default-features = false, features = ["std", "svg"] }"#
    ));
    assert!(manifest.contains("laravel-rust = { version = \"0.2\""));
}

#[test]
fn refuses_a_directory_that_is_not_a_laravel_rust_application() {
    let app = env::temp_dir().join(format!(
        "larust-starter-kit-not-an-app-{}",
        std::process::id()
    ));
    fs::create_dir_all(&app).unwrap();
    fs::write(app.join("Cargo.toml"), "[package]\nname = \"other\"\n").unwrap();

    let output = install(&app, &[]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("isn't a Laravel for Rust application"));
    assert!(!app.join("src").exists());
}

#[test]
fn stops_before_changing_an_existing_application() {
    let app = fresh_app();
    let customized = "// my routes\n";
    fs::write(app.join("src/routes/web.rs"), customized).unwrap();

    let output = install(&app, &[]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("doesn't look like a fresh Laravel for Rust application"));
    assert!(stdout(&output).contains("  src/routes/web.rs"));
    assert!(stderr(&output).contains("--force"));
    assert_eq!(read(&app, "src/routes/web.rs"), customized);
    assert!(!app.join("src/actions").exists());
    assert!(!app.join(MARKER).exists());
}

#[test]
fn treats_extra_migrations_as_an_existing_application() {
    let app = fresh_app();
    fs::write(
        app.join("database/migrations/2026_01_01_000000_create_posts_table.rs"),
        "",
    )
    .unwrap();

    let output = install(&app, &[]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("2026_01_01_000000_create_posts_table.rs"));
}

#[test]
fn force_backs_up_changed_files_before_overwriting_them() {
    let app = fresh_app();
    let customized = "// my routes\n";
    fs::write(app.join("src/routes/web.rs"), customized).unwrap();

    let output = install(&app, &["--force"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_ne!(read(&app, "src/routes/web.rs"), customized);

    let backups: Vec<PathBuf> = fs::read_dir(app.join(".starter-kit-backup"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();

    assert_eq!(backups.len(), 1);
    assert_eq!(
        fs::read_to_string(backups[0].join("src/routes/web.rs")).unwrap(),
        customized
    );
    assert!(!backups[0].join("src/models/user.rs").exists());
}

#[test]
fn detects_an_existing_installation() {
    let app = fresh_app();
    assert!(install(&app, &[]).status.success());

    let output = install(&app, &[]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("already installed"));
}

#[test]
fn reinstalling_with_force_does_not_duplicate_changes() {
    let app = fresh_app();
    assert!(install(&app, &[]).status.success());

    let output = install(&app, &["--force"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stdout(&output).contains("updated"));
    assert_eq!(
        read(&app, "src/lib.rs").matches("pub mod actions;").count(),
        1
    );
    assert_eq!(read(&app, "Cargo.toml").matches("totp-rs").count(), 1);
    assert!(!app.join(".starter-kit-backup").exists());
}

#[test]
fn warns_about_an_unsupported_laravel_rust_version() {
    let app = fresh_app();
    let manifest = read(&app, "Cargo.toml").replace("version = \"0.2\"", "version = \"0.3\"");
    fs::write(app.join("Cargo.toml"), manifest).unwrap();

    let output = install(&app, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("targets laravel-rust 0.2, but the application uses 0.3"));
}

#[test]
fn rejects_unknown_commands_and_options() {
    let unknown_command = Command::new(env!("CARGO_BIN_EXE_larust-starter-kit"))
        .arg("uninstall")
        .output()
        .unwrap();
    let unknown_option = install(&fresh_app(), &["--yes"]);

    assert!(!unknown_command.status.success());
    assert!(stderr(&unknown_command).contains("unknown command `uninstall`"));
    assert!(!unknown_option.status.success());
    assert!(stderr(&unknown_option).contains("unknown option `--yes`"));
}

#[test]
fn prints_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_larust-starter-kit"))
        .arg("--help")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(stdout(&output).contains("Usage: larust-starter-kit install"));
}

#[test]
fn installs_vue_pages_into_a_vue_application() {
    let app = fresh_app_with("vue");

    let output = install(&app, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Fresh Laravel for Rust application detected (Vue)."));

    for (path, contents) in stubs("vue") {
        assert_eq!(read(&app, &path), contents, "{path} wasn't installed");
    }

    assert!(app.join("resources/js/pages/auth/Login.vue").exists());
    assert!(!app.join("resources/js/pages/auth/Login.tsx").exists());
}

#[test]
fn installs_svelte_pages_into_a_svelte_application() {
    let app = fresh_app_with("svelte");

    let output = install(&app, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Fresh Laravel for Rust application detected (Svelte)."));

    for (path, contents) in stubs("svelte") {
        assert_eq!(read(&app, &path), contents, "{path} wasn't installed");
    }

    assert!(app.join("resources/js/pages/auth/Login.svelte").exists());
    assert!(!app.join("resources/js/pages/auth/Login.tsx").exists());
}

#[test]
fn requires_an_inertia_frontend() {
    let app = fresh_app();
    let package = read(&app, "package.json").replace("\"@inertiajs/react\"", "\"left-pad\"");
    fs::write(app.join("package.json"), package).unwrap();

    let output = install(&app, &[]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("Couldn't find an Inertia frontend in package.json"));
    assert!(!app.join(MARKER).exists());
}

#[test]
fn asks_which_frontend_when_there_are_several() {
    let app = fresh_app();
    let package = read(&app, "package.json").replace(
        "\"@inertiajs/react\": \"^3.8.0\",",
        "\"@inertiajs/react\": \"^3.8.0\",\n        \"@inertiajs/vue3\": \"^3.8.0\",",
    );
    fs::write(app.join("package.json"), package).unwrap();

    let ambiguous = install(&app, &[]);

    assert!(!ambiguous.status.success());
    assert!(stderr(&ambiguous).contains("more than one Inertia frontend"));

    let chosen = install(&app, &["--frontend", "vue"]);

    assert!(chosen.status.success(), "{}", stderr(&chosen));
    assert!(app.join("resources/js/pages/auth/Login.vue").exists());
}

#[test]
fn warns_when_the_chosen_frontend_is_not_installed() {
    let app = fresh_app();

    let output = install(&app, &["--frontend", "svelte"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("doesn't depend on @inertiajs/svelte"));
}

#[test]
fn rejects_unknown_frontends() {
    let output = install(&fresh_app(), &["--frontend", "angular"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("unknown frontend `angular`"));
}
