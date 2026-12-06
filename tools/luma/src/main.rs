use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: gear <lex|parse|run> <file.ge>");
        std::process::exit(1);
    }

    let command = &args[1];
    let file_path = &args[2];

    let src = match fs::read_to_string(file_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            std::process::exit(1);
        }
    };

    match command.as_str() {
        "lex" => {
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
        "parse" => {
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
        "run" => {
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
        _ => {
            eprintln!("Unknown command '{}'. Use lex, parse, or run.", command);
            std::process::exit(1);
        }
    }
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
