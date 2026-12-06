# Gear Programming Language

## Welcome to Gear

Gear is a programming language designed as the built-in language for a future native desktop application framework. The relationship is analogous to how Dart powers Flutter, or how Swift powers SwiftUI — the language and the framework are co-designed, but the language stands on its own.

Gear's syntax and semantics are inspired by Swift, the language behind the world's most studied and emulated technology company. However, Gear is an independent language — it does not implement the Swift runtime, Swift ABI, or any Apple frameworks.

This repository contains **the language** — its compiler, interpreter, and tooling. A separate UI framework (`Gear_ui`, analogous to SwiftUI) and application framework (name TBD, analogous to Flutter) will follow in dedicated repositories.

The project is currently in the **bootstrap phase**: the compiler can parse a subset of Gear programs and execute them via a built-in AST interpreter — no external C compiler required.

- [Contributing](#contributing)
- [Getting Started](#getting-started)
- [Language Status](#language-status)
- [Roadmap](#roadmap)
- [Project Structure](#project-structure)
- [Relationship to Swift](#relationship-to-swift)
- [License](#license)

## Contributing

Contributions to Gear are welcomed and encouraged! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

Before submitting a pull request, please make sure your changes build and pass tests:

```bash
cargo build && cargo test
```

## Getting Started

### Prerequisites

- **Rust** (stable toolchain)

### Build

```bash
cargo build
```

### CLI Usage

```bash
gear -V                  # Print version
gear -h                  # Print help
gear run hello.ge        # Run a Gear program
gear lex hello.ge        # Tokenize source
gear parse hello.ge      # Print AST
gear uninstall           # Invoke system uninstaller
```

### Run

```bash
cargo run -- run examples/hello.ge
```

Output:

```
Hello, Gear!
```

### Inspect

```bash
# View lexer output
cargo run -- lex examples/hello.ge

# View parsed AST
cargo run -- parse examples/hello.ge
```

## Language Status

> **Note:** Gear is in an early experimental stage. The language and its toolchain are not production-ready. APIs, syntax, and behavior may change without notice.

### Currently Supported

```gear
func greet(_ name: String) -> String {
    return "Hello, " + name
}

print(greet("Gear"))
```

| Feature | Status |
|---------|--------|
| `func` declarations | ✅ |
| `let` / `var` variable declarations | ✅ |
| `if` / `else` / `else if` | ✅ |
| `while` loops | ✅ |
| `for x in 1...5` / `for x in 1..<5` | ✅ |
| `break` / `continue` | ✅ |
| `guard ... else` | ✅ |
| Integer arithmetic (`+` `-` `*` `/`) | ✅ |
| Comparison operators (`==` `!=` `<` `>` `<=` `>=`) | ✅ |
| Logical operators (`&&` `||` `!`) | ✅ |
| String literals & concatenation | ✅ |
| Boolean literals (`true` / `false`) | ✅ |
| Compound assignment (`+=` `-=` `*=` `/=`) | ✅ |
| Line comments (`//`) | ✅ |
| Automatic semicolon inference | ✅ |

### Types

| Gear Type | Internal Representation |
|-----------|------------------------|
| `Int` | 64-bit signed integer |
| `Bool` | boolean |
| `String` | Rust String |
| `Void` | unit |

### Not Yet Supported

`struct`, `enum`, `Array`, `switch`, `import`, `optional`, `closure`, `generics`, `async`/`await`, `actor`, FFI.

## Roadmap

The interpreter is a transitional form — it validates language semantics without requiring a code generation backend. The path forward:

| Phase | Focus | Status |
|-------|-------|--------|
| **1 — Bootstrap** | Lexer, parser, AST interpreter, Hello World | ✅ |
| **2 — Core Language** | `struct`, `Array`, `enum`, `switch`, string operations | Next |
| **3 — FFI & Standard Library** | C FFI for system calls, Objective-C FFI for macOS frameworks, Python FFI for ecosystem access, file I/O | Planned |
| **4 — Native Backend** | Cranelift or LLVM IR generation for standalone native binaries | Planned |
| **5 — Self-hosting** | Rewrite Gear compiler frontend in Gear itself | Planned |
| **6 — Framework** | `Gear_ui` (declarative UI, like SwiftUI) and application framework (like Flutter) | Planned |

### Ecosystem Vision

| Layer | Analogy | Description |
|-------|---------|-------------|
| **Gear** (this repo) | Dart / Swift | The language |
| **Gear_ui** (future) | SwiftUI | Declarative UI framework |
| **Gear framework** (future) | Flutter | Full application framework |

### Why FFI?

Gear will not reimplement the world. Native capabilities — file I/O, networking, platform APIs — will be accessed through FFI bindings to C, Objective-C, and Python. This lets Gear leverage mature ecosystems while keeping the language core small.

## Project Structure

```
gear/
├── lib/
│   ├── basic/      — source span & infrastructure
│   ├── ast/        — AST definitions
│   ├── parse/      — lexer + parser
│   ├── interp/     — AST interpreter
├── tools/
│   └── luma/       — CLI entry point
├── examples/       — example .ge programs
├── test/           — test suite
└── Cargo.toml      — workspace manifest
```

### Execution Pipeline

```
.ge source → Lexer → Parser → AST → Interpreter → Output
```

## Relationship to Swift

Gear's syntax is inspired by Swift, but Gear is a completely independent language:

- **No Swift source code** is copied, ported, or depended upon
- **No Swift ABI compatibility** — Gear has its own ABI
- **No Apple runtime** — Gear does not depend on any Apple frameworks
- **No iOS/macOS-specific features** — cross-platform support is a long-term goal

## License

Gear is licensed under the [Apache License 2.0](LICENSE.txt).