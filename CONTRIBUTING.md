# 参与 Life-to-Rust

[返回 README](README.md)

欢迎通过 [Issue](https://github.com/GreyFoox/Life-to-Rust/issues) 反馈讲义问题、讨论教程结构，或分享 macOS、Windows 上的运行结果。已有修改也可以直接提 PR。反馈时可以注明相关讲次、运行环境和观察到的现象。

## 提交约定

提交信息采用 [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/#summary) 的 `type(scope): summary` 格式。常见类型有 `feat`、`fix`、`refactor`、`docs`、`test`、`chore` 和 `ci`。教程按讲整理提交，一讲一个 commit。

```text
feat(lec7): add live tuning sliders
fix(lec12): keep grid order stable
refactor(lec6): split mvc
docs: rewrite README
```

## 本地检查

从仓库根目录开始运行以下命令。这些检查与 [CI 配置](.github/workflows/ci.yml) 一致。

```bash
python3 scripts/check_links.py
cd particle-life
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
```
