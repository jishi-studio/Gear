use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

const VERSION: &str = "0.1.0";

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let command = &args[1];

    match command.as_str() {
        "-V" | "--version" => {
            println!("Gear {}", VERSION);
        }
        "-h" | "--help" => {
            print_help();
        }
        "lex" => {
            if args.len() < 3 {
                eprintln!("Usage: gear lex <file.ge>");
                std::process::exit(1);
            }
            run_lex(&args[2]);
        }
        "parse" => {
            if args.len() < 3 {
                eprintln!("Usage: gear parse <file.ge>");
                std::process::exit(1);
            }
            run_parse(&args[2]);
        }
        "run" => {
            if args.len() < 3 {
                eprintln!("Usage: gear run <file.ge>");
                std::process::exit(1);
            }
            run_program(&args[2]);
        }
        "uninstall" => {
            run_uninstall();
        }
        _ => {
            eprintln!("Unknown command '{}'. See 'gear --help'.", command);
            std::process::exit(1);
        }
    }
}

fn print_usage() {
    eprintln!("Usage: gear <command> [options]");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  lex <file>       Tokenize a .ge source file");
    eprintln!("  parse <file>     Parse a .ge source file and print AST");
    eprintln!("  run <file>       Compile and run a .ge source file");
    eprintln!("  uninstall        Invoke the system uninstaller for Gear");
    eprintln!();
    eprintln!("Options:");
    eprintln!("  -V, --version    Print version information");
    eprintln!("  -h, --help       Print this help message");
}

fn print_help() {
    println!("Gear {} — A programming language implemented in Rust", VERSION);
    println!();
    println!("USAGE:");
    println!("    gear <command> [options]");
    println!();
    println!("COMMANDS:");
    println!("    lex <file>       Tokenize a .ge source file");
    println!("    parse <file>     Parse a .ge source file and print the AST");
    println!("    run <file>       Compile and run a .ge source file");
    println!("    uninstall        Invoke the system uninstaller for Gear");
    println!();
    println!("OPTIONS:");
    println!("    -V, --version    Print version information and exit");
    println!("    -h, --help       Print this help message and exit");
    println!();
    println!("EXAMPLES:");
    println!("    gear run examples/hello.ge    Run a Gear program");
    println!("    gear lex examples/hello.ge    Inspect lexer output");
    println!("    gear parse examples/hello.ge  Inspect parsed AST");
    println!();
    println!("For more information, visit https://github.com/jishi-studio/Gear");
}

fn read_source(file_path: &str) -> String {
    match fs::read_to_string(file_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            std::process::exit(1);
        }
    }
}

fn run_lex(file_path: &str) {
    let src = read_source(file_path);
    match gear_parse::lex(&src) {
        Ok(tokens) => {
            for tok in &tokens {
                println!("{:?}", tok);
            }
        }
        Err(e) => {
            eprintln!("Lex error: {} at {:?}", e.message, e.span);
            std::process::exit(1);
        }
    }
}

fn run_parse(file_path: &str) {
    let src = read_source(file_path);
    let tokens = match gear_parse::lex(&src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Lex error: {} at {:?}", e.message, e.span);
            std::process::exit(1);
        }
    };
    match gear_parse::parse(&tokens) {
        Ok(program) => {
            println!("{:#?}", program);
        }
        Err(e) => {
            eprintln!("Parse error: {} at {:?}", e.message, e.span);
            std::process::exit(1);
        }
    }
}

fn run_program(file_path: &str) {
    let src = read_source(file_path);
    let tokens = match gear_parse::lex(&src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Lex error: {} at {:?}", e.message, e.span);
            std::process::exit(1);
        }
    };
    let program = match gear_parse::parse(&tokens) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Parse error: {} at {:?}", e.message, e.span);
            std::process::exit(1);
        }
    };
    let c_code = gear_codegen::generate(&program);

    let out_dir = std::env::temp_dir();
    let c_file = out_dir.join("gear_out.c");
    let exe_file = out_dir.join("gear_out.exe");

    if let Err(e) = fs::write(&c_file, &c_code) {
        eprintln!("Error writing C file: {}", e);
        std::process::exit(1);
    }

    let cc = find_compiler();
    let status = Command::new(&cc)
        .args([&c_file.to_string_lossy(), "-o", &exe_file.to_string_lossy()])
        .status();

    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!("Compilation failed with status: {}", s);
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Failed to invoke compiler '{}': {}", cc, e);
            std::process::exit(1);
        }
    }

    let status = Command::new(&exe_file).status();
    match status {
        Ok(s) => {
            if !s.success() {
                std::process::exit(s.code().unwrap_or(1));
            }
        }
        Err(e) => {
            eprintln!("Failed to run executable: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_uninstall() {
    #[cfg(target_os = "windows")]
    {
        let uninstaller = find_windows_uninstaller();
        match uninstaller {
            Some(path) => {
                println!("Invoking Gear uninstaller...");
                match Command::new(&path).status() {
                    Ok(s) if s.success() => {
                        println!("Uninstallation completed.");
                    }
                    Ok(s) => {
                        eprintln!("Uninstaller exited with status: {}", s);
                        std::process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("Failed to invoke uninstaller '{}': {}", path, e);
                        std::process::exit(1);
                    }
                }
            }
            None => {
                eprintln!("Gear uninstaller not found.");
                eprintln!("Gear may not be installed via the official installer,");
                eprintln!("or the uninstaller registry entry is missing.");
                std::process::exit(1);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        eprintln!("Uninstall is currently only supported on Windows.");
        eprintln!("On other platforms, remove Gear manually.");
        std::process::exit(1);
    }
}

#[cfg(target_os = "windows")]
fn find_windows_uninstaller() -> Option<String> {
    use std::process::Command;

    let reg_query = |key: &str| -> Option<String> {
        let output = Command::new("reg")
            .args(["query", key, "/v", "UninstallString"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if let Some(pos) = line.find("UninstallString") {
                let value = &line[pos + "UninstallString".len()..];
                let value = value.trim_start_matches(|c: char| c.is_whitespace() || c == '_');
                let value = value.trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
        None
    };

    let keys = [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Gear_is1",
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Gear_is1",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Gear_is1",
    ];

    for key in &keys {
        if let Some(path) = reg_query(key) {
            let path = path.trim_matches('"').to_string();
            if Path::new(&path).exists() {
                return Some(path);
            }
        }
    }

    None
}

fn find_compiler() -> String {
    for cc in &["clang", "gcc", "cc"] {
        if Command::new(cc).arg("--version").output().is_ok() {
            return cc.to_string();
        }
    }
    if Path::new("cl.exe").exists() {
        return "cl.exe".to_string();
    }
    "cc".to_string()
}