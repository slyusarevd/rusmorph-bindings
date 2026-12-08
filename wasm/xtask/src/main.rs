use serde::Deserialize;
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TARGET: &str = "wasm32-unknown-unknown";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    target_directory: PathBuf,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
}

fn output(command: &mut Command) -> Result<String> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!("{command:?}: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn run(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .map_err(|error| format!("{command:?}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?}: {status}").into())
    }
}

fn strip_generated_comments(path: &Path) -> Result<()> {
    let source = fs::read_to_string(path)?;
    let mut cleaned = String::with_capacity(source.len());
    let mut in_jsdoc = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if in_jsdoc || trimmed.starts_with("/**") {
            in_jsdoc = !trimmed.ends_with("*/");
            continue;
        }
        if trimmed.starts_with("// ")
            || matches!(trimmed, "/* tslint:disable */" | "/* eslint-disable */")
        {
            continue;
        }
        if trimmed.is_empty() && (cleaned.is_empty() || cleaned.ends_with("\n\n")) {
            continue;
        }
        cleaned.push_str(line);
        cleaned.push('\n');
    }
    fs::write(path, cleaned)?;
    Ok(())
}

fn main() -> Result<()> {
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let repository = module.parent().unwrap();
    env::set_current_dir(module)?;
    let cargo = env!("CARGO");
    let metadata: Metadata = serde_json::from_str(&output(Command::new(cargo).args([
        "metadata",
        "--locked",
        "--no-deps",
        "--format-version",
        "1",
    ]))?)?;
    let package = metadata
        .packages
        .iter()
        .find(|p| p.name == "rusmorph-wasm")
        .ok_or("в Cargo.toml отсутствует пакет rusmorph-wasm")?;
    let sysroot = PathBuf::from(output(Command::new("rustc").args(["--print", "sysroot"]))?);
    let cargo_home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".cargo")))
        .ok_or("не удалось определить каталог Cargo")?;
    let mappings = [
        (cargo_home.as_path(), "/cargo"),
        (&sysroot, "/rust"),
        (module, "/rusmorph-wasm"),
    ];
    let flags =
        mappings.map(|(path, alias)| format!("--remap-path-prefix={}={alias}", path.display()));
    run(Command::new(cargo)
        .args([
            "build",
            "--release",
            "--locked",
            "--lib",
            "-p",
            &package.name,
            "--target",
            TARGET,
        ])
        .env("CARGO_ENCODED_RUSTFLAGS", flags.join("\x1f")))?;

    let binary = metadata
        .target_directory
        .join(TARGET)
        .join("release/rusmorph_wasm.wasm");
    let destination = repository
        .join("packages")
        .join(&package.version)
        .join("wasm");
    fs::create_dir_all(&destination)?;
    run(Command::new("wasm-bindgen")
        .args(["--target", "web", "--out-name", "rusmorph", "--out-dir"])
        .arg(&destination)
        .arg(binary))?;
    for file in ["rusmorph.js", "rusmorph.d.ts"] {
        strip_generated_comments(&destination.join(file))?;
    }
    fs::remove_file(destination.join("rusmorph_bg.wasm.d.ts"))?;
    for file in ["README.md", "LICENSES.txt"] {
        fs::copy(module.join(file), destination.join(file))?;
    }
    println!("Готовая сборка: {}", destination.display());
    Ok(())
}
