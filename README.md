# Tadoku

Tadoku 是一个终端数独应用，使用 Rust、Ratatui 和 Crossterm 构建。它参考 Toptimer 的全屏 TUI 风格，默认中文界面，并尽量让键盘操作自然、可恢复、少打断。

## 功能

- 主菜单：新游戏、继续游戏、设置、帮助、退出
- 难度：简单、普通、困难、专家
- 自动生成有唯一解的题目
- 自动保存当前局面到 `~/.config/tadoku/save.json`
- 中 / 英 / 日三语界面
- 笔记模式、错误高亮、冲突检查、提示、暂停
- 支持方向键、`hjkl`、数字键、退格等终端常用操作

## 运行

```bash
cargo run
```

常用命令：

```bash
cargo run -- init
cargo run -- config
cargo run -- --help
```

## 游戏操作

- `↑/↓/←/→` 或 `h/j/k/l`：移动光标
- `1-9`：填入数字或增删笔记
- `0` / `Backspace` / `Delete`：清空当前格
- `Space`：切换笔记模式
- `c`：检查当前局面
- `H`：填一个提示
- `p`：暂停
- `?`：帮助
- `s`：保存
- `m` / `Esc`：返回主菜单
- `q`：退出

## 开发

```bash
cargo fmt
cargo test
cargo build
```
