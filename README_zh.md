# Gear 编程语言

## 欢迎来到 Gear

Gear 是一门为未来原生桌面应用框架而设计的内置语言。这一关系类似于 Dart 之于 Flutter，或 Swift 之于 SwiftUI——语言与框架协同设计，但语言本身独立存在。

Gear 的语法和语义参考了 Swift——世界上最被学习和致敬的科技公司（Apple）的语言。但 Gear 是一门独立语言——它不实现 Swift 运行时、Swift ABI，也不依赖任何 Apple 框架。

本仓库包含**语言本身**——编译器、解释器和工具链。独立的 UI 框架（`Gear_ui`，类比 SwiftUI）和应用框架（名称待定，类比 Flutter）将在各自的仓库中发布。

项目目前处于 **Bootstrap 阶段**：编译器可以解析 Gear 的一个语法子集，并通过内置 AST 解释器执行程序——无需外部 C 编译器。

- [贡献指南](#贡献指南)
- [快速开始](#快速开始)
- [语言状态](#语言状态)
- [路线图](#路线图)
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

### 构建

```bash
cargo build
```

### CLI 用法

```bash
gear -V                  # 打印版本
gear -h                  # 打印帮助
gear run hello.ge        # 运行 Gear 程序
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

| Gear 类型 | 内部表示 |
|-----------|---------|
| `Int` | 64 位有符号整数 |
| `Bool` | 布尔值 |
| `String` | Rust String |
| `Void` | 单元类型 |

### 尚未支持

`struct`、`enum`、`Array`、`switch`、`import`、`optional`、`closure`、`generics`、`async`/`await`、`actor`、FFI。

## 路线图

解释器是过渡形态——它在不依赖代码生成后端的情况下验证语言语义。前进路径：

| 阶段 | 重点 | 状态 |
|------|------|------|
| **1 — Bootstrap** | Lexer、Parser、AST 解释器、Hello World | ✅ |
| **2 — 核心语言** | `struct`、`Array`、`enum`、`switch`、字符串操作 | 下一步 |
| **3 — FFI 与标准库** | C FFI 系统调用、Objective-C FFI macOS 框架、Python FFI 生态访问、文件 I/O | 规划中 |
| **4 — 原生后端** | Cranelift 或 LLVM IR 生成，产出独立原生二进制 | 规划中 |
| **5 — 自举** | 用 Gear 语言本身重写 Gear 编译器前端 | 规划中 |
| **6 — 框架** | `Gear_ui`（声明式 UI，类比 SwiftUI）和应用框架（类比 Flutter） | 规划中 |

### 生态愿景

| 层级 | 类比 | 说明 |
|------|------|------|
| **Gear**（本仓库） | Dart / Swift | 语言 |
| **Gear_ui**（未来） | SwiftUI | 声明式 UI 框架 |
| **Gear 框架**（未来） | Flutter | 完整应用框架 |

### 为什么需要 FFI？

Gear 不会重新实现一切。原生能力——文件 I/O、网络、平台 API——将通过 FFI 绑定到 C、Objective-C 和 Python 来获取。这让 Gear 能够利用成熟的生态系统，同时保持语言核心精简。

## 项目结构

```
gear/
├── lib/
│   ├── basic/      — 源码位置与基础设施
│   ├── ast/        — AST 定义
│   ├── parse/      — Lexer + Parser
│   ├── interp/     — AST 解释器
├── tools/
│   └── luma/       — CLI 入口
├── examples/       — 示例 .ge 程序
├── test/           — 测试套件
└── Cargo.toml      — workspace 配置
```

### 执行流程

```
.ge 源码 → Lexer → Parser → AST → 解释器 → 输出
```

## 与 Swift 的关系

Gear 的语法参照 Swift，但 Gear 是一门完全独立的语言：

- **不复制、不移植、不依赖** Swift 源码
- **不兼容** Swift ABI — Gear 有自己的 ABI
- **不依赖** Apple 运行时 — Gear 不依赖任何 Apple 框架
- **不提供** iOS/macOS 专有特性 — 全平台支持是长期目标

## 开源协议

Gear 使用 [Apache License 2.0](LICENSE.txt) 开源协议。