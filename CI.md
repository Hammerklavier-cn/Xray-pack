# CI / GitHub Actions

本项目使用 **GitHub Actions** 作为 CI 平台。工作流位于
[`.github/workflows/`](.github/workflows/)。

This project uses **GitHub Actions** as its CI platform. The workflows live in
[`.github/workflows/`](.github/workflows/).

## 启用 Actions / Enable Actions

GitHub Actions 对新仓库默认启用。请确认以下设置：

1. **Settings → Actions → General → Actions permissions** 允许使用 Actions。
2. **Settings → Actions → General → Workflow permissions** 允许读写权限，
   或确认工作流内的 `permissions:` 声明可以生效。
3. 所有任务都运行在 GitHub 托管 Runner 上，不需要配置自建 Runner。

## 工作流一览 / Workflows

| 文件 | 触发方式 | 作用 |
|---|---|---|
| `ci.yml` | push / PR / 手动 | `cargo fmt`、`cargo clippy -D warnings`、`cargo test`（Ubuntu / macOS / Windows） |
| `release.yml` | 推送 `v*` 标签 | 构建全平台 `xray-pack` 二进制、生成 `SHA256SUMS` 并发布 GitHub Release |
| `build-xray.yml` | 手动 | 构建 Xray-core / v2ray-core 多平台压缩包，可选发布 |

依赖更新由 GitHub 原生的 Dependabot 处理（配置见 `.github/dependabot.yml`），
每周自动检查 Cargo 依赖和 GitHub Actions。

CI 使用 `actions-rust-lang/setup-rust-toolchain` 安装 `rust-toolchain.toml`
指定的 stable 工具链，并在三个平台矩阵上运行 Clippy 和测试。

> 如果仓库启用了分支保护（Branch protection），请把必需的 CI 检查设为
> `Format` 以及三个矩阵检查：`Clippy & tests (ubuntu-latest)`、
> `Clippy & tests (macos-latest)`、`Clippy & tests (windows-latest)`。

## Secrets

本项目不需要额外配置 Secrets。Release 工作流使用 GitHub 自动提供的
`secrets.GITHUB_TOKEN`，工作流中已声明 `permissions: contents: write`。

`ci.yml` 同样不需要任何 secret，因此来自 fork 的 PR 也能正常跑检查和测试。

## 平台支持 / Supported platforms

`release.yml` 为以下目标构建并发布二进制（Linux / macOS 为 `tar.gz`，Windows 为 `zip`）：

| OS | Architecture | LibC | File |
|---|---|---|---|
| Linux | x86_64 | glibc | `xray-pack-linux-amd64-gnu.tar.gz` |
| Linux | x86_64 | musl | `xray-pack-linux-amd64-musl.tar.gz` |
| Linux | arm64 | glibc | `xray-pack-linux-arm64-gnu.tar.gz` |
| Linux | arm64 | musl | `xray-pack-linux-arm64-musl.tar.gz` |
| Linux | armv7 | glibc | `xray-pack-linux-arm-gnu.tar.gz` |
| Linux | armv7 | musl | `xray-pack-linux-arm-musl.tar.gz` |
| Linux | riscv64 | glibc | `xray-pack-linux-riscv64-gnu.tar.gz` |
| macOS (Apple Silicon) | arm64 | Darwin | `xray-pack-darwin-arm64-darwin.tar.gz` |
| Windows | x86_64 | MSVC | `xray-pack-windows-amd64-msvc.zip` |

Linux 交叉目标和 macOS / Windows 目标由 GitHub 托管 Runner 完成；Linux 交叉目标
使用 `cross` 构建。`Cargo.toml` 默认使用 vendored OpenSSL 和 libgit2，因此所有
二进制都自包含 OpenSSL；musl 版本为静态链接，可在任意 Linux 发行版上直接运行。

`build-xray.yml` 使用 Go 交叉编译，在 Ubuntu Runner 上并行构建 19 个
Linux / macOS / Windows 和多种 CPU 微架构目标。

## 本地复现 CI / Run CI locally

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

项目在非 macOS 平台默认使用 vendored OpenSSL 和 libgit2，因此通常不需要
手动安装 OpenSSL 开发包；只需要 C 工具链（`gcc`/`clang`、`make`、`perl`）。

## 发布 / Releasing

1. 更新 `Cargo.toml` 中的版本号。
2. 提交并推送。
3. 创建并推送标签：

   ```bash
   git tag v0.4.2
   git push origin v0.4.2
   ```

4. `release.yml` 会构建全部平台的二进制、生成 `SHA256SUMS` 并创建 GitHub Release。

## 手动构建 Core 包 / Manual core build

在 GitHub 的 **Actions → Build Xray/v2ray core bundles → Run workflow**
中选择版本、核心类型、地区和是否创建 Release。默认只上传 Actions artifact，
不创建 Release。勾选创建 Release 时，工作流会生成校验文件、发布预发布版本，
并自动维护形如 `<core>-latest-<region>` 的滚动标签。

## 故障排查 / Troubleshooting

- **Release 创建失败**：检查仓库 **Settings → Actions → General → Workflow
  permissions** 是否允许读写，或是否启用了标签保护规则。
- **Artifact 上传或下载失败**：确认工作流中的 artifact 名称没有被重命名或
  被条件跳过。
- **需要额外并发或更大 Runner**：可在仓库设置中启用更大规格的 GitHub 托管
  Runner，或为特定工作流配置自建 Runner。
