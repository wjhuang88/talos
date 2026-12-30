# Talos

[![Latest Release](https://img.shields.io/github/v/release/wjhuang88/talos)](https://github.com/wjhuang88/talos/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

[English](README.md) · [使用指南](https://talos.hwj.zone/zh/docs.html) · [版本下载](https://github.com/wjhuang88/talos/releases)

Talos 是用 Rust 编写的开源终端编程助手。你可以在项目目录里启动它，追踪跨文件的函数调用、复现测试失败，或审查 Git 差异。你可以选择模型，并在 Talos 请求授权时检查它要修改的文件和执行的命令。

[快速开始](#快速开始) · [模型配置](#模型配置) · [会话管理](#会话管理) · [扩展能力](#扩展能力) · [权限与隐私](#权限与隐私) · [常见问题](#常见问题)

## 用 Talos 做什么

| 任务 | 可以这样问 Talos |
|---|---|
| 熟悉项目 | “找到命令行入口，追踪一个配置项从参数解析到实际生效的完整路径。” |
| 评估改动影响 | “查找这个函数的调用方，列出依赖它返回类型的测试。” |
| 修复缺陷 | “先用一条测试复现问题，再做最小修改，最后重新运行这条测试。” |
| 审查改动 | “分别检查已暂存和未暂存的改动，指出哪些行为变化还缺少回归测试。” |

Talos 支持按文件名和文本搜索，也能在支持的语言中查找符号、引用和导入关系。你可以在同一段对话里让它编辑文件、运行项目工具、查阅 Git 历史。测试运行器等外部命令需要在本机环境中可用。

> 本文介绍 `main` 分支当前已实现的功能，工作区版本为 `0.12.0-preview.5`。同名预览版是打标签时的快照，可能不包含后续改动。默认安装的是稳定版，功能差异见[稳定版说明](https://github.com/wjhuang88/talos/releases/latest)。

## 快速开始

准备好终端和可用的模型服务。安装脚本默认下载预编译的稳定版，也可以[手动下载压缩包](https://github.com/wjhuang88/talos/releases/latest)自行安装。

### 1. 安装 Talos

**使用当前分支**。安装 Git 和 [rustup](https://rustup.rs/) 后，使用仓库[指定的工具链](rust-toolchain.toml)构建 CLI。已有源码时，直接在仓库根目录执行构建命令即可。

```bash
git clone --branch main https://github.com/wjhuang88/talos.git
cd talos
cargo build --locked --release -p talos-cli
```

后续命令中的 `talos` 可以替换为 `target/release/talos`（Windows 下为 `target\release\talos.exe`）的绝对路径，也可以把该目录加入 `PATH`。

**安装稳定版**

**macOS 和 Linux**

```bash
curl -fsSL https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.sh | sh
```

**Windows x86_64（PowerShell）**

```powershell
iex (irm https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.ps1)
```

运行 `talos --version` 检查安装结果。如果找不到命令，请将 `~/.talos/bin`（Windows 下为 `%USERPROFILE%\.talos\bin`）加入 `PATH`，然后重新打开终端。

<details>
<summary>手动下载或安装指定版本</summary>

从 [GitHub Releases](https://github.com/wjhuang88/talos/releases) 下载对应平台的压缩包并解压。

| 平台 | 压缩包 |
|---|---|
| Linux x86_64 | `talos-x86_64-linux.tar.gz` |
| Linux ARM64 | `talos-aarch64-linux.tar.gz` |
| macOS Intel | `talos-x86_64-darwin.tar.gz` |
| macOS Apple Silicon | `talos-aarch64-darwin.tar.gz` |
| Windows x86_64 | `talos-x86_64-windows.zip` |

安装指定版本前，请确认发布页上有对应的标签和平台文件。以下以预览版为例。切换版本前，请备份 `~/.talos` 和单独配置的插件存储目录。

```bash
curl -fsSL https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.sh \
  | TALOS_VERSION=v0.12.0-preview.5 sh
~/.talos/bin/talos --version
```

```powershell
$env:TALOS_VERSION = 'v0.12.0-preview.5'
iex (irm https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.ps1)
& "$env:USERPROFILE\.talos\bin\talos.exe" --version
Remove-Item Env:TALOS_VERSION
```

要恢复稳定版，请清除 `TALOS_VERSION` 并重新运行默认安装脚本。安装脚本只替换可执行文件，不会回退配置或会话数据。旧版本可能无法读取新数据。

</details>

如果已经安装 Rust，也可以通过 [crates.io](https://crates.io/crates/talos-cli) 安装命令行工具。

```bash
cargo install talos-cli --bin talos --locked
```

### 2. 打开项目

在终端中进入一个你信任的项目根目录，运行以下命令。

```bash
talos --version
talos
```

如果尚未配置模型，Talos 会打开模型选择器。选择账号有权使用的模型，按提示配置凭据。之后可以运行 `talos init` 重新打开向导。

**发送代码前**，请确认项目的数据使用规则。Talos 在本机运行，但远程模型服务商可能收到你的提问、文件内容和工具输出。

### 3. 完成第一个任务

先让 Talos 从仓库中找出项目自己的测试方法。

> 阅读 README 和构建配置，找一条小型测试。告诉我它在哪个文件里、怎么单独运行。先不要修改文件或执行命令。

核对路径和命令后，在同一会话里继续。

> 只运行这条测试，告诉我实际执行的命令和结果。如果失败，先解释原因，暂时不要改代码。

收到授权请求时，请检查命令和工作目录。如果缺少测试工具，可以先让 Talos 找出项目的环境搭建说明，再决定是否安装。

默认提示会引导 Talos 核实结论、说明不确定之处，并立即遵循你的纠正或停止要求。询问进度时，原任务仍然保留。用 `--append-system-prompt` 可以追加要求。用 `--system-prompt` 可以替换默认身份和任务指引，工具规则和运行时上下文仍会保留。

## 终端使用方式

在系统终端中运行以下命令。使用 `talos --help` 查看已安装版本支持的选项。

| 命令 | 使用场景 |
|---|---|
| `talos` | 打开交互界面，开始多轮对话 |
| `talos "解释最近一次提交"` | 带着问题进入交互界面 |
| `talos --inline` | 在当前终端中对话，保留滚动历史 |
| `talos -p "总结已暂存的改动"` | 将单次回答输出到标准输出，然后退出 |
| `talos --continue` | 继续当前工作区最近一次会话 |
| `talos --resume` | 从历史会话中选择 |

在脚本中使用前，请先配置模型和凭据。`--no-init` 会跳过首次设置向导。打印模式仍会调用配置的模型，服务商可能收取费用。

```bash
talos --no-init -p "用三条要点总结已暂存的改动，并指出缺少哪些测试。"
```

## 模型配置

在交互界面输入 `/connect` 添加服务商或配置接口地址，再输入 `/model` 选择模型。这两个命令都会打开菜单，无需附加参数。用 `/status` 查看当前模型和 Token 用量。

在终端中可以查询内置模型目录。目录展示 Talos 已知的模型，账号实际可用的范围由服务商决定。

```bash
talos --available-models
talos --available-models --available-models-filter anthropic
```

| 模型服务 | 凭据或配置 |
|---|---|
| OpenAI | `OPENAI_API_KEY` |
| Anthropic | `ANTHROPIC_API_KEY` |
| 兼容 OpenAI 的网关 | 指定 `base_url`、模型 ID 和接口支持的协议 |

使用 GitHub Copilot、Gemini、Azure OpenAI 或 Amazon Bedrock 时，请查阅[服务商接入指南](docs/reference/PROVIDER-PROTOCOLS.md)，确认 `main` 中各项集成的认证方式、支持的接口和限制。

### 接入自定义网关

编辑 `~/.talos/config.toml`，替换示例地址和两处 `your-model`。在启动 Talos 的环境中设置 `MY_GATEWAY_API_KEY`，配置文件中只需填写变量名。

```toml
provider = "my-gateway"
model = "your-model"

[providers.my-gateway]
protocol = "openai-chat"
base_url = "https://gateway.example.com/v1"
api_key_env = "MY_GATEWAY_API_KEY"

[providers.my-gateway.models."your-model"]
context_limit = 32768
output_limit = 4096
```

请按服务商公布的数值填写上下文和输出上限。示例使用 Chat Completions。接入 Responses 时用 `openai-responses`，接入 Anthropic Messages 时用 `anthropic-messages`。更多示例见[配置参考](docs/reference/config.reference.toml)。

## 会话管理

想保留当前讨论并尝试另一种方案时，可以用 `/fork` 复制会话历史。两个会话共用工作目录，任何一边的编辑都会影响同一份文件。

| 对话内命令 | 用途 |
|---|---|
| `/new` | 开始新对话，保留原会话 |
| `/resume` | 列出当前工作区可恢复的其他会话 |
| `/compact` | 压缩发给模型的上下文，保留原始历史 |
| `/todo` | 查看当前会话的待办事项 |
| `/copy last` | 复制最近一次回答 |
| `/export notes.md` | 通过权限检查后将对话导出到文件 |
| `/help` | 查看可用命令 |
| `/quit` | 退出 Talos |

一次任务连续调用很多工具时，Talos 可以整理较早完成的调用并在原回合自动继续，保留你的原始指令、补充要求和最新一批工具结果。完整请求的估算用量达到窗口的 95% 时会触发自动压缩，从 80% 起可用 `/compact` 手动请求。跳过指令原文的摘要只保存在内存中，恢复会话时可从原始记录重建。若必留内容仍超出窗口，可减少附件或输出预留，或选择上下文窗口更大的模型。

### 让 Talos 跨会话记住偏好

笔记本默认关闭。首次启用前，请先退出旧版 Talos 进程。

```sh
talos memory status
talos memory enable
talos memory list
```

新开会话，告诉 Talos“请记住，我喜欢简短的报告”。在第二个会话里询问报告偏好。当前模型自行决定何时读写笔记，操作可能需要你批准。全局笔记属于当前用户的本地配置目录。会话笔记只在同一个持久会话中可见，恢复会话或压缩上下文后仍然保留。

当你说“继续”时，默认提示会引导模型先用对话中已有的信息。缺少先前的决定时，可以查会话笔记。有待办工具时，可以核对尚未完成的工作。旧进度可能已经过时，报告完成前应核实当前文件、测试或任务结果。没有笔记本或待办工具也能继续。证据不足或访问被拒绝时，模型应说明哪些结果无法核实。

在交互终端或桌面端输入 `/memory status` 或 `/memory list session`，可以直接在本机查看笔记。执行 `talos memory disable` 可撤销模型访问权限，并保留已有笔记。删除笔记不会清除聊天记录、旧库和备份。编辑、彻底遗忘或升级旧版前，请阅读[笔记本操作与迁移说明](docs/reference/NOTEBOOK.md)。

SDK 宿主可以启用 `notebook` 功能，通过 `RuntimeBuilder::notebook_store` [接入自己的笔记本存储](docs/reference/RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host)。本地实现使用 SQLite。

### 带着截图提问

选择支持图片输入的模型，输入 `/attach screenshot.png`。用 `/attachments` 检查待发送列表，或用 `/detach 1` 移除第一张图。图片会随下一条消息发送，请提前裁掉敏感信息。

> 对照这张截图和设置页组件，找出可能导致标签文字被截断的布局规则。

在交互界面中还可以用 `/paste-image`、**Ctrl+V** 或 **Alt+V** 添加本机剪贴板里的图片。等附件确认后再发送。如果终端拦截了快捷键，请使用斜杠命令。

也可以将本地图片拖到终端输入框中的文字之间，发送前请检查图片位置。

### 操作本机应用

[本机应用控制](docs/reference/COMPUTER.md)默认关闭。运行 `talos diagnostics computer` 检查平台支持情况。Windows 和 macOS 需要使用可信的本地构建版辅助程序。

在[支持按任务授权的源码构建版](docs/reference/COMPUTER.md#ask-in-ordinary-chat)中，先在当前 TUI 对话执行一次 `/computer setup`。之后可以直接说「把已打开的 TestPad 里唯一的文本框改成『下午三点开会』」。在本机核对应用后，Talos 会继续执行原指令，覆盖前还需要单独确认完整内容。用 `/computer stop` 接管。此流程已在 Linux x86_64 GNU 上验证。

在 x86_64 和 aarch64 上，Linux GNU 应用可通过 [Rust 任务接口](docs/reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task)显式选择可信的同架构静态 musl 辅助程序。SDK 默认初始化和 TUI 仍要求目标平台完全匹配。

Windows x64 MSVC 上，[支持窗口操作的源码构建版](docs/reference/COMPUTER.md#window-actions-on-windows)可通过 `/computer actions SHA256 PATH` 选择可信的本地 0.2.0 辅助程序。可以试试「选择测试应用里的『待办』并核对状态」。每次操作都需确认。采集窗口画面、把画面发给模型需要分别授权。请在隔离测试窗口中使用，通过独立终端复核。

如需手动选择应用并逐次确认，用 `/computer enable`。用 `/computer status` 查看当前模式，用 `/computer disable` 关闭。

## 扩展能力

| 需求 | 选择 |
|---|---|
| 在多个任务中复用操作步骤 | 用 Markdown 编写 Skill |
| 调用其他应用提供的工具 | 本机或远程 MCP 服务 |
| 增加语法高亮和符号分析能力 | 语言包 |
| 仅在本次启动时加载本地 WebAssembly 工具包 | `talos --plugin /path/to/package` |

### Skills

在项目中创建 `.talos/skills/review-tests/SKILL.md`，把常用的测试审查步骤保存在仓库里。个人跨项目复用的 Skill 可以放在 `~/.talos/skills/`。

```markdown
---
name: review-tests
description: 检查改动是否有对应的回归测试。
---

1. 从代码差异中找出发生变化的行为。
2. 为每项行为找到对应测试，列出文件路径。
3. 指出一个尚未覆盖的边界条件。不要修改文件。
```

启动新会话，输入 `/skills` 确认 Talos 已发现这个 Skill，再输入 `/skills activate review-tests`，然后请它审查改动。激活后，指令正文会加入后续模型请求。使用他人提供的 Skill 前请先检查内容。

### MCP

Talos 支持通过本机标准输入输出（stdio）、Streamable HTTP 或旧版 SSE 连接 MCP 服务。如果已有远程服务，可以在 `~/.talos/config.toml` 末尾加入以下配置。

```toml
[[mcp.servers]]
name = "team-docs"
transport = "streamable_http"
url = "https://mcp.example.com/mcp"
auth_token_env = "TEAM_DOCS_TOKEN"
```

替换示例地址，通过环境变量 `TEAM_DOCS_TOKEN` 提供服务所需的 Bearer 令牌，然后重启 Talos。用 `/mcp` 查看启动时的连接状态和工具来源。服务端会收到传给工具的参数，请只连接可信服务。

请直接配置最终地址。Talos 不跟随重定向，SSE 服务公告的 POST 地址须与连接地址同源。远程会话断开或过期后，新调用可以重新连接并核对服务端身份和工具定义。只要其中一项与启动时不一致或无法核验，Talos 就不会发送参数。拒绝初始化的旧版 SSE 服务在重连时也无法核验身份。请先确认变更，再重启 Talos 重新发现工具。

看到 **outcome unknown（结果未知）** 时，服务端可能已经执行了操作。Talos 不会自动重发这次调用，请先在服务端核实结果。**Call not sent（调用未发出）** 表示工具请求没有发出，握手和查询工具清单等准备请求仍可能已送达。

### 语言包与插件

运行 `talos diagnostics languages` 可离线查看当前可用的语法分析器。需要 Rust 或 Python 支持时，可以选择执行对应的安装命令，也可以同时安装两者。

```bash
talos bundle add rust
talos bundle add python
talos bundle list
```

语言包来自 GitHub Releases，使用 WebAssembly 运行，可以处理对应语言的源码。直接下载会检查包结构和兼容性，**不会验证发布者身份**。

重启 Talos 后即可使用已选择的语言。用 `talos --no-saved-languages` 临时跳过加载，或用 `talos bundle remove python` 移除直接下载的 Python 包。用 `/language rust` 检查当前会话的 Rust 语言支持，用 `/plugins` 查看加载的插件。详见[语言包下载](docs/reference/LANGUAGE-DOWNLOAD.md)和[本地扩展包](docs/reference/LOCAL-BUNDLES.md)。

## 权限与隐私

- **工作区访问**。读取工作区文件可能无需确认。写入、删除、修改 Git 状态和运行命令都经过权限检查。已有授权可能覆盖后续操作。
- **工作区之外**。访问外部文件需要对具体路径明确授权。非交互模式下无法获得必要授权时，请求会被拒绝。
- **凭据保护**。建议使用环境变量。直接写入配置的密钥即使在命令输出中被遮蔽，仍然会保存在配置文件里。请避免在仓库、截图和导出的对话中泄露凭据。
- **中断与复查**。按 **Esc** 可中断当前任务。已经执行的操作不会自动撤销。提交前请用 `git status` 和 `git diff` 复查。

想提前了解某项操作需要哪些授权，可以先做权限预检。以 Rust 项目为例，在兼容 POSIX 的终端中运行下面的命令。预检不会执行测试或授予权限。

```bash
talos permissions preflight --operation 'bash={"command":"cargo test"}'
```

## 常见问题

**为什么找不到 README 中的命令？**

用 `talos --version` 和 `talos --help` 核对实际运行的版本。macOS 和 Linux 可运行 `command -v talos`，Windows 可运行 `where.exe talos`。本地编译版和安装脚本下载的稳定版可能同时存在。

**命令输出为什么会被截断或出现乱码？**

前台 shell 和 `exec` 会标明省略的原始字节数，包括截断处未保留完整的 UTF-8 字符。如果预览提示可以续读，可在同一轮让 Talos 继续查看。每次续读都会重新检查权限，只读取保留的报告，不会重跑命令，也无法恢复已丢弃的内容。

本轮内，未读完的报告会一直保留，除非主动释放。默认只用内存，最多保留 8 份，共 4 MiB。新报告放不下时，Talos 会提示容量不足，先前未读完的报告仍可用原游标续读。`read_command_output` 使用返回的字节偏移。不再需要的报告可以让 Talos 释放。请勿为了找回输出而重复执行命令。[SDK 宿主](docs/reference/RUNTIME-SDK-CONTRACT.md#paging-a-foreground-command-report)可显式启用有上限的临时存储，也可以注册自己的命令包装工具。

在 Windows 前台 `powershell` 工具中，运行 `python report.py 2>&1 | Select-Object -Last 6` 这样的命令**无需设置编码**。Talos 能识别单个常见的 Python 3 或 Node.js 文本命令，包括常用的内联写法。审批时会显示本次调用的独立控制台设置。Python 未声明 `PYTHONIOENCODING` 时，Talos 只在子进程环境中补上 `utf-8`，也会影响标准输入及后代进程。命令中声明的 UTF-8 或 GBK 优先于继承值。Node.js 的常规文本按 UTF-8 处理。

PowerShell 可能在过滤前就解码原生输出。Talos 保持 PowerShell 最终的两个写入器为 UTF-8。GBK 程序和 PowerShell 可能共用标准错误流，此时报告还可能附上同一份字节的 UTF-8 片段，便于查看启动错误。原始字节只统计一次。

混合脚本、动态调用、其他编码以及使用 `-E`、`-I` 等参数的 Python 命令保留 PowerShell 原有行为。只有确认整条命令都输出 UTF-8 时，才适合用 `"native_output_encoding": "utf-8"` 强制指定本次前台调用的解码方式。独立控制台设置失败时，命令不会启动。程序自行更换编码、同名包装程序和任意二进制数据仍可能出现乱码。详见[支持的命令形式](docs/decisions/057-windows-powershell-process-boundary.md#i440-automatic-native-text)。

`PowerShell (native exit: unknown) [exit 1]` 表示 PowerShell 执行失败。原生程序即使成功，合并错误流也可能影响 shell 状态。复合命令中的 `$LASTEXITCODE` 还可能来自较早的程序。如果需要程序自身的 `exit_code`，请一开始就用 `exec` 直接传入可执行文件和参数，并尽量让程序输出 UTF-8。长结果可按提示使用 `read_command_output` 续读，避免重复执行有副作用的命令。

**服务商为什么拒绝请求？**

用 `talos config get model` 查看配置中的模型，再用 `/status` 核对当前会话。确认启动 Talos 的终端能读取凭据、账号有模型权限，且网关地址与协议匹配。提交问题时请勿粘贴完整配置。

**为什么找不到之前的会话？**

回到原来的项目目录运行 `talos --resume`。交互界面中的 `/resume` 只列出当前工作区里其他有内容的会话。

**仍未解决？** 请在 [GitHub Issues](https://github.com/wjhuang88/talos/issues) 中提供操作系统、`talos --version` 输出、复现步骤和脱敏后的错误信息。

## 更多资料

- [模型服务协议](docs/reference/PROVIDER-PROTOCOLS.md) — 接口选择、按模型覆盖配置和不同服务的认证方式。
- [本机应用控制](docs/reference/COMPUTER.md) — 了解支持的平台、辅助程序和单个应用的授权范围。
- [浏览器插件](docs/reference/I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session) — 在 Linux x86_64 上试用插件，操作仅限于隔离的本地页面。
- [插件测试工具](crates/talos-plugin-testkit/README.md) — 在加载语言包前检查并测试它。
- [版本说明](https://github.com/wjhuang88/talos/releases) — 查看已发布版本和升级说明。

[Apache License 2.0](LICENSE)
