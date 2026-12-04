mod ast;
mod builtins;
mod error;
mod host;
mod json;
mod lexer;
mod pack;
mod parser;
mod runtime;
mod value;
mod winapp;

use error::Signal;
use runtime::Runtime;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const COLOR_RED: &str = "\x1b[31;1m";
const COLOR_GREEN: &str = "\x1b[32;1m";
const COLOR_YELLOW: &str = "\x1b[33;1m";
const COLOR_CYAN: &str = "\x1b[36;1m";
const COLOR_DIM: &str = "\x1b[90m";
const COLOR_BOLD: &str = "\x1b[1m";
const COLOR_RESET: &str = "\x1b[0m";

const VERSION: &str = env!("CARGO_PKG_VERSION");

const WEB_MAIN: &str = r#"import "kexco";

let port = env_get("KEX_PORT") == null ? 8080 : parse_num(env_get("KEX_PORT"));
let bind_host = env_get("KEX_HOST") == null ? "127.0.0.1" : env_get("KEX_HOST");

server_static("public", "/");

server_route("GET", "/api/hello", (request) => {
    return json_response({
        "ok": true,
        "message": "Hello from Kex",
        "path": request.path
    });
});

server_route("POST", "/api/echo", (request) => {
    return json_response({
        "ok": true,
        "echo": request.body
    });
});

let bound = server_listen(port, bind_host);
kxout("Kex web server listening on http://" + bound.address);
server_run(50);
"#;

const WEB_INDEX: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Kex Web Starter</title>
  <link rel="stylesheet" href="/styles.css">
</head>
<body>
  <main>
    <h1>Kex Web Starter</h1>
    <p id="message">Loading...</p>
    <form id="echo-form">
      <input id="echo-input" placeholder="Type something">
      <button type="submit">Send</button>
    </form>
    <pre id="echo-result"></pre>
  </main>
  <script>
    fetch('/api/hello')
      .then((res) => res.json())
      .then((data) => { document.getElementById('message').textContent = data.message; });

    document.getElementById('echo-form').addEventListener('submit', async (event) => {
      event.preventDefault();
      const text = document.getElementById('echo-input').value;
      const res = await fetch('/api/echo', { method: 'POST', body: text });
      const data = await res.json();
      document.getElementById('echo-result').textContent = JSON.stringify(data, null, 2);
    });
  </script>
</body>
</html>
"#;

const WEB_CSS: &str = r#":root {
  color-scheme: dark;
  font-family: system-ui, sans-serif;
}
body {
  margin: 0;
  min-height: 100vh;
  display: grid;
  place-items: center;
  background: #101218;
  color: #f5f7fb;
}
main {
  width: min(560px, 90vw);
  padding: 32px;
  border-radius: 18px;
  background: #1b1f2a;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.4);
}
input, button {
  font: inherit;
  padding: 10px 12px;
  border-radius: 8px;
  border: 1px solid #3a4256;
}
input { background: #10131b; color: inherit; }
button { background: #4f8cff; border-color: #4f8cff; cursor: pointer; }
pre { white-space: pre-wrap; color: #9de2b2; }
"#;

const APP_MAIN: &str = r#"import "magicwand";

let win = window("My Kex App", 640, 420);

let heading = label(win, "Hello from Kex", 24, 20, 560, 34);
let name = field(win, "", 24, 92, 360, 30);
let greet = button(win, "Greet", 396, 92, 120, 30);
let reply = label(win, "Type a name and press Greet.", 24, 140, 560, 24);

on_click(greet, () => {
    let who = get_text(name);
    if (who == "") {
        who = "world";
    }
    set_text(reply, "Hello, " + who + "!");
});

run(win);
"#;

fn main() {
    let args: Vec<String> = env::args().collect();
    let code = match args.len() {
        0 | 1 => {
            if args.len() == 1 && is_version_flag(&args[0]) {
                banner();
                0
            } else {
                usage();
                0
            }
        }
        _ => dispatch(&args[1..]),
    };
    exit(code);
}

fn is_version_flag(arg: &str) -> bool {
    matches!(arg, "-v" | "--version" | "version")
}

fn banner() {
    println!("{}KEXDRUN Engine v{}{}", COLOR_CYAN, VERSION, COLOR_RESET);
}

fn usage() {
    println!(
        "{}KEXDRUN Engine v{} {} - the Kex programming language{}",
        COLOR_CYAN, VERSION, COLOR_BOLD, COLOR_RESET
    );
    println!();
    println!("{}USAGE{}", COLOR_BOLD, COLOR_RESET);
    println!("  kex <file.kx>              run a script");
    println!("  kex run <file.kx>          run a script");
    println!("  kex check <file.kx>        parse a script without running it");
    println!("  kex build [path]           validate every .kx file in a script or project");
    println!("  kex test [path]            run .kx test scripts and report a summary");
    println!("  kex fmt [--check] [path]   apply conservative whitespace formatting");
    println!("  kex serve <file.kx>        run a web backend with KEX_PORT/KEX_HOST");
    println!("  kex new web <dir>          scaffold a starter website");
    println!("  kex new app <dir>          scaffold a native Windows app");
    println!("  kex builtins               list the standard library");
    println!("  kex pack <subcommand>      manage kex libraries");
    println!("  kex version                print the version");
    println!();
    println!("{}EXAMPLES{}", COLOR_BOLD, COLOR_RESET);
    println!("  kex main.kx");
    println!("  kex new web my-site");
    println!("  kex new app my-app");
    println!("  kex serve my-site/main.kx --port 8080");
    println!("  kex pack install kexco");
    println!("  kex pack list");
    println!();
    println!(
        "{}GETTING STARTED{}  kex pack install kexco",
        COLOR_DIM, COLOR_RESET
    );
}

fn dispatch(args: &[String]) -> i32 {
    match args[0].as_str() {
        "run" => match args.get(1) {
            Some(path) => run_script(Path::new(path)),
            None => {
                eprintln!("{}kex run{} expects a file path", COLOR_RED, COLOR_RESET);
                2
            }
        },
        "check" => match args.get(1) {
            Some(path) => check_script(Path::new(path)),
            None => {
                eprintln!("{}kex check{} expects a file path", COLOR_RED, COLOR_RESET);
                2
            }
        },
        "build" => build_command(&args[1..]),
        "test" => test_command(&args[1..]),
        "fmt" | "format" => fmt_command(&args[1..]),
        "builtins" | "stdlib" => {
            list_builtins();
            0
        }
        "serve" => serve_command(&args[1..]),
        "new" => new_command(&args[1..]),
        "pack" | "kx" | "pkg" => pack_command(&args[1..]),
        "help" | "--help" | "-h" => {
            usage();
            0
        }
        "version" | "-v" | "--version" => {
            banner();
            0
        }
        other if other.starts_with('-') => {
            eprintln!("{}unknown option '{}'{}", COLOR_RED, other, COLOR_RESET);
            usage();
            2
        }
        other => run_script(Path::new(other)),
    }
}

fn check_script(path: &Path) -> i32 {
    let source = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!(
                "{}Kex Error{}: cannot read '{}': {}",
                COLOR_RED,
                COLOR_RESET,
                path.display(),
                e
            );
            return 1;
        }
    };
    let mut rt = Runtime::new();
    match rt.check_source(&source) {
        Ok(()) => {
            println!(
                "{}ok{} {} parses cleanly",
                COLOR_GREEN,
                COLOR_RESET,
                path.display()
            );
            0
        }
        Err(e) => {
            eprintln!(
                "{}Kex {} Error{} [Line {}, Column {}]: {}",
                COLOR_RED, e.phase, COLOR_RESET, e.line, e.col, e.message
            );
            1
        }
    }
}

fn collect_kx_files(path: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_file() {
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("kx"))
            .unwrap_or(false)
        {
            files.push(path.to_path_buf());
        }
        return Ok(());
    }
    if !path.is_dir() {
        return Err(format!("cannot find '{}'", path.display()));
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map_err(|e| format!("cannot read '{}': {}", path.display(), e))?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            let skip = entry
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| {
                    matches!(
                        name,
                        "target" | ".git" | "node_modules" | "Output" | ".vscode"
                    )
                })
                .unwrap_or(false);
            if !skip {
                collect_kx_files(&entry, files)?;
            }
        } else {
            collect_kx_files(&entry, files)?;
        }
    }
    Ok(())
}

fn build_command(args: &[String]) -> i32 {
    let target = args
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut files = Vec::new();
    if let Err(e) = collect_kx_files(&target, &mut files) {
        eprintln!("{}kex build{}: {}", COLOR_RED, COLOR_RESET, e);
        return 2;
    }
    if files.is_empty() {
        eprintln!(
            "{}kex build{}: no .kx files found under '{}'",
            COLOR_RED,
            COLOR_RESET,
            target.display()
        );
        return 2;
    }

    let mut failures = 0;
    for file in &files {
        let source = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => {
                failures += 1;
                eprintln!(
                    "{}error{} {}: cannot read file: {}",
                    COLOR_RED,
                    COLOR_RESET,
                    file.display(),
                    e
                );
                continue;
            }
        };
        let mut rt = Runtime::new();
        match rt.check_source(&source) {
            Ok(()) => {
                println!("{}ok{} {}", COLOR_GREEN, COLOR_RESET, file.display());
            }
            Err(e) => {
                failures += 1;
                eprintln!(
                    "{}error{} {}:{}:{}: {}: {}",
                    COLOR_RED,
                    COLOR_RESET,
                    file.display(),
                    e.line,
                    e.col,
                    e.phase,
                    e.message
                );
            }
        }
    }

    println!();
    if failures == 0 {
        println!(
            "{}build ok{} {} file(s) validated",
            COLOR_GREEN,
            COLOR_RESET,
            files.len()
        );
        0
    } else {
        eprintln!(
            "{}build failed{} {} of {} file(s) reported errors",
            COLOR_RED,
            COLOR_RESET,
            failures,
            files.len()
        );
        1
    }
}

fn test_command(args: &[String]) -> i32 {
    let target = args.first().map(PathBuf::from).unwrap_or_else(|| {
        if Path::new("tests").is_dir() {
            PathBuf::from("tests")
        } else {
            PathBuf::from(".")
        }
    });
    let mut files = Vec::new();
    if let Err(e) = collect_kx_files(&target, &mut files) {
        eprintln!("{}kex test{}: {}", COLOR_RED, COLOR_RESET, e);
        return 2;
    }
    if files.is_empty() {
        eprintln!(
            "{}kex test{}: no .kx files found under '{}'",
            COLOR_RED,
            COLOR_RESET,
            target.display()
        );
        return 2;
    }

    let mut passed = 0;
    let mut failed = 0;
    for file in &files {
        let source = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => {
                failed += 1;
                eprintln!(
                    "{}FAIL{} {}: cannot read file: {}",
                    COLOR_RED,
                    COLOR_RESET,
                    file.display(),
                    e
                );
                continue;
            }
        };
        let mut rt = Runtime::new();
        rt.script_dir = fs::canonicalize(file)
            .ok()
            .and_then(|full| full.parent().map(|parent| parent.to_path_buf()))
            .unwrap_or_else(|| {
                file.parent()
                    .map(|parent| parent.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("."))
            });
        rt.host = host::attach(&host_search_dirs(&rt.script_dir));
        match rt.run_source(&source) {
            Ok(_) | Err(Signal::Exit(0)) => {
                passed += 1;
                println!("{}ok{} {}", COLOR_GREEN, COLOR_RESET, file.display());
            }
            Err(Signal::Exit(code)) => {
                failed += 1;
                eprintln!(
                    "{}FAIL{} {}: exited with code {}",
                    COLOR_RED,
                    COLOR_RESET,
                    file.display(),
                    code
                );
            }
            Err(signal) => {
                failed += 1;
                eprintln!(
                    "{}FAIL{} {}: {}",
                    COLOR_RED,
                    COLOR_RESET,
                    file.display(),
                    signal.message()
                );
            }
        }
    }

    println!();
    println!(
        "{} passed, {} failed, {} total",
        passed,
        failed,
        passed + failed
    );
    if failed == 0 {
        0
    } else {
        1
    }
}

fn fmt_command(args: &[String]) -> i32 {
    let mut check_only = false;
    let mut targets: Vec<PathBuf> = Vec::new();
    for arg in args {
        if arg == "--check" {
            check_only = true;
        } else if arg.starts_with('-') {
            eprintln!(
                "{}kex fmt{}: unknown option '{}'",
                COLOR_RED, COLOR_RESET, arg
            );
            return 2;
        } else {
            targets.push(PathBuf::from(arg));
        }
    }
    if targets.is_empty() {
        targets.push(PathBuf::from("."));
    }

    let mut files = Vec::new();
    for target in &targets {
        if let Err(e) = collect_kx_files(target, &mut files) {
            eprintln!("{}kex fmt{}: {}", COLOR_RED, COLOR_RESET, e);
            return 2;
        }
    }
    files.sort();
    files.dedup();
    if files.is_empty() {
        eprintln!("{}kex fmt{}: no .kx files found", COLOR_RED, COLOR_RESET);
        return 2;
    }

    let mut changed = 0;
    for file in &files {
        let source = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => {
                eprintln!(
                    "{}kex fmt{}: cannot read '{}': {}",
                    COLOR_RED,
                    COLOR_RESET,
                    file.display(),
                    e
                );
                return 1;
            }
        };
        let formatted = format_source(&source);
        if formatted == source {
            continue;
        }
        changed += 1;
        if check_only {
            println!(
                "{}needs formatting{} {}",
                COLOR_YELLOW,
                COLOR_RESET,
                file.display()
            );
        } else {
            match fs::write(file, formatted) {
                Ok(()) => println!("{}formatted{} {}", COLOR_GREEN, COLOR_RESET, file.display()),
                Err(e) => {
                    eprintln!(
                        "{}kex fmt{}: cannot write '{}': {}",
                        COLOR_RED,
                        COLOR_RESET,
                        file.display(),
                        e
                    );
                    return 1;
                }
            }
        }
    }

    if check_only {
        if changed == 0 {
            println!(
                "{}format ok{} {} file(s) checked",
                COLOR_GREEN,
                COLOR_RESET,
                files.len()
            );
            0
        } else {
            eprintln!(
                "{}format needed{} {} of {} file(s)",
                COLOR_RED,
                COLOR_RESET,
                changed,
                files.len()
            );
            1
        }
    } else {
        println!(
            "{}format done{} {} file(s) changed, {} file(s) checked",
            COLOR_GREEN,
            COLOR_RESET,
            changed,
            files.len()
        );
        0
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FmtState {
    Normal,
    LineComment,
    BlockComment,
    Single,
    Double,
    Backtick,
    Escape,
}

struct FmtScanner {
    state: FmtState,
    escaped_from: FmtState,
}

impl FmtScanner {
    fn new() -> Self {
        FmtScanner {
            state: FmtState::Normal,
            escaped_from: FmtState::Normal,
        }
    }

    fn scan_line(&mut self, line: &str) {
        let chars: Vec<char> = line.chars().collect();
        let mut index = 0;
        while index < chars.len() {
            let ch = chars[index];
            match self.state {
                FmtState::Normal => {
                    if ch == '/' && chars.get(index + 1) == Some(&'/') {
                        self.state = FmtState::LineComment;
                        break;
                    } else if ch == '/' && chars.get(index + 1) == Some(&'*') {
                        self.state = FmtState::BlockComment;
                        index += 2;
                        continue;
                    } else if ch == '\'' {
                        self.state = FmtState::Single;
                    } else if ch == '"' {
                        self.state = FmtState::Double;
                    } else if ch == '`' {
                        self.state = FmtState::Backtick;
                    }
                }
                FmtState::Single => {
                    if ch == '\\' {
                        self.escaped_from = FmtState::Single;
                        self.state = FmtState::Escape;
                    } else if ch == '\'' {
                        self.state = FmtState::Normal;
                    }
                }
                FmtState::Double => {
                    if ch == '\\' {
                        self.escaped_from = FmtState::Double;
                        self.state = FmtState::Escape;
                    } else if ch == '"' {
                        self.state = FmtState::Normal;
                    }
                }
                FmtState::Backtick => {
                    if ch == '\\' {
                        self.escaped_from = FmtState::Backtick;
                        self.state = FmtState::Escape;
                    } else if ch == '`' {
                        self.state = FmtState::Normal;
                    }
                }
                FmtState::Escape => {
                    self.state = self.escaped_from;
                }
                FmtState::BlockComment => {
                    if ch == '*' && chars.get(index + 1) == Some(&'/') {
                        self.state = FmtState::Normal;
                        index += 2;
                        continue;
                    }
                }
                FmtState::LineComment => break,
            }
            index += 1;
        }

        if self.state == FmtState::LineComment {
            self.state = FmtState::Normal;
        }
    }

    fn can_trim(&self) -> bool {
        !matches!(
            self.state,
            FmtState::Single | FmtState::Double | FmtState::Backtick | FmtState::Escape
        )
    }
}

fn format_source(source: &str) -> String {
    let crlf = source.contains("\r\n");
    let mut scanner = FmtScanner::new();
    let mut lines: Vec<String> = Vec::new();
    for raw in source.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        scanner.scan_line(line);
        let trimmed = if scanner.can_trim() {
            line.trim_end_matches([' ', '\t'])
        } else {
            line
        };
        lines.push(trimmed.to_string());
    }
    while lines.last().map(|line| line.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    let mut out = lines.join(if crlf { "\r\n" } else { "\n" });
    if !out.is_empty() {
        out.push_str(if crlf { "\r\n" } else { "\n" });
    }
    out
}

fn serve_command(args: &[String]) -> i32 {
    let Some(file) = args.first() else {
        eprintln!("{}kex serve{} expects a file path", COLOR_RED, COLOR_RESET);
        return 2;
    };

    let mut port = env::var("KEX_PORT").unwrap_or_else(|_| "8080".to_string());
    let mut bind = env::var("KEX_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let mut root: Option<PathBuf> = None;
    let mut index = 1;

    while index < args.len() {
        let arg = &args[index];
        if let Some(value) = arg.strip_prefix("--port=") {
            port = value.to_string();
        } else if let Some(value) = arg.strip_prefix("--host=") {
            bind = value.to_string();
        } else if let Some(value) = arg.strip_prefix("--root=") {
            root = Some(PathBuf::from(value));
        } else {
            match arg.as_str() {
                "--port" | "-p" => {
                    index += 1;
                    let Some(value) = args.get(index) else {
                        eprintln!(
                            "{}kex serve{} --port expects a number",
                            COLOR_RED, COLOR_RESET
                        );
                        return 2;
                    };
                    port = value.clone();
                }
                "--host" | "-H" => {
                    index += 1;
                    let Some(value) = args.get(index) else {
                        eprintln!(
                            "{}kex serve{} --host expects an address",
                            COLOR_RED, COLOR_RESET
                        );
                        return 2;
                    };
                    bind = value.clone();
                }
                "--root" => {
                    index += 1;
                    let Some(value) = args.get(index) else {
                        eprintln!(
                            "{}kex serve{} --root expects a directory",
                            COLOR_RED, COLOR_RESET
                        );
                        return 2;
                    };
                    root = Some(PathBuf::from(value));
                }
                other => {
                    eprintln!(
                        "{}kex serve{} unknown option '{}'",
                        COLOR_RED, COLOR_RESET, other
                    );
                    return 2;
                }
            }
        }
        index += 1;
    }

    let path = Path::new(file);
    if !path.is_file() {
        eprintln!(
            "{}Kex System Error{}: unable to locate target file '{}'",
            COLOR_RED,
            COLOR_RESET,
            path.display()
        );
        return 1;
    }

    let base = fs::canonicalize(path)
        .ok()
        .and_then(|full| full.parent().map(|parent| parent.to_path_buf()))
        .unwrap_or_else(|| {
            path.parent()
                .map(|parent| parent.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."))
        });
    let root = root
        .map(|value| fs::canonicalize(&value).unwrap_or(value))
        .unwrap_or(base);

    env::set_var("KEX_PORT", &port);
    env::set_var("KEX_HOST", &bind);
    env::set_var("KEXCO_ROOT", &root);

    println!(
        "{}serving{} {} on http://{}:{} (static root {})",
        COLOR_CYAN,
        COLOR_RESET,
        path.display(),
        bind,
        port,
        root.display()
    );
    run_script(path)
}

fn new_command(args: &[String]) -> i32 {
    match args.first().map(|value| value.as_str()) {
        Some("web") | None => {
            let directory = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("webapp"));
            scaffold_web(&directory)
        }
        Some("app") | Some("windows") | Some("desktop") => {
            let directory = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("app"));
            scaffold_app(&directory)
        }
        Some(other) => {
            eprintln!(
                "{}kex new{} unknown template '{}'",
                COLOR_RED, COLOR_RESET, other
            );
            eprintln!("available templates: web, app");
            2
        }
    }
}

fn scaffold_web(directory: &Path) -> i32 {
    let public = directory.join("public");
    if let Err(e) = fs::create_dir_all(&public) {
        eprintln!(
            "{}kex new{} could not create '{}': {}",
            COLOR_RED,
            COLOR_RESET,
            public.display(),
            e
        );
        return 1;
    }

    let files = [
        (directory.join("main.kx"), WEB_MAIN),
        (public.join("index.html"), WEB_INDEX),
        (public.join("styles.css"), WEB_CSS),
    ];
    for (path, contents) in files {
        if path.exists() {
            println!(
                "{}skipped{} {} (already exists)",
                COLOR_YELLOW,
                COLOR_RESET,
                path.display()
            );
        } else {
            match fs::write(&path, contents) {
                Ok(()) => println!("{}created{} {}", COLOR_GREEN, COLOR_RESET, path.display()),
                Err(e) => {
                    eprintln!(
                        "{}kex new{} could not write '{}': {}",
                        COLOR_RED,
                        COLOR_RESET,
                        path.display(),
                        e
                    );
                    return 1;
                }
            }
        }
    }

    println!();
    println!(
        "{}next{} kex serve {}/main.kx --port 8080",
        COLOR_DIM,
        COLOR_RESET,
        directory.display()
    );
    0
}

fn scaffold_app(directory: &Path) -> i32 {
    if let Err(e) = fs::create_dir_all(directory) {
        eprintln!(
            "{}kex new{} could not create '{}': {}",
            COLOR_RED,
            COLOR_RESET,
            directory.display(),
            e
        );
        return 1;
    }

    let main = directory.join("main.kx");
    if main.exists() {
        println!(
            "{}skipped{} {} (already exists)",
            COLOR_YELLOW,
            COLOR_RESET,
            main.display()
        );
    } else {
        match fs::write(&main, APP_MAIN) {
            Ok(()) => println!("{}created{} {}", COLOR_GREEN, COLOR_RESET, main.display()),
            Err(e) => {
                eprintln!(
                    "{}kex new{} could not write '{}': {}",
                    COLOR_RED,
                    COLOR_RESET,
                    main.display(),
                    e
                );
                return 1;
            }
        }
    }

    println!();
    println!(
        "{}next{} kex pack install magicwand",
        COLOR_DIM, COLOR_RESET
    );
    println!(
        "{}then{} kex run {}/main.kx",
        COLOR_DIM,
        COLOR_RESET,
        directory.display()
    );
    0
}

fn list_builtins() {
    let list = sorted_builtins();
    let width = list.iter().map(|(n, _)| n.len()).max().unwrap_or(0);
    for (name, description) in &list {
        println!(
            "  {}{:<width$}{}  {}{}",
            COLOR_GREEN,
            name,
            COLOR_RESET,
            COLOR_DIM,
            description,
            width = width
        );
    }
    println!();
    println!(
        "{} {} builtins, plus method syntax on strings, arrays and objects{}",
        COLOR_DIM,
        list.len(),
        COLOR_RESET
    );
}

fn sorted_builtins() -> Vec<(&'static str, &'static str)> {
    let mut list: Vec<(&'static str, &'static str)> = builtins::BUILTINS
        .iter()
        .map(|(n, d, _)| (*n, *d))
        .collect();
    list.sort_by_key(|(n, _)| *n);
    list
}

fn run_script(path: &Path) -> i32 {
    let mut rt = Runtime::new();
    rt.script_dir = fs::canonicalize(path)
        .ok()
        .and_then(|full| full.parent().map(|parent| parent.to_path_buf()))
        .unwrap_or_else(|| {
            path.parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."))
        });
    rt.host = host::attach(&host_search_dirs(&rt.script_dir));

    let source = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!(
                "{}Kex System Error{}: unable to locate target file '{}' ({})",
                COLOR_RED,
                COLOR_RESET,
                path.display(),
                e
            );
            return 1;
        }
    };

    match rt.run_source(&source) {
        Ok(code) => code,
        Err(signal) => match signal {
            Signal::Exit(code) => code,
            Signal::Error(value) => {
                eprintln!(
                    "{}Kex Runtime Error{} in {}: {}",
                    COLOR_RED,
                    COLOR_RESET,
                    path.display(),
                    value.to_display()
                );
                1
            }
            other => {
                eprintln!(
                    "{}Kex Runtime Error{} in {}: {}",
                    COLOR_RED,
                    COLOR_RESET,
                    path.display(),
                    other.message()
                );
                1
            }
        },
    }
}

fn host_search_dirs(script_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![script_dir.to_path_buf(), script_dir.join("kexco")];
    for ancestor in script_dir.ancestors().skip(1) {
        if ancestor.file_name().is_none() {
            break;
        }
        dirs.push(ancestor.to_path_buf());
        dirs.push(ancestor.join("kexco"));
    }
    if let Ok(current) = env::current_dir() {
        dirs.push(current.clone());
        dirs.push(current.join("kexco"));
        for ancestor in current.ancestors().skip(1) {
            if ancestor.file_name().is_none() {
                break;
            }
            dirs.push(ancestor.to_path_buf());
            dirs.push(ancestor.join("kexco"));
        }
    }
    if let Some(name) = pack::find("kexco") {
        dirs.push(name.installed_dir());
    }
    dirs.push(pack::pack_dir().join("kexco"));
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("kexco"));
            dirs.push(parent.to_path_buf());
        }
    }
    dirs.push(PathBuf::from("."));
    dirs
}

fn pack_command(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        Some("install") | Some("i") | Some("add") => {
            let Some(name) = args.get(1) else {
                eprintln!(
                    "{}kex pack install{} expects a package name, folder or url",
                    COLOR_RED, COLOR_RESET
                );
                return 2;
            };
            println!(
                "{}kex pack{} resolving '{}' ...",
                COLOR_CYAN, COLOR_RESET, name
            );
            match pack::install(name) {
                Ok(dir) => {
                    println!(
                        "{}installed{} {} -> {}",
                        COLOR_GREEN,
                        COLOR_RESET,
                        name,
                        dir.display()
                    );
                    let entry = dir.join(
                        pack::find(name)
                            .map(|p| p.entry)
                            .unwrap_or_else(|| "mod.kx".to_string()),
                    );
                    if entry.is_file() {
                        println!(
                            "{}use it with{}   import \"{}\";",
                            COLOR_DIM, COLOR_RESET, name
                        );
                    }
                    0
                }
                Err(e) => {
                    eprintln!("{}kex pack error{}: {}", COLOR_RED, COLOR_RESET, e);
                    1
                }
            }
        }
        Some("list") | Some("ls") => {
            let list = pack::installed();
            if list.is_empty() {
                println!(
                    "{}no packages installed in {}{}",
                    COLOR_DIM,
                    pack::pack_dir().display(),
                    COLOR_RESET
                );
                println!("{}try{} kex pack install kexco", COLOR_DIM, COLOR_RESET);
                return 0;
            }
            println!(
                "{}installed packages{} ({})",
                COLOR_BOLD,
                COLOR_RESET,
                pack::pack_dir().display()
            );
            for (name, version, description) in list {
                println!(
                    "  {}{:<12}{} {:<8} {}{}{}",
                    COLOR_GREEN, name, COLOR_RESET, version, COLOR_DIM, description, COLOR_RESET
                );
            }
            0
        }
        Some("info") | Some("show") => {
            let Some(name) = args.get(1) else {
                eprintln!(
                    "{}kex pack info{} expects a package name",
                    COLOR_RED, COLOR_RESET
                );
                return 2;
            };
            match pack::find(name) {
                Some(pkg) => {
                    println!("{}{}{}", COLOR_BOLD, pkg.name, COLOR_RESET);
                    println!("  version      {}", pkg.version);
                    println!("  description  {}", pkg.description);
                    println!("  source       {}", pkg.source);
                    println!("  entry        {}", pkg.entry);
                    if !pkg.host.is_empty() {
                        println!("  host         {}", pkg.host);
                    }
                    println!("  registry     {}", pkg.origin);
                    println!("  install dir  {}", pkg.installed_dir().display());
                    println!(
                        "  installed    {}",
                        if pkg.is_installed() { "yes" } else { "no" }
                    );
                    if let Some(v) = pkg.installed_version() {
                        println!("  local version {}", v);
                    }
                    0
                }
                None => {
                    eprintln!(
                        "{}'{}' is not in any registry{}",
                        COLOR_RED, name, COLOR_RESET
                    );
                    1
                }
            }
        }
        Some("remove") | Some("uninstall") | Some("rm") => {
            let Some(name) = args.get(1) else {
                eprintln!(
                    "{}kex pack remove{} expects a package name",
                    COLOR_RED, COLOR_RESET
                );
                return 2;
            };
            match pack::remove(name) {
                Ok(()) => {
                    println!("{}removed{} {}", COLOR_GREEN, COLOR_RESET, name);
                    0
                }
                Err(e) => {
                    eprintln!("{}kex pack error{}: {}", COLOR_RED, COLOR_RESET, e);
                    1
                }
            }
        }
        Some("update") => {
            let Some(name) = args.get(1) else {
                println!("{}registered packages{}", COLOR_BOLD, COLOR_RESET);
                for pkg in pack::registry() {
                    println!(
                        "  {}{:<12}{} {:<8} {}{}{}",
                        COLOR_GREEN,
                        pkg.name,
                        COLOR_RESET,
                        pkg.version,
                        COLOR_DIM,
                        pkg.description,
                        COLOR_RESET
                    );
                }
                return 0;
            };
            println!("{}updating{} {} ...", COLOR_CYAN, COLOR_RESET, name);
            match pack::install(name) {
                Ok(_) => {
                    println!("{}up to date{}", COLOR_GREEN, COLOR_RESET);
                    0
                }
                Err(e) => {
                    eprintln!("{}kex pack error{}: {}", COLOR_RED, COLOR_RESET, e);
                    1
                }
            }
        }
        Some("search") => {
            let needle = args
                .get(1)
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            let matches: Vec<_> = pack::registry()
                .into_iter()
                .filter(|p| {
                    needle.is_empty()
                        || p.name.to_ascii_lowercase().contains(&needle)
                        || p.description.to_ascii_lowercase().contains(&needle)
                })
                .collect();
            if matches.is_empty() {
                println!("{}nothing matches '{}'{}", COLOR_DIM, needle, COLOR_RESET);
                return 0;
            }
            for pkg in matches {
                println!(
                    "  {}{:<12}{} {:<8} {}{}{}",
                    COLOR_GREEN,
                    pkg.name,
                    COLOR_RESET,
                    pkg.version,
                    COLOR_DIM,
                    pkg.description,
                    COLOR_RESET
                );
            }
            0
        }
        Some("path") => {
            println!("{}", pack::pack_dir().display());
            0
        }
        Some("home") => {
            println!("{}", pack::kex_home().display());
            0
        }
        Some("host") => {
            let mut rt = Runtime::new();
            rt.host = host::attach(&host_search_dirs(Path::new(".")));
            match &rt.host {
                Some(bridge) => {
                    println!(
                        "{}host attached{} via {}",
                        COLOR_GREEN,
                        COLOR_RESET,
                        bridge.script().display()
                    );
                    0
                }
                None => {
                    println!(
                        "{}no host attached{} (kex pack install kexco)",
                        COLOR_YELLOW, COLOR_RESET
                    );
                    1
                }
            }
        }
        Some("help") | None => {
            println!("{}", pack::help());
            0
        }
        Some(other) => {
            eprintln!(
                "{}unknown pack subcommand '{}'{}",
                COLOR_RED, other, COLOR_RESET
            );
            println!("{}", pack::help());
            2
        }
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;
    use crate::value::KexValue;

    fn run(source: &str) -> Runtime {
        let mut rt = Runtime::new();
        rt.run_source(source).expect("source should run");
        rt
    }

    #[test]
    fn arithmetic_and_variables() {
        let rt = run("let x = 2 + 3 * 4; x = x + 1;");
        assert_eq!(rt.get_var("x"), KexValue::Number(15.0));
    }

    #[test]
    fn functions_and_closures() {
        let rt = run("fn make(n) { return (x) => x + n; }
             let add = make(5);
             let result = add(3);");
        assert_eq!(rt.get_var("result"), KexValue::Number(8.0));
    }

    #[test]
    fn collections_and_methods() {
        let rt = run("let a = [1, 2]; a.push(3);
             let o = { a: 1 };
             let value = a[2] + o.a;");
        assert_eq!(rt.get_var("value"), KexValue::Number(4.0));
    }

    #[test]
    fn runtime_errors_report_a_line() {
        let mut rt = Runtime::new();
        let err = rt
            .run_source("let x = 1;\nundefined_fn();")
            .expect_err("call should fail");
        assert!(err.message().contains("line 2"), "got {}", err.message());
    }

    #[test]
    fn checker_reports_a_location() {
        let err = Runtime::new()
            .check_source("let = ;")
            .expect_err("invalid source should fail");
        assert!(err.line >= 1);
        assert!(!err.message.is_empty());
    }

    #[test]
    fn json_rejects_trailing_data() {
        assert!(Json::parse("{}").is_ok());
        assert!(Json::parse("{} trailing").is_err());
    }

    #[test]
    fn formatter_trims_code_but_not_strings() {
        let source = r#"let x = 1;   
let s = `a   
b   `;  
"#;
        let formatted = format_source(source);
        assert_eq!(
            formatted,
            r#"let x = 1;
let s = `a   
b   `;
"#
        );
    }
}
