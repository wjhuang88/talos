# Talos

### SQLite 迁移（开发候选）

SQLite 升级候选使用 bundled SQLite 3.54.1 和 rusqlite 0.43。
直接使用 rusqlite 错误类型的 Rust 调用方需要同步升级；恢复索引操作现在要求
可变索引引用。API、数据兼容及回退要求见 [ADR-106](docs/decisions/106-sqlite-native-upgrade-and-error-type-migration.md)。
这项依赖类型变更需要随下一个 minor 版本交付，不属于 0.10 补丁升级，也不要求
改写已有会话数据。交付前仍需原生平台和运行宿主验收。


### 进程内存策略（I316 开发中）

Unix 和 Windows 前台 Shell 每条输出流最多保留 1 MiB 原始字节，并显示截断提示；
超时或取消时由进程监督器清理进程组或 Job，宿主可通过清理凭证确认完成。
结果先显示 stdout，再显示 stderr，不保留两条流的交错到达顺序。

Shell 和 `exec` 支持可选整数参数 `memory_limit_mib`，范围为 64～65536，
1 MiB = 1048576 字节；省略时保留 2048 MiB 默认策略。exec 的顺序、并行和
管道步骤继承请求值，也可逐步骤显式覆盖。限制逐进程应用；后台执行支持单个
命令，不支持组合任务。

Unix 使用虚拟地址空间限制 `RLIMIT_AS`，不是 RSS；省略参数时为 best-effort，
显式设置失败则拒绝启动，包括拒绝该设置的 macOS 环境。不会提高继承的硬上限。
Windows 使用 Job 的逐进程 committed-memory 限制，默认值的实际强制执行是新增
行为，可能拒绝此前可分配超过 2 GiB 的命令。两者都不是整个进程树的总内存配额。
工具输出说明所用策略，不将 best-effort 描述为已验证的强制限制。完整请求仍受
权限控制。本开发变更仅能随下一个 minor 版本及 API 迁移交付，不属于 0.10 补丁承诺。

[![Release](https://github.com/wjhuang88/talos/actions/workflows/release.yml/badge.svg)](https://github.com/wjhuang88/talos/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/wjhuang88/talos)](https://github.com/wjhuang88/talos/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.96%2B-orange)](https://www.rust-lang.org/)

[English](README.md)

Talos 是一个 Rust 原生的本地编码 Agent，面向希望在自己机器上运行、审查和扩展 Agent
运行时的开发者。它提供终端 UI、模型提供商适配、会话历史、内置编码工具、显式权限控制、
运行时 Skills、MCP/RPC 集成和项目治理支持，同时保持默认本地、边界清晰、可审计。

当前工作区面向 [`v0.12.0-preview.5` 预览版](docs/releases/v0.12.0-preview.5.md)。
在终端输入框中，可以把图片拖到文字之间。要试用 [Computer](docs/reference/COMPUTER.md)，
请先选择一个应用，再逐项确认操作。Computer 默认关闭。

`main` 上的安装器默认选择[最新稳定版](https://github.com/wjhuang88/talos/releases/latest)。
试用预览版时，请先在 [GitHub Releases](https://github.com/wjhuang88/talos/releases)
确认对应平台的文件已发布，再按[安装说明](#安装)指定完整标签。旧安装脚本可能会自动选中预览版。
后续规划见[项目状态](#项目状态)。

## 主要能力

- **本地优先的编码 Agent**：支持交互式 TUI、inline 模式和脚本友好的 print 模式。
- **可配置的提供商与模型**：通过无参数的 `/connect` 和 `/model` 选择器添加 OpenAI 或 Anthropic 兼容提供商、发现模型并切换当前会话，不再解析命令字符串。
- **视觉附件**支持 PNG、JPEG、GIF 和 WebP。可以在 TUI 中拖入图片、使用 `/attach`，或在 print 模式使用 `--attach`。Talos 会检查模型能力、路径权限、文件格式、大小、像素和内容是否发生变化。
- **默认安全的工具运行时**：文件写入、删除、Git 写操作、Shell 执行、网络动作和 MCP 工具都经过显式权限边界。
- **Rust 原生核心**：基于 workspace 的小 crate 架构，默认不依赖 Node/Python 运行时。
- **可嵌入 Rust 运行时**：初始 `talos-runtime` facade 允许其他 Rust 项目在不依赖 Talos CLI/TUI crate 的情况下构造安全的进程内 Agent 运行时。
- **可审计内部结构**：记忆、配置、CLI/TUI 和 agent compaction 等超大模块已拆成聚焦的 Rust 模块，并通过行为保持验证。
- **内置编码工具**：覆盖文件、搜索、编辑、Shell、符号索引、目录树、diff/stat、Git、HTTP 请求和 Web 搜索。
- **持久会话与记忆**：SQLite 会话历史、搜索、分支/分叉、导出、语义记忆固化和保留策略预览。
- **渐进式上下文**：运行时 Skill 发现和显式 Skill 主体/引用激活，不把隐藏内容直接倒入可见历史。
- **请求上下文预算**：TUI 在取得准入证据前显示 `?`，之后显示本地估算 `~N%`，包含工具定义、安全余量和输出预留，不使用计费量计算。超限时仅从当前请求中有界移除较旧的完整工具交换，保留指令与最新完整交换；无法恢复则明确拒绝，不重放工具。未发布的整请求 checkpoint 保留 Actor 原始历史，派生投影可重建；TUI/inline 提供手动压缩入口。自动压缩尝试显示临时进度、token 估算和有界失败原因，不展示 checkpoint 内容。 摘要生成可使用请求内短来源标识，安装前恢复原始标识并校验来源与预算；过长摘要最多在同一截止时间内缩短一次，不接受未完整结束的响应。后续模型提交的检查点在重新验证来源身份与有效授权后使用自己的准备预算，不沿用旧发现操作的工作期限。 可用 `history_search` 的 `source_search` 模式定位可提交的检查点来源，再以 `source_detail` 读取，包括初始正文缓存之外的来源。检索仅覆盖有界安全正文投影；持久历史搜索引用仍不能代替检查点来源授权。 检查点替换可压缩的旧前缀；从倒数第十条用户消息起的后缀保持不变，不包含在检查点来源检索中。
- **模型主动 checkpoint（未发布、部分实现）**：Runtime 与 CLI 注册 `compact_context` 和 `history_search`。模型先发现不透明 snapshot；压缩受理后另有最终结果，有界搜索/详情用于恢复符合权限与持久化策略的原始历史，不重跑原工具。持久历史恢复要求受支持的本地存储与获准恢复投影；旧的未验证工具结果可能不可恢复。持久恢复通过 Runtime/Session 存储提供；旧 CLI 存储尚不提供恢复凭据，因此其持久搜索/详情仍不可用。Windows 持久恢复与 fork 候选已通过原生 workspace 测试，但尚未合并，完整平台验收仍未完成。参见 [Runtime SDK 契约](docs/reference/RUNTIME-SDK-CONTRACT.md)与 [I313 验收状态](docs/iterations/I313-model-checkpoint-history.md)。
- **可扩展表面**：MCP 工具、Hooks、JSON-RPC、工程治理状态和显式本地只读 WASM 包已实现；远程插件分发与浏览器控制面仍单独受限。

未发布的 CLI 启动历史恢复已在 TUI、交互和 inline 模式接入可取消分页。
读取失败会停止启动，不再静默使用空历史。超大单条记录、损坏或不支持的来源
会返回错误，原始历史文件保留。`/resume` 和模型切换也使用分页恢复，恢复失败保留当前会话；
CLI fork 从同一捕获历史分页暂存原字节，并在取消时清理未发布子会话；要求文件系统支持硬链接。
参见[启动兼容性边界](docs/reference/RUNTIME-SDK-CONTRACT.md#cli-startup-history-restoration-i313-candidate)。

终端中的 Markdown 表格会在单元格内换行。窗口过窄时，每行数据按列名和值分项显示。

## 当前 Release 边界

`v0.12.0-preview.5` 适合本地开发者在自己机器上使用，并由操作者审查工具动作和配置。它还不是远程多用户服务、
插件市场、浏览器自动化控制面或自主后台守护进程。

本次预览版包含以下能力。

- TUI、inline 和 print 运行模式。
- 用 `talos bundle add` 从 GitHub Releases 按需安装 Rust 或 Python，并为后续会话选择该语言包。
  这种方式不验证发布者。签名安装仍需另行选择。用 `talos bundle list` 离线检查本地清单。
  插件作者可单独下载 Plugin Test Kit。
- TUI 模式下默认启动只读 loopback dashboard；成功后会在仅用于显示的 TUI Logo 区域给出
  完整、可复制的纯文本本地 URL。普通宽度占一行，窄宽度会完整换行而不截断；启动失败仍
  显示临时错误提示。浏览器中的 `/`、`/status`、`/history`、`/governance`、`/config` 和
  `/extensions` 共享一套浅色、紧凑、Nord 衍生的只读界面，提供清晰的键盘焦点、响应式布局
  和确定性的空状态。五个数据路由仅在显式 `Accept: text/html` 时返回渲染页面；未显式请求
  HTML 时继续保持现有 JSON/纯文本接口。`/activity` 新增基于有界 SSE 的 GET/只读实时工作区，
  展示当前 Session/模型/Turn、白名单语义活动、权威用量，以及成功写入并再次脱敏的运行日志；
  prompt/消息正文、thinking/reasoning、审批参数、原始工具输入/结果、凭据和未知事件变体不会
  进入该投影。重连仅使用进程内事件 ID 和有界 replay/reset，不构成持久 Session 历史。当前
  Dashboard UI 仅提供英文界面，双语
  README 不代表页面本身已经国际化。所有动态内容都会在展示前进行 HTML 转义和输出边界
  脱敏，配置继续保持掩码。服务仅绑定 `127.0.0.1`，不注册任何写入/动作路由；per-process
  bearer token 默认关闭。设置 `[dashboard] loopback_only = false` 后要求 token，Logo 条目只
  显示不含 token 的基础 URL 和 `authentication required`，凭据不会显示或写入日志。当前
  TUI 不发送终端超链接转义序列。默认 loopback 模式是受支持的浏览器实时查看路径；要求认证
  的模式仍只支持显式请求头，不新增浏览器 token 交付机制。
- 本地模型配置，密钥显示自动脱敏。
- 无参数的提供商/模型选择器、自定义兼容提供商向导、受限模型发现和结构化会话切换。
- 面向目录确认支持视觉输入模型的显式本地图片附件，采用精确路径授权和安全历史摘要。Anthropic 兼容 wire 行为已有 fixture 覆盖；真实 Provider 验证取决于操作者凭据。
- 带权限控制的内置编码工具。
- 会话存储、搜索、清理、维护、记忆固化和探索库导入。
- 从 `.talos/skills/`、`~/.talos/skills/` 和父级 `.talos/skills/` 发现运行时 Skills。
- MCP stdio 工具和 JSON-RPC 基础设施。
- 通过可重复的 `--plugin DIRECTORY` 显式加载本地只读 WASM 包；未指定时不会加载，
  已加载工具仍经过权限、来源标记和资源上限。
- `talos-runtime` crate 中的初始 Rust 嵌入 facade。

以下能力仍在规划或研究中。

- 嵌入式运行时 facade 的稳定 1.0 SDK 承诺。
- 从 dotagents shared directory 发现 `~/.agents/skills/`。
- 远程 Web 控制、浏览器自动化、Web 批准和 Web 写操作/动作路由。
- 插件市场、无人值守安装、自动激活、host call 和可写插件。
- 当前 web/fetch 基础能力之外的 PDF/Office 文档解析。
- 远程或 P2P 会话控制。

## 安装

### 下载 Release

macOS 或 Linux 安装最新稳定版。

```bash
curl -fsSL https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.sh | sh
```

Windows x86_64 在 PowerShell 中安装最新稳定版。

```powershell
iex (irm https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.ps1)
```

请先在 [GitHub Releases](https://github.com/wjhuang88/talos/releases) 确认对应平台的预览版文件已发布，
备份 `~/.talos` 和单独设置的插件存储，再使用以下命令指定完整标签。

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

安装器只替换可执行文件，配置、会话和插件数据不会随版本回退。`TALOS_INSTALL_DIR` 只改变程序位置。
建议使用独立测试存储。更改策略、保存语言选择或安装原生包之前，请先升级共享存储的所有客户端。
旧版可能拒绝新记录，请保留信任和撤销历史。清除 `TALOS_VERSION` 后再次运行默认命令即可恢复稳定版。
标签或对应平台的文件缺失时，安装会停止。

安装脚本放在 `install/`，因为它们是面向用户的 release 入口。开发和治理脚本放在
`scripts/`；pre-1.0 安装器目录清理后，不再保留旧的 `scripts/install.*` 路径。

也可以从 [GitHub Releases](https://github.com/wjhuang88/talos/releases) 下载对应平台的压缩包，然后解压：

```bash
tar -xzf talos-aarch64-darwin.tar.gz
chmod +x talos
./talos --help
```

已发布的压缩包名称：

| 平台 | 压缩包 |
|---|---|
| Linux x86_64 | `talos-x86_64-linux.tar.gz` |
| Linux ARM64 | `talos-aarch64-linux.tar.gz` |
| macOS Intel | `talos-x86_64-darwin.tar.gz` |
| macOS Apple Silicon | `talos-aarch64-darwin.tar.gz` |
| Windows x86_64 | `talos-x86_64-windows.zip` |

Windows ARM64 产物暂未发布。

### Cargo Install 状态

Cargo 默认安装 crates.io 当前提供的稳定版。

```bash
cargo install talos-cli --bin talos --locked
```

试用预览版时，请先在 [crates.io](https://crates.io/crates/talos-cli) 确认版本已发布，再指定完整版本号。
第二条命令用于安装可选的独立测试工具。

```bash
cargo install talos-cli --bin talos --locked --version '=0.12.0-preview.5'
cargo install talos-plugin-testkit --locked --version '=0.12.0-preview.5'
```

要从本地源码安装，请运行以下命令。

```bash
cargo install --path crates/talos-cli --bin talos --locked
```

### 首次启动设置

未配置模型时启动 Talos，TUI 会打开模型选择器而不是直接报错。选择一个模型即可开始。
如果该模型的提供商需要凭据，Talos 会提示设置 API key。

在 CI 或非交互环境中跳过向导：

```bash
talos --no-init -p "summarize this repo"
```

### 配置管理

无需手动编辑 TOML 即可查看和修改配置：

```bash
talos --config-list                          # 打印所有设置（密钥已脱敏）
talos --config-get model                     # 查询单个值
talos --config-set model=claude-sonnet-4-20250514  # 设置并持久化
talos --config-set providers.anthropic.api_key_env=ANTHROPIC_API_KEY

# 子命令形式（与上面的 flag 等价）：
talos config list
talos config get model
talos config set model claude-sonnet-4-20250514

# 删除 provider 配置或清除凭据（需要 --confirm）：
talos config unset providers.my-gateway --confirm             # 删除整个自定义 provider
talos config unset providers.anthropic --confirm              # 清除内置 provider 的用户凭据
talos config unset providers.my-gateway.api_key --confirm     # 仅清除 API key
```

`config unset` 用于删除 `[providers.<name>]` 配置项或清除单个 `api_key` 字段。缺少
`--confirm` 时命令拒绝修改配置，文件保持字节级不变。删除自定义 provider 会完全移除；
删除内置 provider（如 `anthropic`）的用户配置会清除凭据和覆盖配置，但 provider 仍可通过
内置目录使用。删除当前活跃 provider 不会崩溃——下次启动或 `/model` 会重新打开模型选择器。
用户自行设置的环境变量不会被删除。

未发布的审批滚动历史候选会向内置审批评估器提供同一活动解析器/会话的最近八条判断：
脱敏的工具与评估类别、可用的公开影响摘要和决策点，以及对应的回退结果。
历史仅保存在内存中，每条序列化后不超过 1024 字节，整个历史封装不超过 8192 字节。
当前请求预算不足时移除较旧历史，不截断当前证据；历史批准不会覆盖权限规则或授权新调用。
`/auto on`、替换解析器或切换权限会话后，新请求不再使用旧历史；重置不能撤回已经构造或发送的模型请求。

记录会区分实际观察到的人工选择、无法确认来源的旧宿主选择、审批界面不可用和请求取消。
候选的 TUI 请求逐条关联响应；切换会话、关闭传输或取消 TUI 运行会使旧请求失效。
完整平台与集成验收尚未完成，此候选不代表已发布交付。
剩余验收见[审批历史任务](docs/tasks/auto-approval-rolling-history.md)。

### 按需下载和离线安装语言插件包

本预览版支持[从 GitHub Releases 直接获取语言包](docs/reference/LANGUAGE-DOWNLOAD.md)。按需执行一条或两条安装命令，每条只下载对应语言的 0.3.0 预览包。

```sh
talos bundle add rust
talos bundle add python
talos bundle list
```

重启后，CLI 和 TUI 离线检查本地文件，首次高亮或查询符号时才加载对应的 WASM 模块。两种语言可在同一会话使用。
加 `--no-saved-languages` 可跳过本次加载。执行 `talos bundle remove python` 可移除一个直接下载的包，已有会话不受影响。

直接下载依赖 GitHub 和本地用户目录。Talos 会检查文件格式和兼容性，**不验证发布者身份**。隔离的语言模块可处理匹配的源码。
无需密钥、Python 或外部下载器。预览版 2 尚无 `bundle add` 命令。普通启动不会下载语言包。

可用 [`talos diagnostics languages`](docs/reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#inspect-this-build)
查看文件扩展名、语言别名、当前构建可用的语法和下载命令识别的包 ID。脚本可加 `--json`。
该命令可离线运行，无需项目、模型或配置。例如，当前构建能识别 `.yaml` 文件，但没有直接启用 YAML 语法。
查看已安装的包请用 `talos bundle list`。

语言插件只分发 [TBND v1](docs/decisions/118-tbnd.md) 文件。旧 ZIP 候选需从源码重新打包，另用空目录演练。
[独立测试工具](crates/talos-plugin-testkit/README.md) 仍可检查显式开发目录。

在交互界面输入 [`/language rust` 或 `/language python`](docs/reference/LANGUAGE-DOWNLOAD.md#ask-in-the-tui)，
可以在私密面板里查看当前会话使用的语言提供者和本地安装状态。按 Esc 返回。
默认目录没有安装或排除记录时，可按 **E** 查看直连方案，确认安装后才会联网。

#### 既有签名流程与离线工具

发布者获批后，语言面板会在联网前显示包版本和确切的发布地址。索引续签后仍可提供原版本的包。
先确认联网查看签名信息，核对后再单独确认安装。

Talos 通过 Rust 库和包内的 WASM 模块提供语言支持，
使用 Python 语言包无需安装 Python 解释器。

要[离线检查原生包](docs/reference/LOCAL-BUNDLES.md#inspect-a-native-file)，可在本预览版中运行
`talos bundle inspect-native --target x86_64-unknown-linux-gnu demo.tbnd`。
把目标改成该包预期的平台。命令核对包内程序、工具和服务的格式及摘要，不安装、不运行，也不验证发布者身份。
还可用 [`talos bundle check-protocol --capability test.computer exchange.bin`](docs/reference/HELPER-PROTOCOL.md)
离线检查模拟消息记录。本版独立 Test Kit 也支持该检查。

要在[当前 TUI 对话中使用 Computer](docs/reference/COMPUTER.md#use-computer-in-chat)，请安装本预览版，用 `talos diagnostics computer` 查看匹配的目标平台。
Linux、Windows x64 MSVC 和两种 Mac 架构都可输入 `/computer enable SHA256 PATH`，填写独立核对的整包摘要和本地可信包的绝对路径。
在 Linux 的 x86_64 和 ARM64 musl 构建，以及 x86_64 GNU 构建中，直接输入 `/computer enable` 即可核对并确认[下载匹配的 GitHub Release 包](docs/reference/COMPUTER.md#linux-downloads)。
下载不会授予桌面操作权限。再次使用时，Talos 会离线复核已缓存的包。
Windows 和 macOS 仍需可信的本地构建，[插件仓](https://github.com/wjhuang88/talos-plugins/blob/main/docs/tasks/computer-extraction.md)负责后续真机验收和助手发版。
在 macOS 上，Talos 现在会[保留助手文件直到进程退出](docs/tasks/computer-macos-image-lifetime.md)，避免在启动或列出窗口时过早删除它。

选择一个应用并确认原生程序后，可请求替换可编辑控件的整段文本。程序以你的权限运行，每次操作都要单独批准。
用 `/computer status` 查看状态，`/computer disable` 停用。独立终端入口见 `talos computer session --help`。
两种入口均默认关闭。若写入回执丢失，请先自行检查应用、确认旧进程已退出，再运行 `talos computer recover`。

已有[签名离线仓库](docs/reference/OFFLINE-BUNDLES.md#store-a-native-bundle)时，可给 `bundle verify`、`install` 或 `rollback` 加上 `--native`。
Talos 按当前构建的操作系统、处理器和 ABI 自动选包。确认安装后只保存完整的 `.tbnd`，不解包、不运行程序。
不同平台请使用不同的私有存储目录，旧版 Talos 无法读取新的原生包记录。

可用 `talos bundle download rust --version 0.3.0 --source "$BASE" --root-sha256 "$PIN"`
[按需获取单个语言包](docs/reference/LANGUAGE-DOWNLOAD.md)。Python 使用 `python` 和自己的 HTTPS 仓库、根指纹。
第一次调用只取签名元数据。核对完整预览后，用相同参数加 `--approve` 和确认摘要，仅安装所选语言，已有合格文件会复用。
要优先使用大陆站点，把它填在 `--source`。也可以在预览和确认两次命令中都加上
[`--mirror "$ALTERNATE"`](docs/reference/LANGUAGE-DOWNLOAD.md#choose-an-alternate)，核对两个地址和顺序后再确认。
首选站临时不可用时，Talos 最多切换一次。验证失败会停止下载。

官方包在 [GitHub Releases](docs/reference/LANGUAGE-DOWNLOAD.md#use-github-releases) 发布后，
可用 `--source github` 指定来源，同时提供准确版本和通过独立渠道确认的根指纹。
Talos 会自动处理一次经过校验的附件跳转。此方式不支持 `--mirror`。
目前尚无正式插件包或预置生产根。普通启动不会下载语言包。

如果发布者只续签了索引，本预览版可在 `bundle download` 中分别指定发布版本和包版本。
例如 `--source github --release 0.3.1 --version 0.3.0` 从 0.3.1 的签名索引中选择 0.3.0 的包。
请通过独立渠道确认当前发布版本。预览版 2 要求这两个版本一致。

可用 `talos bundle refresh rust --source github --release "$RELEASE" --root-sha256 "$PIN"`
[查看已安装语言包的续期或撤回](docs/reference/OFFLINE-BUNDLES.md#refresh-an-installed-language)。
请填写签名索引所在的发布版本。刷新只下载元数据，确认前请核对它对已保存选择的影响。

离线操作支持 `talos bundle verify`、`install`、`status` 和 `rollback`。请通过独立可信渠道取得初始根指纹，
用 `verify` 验证签名和完整的 `.tbnd` 文件，核对版本、目录和摘要后再用 `--approve` 批准本次操作。
升级会保留上一版，显式回退会重新验签。安装不会激活插件或授予权限。
详见[离线安装与恢复指南](docs/reference/OFFLINE-BUNDLES.md)。

可用 `talos bundle list` [离线查看已安装的插件包](docs/reference/LOCAL-BUNDLES.md)，无需配置模型。
在 TUI 输入 `/plugins` 可查看当前会话和本地清单。Desktop 实时模式的“设置”只显示托管包及其排除记录。
发现插件不会自动下载、启用或授予权限。

用 `talos bundle status talos-language-rust --publisher` [离线核对发布者](docs/reference/LOCAL-BUNDLES.md#check-the-publisher-offline)。
检查 Python 时把包名换成 `talos-language-python`。当前版本的内置认可名单为空。
看到 `no_record` 时，请通过独立可信的渠道向作者核对初始根指纹、版本、整包摘要和模块摘要。

用 `talos bundle policy talos-language-rust disabled` 预览[本地排除设置](docs/reference/LOCAL-BUNDLES.md#record-exclusions)。
核对目录、包 ID 和变更后，在原命令后加 `--approve` 和预览中的确认摘要。将 `disabled` 换成
`removed` 可记录移除意向并保留文件，换成 `clear` 可清除这条记录。
即使在下一次调用前清除排除记录，原来的授权也会失效。请重新运行 `talos bundle session`
预览并确认该语言，另一种语言的授权保持有效。首次更改 Rust 或 Python 的排除设置前，
请升级使用该目录的所有客户端。卸载时也可能触发迁移，旧客户端将拒绝整份新策略。

要[卸载一个受管插件包](docs/reference/LOCAL-BUNDLES.md#uninstall-one-bundle)，请先关闭旧版 Talos，
运行 `talos bundle uninstall talos-language-rust`。核对所有版本、文件大小和失去回退能力的影响后，
在原命令后加 `--approve` 和本次预览的确认摘要。任一版本仍被占用时，卸载会停止。
卸载保留信任记录、版本收据和排除设置。重装与清除排除设置需要分别确认。

要[仅在本次运行中使用已安装的语言包](docs/reference/LOCAL-BUNDLES.md#choose-an-installed-language)，
先执行 `talos bundle session rust` 或 `talos bundle session python`。通过独立渠道核对发布者的初始根指纹，
检查来源、版本和文件摘要。所选插件可以收到对应语言的源码，用于高亮和符号查询。
分别将预览中的 `approval_sha256` 作为确认摘要，例如
`talos --tui --use-language rust="$RUST_SHA" --use-language python="$PYTHON_SHA"`。
只需一种语言时省略另一项。显式参数只影响本次运行。

本预览版还支持[记住语言包](docs/reference/LOCAL-BUNDLES.md#remember-an-installed-language)。
请先升级共用默认目录的所有客户端，旧版本无法读取迁移后的记录。
运行 `talos bundle prepare-choice rust`，核对预览并在同一命令后加 `--approve SHA256` 完成迁移。
再单独预览并确认 `talos bundle remember rust`。将 `rust` 换成 `python` 可单独选择 Python。
此后各工作区的 CLI 和 TUI 会在启动时离线核验，并在首次高亮或符号查询时把相应源码交给所选插件。
本次跳过所有已保存选择可加 `--no-saved-languages`。指定 `--plugin` 或 `--use-language` 也会跳过全部已保存选择。
预览并确认 `talos bundle forget rust` 可取消后续使用。要阻止已打开的会话继续调用，请禁用该包。

嵌入式应用可以从源码启用 [SDK 的 `managed-languages` 功能](docs/reference/RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime)。
每次创建运行时都需要用户单独确认要使用的语言包。SDK 离线核验私有目录，在首次获准查询该语言的符号时初始化插件。
CLI 和 TUI 保存的选择仅对这两个客户端生效。

在 [Desktop 真实模式](crates/talos-desktop/README.md#中文操作说明)中，可在首次发送或恢复任务前选择已安装的 Rust 和 Python 包。
请独立核对发布者指纹，并逐包确认。选择仅对本次任务有效。工具权限仍需单独判断，首次获准查询相应符号时才初始化插件。

## 开发

### 从源码构建

环境要求：

- Rust 1.96 或更新版本
- Cargo

```bash
cargo build --locked --release -p talos-cli
./target/release/talos --help
```

如需在本地构建全部发布产物：

```bash
./build.sh
```

多平台构建产物和校验和会写入 `dist/`。

## 配置模型提供商

Talos 从 `~/.talos/config.toml` 读取配置。密钥可以直接写在配置文件中（`api_key`），也可以通过环境变量引用（`api_key_env`）。内联密钥会保存在配置文件中（建议 chmod 600），并在所有显示输出（`talos config list`、`talos config get`、debug 日志）中自动脱敏。详见 [ADR-023](docs/decisions/023-inline-api-key-boundary.md)。

Anthropic 示例（环境变量模式）：

```toml
provider = "anthropic"
model = "claude-sonnet-4-20250514"

[providers.anthropic]
api_key_env = "ANTHROPIC_API_KEY"
```

Anthropic 示例（内联密钥）：

```toml
provider = "anthropic"
model = "claude-sonnet-4-20250514"

[providers.anthropic]
api_key = "sk-ant-..."
```

OpenAI 兼容网关示例：

```toml
provider = "my-gateway"
model = "your-model"

[providers.my-gateway]
protocol = "openai-chat"
base_url = "https://your-gateway.example.com/v1"
api_key_env = "OPENAI_COMPAT_API_KEY"

[providers.my-gateway.models.your-model]
context_limit = 202752
output_limit = 4096
```

尚未发布的 I311 候选实现增加自定义模型目录能力推断与显式负面覆盖。优先级、端点不确定性、
当前交付状态及 Rust 配置迁移见[能力推断说明](docs/reference/MODEL-CAPABILITY-INFERENCE.md)。

Talos 也支持在 provider 或模型级配置 `protocol = "openai-responses"`。官方 OpenAI 在未显式
配置协议且支持已确认时使用 Responses；未确认的兼容网关仍使用 Chat。显式 `openai-chat`
可用于回退，系统不会自动跨协议重试。模型选择器与目录浏览器显示生效协议及其来源。优先级、
模型级覆盖和公共枚举的 pre-1.0 minor 版本迁移要求见
[协议配置与迁移说明](docs/reference/PROVIDER-PROTOCOLS.md)。

本预览版的 [Chat Completions](docs/reference/PROVIDER-PROTOCOLS.md#chat-completions-tool-calls)
会在参数续片使用空占位时保留已知的工具调用 ID 和名称。并行调用时，网关须为每个分片提供索引。

模型使用不同 HTTP API 根地址时，可同时设置
`providers.<provider>.models.<model>.base_url` 与显式 `protocol`。模型级地址优先于 provider 地址；
支持 HTTPS 与本机 loopback HTTP。

公开 GitHub Copilot 端点需要有 Copilot 推理权限的静态令牌，而非 Anthropic API key。
连接设置保留目录声明的 `GITHUB_TOKEN`；手写 TOML 必须显式指定凭证环境变量。
例如指定凭证来源和模型级 Messages 协议：

```toml
provider = "github-copilot"
model = "claude-sonnet-4.6"

[providers.github-copilot]
api_key_env = "COPILOT_GITHUB_TOKEN"

[providers.github-copilot.models."claude-sonnet-4.6"]
protocol = "anthropic-messages"
```

公开 Copilot 连接使用 Bearer 鉴权和真实的 Talos 归属标识。Talos 不执行 OAuth 登录、令牌交换、
刷新或企业端点发现；套餐、令牌权限及模型/集成访问权仍由服务端决定。详见
[Copilot 凭证约定](docs/reference/PROVIDER-PROTOCOLS.md#public-github-copilot-static-credentials)。

启动 Talos 前设置对应的环境变量：

```bash
export ANTHROPIC_API_KEY="..."
```


尚未发布的 Gemini 实现候选（#838）支持 `google-gemini` 及显式 AI Studio 或 Vertex
认证配置，已实现 Native、Compat 和 TalosStrict 浏览器工具及仅限存活会话的签名回放。
仅 `google/gemini-2.5-flash` 与 `google-vertex/gemini-2.5-flash` 两个精确目录组合，
在认证配置匹配且端点未替换时推断该协议；显式协议配置优先。最终验收仍待完成。配置示例、ADC 发现规则及迁移限制见
[Gemini 传输说明](docs/reference/PROVIDER-PROTOCOLS.md#explicit-gemini-transports-unreleased-implementation-candidate)。

Azure 实现候选（I323 / #914）通过显式 `azure-openai` 配置支持模型级 Chat/Responses
消息体和 deployment 别名。v1 支持两种消息体，显式日期版本的 deployment 模式仅支持 Chat。
认证可选择 API key 或指定环境变量中的 Entra token；token 在发请求时读取，不包含自动登录、
签发或刷新。配置见[协议参考](docs/reference/PROVIDER-PROTOCOLS.md)，迁移见
[SDK 契约](docs/reference/RUNTIME-SDK-CONTRACT.md)。当前仍待完整验收，未发布，也不代表
已完成真实 Azure 服务验收。

Bedrock 开发分支支持通过显式协议 `amazon-bedrock` 使用 ConverseStream。在运行 Talos 的进程中设置 `AWS_REGION` 和 AWS 环境凭据。参见 [Bedrock 配置示例](docs/reference/PROVIDER-PROTOCOLS.md#amazon-bedrock-conversestream)。

固定目录审计仅允许 22 个精确 Azure 模型组合在有效的显式 v1 资源配置下推断 Responses；显式协议及消息体配置优先。

## 运行 Talos

在当前目录启动交互式 TUI：

```bash
talos "inspect this repository"
```

使用 print 模式执行一次性提示：

```bash
talos -p "summarize this repository"
```

在交互式 TUI 中，模型请求开始时显示 `Connecting...`。内置 OpenAI 兼容与 Anthropic
provider 发生真实的有界重试时，会按 provider 配置的重试序号和上限显示
`Reconnecting... (attempt n/m)`。该活动状态是瞬态的，在收到内容、失败、取消或完成时清除；
未实现类型化进度的 provider 继续保持兼容的静态 `Connecting...` 显示。即使重试很快，初始
`Connecting...` 也会至少显示一个活动帧，再切换到真实的 reconnect 状态。

显式指定工作区：

```bash
talos --workspace /path/to/project "analyze the current architecture"
```

使用 mock provider 做确定性的本地冒烟测试：

```bash
talos -p --mock "/mock-request summarize this repository"
```

### 验证计划

预览 Talos 对某个验证 profile 期望执行的命令，但不实际运行它们：

```bash
talos validate plan --profile workspace
talos validate plan --profile i076
talos validate plan --profile governance --json
```

验证计划是只读表面。它只列出必需检查和缺失前置条件，不会执行命令、安装依赖、编辑文件、
push、publish 或打 tag。

执行内置 allowlisted 验证 profile 并输出证据：

```bash
talos validate run --profile governance --json
talos validate run --profile workspace
```

验证执行只接受内置 profile，证据包含命令、退出状态和有界 stdout/stderr 摘要。
Cargo 检查可能运行构建脚本、下载依赖及写入构建产物，因此 run 不是只读操作；
profile 白名单也不等于权限授权。该接口不提供任意命令或发布操作。

每项宿主检查的固定时限为 15 分钟，每路输出上限为 2 MiB；Cargo 测试使用精简进度输出。
输出溢出、超时和清理未确认仍判为失败，返回证据摘要另行限制长度。

模型工具 `agile_summary` 与 `validate_project` 已在 I315 交付。
明确的进度、待办或任务相关治理问题适用 summary；普通聊天、孤立代码解释和重复刷新
未变化状态不适用。治理 manifest 或 Board、迭代索引、backlog 三个标准文件中的任意两个
可启用 summary，小项目及 Planned 项目也适用，不要求 Active 迭代。
内置工具 `validate_project` 通过相同的治理文件识别工作区。它接受 `mode: plan|run` 和可选的 `profile: governance`，在进程内规划或运行只读治理检查。

### 治理变更预览

在写入前预览一个受限的治理 owner doc 更新：

```bash
talos governance iteration-record preview \
  --iteration I096 \
  --date 2026-07-04 \
  --record-type validation \
  --record "Recorded validation evidence."
```

确认预览后才应用同一变更：

```bash
talos governance iteration-record write \
  --iteration I096 \
  --date 2026-07-04 \
  --record-type validation \
  --record "Recorded validation evidence." \
  --confirm-preview
```

写入路径刻意保持很窄：它只会向选定 iteration owner doc 追加一行，并在写入后运行治理校验；
如果校验失败，会回滚文件。

### 管理本地存储

查看本地存储用量（只读）：

```bash
talos storage status
```

预览会被清理的会话（dry-run，不删除文件）：

```bash
talos storage cleanup --max-sessions 20
talos storage cleanup --max-age-days 30 --workspace /path/to/project
```

删除旧会话（需显式 apply 并保护当前活动会话）：

```bash
talos storage cleanup --apply --max-age-days 90 --protect-session <active-uuid>
```

运行 SQLite 维护操作：

```bash
talos storage maintenance --checkpoint --vacuum --reconcile
```

### 记忆

将会话情景记忆固化为语义记忆：

```bash
talos memory consolidate --session <session-uuid>
talos memory consolidate                  # 最近的工作区会话
```

查看记忆库状态（仅计数和大小，不暴露内容）：

```bash
talos memory status
```

预览记忆保留候选（dry-run，不删除）：

```bash
talos memory retention --min-confidence 0.5
```

### 探索库

将本地文件导入可搜索的研究库：

```bash
talos explore ingest --file README.md --title "项目说明"
```

搜索已导入的来源：

```bash
talos explore search --query "会话管理" --limit 10
```

### TUI 行内图片

选择确认支持图片输入的模型。在会话空闲时，把光标放在想插图的位置，拖入本地图片或单独粘贴图片路径。出现 `[Checking]` 后可以继续打字。工作区外的文件需要获得对应路径的读取授权。看到彩色编号后，按 Enter 发送。

例如，`对比 [Image #1] 和 [Image #2]` 会按这个顺序发送文字和两张图片。左右键可以整块跳过标记，Backspace 或 Delete 删除对应图片，其余图片自动重新编号。Ctrl+C 清空草稿，也可以只发图。每条消息最多 4 张图片，单张不超过 20 MiB，合计不超过 50 MiB。通过 `/attach` 或剪贴板另行添加的图片也计入上限，排在行内图文之后。

可以使用绝对路径、相对 Talos 工作区的路径或本机 `file:///` 地址。带空格的路径请用引号括起来，或在空格前加反斜杠。可以一次粘贴多条路径。如果其中有 `//server/image.png` 这样的网络共享路径，Talos 会拒绝整次附加。

Talos 通过终端的括号粘贴事件识别拖入操作。如果终端只逐字输入路径，请用 `/attach <路径>`。手打路径、粘贴夹有路径的正文、手打 `[Image #1]` 都按文字处理。命令和凭据输入框不会触发自动附加。

如果按 Enter 前图片被替换或删除，Talos 会停止发送，提示原因并移除失效的图片。模型请求发出前还会再次核验文件。切换会话、切换模型或会话拒绝接收后，需要重新拖入图片。Talos 会保留新输入的内容，按上方向键可找回之前的正文。重新打开会话时，历史记录保留编号和图文顺序，不会根据编号重新读图。

### 交互命令

在交互式 TUI 中，于输入区开头键入 `/` 即可打开命令菜单。继续输入可筛选命令，使用
`Up`/`Down` 移动选项，按 `Enter` 或 `Tab` 完成命令。`Backspace` 编辑筛选内容，`Esc`
关闭菜单但保留输入区文本。使用 `/help` 可以查看当前会话可用的命令。Skill 相关命令也可在
inline 模式中使用。

输入区会按终端宽度自动折行。`Shift+Enter` 插入换行，普通 `Enter` 提交。Talos 会先探测
终端是否支持增强键盘协议，再启用完整的修饰键上报；对于不支持该协议的终端或复用器，
可使用兼容性换行键 `Ctrl+J`。

历史区滚动离开底部后，提示行会显示 `Ctrl+Down to return to bottom`。
按 `Ctrl+↓` 或 `Ctrl+End` 回到最新内容并恢复跟随输出；临时通知优先显示，清除后恢复滚动提示。
`Esc` 保留原有中断任务和关闭面板行为。

Git 状态通过文件变更通知异步刷新，复用现有事件循环合并连续变更；通知正常时每 30 秒
补充校验一次，监听失败时退回每 2 秒轮询并重试监听。macOS 的原生后端
暂不能保证监听数量有界，因此仍使用每 2 秒轮询。`Git ?` 表示没有新鲜的状态结果，
包括扫描失败或超时；扫描不会阻塞输入。

在活动 turn 中按 `Esc` 可请求中断。`Ctrl+C` 清空输入区内容；输入区为空且空闲时，
连续按两次 `Ctrl+C` 退出 Talos。正常退出会恢复终端输入和显示模式；如果 Talos 被强制终止后
shell 仍处于 raw 或鼠标上报状态，请运行 `reset` 或打开新终端。

如果你在模型仍在处理时输入消息，会自动排队并在当前 turn 完成后按 FIFO 顺序发送。TUI 在输入区上方显示排队消息的紧凑预览（最多 6 行；较长队列显示 `+N more` 摘要）。输入被接受后会保持可见，直到进入历史或对应提交结束；接收确认本身不会隐藏消息。空间允许时，即使实时输出很长，也会为排队正文保留一行。跟随最新输出时，已完成的用户背景块与实时输出之间留有一行无背景空行；终端高度极小时，必需控件和输入区优先于可选间距。如果按 `Esc` 取消活动 turn，已经接受的排队输入会自动成为同一会话的下一个 turn。模型或提供商切换会继续阻塞，直到该输入被会话接受且队列耗尽。
空闲会话的第一条消息会直接提交，不显示“已排队”的提示。

TUI 中可用的斜杠命令：

| 命令 | 说明 |
|---|---|
| `/help` | 显示可用命令 |
| `/quit`、`/exit` | 退出 Talos |
| `/status` | 显示会话信息（模型、token 用量） |
| `/compact` | 未发布，TUI/inline：压缩模型上下文，保留原始历史；在完整工具批次边界或回合结束后执行 |
| `/plugins` | 显示已加载的插件包、注册能力和本地诊断信息 |
| `/mcp` | 显示 MCP 服务状态和已观察到的工具来源 |
| `/skills` | 列出运行时可用技能和当前激活状态 |
| `/skills activate <name>` | 激活一个 Skill 主体，加入后续模型请求上下文 |
| `/skills reference <path>` | 为当前激活 Skill 加载一个有大小上限的引用文件 |
| `/copy last` | 复制上一条助手消息到剪贴板 |
| `/copy all` | 复制完整对话记录到剪贴板 |
| `/export <path>` | 导出对话记录到文件（需权限批准） |
| `/computer enable`、`/computer status`、`/computer disable` | 在当前对话选择一个本地应用，查看状态或停用 Computer |
| `/new` | 开始新会话（保留旧会话） |
| `/resume` | 列出当前工作区内其他非空可恢复会话；`/resume <N>` 按序号选择，`/resume <UUID>` 也仅接受该过滤后列表中的会话 |
| `/fork` | 分叉当前会话（将历史记录克隆到子会话） |
| `/delete` | 打开会话选择器（排除当前会话）；选择一行进行删除 |
| `/todo`、`/todo list`、`/todo show <id>`、`/todo stats`、`/todo export [json|markdown]` | 查看或导出当前会话的待办事项；用户斜杠命令仅支持只读操作 |
| `/hooks` | 显示已配置 Hook 的诊断信息（声明路径、是否存在、校验状态），不执行 Hook |
| `/agile [status]` | 显示只读治理状态：看板概览、打开中的迭代、Manifest、以及 Rust 校验发现 |
| `/model` | 打开模型选择器，在运行时浏览和切换模型；模型按提供商分组，当前模型显示在顶部分组，输入内容可按分组过滤。仅接受无参数形式：`/model gpt-4o` 会显示纠正信息并打开选择器 |
| `/connect` | 打开提供商选择器以连接新的提供商（凭据及可选的自定义端点/`base_url`）。仅接受无参数形式：`/connect openai` 会显示纠正信息并打开选择器 |

查看打包模型目录时，`--available-models` 默认只输出有上限的结果，模型行使用
`provider/model` 以避免重复模型名歧义：

```bash
talos --available-models
talos --available-models --available-models-filter openai/gpt-4
talos --available-models --available-models-all
```

使用 `/model` 在已配置凭据的提供商之间切换模型。选择器仅显示当前可用的模型，按提供商分组，并将当前使用的模型固定在"当前"分组中。`/model` 和 `/connect` 均为**严格无参数命令**：输入 `/model gpt-4o` 或 `/connect openai` 不会直接切换模型或开始凭据录入，而是显示一条纠正信息并打开相应选择器，让用户在面板中搜索和选择。使用 `/connect` 添加或更新提供商凭据。`/connect` 会从打包的离线 `models.toml` 显示提供商配置选项，提示输入 API key，并可选地提供自定义端点（`base_url`）以适配兼容网关的提供商。对于目录元数据已内置默认端点的标准提供商，在输入 API key 后可直接提交，无需填写 URL；自定义提供商（或任何没有内置端点的行）仍需填写非空的 `base_url`。`/connect` 选择器还提供**添加自定义提供商**入口，打开一个可取消的向导：输入提供商名称（1–64 位 slug）、选择协议（`openai-chat`、`openai-responses` 或 `anthropic-messages`）、输入 HTTPS base URL（仅 loopback 可用 HTTP）、输入 API key（已脱敏），然后确认。向导以一次原子配置更新保存所有字段——取消或任何验证错误都会保持现有配置不变。全新安装无需手动初始化目录：Talos 不再为模型元数据创建运行时 `catalog.db`。模型/提供商元数据更新只通过 `BUILD_MODELS=1` 在构建期完成；旧的 `--import-models` 标志仅保留为 no-op 兼容提示。

## Skills

Talos 会在启动时发现运行时 Skill 元数据，并把可用 Skill 的简要清单加入模型上下文。
YAML frontmatter 中的 `name` 和 `description` 为必填字段。`triggers` 可以省略，省略时与
`triggers: []` 等价。显式空列表和非空列表保持既有行为；标量、映射或包含映射项的错误
结构会作为 YAML 解析错误被拒绝。Skill 作者应将 trigger 项写成字符串；Talos 保留旧版本
已经接受的 YAML 标量转换行为。

发现路径包括：

- `.talos/skills/`（当前工作区）
- `~/.talos/skills/`
- 从当前目录向上到 Git 根目录之间的父级 `.talos/skills/`

在 TUI 或 inline 模式中使用 `/skills` 查看已发现 Skill 和当前激活状态。使用
`/skills activate <name>` 可以显式加载一个 Skill 的 `SKILL.md` 主体到后续模型请求上下文；
使用 `/skills reference <relative-path>` 可以从该 Skill 目录内加载一个受大小限制的引用文件。
Skill 主体和引用内容不会被直接打印到滚动历史、诊断信息或可见对话导出中。引用路径必须是
相对路径，并且不能逃逸出当前激活 Skill 的目录。

### 嵌入式运行时中的 Skill

`RuntimeBuilder::skill_index` 只注入第 0 层（名称和简介），模型看不到 `SKILL.md` 正文和参考文件。
嵌入方有两种方式提供更多内容：

- **宿主激活**：用 `RuntimeSkillActivation` 生成与 `/skills activate`、`/skills reference`
  相同格式和预算的内容，在 `submit` 之前调用 `RuntimeHandle::set_skill_context`；
  `clear_skill_context` 清除。回合进行中修改会被拒绝并发出 `SessionEvent::Error`；该上下文不写入持久会话。
- **模型按需读取（需显式开启）**：`RuntimeBuilder::skill_read_tool(skills)` 为一个或多个绑定技能注册只读
  `skill_read` 工具，返回 `SKILL.md` 正文和文件清单，或技能目录内的相对 `reference` 文件；每次最多 48 KiB，
  用 `offset` 续读。拒绝绝对路径、`..`、指向目录外的符号链接、非 UTF-8 文件和超过 2 MiB 的文件。
  结果是普通工具结果（保留在历史中），不修改系统提示词。调用方自行注册的同名 `skill_read` 工具优先，
  因此切换到内置实现后即可移除自定义实现。

`SkillManager::load_reference` 也采用相同的路径限制和大小检查。

当前 I300 开发候选将 `git_add` 路径作为工作区相对路径按字面处理。
工具先申请专用的 Git 配置链发现授权，再单独审批生成的暂存计划；配置值仅供内部使用。
发现阶段要求主机 Git 支持 `git var GIT_ATTR_SYSTEM` 和 `GIT_ATTR_GLOBAL`。
不支持的过滤器、钩子、fsmonitor、对象 alternates 和 split index 会被拒绝，
兜底执行需另行授权。尚未发布的候选已实现经过计划审批的 Add、Commit、
非递归 Checkout、受限 Push 和原生 Pull。Pull 先审批配置发现，再以 Bash 粒度
一次审批冻结的完整命令及其传递效果；Auto 可通过专用模型审查批准最终命令，
显式 Deny 和仅人类审批策略仍然有效。这不提供逐路径或端点隔离，失败可能留下部分效果。
Windows 候选已启用生产准备及 Job 监督，相关 MSVC 测试目标通过 cargo xwin 编译；
Windows 原生执行、当前提交 CI 和完整验收仍待验证。T7 尚未完成。

已验证的 Git for Windows 版本在 Talos 外执行默认 `git://` Push 也会挂起；
显式仓库配置 `git config sendpack.sideband false` 可完成该传输测试。
Talos 保留用户配置，不自动应用这一兼容配置；超时可能留下部分远端效果。
详见 [I300 迁移清单](docs/reference/I300-GIT-AUTHORIZATION-MIGRATION.md)。
候选版的非递归 checkout 替换非空子模块目录时，先发现目录条目，再逐项申请删除权限，
其中包括未跟踪文件和 Unix FIFO/socket 条目。有效配置源仍受保护；符号链接和不支持的特殊条目
会被拒绝。执行失败可能留下部分 Git 效果。
未经过计划审批的直接变更调用会被拒绝。已授权执行
会显式固定 `maintenance.autoDetach=false`、`gc.autoDetach=false`，让自动维护在前台
共享调用生命周期；不会禁用维护工作。

## 内置能力

断电或进程异常退出后，用 `talos -c` 恢复会话时，开发候选会将缺少结束记录的
旧任务标记为中断，并允许继续提交新请求。旧任务不会自动重跑；已执行工具的
副作用可能仍然存在。未开始的排队任务沿用恢复暂停规则。
同一会话被另一个新版进程占用时会拒绝恢复；升级后请先退出仍打开该会话的旧版
Talos。损坏或截断的日志会保留原文件并报告错误，不会自动删除记录来强行继续。

Talos 自带一组面向编码 Agent 工作流的工具：

- 文件和目录：`read`、`write`、`edit`、`delete`、`ls`、`tree`、`glob`
- 搜索和检查：`grep`、`diff`、`stat`
- 代码智能：`find_symbol`、`find_references`、`list_symbols`、`list_imports`
- Git：`git_status`、`git_diff`、`git_log`、`git_show`、`git_branch_list`、`git_add`、`git_commit`、`git_push`、`git_pull`、`git_checkout`
- 网络：`fetch_url`（有边界的 URL 上下文读取 — 公开页面、HTML 提取、JSON）、`http_request`（按需披露的高级 HTTP/API 检查 — 自定义方法/请求头/请求体，通过 continuation 触发）、`save_url`（下载 URL 到本地文件 — 网络+写入双重权限）、`web_search`
- 图片读取：`read_image`（模型主动调用的图片读取工具，仅面向支持图片输入的模型；通过共享安全校验模块验证 PNG/JPEG/GIF/WebP；精确路径授权；返回安全摘要和一次性 provider continuation artifact（ADR-051）；仅当当前模型 catalog 元数据确认 `image_input = true` 时才呈现给模型）
- Shell 兜底：Unix 使用 `bash`（通过 `sh -c`），Windows 使用 `powershell`（通过 `powershell.exe -NoProfile -NonInteractive`）。两者都经过执行权限管线。
  在 Windows 上，每次启动 `exec` 或 PowerShell 时，Talos 都会跳过继承的 `=ExitCode` 等私有项，保留 `=C:` 等盘符对应的当前目录。父进程环境保持原样，`exec` 显式传入的无效环境变量仍会被拒绝。
  开发版在 Windows 宿主没有连接控制台时，请求系统为前台和后台命令工具省去控制台窗口。已连接的控制台和伪控制台沿用原有行为。程序仍可自行打开窗口。[桌面焦点变化待实机验证](docs/iterations/I384-windows-console-visibility.md)。

`diff` 在每一行旁显示旧／新文件行号；空列表示该侧没有对应行（新增或删除）。
`edit` 预览为删除片段标注原文件行号，为新增片段标注结果文件行号；多个锚定修改
会计入此前增删行的偏移。长编辑预览会明确标示省略，空侧和省略说明不伪造行号。

默认提示词会要求模型优先使用内置工具，只有在原生工具无法覆盖任务时才使用 Shell 命令兜底。
它也强调准确性优先于迎合：不能奉承、编造引用，证据不足时不能隐藏不确定性。

当前开发候选为等待中的工具显示活动动画，并在高度受限时保留排队消息正文。
`validate_project` 的工具结果按检查项显示：计划明确标注 `NOT EXECUTED`，
运行结果显示每项状态、权限决定、退出码和诊断。失败、拒绝和跳过不会显示为通过。
历史回放使用相同格式；模型、会话存储及导出仍保留原始 JSON 证据。
进程摘要展示 action、job ID 和读取/等待边界。edit 结果使用柔和的红绿背景，
覆盖包含中文的换行行；原始存储结果与导出内容保持不变。
原生 Todo 的实时结果根据生成时记录的位置显示状态符号和进行中条目高亮，
多行用户文本不会生成额外状态标记。恢复的旧结果没有临时元数据时按原文显示。
Rust SDK 调用方参见 [I299 迁移说明](docs/reference/I299-TODO-PRESENTATION-MIGRATION.md)。

在标准 CLI/TUI/inline 组合中，`read` 会向当前模型提供紧凑的两位十六进制行锚点，后端以
有界内存文件快照和完整 revision 负责校验；`edit` 可以据此执行防止陈旧读取的原子行编辑，
同时继续兼容原有字符串替换输入。snapshot handle 和行 hash 只用于当前模型协作，不进入 Hook、
审批展示、可见历史、导出、Transcript 或 TLOG；展示和历史仍保留脱敏后的普通文件内容。
Runtime 重建或恢复后必须重新读取文件，所有写入仍按当前权限策略重新判断。

长文件按每页最多 4,000 字节返回完整行。看到 `[continue read {...}]` 时，用相同的
路径和提示里的参数再次调用 `read`。从零开始的 `offset` 按实际返回的行数推进。
超长单行会分段显示 UTF-8 字节范围，按 `byte_offset` 接着读。片段没有编辑锚点。
路径或内容改变后，需要重新读取以获取新的版本标识。

前台 `exec`、`bash` 和 `powershell` 的预览末尾如果给出了 `read_command_output`，
可在同一轮内按提示的引用和字节偏移读取已保留的文本。每页都检查续读工具和原命令
的权限，续读不会重新执行命令。每轮最多保留 8 条、共 4 MiB，包含命令信息。
达到上限时先淘汰最早的记录，结束或取消本轮时清空。会话保留预览，省略取回的页面。
采集时已丢弃的字节无法恢复。搜索、HTTP 和文档结果受限时，按提示缩小范围。
每多读一页都会占用后续模型请求的上下文。开启可选的 Shell 压缩时，超过预览预算
的结果仍展示两路输出。进程因信号终止时可能没有退出码，超时会单独标明。

文件工具默认仍限制在工作区内。交互式权限组合访问工作区外路径时，Talos 会让用户选择；
批准只绑定当前工具操作和规范化后的准确路径。拒绝、headless 模式缺少批准处理器、跨路径或
跨操作复用、以及批准后符号链接目标变化都会安全拒绝。

TUI 中的批准结果会保留对应工具名；临时 `Calling tools...` 兼容标记会一直保留到真实结构化工具调用确认后才抑制。没有匹配调用的直接结果或审批事件会保留标记，不会生成错误的关联结果。

显式加载一个受限的本地只读插件包：

```bash
talos --plugin /path/to/plugin-package
```

多个包可重复传入 `--plugin`。`/plugins` 显示成功加载的包和已注册能力。本版还会单独列出托管目录中的插件包，无需传入 `--plugin`。

使用源码构建的 Talos 和两个可信的[语言开发包目录](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/README.md#build-the-language-guests)，可运行以下命令

```bash
talos --tui --plugin /path/to/rust --plugin /path/to/python
talos --print --plugin /path/to/rust --plugin /path/to/python "列出这个项目中的符号"
```

TUI、打印、管道输入、行内和 RPC 模式的四个符号工具按语言选择插件，TUI 的代码高亮也使用同一选择。
两个目录的顺序可以互换。每种语言只能选一个包，其他语言继续使用内置实现。
插件停止或调用失败时，相应的符号查询可能不可用，TUI 会保留代码原文。
要仅使用内置解析器，请省略 `--plugin` 和 `--use-language`，并加上 `--no-saved-languages`。
详见[语言选择与恢复](docs/reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)。

## MCP 工具

在 `~/.talos/config.toml` 中配置本地 stdio MCP 服务：

```toml
[[mcp.servers]]
name = "filesystem"
transport = "stdio"
command = "/path/to/mcp-server"
args = ["/path/to/workspace"]
env = {}
```

嵌入式宿主可以调用 `talos_mcp::client::transport::McpTransport::connect_supervised_stdio`
启用 stdio 进程托管。宿主先启动受托管的服务，再把服务的异步 stdout、stdin 和持有清理职责
的守卫传给构造函数。Talos 完成 MCP 初始化后返回可交给 `McpDispatcher` 的传输对象。
初始化失败、超时或取消都会释放守卫。连接建立后，最后一个传输对象或 dispatcher 引用释放时，
守卫也会释放。

守卫释放时应立即请求清理，避免阻塞或 panic。即使调用方仍持有连接，宿主也应在服务退出时
触发同一套清理流程。宿主负责清理期限、错误报告和完成确认。在 macOS 上，配合托管的服务及
其 helper 可以分别接入该连接的私有通道，在通道关闭时退出，包含处于不同进程组的 helper。
如果进程无法配合，宿主需要有能力确认对所有待清理后代进程的控制权。配置文件中的普通
`stdio` 启动只托管直接子进程。

Talos 会在 TUI、print、inline、interactive 和 RPC 模式的首个模型回合前启动已配置的
服务并发现工具。工具名称使用 `mcp:<server>:<tool>` 格式。只读标注会被保留，其他 MCP
工具进入正常批准流程；无法交互批准时默认拒绝。单个服务启动失败不会中止会话，每个
MCP 请求也有超时上限。TUI 中可使用 `/mcp` 查看启动连接快照和本会话已观察到的
工具来源。

会话期间 MCP 工具集保持不变，以维持模型可见工具定义和提示词缓存前缀稳定。修改 MCP
配置后需要重启会话。当前已支持 stdio、传统 SSE 和 Streamable HTTP transport；
所有 transport 仍受权限控制。

源码构建仍使用 `initialize` 握手，支持协商到 `2025-11-25` 及更早的已知版本。
仅支持 `2026-07-28` 新流程的服务需要另行适配。HTTP 响应格式异常时，Talos 返回错误类别
或状态码，诊断中不包含异常响应正文。

## 在 Rust 中嵌入 Talos

0.10.1 新增单一直接 Talos 依赖的 SDK：自定义 provider、工具、权限规则、sandbox
适配器与类型化事件所需的规范类型可从 `talos_runtime` 导入。这些新增路径首次随
`0.10.1` 发布。源码 `quickstart` 仅通过 facade 实现本地 provider；其他示例可以选用
`talos-provider` 的 mock 辅助功能。原始 crate 导入路径保持兼容，详见
[I280 迁移说明](docs/reference/I280-RUNTIME-FACADE-MIGRATION.md)。

Rust 应用可以依赖 `talos-runtime` crate，在不链接 Talos CLI 或 TUI crate 的情况下嵌入
核心 Agent 循环。当前 pre-1.0 初始 facade 提供 `RuntimeBuilder` 和 `RuntimeHandle`，
用于注入 provider/tool、接收类型化事件流、中断、关闭和显式 request preview。
嵌入方也可以通过 `RuntimeBuilder` 提供审批处理器，并替换或追加运行时系统提示词。

关闭过程中，若 pending journal 确实不存在，暂停未启动任务会返回零，不创建 SQLite 或父目录。
这只是操作时的空快照；其他 store 实例之后仍可持久接纳任务，Running 状态保持原语义。

运行时关闭现在具有有界且可共享的契约。`RuntimeHandle::shutdown_controller()` 返回可克隆、
只能发起关闭的 controller；`ShutdownOptions` 在同一个单调总 deadline 下选择
`FinishCurrent` 或 `Interrupt`，所有调用方会得到同一份脱敏 `ShutdownReport`。关闭 fence
生效后，新的 SDK submit 会返回类型化 `RuntimeClosing`，不会再入队。原有消费式
`RuntimeHandle::shutdown()` 仍然保留，并在清理未完成时返回 `ShutdownIncomplete`，不会伪报
成功。

持久化 Session 的独占租约覆盖 Turn 终态写入和有序清理。成功关闭后可立即尝试重新打开，
其他进程也可能先取得租约。仅收到取消终态时，租约仍然有效。如果仍有工作任务持有租约，
或运行时无法确认解锁，`ShutdownReport::actor()` 返回
`ShutdownActorOutcome::LeaseReleaseFailed`，`is_complete()` 为假。发生崩溃后，
操作系统可能需要等继承的文件句柄关闭才能释放锁。

在 actor 自己完成持久化协调后，关闭流程会在同一个总 deadline 内，按固定顺序且仅执行
一次构建期冻结的 Talos 自有资源 finalizer。`ShutdownReport::finalizers()` 只包含固定标识和
类型化结果，不支持嵌入方任意 callback 或调用方提供的报告文本。默认组合包含后台任务清理。

注册的工具默认会经过权限包装。在 headless 嵌入模式下，未解决的 `Ask` 决策会被拒绝，
除非 embedder 提供更窄的 allow-list 规则。

待处理提交的 sidecar 不存在时，启动恢复将其视为空收件箱，不会仅为读取而创建目录或数据库。
需要持久化的结构化提交仍先写入 journal 再确认；已有 journal 的恢复与错误检查保持有效。
含 `..` 的路径保守沿用原有的目录和数据库初始化行为。

嵌入方可以把 `RuntimeBuilder` 绑定到 host 指定目录中的 durable Session。每个 turn 会以
Success、Error 或 Cancelled 终态原子落盘；若已完成的安全工具交换之后发生错误或中断，
重启会精确恢复一次最近的闭合、安全前缀，并明确保留“该 turn 未正常完成”的结果。若取消
发生在任何可持久化事实之前，则只记录隐藏终态，不伪造可见 turn。未完成的 assistant
片段、原始 provider 响应、private tool data 与认证材料不会进入 transcript。

源码嵌入方实现 opt-in prepared 网络工具时，需要使用完整 scoped approval 回调；
旧参数式 SDK 默认回调会拒绝这种新 scope。[网络 carrier 迁移说明](docs/reference/SEARCH-001-C-NETWORK-CARRIER-MIGRATION.md)
记录新增 API、精确 endpoint 绑定和 wrapper 要求。[受控直连传输](docs/reference/SEARCH-001-C-CONTROLLED-TRANSPORT.md)
已提供本地 HTTP/TLS/SNI、受限 CONNECT 与有界表单 POST 证据，默认启用前仍需完成更广的代理支持、环境配置迁移及协议验证。本 SEARCH-001-C
基础设施阶段尚未切换默认搜索传输，也未发布新版本。

这还不是稳定的 1.0 SDK 承诺。当前公开嵌入表面是 `talos-runtime` 以及它从
`talos-core` 重新导出的协议和 trait 类型；低层 `talos-agent` 构造器仍视为实现表面，
除非文档另行声明。

`talos-runtime` 已在 crates.io 发布，包括 `0.10.1`。更新 SDK 依赖前，请用
`cargo info talos-runtime` 查询可用版本；新 registry 版本在 GitHub release 之后发布。
详见 [RUNTIME-SDK-CONTRACT](docs/reference/RUNTIME-SDK-CONTRACT.md) 和
[历史 publish gate packet](docs/reference/PUBLISH-GATE-PACKET-2026-07-02.md)。

直接从源码依赖 `talos-tools` 时，默认只启用本地 `file-read` 和 `search` 能力。写文件、
文档提取、Shell、Git、网络、图片和代码智能需要显式选择对应 Cargo feature。Talos CLI
显式启用 `coding`，因此工作区常规 `cargo build` 和 `cargo run -p talos-cli` 的产品工具集合
保持不变。

## 安全模型

- 只读工作区工具可以免批准执行。
- 文件写入、删除、Git 写操作和 Shell 执行会进入权限流程。
- 工具展示优先显示工具定义声明的关键参数，而不是原始 JSON。
- 本地密钥应放在环境变量或私有配置文件中，不应进入源码。
- Talos 不会自动提交代码。Git 提交只会在用户或工具显式请求时发生。

### 网络工具的跳转确认

`fetch_url`、`http_request` 和 `save_url` 每次遇到 HTTP 302 都会在请求下一个地址前暂停，
即使地址属于同一个站点。请核对前后两个站点、请求方法和文件操作。提示会隐藏路径和查询参数。
如果目标不符合预期，请拒绝。Auto 无法代答，在这个提示上选择“始终允许”也只批准本次跳转。
拒绝、超时、关闭提示或没有交互通道时，Talos 会停止跳转并保留目标文件。
默认的 `--repl` 工具清单不含这三个网络工具。
[官方包下载](docs/decisions/138-github-bundle-delivery.md)由 Talos 按系统请求规则处理跳转。

### Auto 审核边界

可设置 `[auto] locale = "zh-CN"`，作为模型解释、人工待确认事项及低置信度检测的
展示回退语言。标签支持 `language[-Script][-REGION]`，如 `zh-Hans-CN`、`en-001`；
POSIX 编码或修饰后缀会被移除。不接受变体、扩展、格式错误的尾部或超过 64 个 ASCII
字节的标签。无效或空值依次回退到有效的 `LC_ALL`、`LANG`、`en-US`。

语言检测只使用本会话最近八条有界的用户消息，忽略模型、工具输出及低置信度内容。
目前启发式覆盖中文、英文、日文、韩文、俄文、阿拉伯文与印地文；短文本、纯代码、
混合或未支持的语言使用配置的回退语言，不根据文字系统猜测地区。缓存仅保留摘要、
语言与置信度，不保留消息原文；重复快照重新计算当前窗口的票数，不累积重复证据。
权限会话轮换会重置缓存，旧会话的延迟观察不会覆盖新会话的语言证据。

模型解释按检测到的语言提示生成，实际翻译质量由所选模型决定。技术失败使用不含
审核原文的固定提示，独立采用配置的回退语言；中文、日文有固定译文，其他语言的
这类提示使用英文。这不承诺整个应用界面的翻译。语言只影响展示，不改变 Allow/Ask/Deny、
权限授权、请求摘要或审核消息范围，也不增加独立语言检测模型调用或发送完整聊天历史。

Shell 权限申请可先由模型分析；显式配置的 `Ask` 仍保留人工确认，模型不能覆盖。
审核使用真实执行参数与工具提供的目录，可纳入工作区内脚本的完整有界快照；缺失、
超限、敏感或无法解析的依赖会明确标记。可变脚本快照不等于执行绑定，不能据此自动
放行。权限面板会展示可用的模型影响摘要与待确认事项，并区分审核失败和风险结论。

Auto 审核失败会区分超时、请求/流失败、响应不完整和字节上限；日志只记录安全的
失败类别、会话关联、耗时及字节计数，不记录原始审核内容、命令或提供商错误。
提供商的 4096-token 生成上限与本地文本/推理合计 16 KiB 字节上限相互独立。
GLM-5.3 的 Auto 请求使用 `thinking.type = enabled` 与 `reasoning_effort = low`，
不改变普通会话、其他辅助请求或其他模型的请求设置。交互式 CLI/TUI 不再采用固定
8 秒计时或 30 秒上限，而使用外层权限请求的剩余时限。传输/空闲超时、取消、
输出限制与最终权限校验仍然生效；审核失败不产生执行授权。

## 贡献与本地检查

PR `#83` 采用之后新启动的受治理实现，应先遵循
[智能体协作与任务认领](docs/sop/AGENT-COLLABORATION.md)：在 owner document 中回填真实的
claim PR 编号，通过允许的授权路径合并认领，再从包含该认领记录的目标分支创建实现分支。
仍处于 Open 状态的 claim PR 不构成任务占用。

采用前已经存在的工作按原治理基线完成。仅修改措辞、修复链接或格式、同一 PR 范围内的
reviewer follow-up，以及不改变行为、API、安全、依赖、发布授权、持久化数据或 owner 状态的
机械性 CI/fixture 维护，可以使用单 PR。紧急事故与安全响应可使用文档规定的 emergency
override，但应在完成遏制后的两个工作日内补齐治理状态。

常用检查命令：

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all
```

GitHub Release 工作流由 tag 触发：

- 稳定版本：`v0.1.0`
- 预发布版本：`v0.1.0-alpha.1`、`v0.1.0-beta.1`、`v0.1.0-rc.1`、`v0.1.0-pre.1`、`v0.1.0-dev.1`

创建 tag 前，请运行与 CI 和 Release workflow 相同的预检：

```bash
./scripts/release_preflight.sh v0.12.0-preview.5
```

仓库通过 `rust-toolchain.toml` 固定 Rust/Clippy 工具链；不要使用其他工具链直接发布。

发布工作流分别在 Linux、macOS 和 Windows 上构建对应平台的文件。

post-v0.2.0 加固素材集中在
[RELEASE-NOTES-DRAFT-2026-07-02](docs/reference/RELEASE-NOTES-DRAFT-2026-07-02.md)。实际可用下载以 GitHub Releases 为准。
兼容性变化见[预览版说明](docs/releases/v0.12.0-preview.5.md)。

## 项目状态

Talos 正从核心运行时实现阶段进入产品化加固和差异化体验阶段。接下来的研究重点是：

- `AGENT-002-B`：扩展已发布 shared Skills 目录之外的 dotagents 兼容。
- `TOOL-004`：先确定搜索引擎方向，再做工具集整体重构。
- `TOOL-007`：工具集综合审计，并纳入 WEBFETCH Phase 2+ 规划。
- `WEB-001`：在只读 loopback dashboard MVP 之外继续扩展本地 Web 控制面。

当前工程状态不再放在 README 中维护，请查看项目治理文档：

- [Board](docs/BOARD.md)：当前、Review 和下一步工作
- [Implementation Roadmap](docs/roadmap/IMPLEMENTATION-ROADMAP.md)：阶段规划
- [Product Backlog](docs/backlog/PRODUCT-BACKLOG.md)：需求和故事清单
- [Iterations](docs/iterations/)：迭代记录和验收证据

## 文档

| 主题 | 文档 |
| --- | --- |
| 架构 | [docs/reference/ARCHITECTURE.md](docs/reference/ARCHITECTURE.md) |
| 参考项目 | [docs/reference/REFERENCE-PROJECTS.md](docs/reference/REFERENCE-PROJECTS.md) |
| 决策记录 | [docs/decisions/](docs/decisions/) |
| 本地开发 | [docs/sop/LOCAL-DEV.md](docs/sop/LOCAL-DEV.md) |
| 测试策略 | [docs/sop/TESTING.md](docs/sop/TESTING.md) |
| 智能体协作与任务认领 | [docs/sop/AGENT-COLLABORATION.md](docs/sop/AGENT-COLLABORATION.md) |
| Git 工作流 | [docs/sop/GIT-WORKFLOW.md](docs/sop/GIT-WORKFLOW.md) |
| 公开产品站 | [https://talos.hwj.zone](https://talos.hwj.zone) &mdash; 静态 GitHub Pages 站点（源码见 [`site/`](site/)） |

## License

Talos 使用 [Apache License 2.0](LICENSE) 授权。

### 后台任务轮询归集

TUI 将同一后台任务连续的 `process read/status` 折叠为一条摘要，显示最新状态、
已完成轮询次数和已读取文本字节数；点击摘要可展开／收起原始调用及结果详情。
字节数统计本组实际返回的 UTF-8 文本，包含重复读取，不代表进程总输出。
错误、终态、不同任务及穿插的对话／工具调用会分开显示；输出截断、丢失和部分读取
仍在摘要中提示。历史恢复和终端缩放使用相同归集方式，原始会话与导出内容保留。

### 工具选择与前后台执行

共享系统提示按操作目的选择当前可用的专用工具，覆盖文件、代码搜索、Git 读写、
网络、项目验证和会话后台任务；专用工具已覆盖的操作不通过 shell、`exec` 或解释器
脚本重复实现。只有工具不可用或存在明确能力缺口时才在已有授权内回退，不能通过
换工具绕过拒绝、快照检查、审批或输出限制。需要 shell 语法时直接调用平台 shell
工具，普通程序参数执行使用 `exec`，避免不必要的嵌套包装。

命令默认前台执行，耗时长本身不是后台化理由。仅在有独立工作可并行推进，或服务
需要与前台操作配合时使用后台；保留任务句柄，按需读取返回游标，确认终态并清理
临时服务。这些规则也适用于自定义 identity 提示；它们是模型选择指引，不替代运行时
权限检查，也不保证模型永远不会选错工具。

### 工具连续失败时的反馈

默认情况下，同一操作连续三次遇到相同错误时，模型会在第三次的结果中看到失败次数、原因和调整建议。
再次提交相同请求时，Talos 会返回提示并跳过重复执行。模型可以在同一轮修正参数或改用其他获准的工具。
调用成功或开始新一轮后重新计数。每次请求模型仍会消耗时间和 token，在 TUI 中可按 `Esc` 中断。
浏览器和桌面工具如需使用原始私有参数，会保留各自的结果格式。公开的占位值无法判断请求是否相同，因此这些调用不适用这条反馈规则。

嵌入式宿主可以向 `RuntimeBuilder::tool_failure_threshold` 或 `Agent::with_tool_failure_threshold`
传入正整数（`std::num::NonZeroU32`）调整阈值。

### 执行保护与暂停说明

同一轮可以继续执行超过 50 次工具调用，无需因累计次数输入“继续”。长轮次可能占用更多时间、
内存和付费模型请求。可在交互界面按 `Esc` 请求中断。权限检查、工具超时和上下文限制仍然有效。

同一工具用相同参数连续成功 20 次后，Talos 会在第 21 次执行前暂停。换工具、换参数或开始新一轮都会重新计数。
例如，连续读取文件 A 20 次，中间读一次文件 B，再读 A 就从第 1 次算起。交替调用可能让任务持续运行。
同批被去重的请求不计次。连续失败时另按上面的失败反馈规则处理。

Talos 会显示暂停原因并保存到会话历史，恢复和导出后仍可查看。暂停不表示任务已经完成。
依赖文件改动的验证应在修改完成后提交。


### 后台任务完成后的行为

后台作业成功、失败或超时后，原会话会自动继续。运行时提供作业 ID 和终态；查看输出仍须通过现有权限检查的 process 工具。
