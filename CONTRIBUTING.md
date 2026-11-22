# 贡献指南 / Contributing

感谢你愿意参与 Xray-pack！本项目托管在
[Codeberg](https://codeberg.org/Hammerklavier/Xray-pack)，请在那里提交 Issue
和 Pull Request。

Thanks for contributing! The project is hosted on
[Codeberg](https://codeberg.org/Hammerklavier/Xray-pack); please open issues
and pull requests there.

## 开发环境 / Development setup

- Rust stable（项目根目录的 `rust-toolchain.toml` 会自动选择）
- Go（用于实际编译 Xray-core / v2ray-core）

```bash
git clone ssh://git@codeberg.org/Hammerklavier/Xray-pack.git
cd Xray-pack
cargo build
```

## 提交前检查 / Checks before submitting

请确保以下命令全部通过：

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

CI 会运行同样的检查（见 [`.forgejo/workflows/ci.yml`](.forgejo/workflows/ci.yml)）。
提交前也可以运行：

```bash
./test-clippy.sh
./test-run.sh --help
```

## 代码风格 / Style

- 使用 `cargo fmt` 的默认格式。
- 公共函数和容易误解的逻辑请写注释。
- 修复 Bug 时尽量补充一个能复现问题的单元测试。
- 不要提交 `target/`、`dist/` 或临时文件。

## 提交信息 / Commit messages

推荐使用 Conventional Commits：

```text
feat: add ...
fix: handle ...
ci: ...
docs: ...
chore(deps): ...
```

## Pull Request

- 一个 PR 聚焦一件事。
- 在 PR 描述里说明动机、行为和测试方式。
- 如果改变了用户可见的行为或命令行参数，请同步更新 `README.md` 和
  `README_zh.md`。
- CI 工作流、发布流程的变化请同时更新 [`CI.md`](CI.md)。

## 许可证 / License

提交代码即表示你同意以项目的
[GNU General Public License v3.0](LICENSE) 许可发布你的贡献。
