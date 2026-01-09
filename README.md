# moyu - 命令行阅读工具

一个简单易用的命令行阅读工具，专为 txt 和 epub 电子书优化。

## 功能特性

- 📖 **逐段阅读** - 每次回车显示一段内容
- 🔄 **断点续读** - 自动保存阅读进度，下次打开自动跳转
- 📚 **多格式支持** - 支持 txt 和 epub 格式
- ⚙️ **灵活配置** - 支持自定义每次显示段落数
- ⬅️ **回退翻页** - 支持回退到上一页

## 安装方式

```bash
cargo build --release
```

编译后的可执行文件位于 `target/release/moyu.exe`

## 使用方法

```bash
# 阅读 txt 文件
moyu --file book.txt

# 阅读 epub 文件
moyu --file book.epub

# 自定义每次显示5段
moyu --file book.txt --lines 5

# 重置阅读进度（从头开始）
moyu --file book.txt --reset
```

## 操作说明

| 按键 | 功能 |
|------|------|
| `回车` | 下一段 |
| `w` / `k` / `↑` | 上一段（回退） |
| `q` | 退出并保存进度 |
| `r` | 阅读完毕后重新开始 |

## 进度保存

阅读进度自动保存在 `.moyu_progress` 文件中（与原书同一目录），下次打开同一文件时自动跳转到上次位置。

## 依赖

- Rust 2024 Edition
- clap - 命令行参数解析
- zip - EPUB 文件解析
- serde - 进度序列化
