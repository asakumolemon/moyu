# IFLOW.md - 项目说明文档

## 项目概述

**moyu** 是一个 Rust 编写的命令行阅读工具，专为 txt 文件阅读体验优化。

### 核心功能
- 📖 逐段阅读：每次回车显示一段内容
- 📍 位置记忆：自动保存阅读进度，下次打开自动跳转
- ⚙️ 灵活配置：支持自定义段落行数
- 🔄 断点续读：从上次位置继续阅读

### 核心技术
- **编程语言**: Rust
- **版本**: 0.1.0
- **Edition**: 2024
- **依赖库**:
  - `clap` - 命令行参数解析
  - `serde` / `serde_json` - 进度序列化

### 项目结构

```
moyu/
├── Cargo.toml              # 项目配置文件
├── src/
│   └── main.rs             # 主程序入口
├── .gitignore              # Git 忽略配置
├── IFLOW.md                # 项目说明文档
├── info.md                 # 项目信息文件
└── target/
    └── release/
        └── moyu.exe        # 可执行文件
```

## 构建与运行

### 开发命令

```bash
# 运行项目
cargo run -- --file <txt文件路径>

# 调试模式编译
cargo build

# 发布模式编译
cargo build --release

# 运行测试
cargo test

# 代码检查
cargo check

# 代码格式化
cargo fmt

# 代码检查警告
cargo clippy
```

### 运行方式

```bash
# 基本用法（读取 demo.txt）
moyu --file demo.txt

# 自定义每次显示5行
moyu --file demo.txt --lines 5

# 重置阅读位置（从头开始）
moyu --file demo.txt --reset

# 查看帮助
moyu --help
```

### 使用说明

1. **启动阅读**:
   ```bash
   moyu --file 你的小说.txt
   ```

2. **阅读控制**:
   - `回车键` - 阅读下一段
   - `q` - 退出并保存进度
   - `r` - 阅读完毕后重新开始

3. **进度保存**:
   - 程序自动在 txt 文件同目录下生成 `.moyu_progress` 文件
   - 第二次打开同一文件时自动跳转到上次位置

## 开发规范

### 编码风格
- 使用 Rust 2024 Edition
- 遵循 `rustfmt` 默认格式化规范
- 使用 `cargo clippy` 进行代码质量检查

### 架构设计

```
main.rs
├── Args                    # 命令行参数结构
├── ReadingProgress         # 阅读进度数据结构
├── read_paragraphs()       # 读取并分割文件
├── load_progress()         # 加载进度
├── save_progress()         # 保存进度
└── main()                  # 主循环
```

### 测试实践
- 使用 Rust 内置测试框架
- 通过 `cargo test` 运行所有测试

## 进度文件格式

阅读进度以 JSON 格式保存在 `.moyu_progress` 文件中：

```json
{
  "file_path": "C:/path/to/book.txt",
  "position": 42,
  "total_paragraphs": 365
}
```

## 后续开发

潜在优化方向：
- [ ] 添加跳转功能（`g <段落号>`）
- [ ] 支持进度百分比显示
- [ ] 添加阅读统计
- [ ] 支持多种分段方式（按字符数/按固定长度）
- [ ] 添加主题切换（夜间模式）
- [ ] 支持书签名管理

## 依赖管理

当前依赖：

```toml
[dependencies]
clap = { version = "4.4", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

添加新依赖：
```bash
cargo add <包名>
```