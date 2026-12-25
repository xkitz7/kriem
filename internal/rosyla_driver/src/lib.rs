use clap::{Parser, Subcommand};
use rosyla_lex::lex;
use rosyla_lower::emit_llvm_ir;
use rosyla_parse::{parse, render_diagnostic};
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_CONFIG: &str = "[main]\n\
name = \"\"\n\
author = \"\"\n\
description = \"\"\n\
version = \"0.1.0\"\n\
edition = \"2024\"\n\n\
[dependencies]\n";

#[salsa::input]
pub struct SourceFile {
    pub path: String,
    pub text: String,
}

#[salsa::tracked(returns(copy))]
pub fn source_len(db: &dyn salsa::Database, file: SourceFile) -> usize {
    file.text(db).len()
}

#[salsa::db]
#[derive(Clone, Default)]
pub struct DriverDatabase {
    storage: salsa::Storage<Self>,
}

#[derive(Parser)]
#[command(
    name = "rosyla",
    version,
    about = "The Rosyla compiler",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct Cli {
    #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
    help: Option<bool>,

    #[arg(long = "version", short = 'v', action = clap::ArgAction::Version)]
    version: Option<bool>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize Rosyla project files in the current directory
    #[command(disable_help_flag = true)]
    Init {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
    },
    /// Build a Rosyla project
    #[command(disable_help_flag = true)]
    Build {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
        #[arg(default_value = ".")]
        path: String,
    },
    /// Compile and run a Rosyla project
    #[command(disable_help_flag = true)]
    Run {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
        #[arg(default_value = ".")]
        path: String,
    },
    /// Check source memory safety without compiling
    #[command(disable_help_flag = true)]
    Check {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
        #[arg(default_value = ".")]
        path: String,
    },
    /// Remove generated build artifacts
    #[command(disable_help_flag = true)]
    Clean {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
        #[arg(default_value = ".")]
        path: String,
    },
    /// Print project metadata
    #[command(disable_help_flag = true)]
    Report {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
        #[arg(default_value = ".")]
        path: String,
    },
    /// Create a new Rosyla project
    #[command(disable_help_flag = true)]
    New {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help)]
        help: Option<bool>,
        name: String,
    },
    /// Show the Rosyla easter egg
    #[command(disable_help_flag = true)]
    Cute {
        #[arg(long = "help", short = 'h', short_alias = '?', action = clap::ArgAction::Help, default_value_t = false)]
        help: bool,
    },
}

pub fn run() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Cute { .. }) => println!("Thank you! ^_^"),
        Some(Commands::Init { .. }) => init(Path::new(".")),
        Some(Commands::Build { path, .. }) => {
            let _ = build(&path);
        }
        Some(Commands::Run { path, .. }) => run_project(&path),
        Some(Commands::Check { path, .. }) => check(&path),
        Some(Commands::Clean { path, .. }) => clean(&path),
        Some(Commands::Report { path, .. }) => report(&path),
        Some(Commands::New { name, .. }) => new_project(&name),
        None => println!("Rosyla - use --help to list commands"),
    }
}

fn resolve_project(path: &str) -> (PathBuf, PathBuf) {
    let input = Path::new(path);
    if input.is_dir() {
        let root = input.to_path_buf();
        let source = root.join("src").join("main.km");
        (root, source)
    } else if input.is_file() {
        let source = input.to_path_buf();
        let parent = source
            .parent()
            .unwrap_or_else(|| Path::new("."));
        let root = if parent.ends_with("src") {
            parent
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf()
        } else {
            parent.to_path_buf()
        };
        (root, source)
    } else {
        let root = input.to_path_buf();
        (root.clone(), root.join("src").join("main.km"))
    }
}

fn resolve_source_path(path: &Path) -> PathBuf {
    let (_, source) = resolve_project(&path.to_string_lossy());
    source
}

fn project_root(path: &str) -> PathBuf {
    resolve_project(path).0
}

fn init(root: &Path) {
    if let Err(error) = fs::create_dir_all(root.join("src")) {
        eprintln!("Could not create project directories: {error}");
        return;
    }
    let config = root.join("build.cfg");
    if !config.exists() {
        if let Err(error) = fs::write(&config, DEFAULT_CONFIG) {
            eprintln!("Could not write {}: {error}", config.display());
            return;
        }
    }
    let source = resolve_source_path(root);
    if !source.exists() {
        if let Err(error) = fs::write(&source, "// Main program\n") {
            eprintln!("Could not write {}: {error}", source.display());
            return;
        }
    }
    println!("Initialized Rosyla project at {}", root.display());
}

fn new_project(name: &str) {
    let root = Path::new(name);
    if root.exists() {
        eprintln!("{} already exists", root.display());
        return;
    }
    init(root);
}

fn check(path: &str) {
    let file_path = resolve_source_path(Path::new(path));

    match fs::read_to_string(&file_path) {
        Ok(text) => {
            let db = DriverDatabase::default();
            let _lexed = lex(&text).count();
            let (_ast, parse_diagnostics) = parse(&text);
            for diagnostic in parse_diagnostics {
                eprint!(
                    "{}",
                    render_diagnostic(&file_path.display().to_string(), &text, &diagnostic)
                );
            }
            let file = SourceFile::new(&db, file_path.display().to_string(), text);
            println!(
                "Memory-safety analysis requested for {} ({} bytes; safety frontend not implemented; no compilation performed)",
                file_path.display(),
                source_len(&db, file)
            );
        }
        Err(error) => eprintln!("Could not read {}: {error}", file_path.display()),
    }
}

fn build(path: &str) -> bool {
    let input = Path::new(path);
    let root = project_root(path);
    let source = resolve_source_path(input);
    let text = match fs::read_to_string(&source) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Could not read {}: {error}", source.display());
            return false;
        }
    };
    let (ast, diagnostics) = parse(&text);
    for diagnostic in &diagnostics {
        eprint!(
            "{}",
            render_diagnostic(&source.display().to_string(), &text, diagnostic)
        );
    }
    if !diagnostics.is_empty() {
        eprintln!("Build stopped due to parser diagnostics.");
        return false;
    }

    let ir = emit_llvm_ir(&ast);
    let build_dir = root.join("build");
    if let Err(error) = fs::create_dir_all(&build_dir) {
        eprintln!("Could not create {}: {error}", build_dir.display());
        return false;
    }
    let object = build_dir.join("main.o");
    let mut clang = std::process::Command::new("clang");
    let clang = clang
        .arg("-w")
        .args(["-c", "-o"])
        .arg(&object)
        .arg("-x")
        .arg("ir")
        .arg("-")
        .env("CLANG_NO_DEFAULT_CONFIG", "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn();

    match clang {
        Ok(mut child) => {
            use std::io::Write;
            if let Some(mut stdin) = child.stdin.take() {
                if let Err(error) = stdin.write_all(ir.as_bytes()) {
                    eprintln!("x Error!: could not send LLVM IR to clang: {error}");
                    let _ = child.kill();
                    return false;
                }
            }
            match child.wait_with_output() {
                Ok(output) if output.status.success() => {}
                Ok(output) => eprintln!(
                    "x Error!: clang failed with status {}\n\n  ==> {}\n{}",
                    output.status,
                    object.display(),
                    String::from_utf8_lossy(&output.stderr)
                ),
                Err(error) => eprintln!("x Error!: could not wait for clang: {error}"),
            }
        }
        Err(error) => eprintln!(
            "x Error!: could not run clang: {error}\n\n  ==> {}\n",
            object.display()
        ),
    }

    if !object.is_file() {
        return false;
    }
    let executable = build_dir.join(if cfg!(windows) { "main.exe" } else { "main" });
    match std::process::Command::new("clang")
        .arg(&object)
        .arg("-o")
        .arg(&executable)
        .status()
    {
        Ok(status) if status.success() => true,
        Ok(status) => {
            eprintln!("x Error!: linker failed with status {status}");
            false
        }
        Err(error) => {
            eprintln!("x Error!: could not run system linker: {error}");
            false
        }
    }
}

fn run_project(path: &str) {
    if !build(path) {
        return;
    }
    let root = project_root(path);
    let executable = root
        .join("build")
        .join(if cfg!(windows) { "main.exe" } else { "main" });
    match std::process::Command::new(&executable).status() {
        Ok(_) => {}
        Err(error) => eprintln!(
            "x Error!: could not run {}\n\n  ==> {}\n",
            error,
            executable.display()
        ),
    }
}

fn clean(path: &str) {
    let root = project_root(path);
    let build_dir = root.join("build");
    match fs::remove_dir_all(&build_dir) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let _ = root;
        }
        Err(error) => eprintln!(
            "x Error!: could not clean {}\n\n  ==> {}\n",
            error,
            build_dir.display()
        ),
    }
}

fn report(path: &str) {
    let root = project_root(path);
    let config = root.join("build.cfg");
    match fs::read_to_string(&config) {
        Ok(text) => println!("Project: {}\n{}", root.display(), text),
        Err(error) => eprintln!("Could not read {}: {error}", config.display()),
    }
}

#[salsa::db]
impl salsa::Database for DriverDatabase {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_length_is_available_from_salsa() {
        let db = DriverDatabase::default();
        let file = SourceFile::new(&db, "main.km".to_owned(), "let x = 1;".to_owned());
        assert_eq!(source_len(&db, file), 10);
    }

    #[test]
    fn init_creates_project_files() {
        let temp = std::env::temp_dir().join(format!("rosyla-init-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        init(&temp);
        assert!(temp.join("build.cfg").is_file());
        assert!(temp.join("src/main.km").is_file());
        fs::remove_dir_all(temp).unwrap();
    }
}
