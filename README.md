# Lacus

Lacus 是一个面向 macOS 的本地编程助手。你可以按工作区管理会话，查看代码变更，运行终端命令，并通过 MCP 和插件扩展工具。桌面端、终端界面和 ACP 客户端共用 Rust App Server。

## 本地开发

使用 `rust-toolchain.toml` 指定的 Rust 工具链。开发脚本 `./dev` 使用独立的数据目录。传入自己的模型配置文件即可启动终端界面。

```sh
./dev help
./dev --model-config /path/to/models.json
./dev stop
```

如需登录 Lacus 账户，在编译前通过环境变量 `LACUS_ACCOUNT_URL` 指定账户服务地址。账户用于登录和查看用量，模型提供商需要另行配置。请勿将服务地址或凭据提交到仓库。

前端使用 `.node-version` 指定的 Node.js，在仓库根目录运行以下命令。

```sh
npm ci --prefix web
npm run build --prefix web
npm test --prefix web
```

## 构建桌面端

在 Apple Silicon Mac 上安装 Xcode 命令行工具、Rust、Node.js 和 Python 3。确保 `master` 工作区干净、与 `origin/master` 一致，并已设置 `LACUS_ACCOUNT_URL`。在仓库根目录运行 `node scripts/build-macos-app.mjs`，产物位于 `dist/macos/Lacus.app`。应用内含 Web 界面、命令行工具、默认插件和供 SSH 连接使用的 Linux 后端。

## 文档与许可

- [开发环境](docs/architecture/build.md) · [本地开发与账户配置](docs/architecture/development.md)
- [功能清单](docs/feature-list.md) · [命令行](docs/zh/design/cli-commands.md) · [插件开发](docs/typescript-plugin-authoring.md)
- [架构](docs/architecture/README.md) · [文档索引](docs/INDEX.md)

Lacus 派生自 arcships 以 MIT 许可证发布的源码。版权与第三方声明见 [LICENSE](LICENSE) 和 [NOTICE](NOTICE)。
