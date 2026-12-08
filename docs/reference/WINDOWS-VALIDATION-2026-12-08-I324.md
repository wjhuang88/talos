# I324 Windows 原机取证，2026-12-08

Windows 25H2 26200.9974，Scoop Git 2.36.1.windows.1。原机工作树 HEAD 为 2f39a080e133491d38708f4a249d545138b84d60，talos-tools 0.10.1，固定 Rust 1.99.0 MSVC。certutil 测得本次 talos_tools-87e5d53b2ed248e0.exe 的 SHA-256 为 85623a8cecba3ab9856b8db958e4b8a369aa69a397f38860ed0e2b7fd3c41ba9。

## 操作与结果

原历史夹具未获确认。在 target 下两份 i324-windows-validation 工作树及临时目录下两个 talos-i324-* 残留目录中，按文件名搜索均未找到 large.bin。当前源码 fixture() 使用 tempfile::TempDir，每次测试新建仓库。本次为重建夹具。

- 在原机用户上下文运行 cargo +1.99.0-x86_64-pc-windows-msvc test --locked -p talos-tools --features git --lib checkout_and_commit_support_tracked_content_over_16_mib -- --nocapture。构建成功。17 MiB Checkout 计划返回，execute_approved 后结果报错，checkout.rs:3298 断言失败。后续 Commit 未到达。直接运行同一测试程序复测退出 101。
- 独立运行该测试程序的 real_commit_preserves_index_semantics_and_all_excludes_untracked 用例。commit.rs:726 执行结果断言失败，退出 101。此用例使用自身的索引夹具。
- 两次首条产品错误均为 `invalid input: Git attribute path discovery unavailable; use a Git installation supporting GIT_ATTR_SYSTEM/GLOBAL or a separately authorized invocation`。

## 进程与保护

未观察到最终写入进程。Win32_Process 实时采样捕获夹具初始化 add 的 PID 链 29076 → 1912 → 27560 → 29960，init 的 PID 链 29076 → 19932 → 33124 → 2036。两条链均由测试程序依次启动或间接启动以下映像。

1. C:\ProgramData\scoop\shims\git.exe
2. C:\ProgramData\scoop\apps\git\current\cmd\git.exe
3. C:\ProgramData\scoop\apps\git\2.36.1.windows.1\mingw64\bin\git.exe

current 的文件系统目标为 2.36.1.windows.1 目录。采样可能遗漏短命进程。Win32_DeviceGuard 返回 CodeIntegrityPolicyEnforcementStatus=2、UsermodeCodeIntegrityPolicyEnforcementStatus=0。未取得与目标进程关联的 DLL 加载及强制策略证据。

## 验收状态

原机兼容性验收失败。当前记录不能证明最终 writer 的身份、用户态模块保护或成功执行 17 MiB Commit。保留生产配置、安全策略及原现场。11 月 17 日历史记录中的环境守卫拒绝对应另一个构建。

## 原机属性来源补测

- 通过 Scoop shim，在保留 `GIT_INSTALL_ROOT` 的原机进程环境下对新建临时仓库运行 Git 2.36.1.windows.1。两条 `git var GIT_ATTR_SYSTEM` 和 `git var GIT_ATTR_GLOBAL` 均退出 129。
- 对临时夹具传入 `-c core.attributesFile=<临时文件>` 后，`git check-attr` 返回该文件中的唯一标记。基线查询没有该标记。两次查询均退出 0。
- 安装的 `current/etc/gitattributes` 存在，515 字节。`current/mingw64/etc/gitattributes` 未找到。对同一组七个路径执行 `git check-attr --all`，基线返回一条记录。仅对照组设置进程级 `GIT_ATTR_NOSYSTEM=1` 后返回零条，均退出 0。
- 对照确认系统属性层在该次查询中实际生效。确切文件打开路径、默认全局属性路径及执行器的运行期保护仍待取证。本次诊断只操作临时夹具。

## 文件访问跟踪

原机的 `logman query providers Microsoft-Windows-Kernel-File` 确认可用的 ETW 提供程序。首次启动命令因重复传入 `-p` 被拒绝。改为单提供程序后，原机用户上下文返回 `Access is denied. Try running this command as an administrator.`。查询在启动成功之后才运行，本次未生成可用跟踪。下一次采集需要以管理员权限启动临时跟踪，并保留普通用户上下文运行 Git，以维持原始环境和访问令牌。

### ETW 重试结果

采集器成功启停。通过桌面 Shell 启动独立 `git check-attr` 探针，Kernel-Process 事件显示 shim（20420）→ 版本目录 cmd/git.exe（27344）→ mingw64/bin/git.exe（14380）。未单独核验探针的访问令牌。以下为 PID 14380 的 Kernel-File 打开请求（事件 12）与结束事件（24）按 IRP 配对的全部四条属性路径记录。

| 路径（安装根、用户目录及临时仓库相对路径） | NTSTATUS |
|---|---|
| 安装根 `etc/gitattributes` | `0`，成功 |
| 用户目录 `.config/git/attributes` | `0xC000003A`，路径不存在 |
| 临时仓库 `.gitattributes` | `0xC0000034`，名称不存在 |
| 临时仓库 `.git/info/attributes` | `0xC0000034`，名称不存在 |

原始 ETL 仅保留本机。结果确定了这次独立查询的属性来源。Talos 最终写入进程、其用户态模块保护以及 17 MiB Commit 仍未验证。#919 验收未通过。

## 第二轮：路线 A 的强制保护证据

Windows 构建仍为 26200.9974。本轮使用非管理员、非 SYSTEM 令牌，只读核查已有记录。首轮 Device Guard 的内核和用户模式状态分别为 2 和 0。本轮 Device Guard WMI 和 Security 日志均拒绝访问，CiTool 策略清单查询返回 0x80070005。当前完整生效策略及其对该用户 Git 和 DLL 的作用范围未核实。

Code Integrity Operational 已启用。2026-11-21 00:55:38（UTC+8）的四条事件 3099 均返回 0x0。下列名称及 GUID 来自历史加载记录。

| 策略名称 | GUID |
|---|---|
| Microsoft Windows Driver Policy | d2bda982-ccf6-4344-ac5b-0b44427b6816 |
| Microsoft Windows Virtualization Based Security Policy | a072029f-588b-4b5e-b7f9-05aad67df687 |
| Microsoft Windows Cross Certificates for Code Integrity Exceptions Audit Policy | 784c4414-79f4-4c32-a6a5-f0fb42a51d0d |
| Microsoft Windows Endpoint Security Policy | 60fd87f8-4593-44a0-91b0-2e0da022f248 |

可读的 1,374 条 CI 记录按 git.exe 或 Scoop Git 安装路径检索，匹配为零。AppLocker EXE and DLL 通道已启用、记录数为零。未找到 Sysmon Operational 通道。日志缺少匹配记录不能证明策略不存在。

最终写入进程未观察到。现有进程链对应夹具初始化或独立属性查询。第二轮未获得经审查的产品验收候选，未重跑产品用例。原始日志保留本机。

第二轮按停止条件结束，#919 保持开放。若继续路线 A，请由维护者与安全负责人核实具体强制策略在发现至写入期间对目标 Git 及用户态 DLL 的覆盖。取得足以评审的新证据及经审查的候选 SHA 后，再执行原机 17 MiB Checkout 和 Commit 验收。若改变部署或支持范围，需另行作出明确决策。

## 管理员复核及属性来源代码评审

2026-12-08 13:02:53 UTC+08:00 在管理员、非 SYSTEM 令牌下，CiTool 列表退出码和 OperationResult 均为 0。Endpoint 策略 60fd87f8-4593-44a0-91b0-2e0da022f248 版本 10.0.29526.0 生效，含 UMCI 选项；活动文件 SHA-256 为 AB4FB92A017505BD36C01C5DD8E65BD1CED8EC5AB3FBF20BC1CD69D0CE0DDB47，与历史 3099 事件相符。未取得逐文件规则判定。脱敏模块表的 70 行对应独立探针的 3 个 EXE 和按进程分别列出的 67 条 DLL 路径；哈希和签名取自后续核查时的磁盘文件。原始策略及 ETL 留存原机。

- [逐文件回件](../tasks/evidence/git-compat-001/windows-2026-12-08/git-module-assessment.csv)
- [GLOBAL 与 SYSTEM 输入契约评审](../tasks/evidence/git-compat-001/windows-2026-12-08/attribute-input-review.md)

GLOBAL 可复用已有的路径计算。SYSTEM 仍缺少将已绑定的启动器与实际写入时的属性来源关联的可信依据。原环境产品验收仍未通过。
