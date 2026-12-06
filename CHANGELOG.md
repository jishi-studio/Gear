# Changelog

All notable changes to Gear will be documented in this file.

## [0.2.0] - 2026-12-06

### Changed
- Replaced C backend with AST interpreter — no external C compiler required
- `gear run` now executes via built-in interpreter instead of generating C code
- Removed `lib/codegen` (C backend) entirely
- Prerequisites reduced to Rust only (no C compiler needed)

### Added
- `lib/interp` crate: tree-walking AST interpreter
  - `Value` type system: `Int`, `Bool`, `Str`, `Void`
  - Scope stack with variable lookup
  - Control flow: `return`, `break`, `continue` via `Flow` enum
  - Built-in `print` function
  - String concatenation (String+String, String+Int, Int+String)
- CLI commands: `-V`/`--version`, `-h`/`--help`, `uninstall`
- `README_zh.md` — Chinese README

### Removed
- `lib/codegen` — C backend code generation (360 lines)
- External C compiler dependency (`clang`/`gcc`/`cc`/`cl.exe`)
- `find_compiler()` function from CLI

## [0.1.0] - 2026-12-06

### Added
- Bootstrap compiler foundation
- Lexer for Gear syntax subset
- Parser producing AST
- C backend code generation
- CLI driver with `lex`, `parse`, `run` commands
- Hello World example (`examples/hello.ge`)
- `let` variable declarations
- `if` / `else` / `else if` conditional branches
- Integer literals and arithmetic (`+` `-` `*` `/`)
- Comparison operators (`==` `!=` `<` `>` `<=` `>=`)
- Boolean literals (`true` / `false`)
- Line comments (`//`)