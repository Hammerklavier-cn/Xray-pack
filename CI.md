# CI / Codeberg Actions

本项目使用 **Codeberg（Forgejo Actions）** 作为唯一的 CI 平台。工作流位于
[`.forgejo/workflows/`](.forgejo/workflows/)。

This project uses **Codeberg (Forgejo Actions)** as its only CI platform. The
workflows live in [`.forgejo/workflows/`](.forgejo/workflows/).

## 启用 Actions / Enable Actions

仓库的 Actions 默认是关闭的。请在有权限的账号中打开：

1. 仓库 **Settings → Units → Overview**
2. 勾选 **Actions**
3. 在 **Settings → Actions → Runners** 中确认能看到 Codeberg 托管 Runner

> Codeberg 托管 Runner 的标签是 `codeberg-tiny`（1C/2G/2 分钟）、
> `codeberg-small`（2C/4G/5 分钟）和 `codeberg-medium`（4C/8G/10 分钟）。
> 这些 Runner 只提供 Linux/amd64 环境，并且有严格的公平使用限制。

## 工作流一览 / Workflows

| 文件 | 触发方式 | 作用 |
|---|---|---|
| `ci.yml` | push / PR / 手动 | `cargo fmt`、`cargo clippy -D warnings`、`cargo test` |
| `release.yml` | 推送 `v*` 标签 | 构建并发布 `xray-pack` 二进制 |
| `build-xray.yml` | 手动 | 构建 Xray-core / v2ray-core 多平台压缩包，可选发布 |
| `renovate.yml` | 每周一 / 手动 | 自动更新 Cargo 依赖（替代 Dependabot） |

所有 Rust 任务都运行在 `ghcr.io/catthehacker/ubuntu:rust-latest` 容器中，
以避免在每次运行时重新安装 Rust 工具链。

> 如果仓库启用了分支保护（Branch protection），请把必需的 CI 检查改为
> `Format` 和 `Clippy & tests`。旧的 GitHub 检查名（`Test on ubuntu-latest`）
> 已经不存在。

## 必需的 Secrets / Required secrets

在 **Settings → Actions → Secrets** 中添加：

| Secret | 用途 | 权限 |
|---|---|---|
| `RELEASE_TOKEN` | 创建/更新 Release、写入产物 | `write:repository` |
| `RENOVATE_TOKEN` | Renovate 创建 PR 和分支 | `read:repository`, `write:repository`, `read:issue`, `write:issue` |
| `RENOVATE_GITHUB_COM_TOKEN` | （可选）拉取 GitHub 上的依赖 Release Notes | 只读 GitHub token |

如果暂时没有 `RELEASE_TOKEN`，工作流会回退到自动生成的
`secrets.GITHUB_TOKEN`（Forgejo 会自动提供）。但 Forgejo 正在把自动 token
改为只读，长期使用请配置 `RELEASE_TOKEN`。

`ci.yml` 本身不需要任何 secret，因此来自 fork 的 PR 也能正常跑检查和测试。

## 可选变量 / Optional variables

| 变量 | 默认值 | 说明 |
|---|---|---|
| `CROSS_RUNNER` | 未设置 | 设置后启用 `release.yml` 的交叉编译任务。值应是自托管 Runner 的标签，例如 `self-hosted`。该 Runner 必须支持 Docker，因为 `cross` 需要它。 |
| `VENDOR_OPENSSL` | 未设置 | 设为 `1` 时，Linux GNU 发布版也会从源码编译并静态链接 OpenSSL（更慢，但运行时不再依赖系统 OpenSSL 3）。 |

## 平台限制 / Platform limits

Codeberg 托管 Runner 只有 Linux/amd64，因此默认的 `release.yml` 只发布：

- `xray-pack-linux-amd64-gnu.tar.gz`
- `xray-pack-linux-amd64-musl.tar.gz`

GNU 版本默认链接构建机的系统 OpenSSL 3，以缩短 CI 构建时间；这意味着
目标系统需要兼容的 OpenSSL 3.x。musl 版本始终静态链接、完全自包含，是
跨发行版分发时的推荐选择。

如果需要 GNU 版本也不依赖系统 OpenSSL，请设置仓库变量
`VENDOR_OPENSSL=1`，`release.yml` 会重新启用 vendored OpenSSL 构建。

`build-xray.yml` 里的 Xray-core 包不受影响：Go 可以直接交叉编译到
Linux/Windows/macOS 和多种 CPU 微架构，19 个目标都能在托管 Runner 上完成。

如果需要发布 macOS、Windows 或 ARM 的 `xray-pack` 二进制，请准备一台带
Docker 的自托管 Runner，然后设置仓库变量 `CROSS_RUNNER`。`release.yml`
的 `build-cross` 任务会自动启用。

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

4. `release.yml` 会构建二进制、生成 `SHA256SUMS` 并创建 Release。

## 手动构建 Core 包 / Manual core build

在 Codeberg 的 **Actions → Build Xray/v2ray core bundles → Run workflow**
中选择版本、核心类型、地区和是否创建 Release。默认只上传 Actions
artifact，不创建 Release。

> 该工作流会并行构建 19 个 Go 目标，属于较重的手动任务。请遵守 Codeberg
> 的公平使用原则，避免频繁触发。日常 PR 只运行轻量的 `ci.yml`。

## 与 GitHub 的差异 / Differences from GitHub

- 工作流目录是 `.forgejo/workflows/`，不是 `.github/workflows/`。
- 短名称的 `uses: actions/checkout@v7` 会解析到 `data.forgejo.org` 镜像。
  本项目一律使用完整 URL，避免实例配置差异。
- `upload-artifact` / `download-artifact` 使用 Forgejo 的分支：
  `code.forgejo.org/forgejo/upload-artifact@v5` 与
  `code.forgejo.org/forgejo/download-artifact@v7`。
- 没有 Dependabot；使用 Renovate。
- `permissions:` 键在 Forgejo Actions 中不生效，已从工作流中移除。
- 发布使用 `code.forgejo.org/actions/forgejo-release@v2`，而不是
  `softprops/action-gh-release`。

## 故障排查 / Troubleshooting

- **Job 一直排队**：`runs-on` 的标签没有在线 Runner。检查
  **Settings → Actions → Runners**。
- **`repository not found`**：`uses:` 使用了短名称，但镜像里没有该 Action。
  改成 `https://data.forgejo.org/...` 或 `https://code.forgejo.org/...`。
- **Artifact 上传失败**：确认 Runner 已启用 artifact 服务；托管 Runner
  默认支持。
- **Release 创建失败**：检查 `RELEASE_TOKEN` 是否有 `write:repository`
  权限，以及标签是否已存在。
- **超过 10 分钟被取消**：托管 Runner 的硬限制。拆分任务、启用缓存，或
  改用自托管 Runner。
