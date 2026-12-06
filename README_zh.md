# Gear 编程语言

## 欢迎来到 Gear

Gear 是一门用 Rust 实现的实验性编程语言。表面语法参照 Swift，但 Gear 是独立语言——它不实现 Swift 运行时、Swift ABI，也不依赖任何 Apple 框架。

Gear 探索的是原生桌面端开发的问题——构建一门易于上手、内存安全、能够生成独立原生二进制文件的语言，而不依赖沉重的运行时或特定平台的框架。

项目目前处于 **Bootstrap 阶段**：编译器可以解析 Gear 的一个语法子集，并通过 C 后端执行程序。

- [贡献指南](#贡献指南)
- [快速开始](#快速开始)
- [语言状态](#语言状态)
- [项目结构](#项目结构)
- [与 Swift 的关系](#与-swift-的关系)
- [开源协议](#开源协议)

## 贡献指南

欢迎并鼓励对 Gear 的贡献！请参阅 [CONTRIBUTING.md](CONTRIBUTING.md) 了解详细指南。

提交 Pull Request 前，请确保你的改动可以构建并通过测试：

```bash
cargo build && cargo test
```

## 快速开始

### 前置条件

- **Rust**（stable 工具链）
- **C 编译器** — `clang`、`gcc`、`cc` 或 `cl.exe`（MSVC）任一即可

### 构建

```bash
cargo build
```

### CLI 用法

```bash
gear -V                  # 打印版本
gear -h                  # 打印帮助
gear run hello.ge        # 编译并运行
gear lex hello.ge        # 词法分析
gear parse hello.ge      # 输出 AST
gear uninstall           # 唤醒系统卸载程序
```

### 运行

```bash
cargo run -- run examples/hello.ge
```

输出：

```
Hello, Gear!
```

### 调试

```bash
# 查看 Lexer 输出
cargo run -- lex examples/hello.ge

# 查看 AST
cargo run -- parse examples/hello.ge
```

## 语言状态

> **注意：** Gear 处于早期实验阶段，语言和工具链尚未达到生产可用状态。API、语法和行为可能随时变更。

### 当前支持的语法

```gear
func greet(_ name: String) -> String {
    return "Hello, " + name
}

print(greet("Gear"))
```

| 特性 | 状态 |
|------|------|
| `func` 函数声明 | ✅ |
| `let` / `var` 变量声明 | ✅ |
| `if` / `else` / `else if` | ✅ |
| `while` 循环 | ✅ |
| `for x in 1...5` / `for x in 1..<5` | ✅ |
| `break` / `continue` | ✅ |
| `guard ... else` | ✅ |
| 整数算术运算（`+` `-` `*` `/`） | ✅ |
| 比较运算（`==` `!=` `<` `>` `<=` `>=`） | ✅ |
| 逻辑运算（`&&` `||` `!`） | ✅ |
| 字符串字面量与拼接 | ✅ |
| 布尔字面量（`true` / `false`） | ✅ |
| 复合赋值（`+=` `-=` `*=` `/=`） | ✅ |
| 行注释（`//`） | ✅ |
| 自动分号推导 | ✅ |

### 类型

| Gear 类型 | C 映射 |
|-----------|--------|
| `Int` | `int` |
| `Bool` | `int`（0/1） |
| `String` | `char*` |
| `Void` | `void` |

### 尚未支持

`class`、`struct`、`enum`、`protocol`、`extension`、`switch`、`import`、`optional`、`closure`、`generics`、`async`/`await`、`actor`。

## 项目结构

```
gear/
├── lib/
│   ├── basic/      — 源码位置与基础设施
│   ├── ast/        — AST 定义
│   ├── parse/      — Lexer + Parser
│   ├── codegen/    — C 后端
├── tools/
│   └── luma/       — CLI 入口
├── examples/       — 示例 .ge 程序
├── test/           — 测试套件
└── Cargo.toml      — workspace 配置
```

### 编译流程

```
.ge 源码 → Lexer → Parser → AST → C 后端 → C 编译器 → 可执行文件
```

## 与 Swift 的关系

Gear 的语法参照 Swift，但 Gear 是一门完全独立的语言：

- **不复制、不移植、不依赖** Swift 源码
- **不兼容** Swift ABI — Gear 有自己的 ABI
- **不依赖** Apple 运行时 — Gear 不依赖任何 Apple 框架
- **不提供** iOS/macOS 专有特性 — 全平台支持是长期目标

## 开源协议

Gear 使用 [Apache License 2.0](LICENSE.txt) 开源协议。