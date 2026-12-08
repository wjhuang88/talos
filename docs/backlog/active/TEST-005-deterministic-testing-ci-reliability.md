# TEST-005: Deterministic Testing and CI Reliability Governance

**Status**: Complete on closeout publication

Completion Commit: 7188a74d52b2ce7829b2f3010a776525fb401112 (E), 972137e5c (A), 5138771cf (B), b79880e06 (C), 8bad1c0f0 (D), c9fb72407 (F), c5659ed7d (G)
**Type**: Technical / Governance Epic
**Parent Epic**: None

| Field | Value |
|---|---|
| Story ID | TEST-005 |
| Priority | P1 (proposed; scheduling not selected) |
| Source Issue | [#1069](https://github.com/wjhuang88/talos/issues/1069) |
| First child | [TEST-005-A / #1070](TEST-005-A-ci-failure-census.md) |
| Selected Iteration | None — Epic coordination only |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | None — coordination only; separate child claims required |
| Claimed At | Not applicable |
| Source Issue | #1069 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | None |
| Last Updated | 2026-11-29 |
| Handoff / Release Condition | Select a bounded child and establish an effective claim before execution; preserve separately owned residuals. |

## Identity / Goal / Value

维护者和开发 Agent 需要可信的 CI 红绿结论。相同受控输入应产生相同逻辑判定；真实竞态、安全缺陷、原生差异和性能退化不得被隐藏。

## Scope, evidence, dependencies, and acceptance

## 2. 当前发现与可追溯证据

### E1 — Checkpoint 恢复：真实 I/O、执行预算与业务断言耦合（已观察到跨基线偶发失败）

- Test: `session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor`，`crates/talos-agent/src/session/tests.rs`。
- [CI4728 原始 Windows job](https://github.com/wjhuang88/talos/actions/runs/46118283216/job/140896945223)：tests.rs:7118 首先出现 `history/checkpoint execution unavailable`，继而 :7811 第二次 Submit 的 Success 断言失败；单测 40.12s。对照 [CI4727](https://github.com/wjhuang88/talos/actions/runs/46117964530/job/140895958023)。
- [差分诊断报告](https://github.com/wjhuang88/talos/commit/b406b87c20b14b08036688461ee37faba485caca)：8300 条历史记录；本地 Windows Main/PR 各 10/10，托管 Windows Main/PR 各 12/13 成功（各 1 次失败）。基线 restart 查询成功后交付前剩 464ms，最终 `delivery_source_or_snapshot_unavailable`；另一 Runner 的 PR restart 较早出现 `linear_index_build_failed` / `archive_evidence_unavailable`，剩余约 1999ms。两次 restart 与原始父进程失败是否同源尚未证实；不能断言 SQLite 锁冲突、Runner 负载或 I338 是根因。
- [#1053](https://github.com/wjhuang88/talos/pull/1053) / [#1054](https://github.com/wjhuang88/talos/pull/1054) 及 [修复 diff](https://github.com/wjhuang88/talos/commit/da1645ced275edd4fecc5978d2b39711ebab5fb0) 已针对 Windows seal/重复校验范围修复。应核验修复后的复发情况，不重复实现。
- 测试设计风险：同一场景混合来源映射正确性、真实文件/索引恢复、Actor 事件、重启及时间预算；最终成功断言不能区分失败层。拆分逻辑、真实存储语义和压力/预算契约；保留完整原生端到端覆盖。

### E2 — Recovery Source Binding：真实时间污染逻辑测试（已修正一处）

- `cooperative_recovered_sources_bind_long_history_and_refuse_foreign_or_expired`，`crates/talos-agent/src/session/tests.rs:8786`（证据 revision）。
- 8300 条历史记录，使用 `tokio::time::Instant::now() + Duration::from_secs(10)`；目标是来源绑定、取消撤权、过期拒绝、外部来源及内容篡改拒绝、提交后映射正确性，而不是实际执行速度。
- [153971bc](https://github.com/wjhuang88/talos/commit/153971bcab215130bf09f281ee555894e24cbf36) 仅将 `#[tokio::test]` 改成 `#[tokio::test(start_paused = true)]`；[CI4773](https://github.com/wjhuang88/talos/actions/runs/46233130691) 成功。该改动证明仓库已采取时钟隔离措施，但单次通过不证明所有相关问题已消失，也未完成原失败日志的全面核验。
- 审计 Tokio 时钟、std::time::Instant、系统时间、外部 I/O/进程 timeout 的实际来源。Tokio 虚拟时钟不能控制其余时钟；不得机械地给所有测试加 start_paused。用显式推进时间、同步及受控故障建立确定性。

### E3 — Git 自动权限审查：前置环境发现失败污染最终业务 oracle（同 SHA 重跑成功，底层原因未闭环）

- `tests::git_auto::real_registered_git_mutations_execute_only_after_operation_specific_auto_review`，`crates/talos-agent/src/tests/git_auto.rs:512`。
- [CI4657 attempt 1 原始 Windows job](https://github.com/wjhuang88/talos/actions/runs/45653152919/job/139342835881)：730/731，唯一失败为 `git_push/allow: invalid input: Git configuration path discovery unavailable; use a separately authorized invocation`，left false / right true。Git 2.56.1.windows.1；[同 SHA attempt 2 记录](https://github.com/wjhuang88/talos/pull/1029#issuecomment-7188153348) 全部通过（head `26620ebc00f7323aff1c9a22481654997211a4ac`）。
- 实际 oracle 为 `assert_eq!(!result.is_error, scenario == "allow", ...)`；真实 Git discovery 可以在进入目标权限/执行阶段前拒绝。安全 fail-closed 不能因测试便利被放宽。
- 拆分确定性的权限判定、真实 Git 配置发现、发现失败时的安全拒绝、完整 native mutation 验收；诊断必须记录首个失败阶段及脱敏 typed reason。与 #919 / I324 协调，具体产品 Git 兼容性修复仍由原 owner 负责。

### E4 — 真实生产竞态不是 flaky test（正向范例）

- I338 / #1024 / #1034 中 producer completion clock sampling 可跨过 deadline，造成超时后发布凭据；具名回归 `producer_rechecks_deadline_after_completion_clock_sample`。
- [Red fixture](https://github.com/wjhuang88/talos/commit/ba8adeaefa406fa8acd67eab2aaf11db2bb9cfd1) 与 [Green 修复](https://github.com/wjhuang88/talos/commit/afc4a5b1db419b290adec19bb15f1f630e75bbdc) 在采样后重新校验 admission。保留受控竞态 Red/Green 方法；不要用延长 deadline、删除 assertion 或 retry 掩盖真正违反契约的行为。

### E5 — 测试可能虚假通过：oracle 不充分

- [#928 review](https://github.com/wjhuang88/talos/pull/928#discussion_r4666109888)：malformed-byte fixture 先在 blob hash 验证处失败，traversal fixture 先因缺少 blob 失败；笼统 `is_err()` 即使删除目标解析/路径校验仍可能通过。
- [整改记录](https://github.com/wjhuang88/talos/pull/928#issuecomment-7103536135)：独立、完整、匹配 OID 的 fixture，断言具体拒绝原因。
- 审计目标分支可达性、前置条件、typed errors、状态/副作用与调用次数；高风险负向/安全用例应有针对性 Red-first 或变异验证。既避免错误红，也避免虚假绿。

### E6 — 既有专项证据（纳入台账，不抢占 owner）

- #316 / TEST-001：并行测试修改进程级 HOME，导致 config/CLI 读取其他测试的临时或已删除目录而 PermissionDenied；独立执行/隔离 HOME 后通过。既有 owner Ready / Unclaimed，按该 owner 推进；本 Epic 仅统一验收和共用设施协调。
- #768：macOS 全 workspace 并行运行时真实 socket 拒绝 fixture 间歇收到 Request/reset 而不是预期 Refused，两个具名测试交替失败，单独运行通过；需要核对当前状态及真实传输契约，不武断将所有 reset 视为 refused。
- #717 / TEST-003：Windows 当前进程 handle 诊断及未知 native lifetime 残留；TEST-004/#729 已有独立关闭证据；不能用总句柄计数波动或重复重跑替代资源归属证据。
- TEST-002 / I227：tombstone-pruning fixture 性能已完成，作为既有优化证据，不重新开启已完成 scope，除非发现新回归。

### E7 — CI 红不全部是非确定性测试

初查记录：#4567 attempt 1 单一 Windows Session 失败，attempt 2 同 SHA 通过（见 #928）；#4578、#4645、#4751 的 Rustfmt 是确定性格式失败；#4671 的 `ignore::gitignore::GitignoreBuilder` E0433 是 feature 依赖缺失（见 #1035），不是随机测试；#4673 包含格式及远端 Issue-owner drift（其他会话新增 Issue 会改变校验输入）；#4657/#4728 如上。区分格式/编译/治理/网络/Runner 故障/测试 oracle/产品缺陷；不得把所有红灯计作 flaky，也不能把不同 SHA 的通过当成同 SHA 重跑对照。

以上为初步抽样，不是近 30 天完整 CI 统计，也不是全仓测试静态审计。未知原因标记 Unknown；不宣称现有 flaky 比例或全部根因已证实。

## 3. 系统性工作拆分（A–G）

| Slice | Deliverable | Acceptance / dependencies |
|---|---|---|
| [TEST-005-A](TEST-005-A-ci-failure-census.md) — CI failure census / Spike | 最近 30 天（执行时固定窗口）的 CI run / attempt / job / test 失败指纹台账，覆盖 main 和 PR；保留首轮及重跑、取消/跳过、编译和治理等非测试失败 | 逐条可回溯 SHA/run ID/attempt/job/step/test/platform/toolchain/features、失败原因、首个异常、对照与 owner；注明缺失或过期日志；已知 E1–E7 全纳入，形成首批可执行审计基线 |
| [TEST-005-B](TEST-005-B-repository-wide-oracle-audit.md) / [#1092](https://github.com/wjhuang88/talos/issues/1092) — Repository-wide oracle audit | 按 Cargo workspace、原生平台及 feature matrix 清点测试源码、集成 fixture、脚本及 CI 验收 oracle；静态候选 + 人工验证 | 对每条记录路径/具名测试、真实契约、触发机制、证据、严重性、层级、归属、修复建议；区分已证实/疑似/排除；每 crate 覆盖范围可核对；不得仅 grep 后宣称缺陷 |
| [TEST-005-C](TEST-005-C-deterministic-test-contracts.md) / [#1097](https://github.com/wjhuang88/talos/issues/1097) — Test contract and governance (Complete / Closed on closeout publication) | Under a separate effective claim, update docs/sop/TESTING.md and applicable review criteria for L1–L4 contracts, clocks/order, fixture isolation, precise negative assertions, diagnostics, exceptions and review routing | Use published A evidence and the published #1096 findings; clarify `current_thread` is not a timeout; preserve existing safety/release gates, with any gate change separately authorized |
| TEST-005-D — Shared test infrastructure | 先盘点现有 helpers 与 Cargo feature/依赖；按真实重复需求收敛 test-only 时钟、同步 gate、workspace/env、process、transport、事件记录、故障注入及诊断能力 | C 后实施；避免新建万能 crate/重复框架、生产 API 扩张和循环依赖；具名 fixture 证明时钟控制、并发可控、隔离、清理和 typed failure；必要的生产注入边界需设计审查 |
| TEST-005-E — Prioritized remediation | 先 Agent/Session/Checkpoint、Git/permission、config/CLI、Windows process、MCP/Tools/Search，再 Provider/Runtime/TUI/Desktop/SDK/其余 workspace；按实际风险排序 | A/B 后按 owner/非重叠 slice 分批；D 的对应设施可用后复用；已归属 #316/#717/#768/#919 等由原 owner 修复或显式移交；每项保留旧失败证据、新 regression、原生验收；真实产品缺陷单独归属 |
| TEST-005-F — Reproducibility qualification | 精确 SHA、固定 toolchain/features、隔离 fixture、串行与并行、native OS、必要的负载/故障注入差分 | 按 A/B 风险设定并记录重复次数/样本分母；建议每个已修复 P0 高风险逻辑测试至少 20 次同输入重复、单独/并行均验证，真实 native 样本预算在计划中批准；零非预期失败不等于数学证明；发现复发不允许通过盲重跑关闭 |
| TEST-005-G — Continuous CI quality | 失败诊断、结构化台账/统计、首轮成功率和同 SHA 不一致率、新增测试审查与持续准入 | C/F 基线支撑；保留每个 attempt；非产品故障有清晰 owner；重跑只能作为有界诊断并标记原失败，不能自动洗绿；新增或修改的 L1/L2 测试遵守确定性规范 |

A/B 可先做只读审计并明确依赖，C 依赖审计结论；D/E 可按不重叠模块交错推进；F 验收各修复；G 最终固化。子任务需独立 owner、验收与 claim，不允许多个 active claim 共用一个 Work Slice。先完成 A 的证据清单和分类方法，再决定后续具体优先级。

## 4. 审计规则：测试正确性必须基于因果关系与不变量

- **时间**：识别 sleep 后猜测任务完成、固定毫秒阈值、真实时间驱动 TTL/重试/取消/超时。逻辑时钟可控并显式 advance；真实 timeout 用于防挂死 watchdog 时应单独报告，不作为普通业务完成的判据；真实 SLA/资源预算仍保留真实测试。
- **并发**：用 oneshot/Notify/barrier/受控 producer/poll checkpoint 建立 happens-before；验证必要的偏序、不变量和取消/发布边界，不把合法的非契约事件交错判错；检查 lost notification、cleanup/reap、全局状态污染。
- **环境**：隔离 HOME/USERPROFILE/cwd/PATH、Git 配置、临时目录、数据库、端口、文件锁及子进程；优先 per-test 输入/子进程 env，确需全局变更时共用 guard；不依赖外部真实网络服务；原生工具兼容、版本、文件系统语义必须独立表征。
- **数据/顺序**：避免未声明的 HashMap/目录遍历顺序、时间戳分辨率、locale、换行符、路径分隔、随机 seed 等隐含条件；有序契约应明确验证顺序，不可盲目排序掩盖问题。Property test 固化失败 seed 和最小样本。
- **oracle 有效性**：不能只看 is_err/is_ok、错误文本片段或最终 Success；构造 coherent fixture、验证目标阶段确实到达，检查具体 typed reason、状态/副作用、调用次数、资源清理；反例与正例互补，防止空洞断言。
- **性能**：将大 fixture 用于必要的边界/压力覆盖；纯逻辑用最小充分 fixture；性能阈值明确定义平台/负载/采样和合同依据，不使用偶然测量作为通用逻辑 oracle。

上述是全仓待验证的风险清单，不是声称所有模式均已在仓库中发现。

### 测试层级与不变约束

| Layer | Responsibility |
|---|---|
| L1 确定性逻辑 | 解析、权限判定、类型/协议契约、状态机；纯逻辑、虚拟输入 |
| L2 确定性组件 | Actor、Provider、MCP、异步事件/重试/取消；受控时钟与同步、模拟传输/隔离 fixture |
| L3 原生集成 | Windows/Linux/macOS、真实 Git/SQLite/TLOG、进程/文件锁/真实传输；隔离资源，验证契约并保留平台差异 |
| L4 性能/压力 | 大历史、资源占用、吞吐、明确 SLA、并发调度探索；独立报告基线、负载和容许范围 |

此分层是建议设计，不等于现在调整 CI required checks。保留所有现有跨平台、feature、安全、权限 fail-closed、release preflight 验收；不得通过 #[ignore]、删断言、扩大容忍结果、默认串行、延长所有 timeout 或盲目重跑换取绿色。任何有实际合同依据的超时调整、原生隔离或例外需记录原因、owner、证据及退出条件。禁止生产逻辑为测试而降低安全/可靠性。

## 5. CI 证据和度量

失败指纹至少包含：run/attempt/job/step、head SHA 与实际 checkout/merge SHA、OS/Runner image/toolchain、feature flags、并发度/seed、crate/test/fixture、错误类型、首个失败事件及脱敏诊断、是否可复现、前后 SHA、owner 与 disposition。区分 test panic 注入/expected panic 与实际失败；同一失败的 downstream aggregate 不重复计数；不同代码、环境、远端治理状态不冒充同输入。

指标定义并公布分母及缺失数据：first-attempt success rate（完成且适用的首轮 run）、same-SHA rerun discordance（有可比较重跑的样本）、按 OS/测试层/失败分类统计非确定性、复发数、未归因数及 age。取消/跳过/未适用和编译/治理等非测试失败分列。以基线和同口径后测衡量，不预先编造目标百分比。保留失败 attempt 的链接/脱敏 artifact，禁止记录 credential、用户会话内容、宿主敏感路径等。

## 6. Epic 完成条件 / Required Reads

- [x] A/B 完成，所有 workspace crate/适用 feature 与平台范围明确；每条历史失败及发现都有证据、分类与 disposition，无法恢复的日志/未知根因明确标记，不假称解决。
- [x] C/D 确定性规范和必要共用测试设施经评审并有实际 regression；无不必要依赖或生产行为更改。
- [x] 高风险 P0/P1 已修复并通过 F 的精确 SHA 对照，或由维护者明确批准、单独 owner 跟踪的残留（不得将未修复项写成通过）；已存在 owner 任务保留独立状态。
- [x] 真实竞态有可复现的 Red/Green 或等价证据；关键负向测试证明目标边界可达且正确拒绝；保留 native/security 测试。
- [x] 对适用全验证改动，仓库 pinned Rust + locked fmt/check/test/clippy、标准 release preflight 与 required native CI 通过；治理 validators 通过；遵循独立审查/单维护者流程。不得通过重跑覆盖原失败历史。
- [x] G 的统计、诊断、例外和新增测试审查机制实际可运行，文档与 owner/Board/Issue 同步；完成时 owner 记录真实 Completion Commit，父 Issue 才能按 SOP 关闭。

Required Reads: [AGENTS.md](https://github.com/wjhuang88/talos/blob/main/AGENTS.md), [TESTING.md](https://github.com/wjhuang88/talos/blob/main/docs/sop/TESTING.md), [REQUIREMENT-INTAKE.md](https://github.com/wjhuang88/talos/blob/main/docs/sop/REQUIREMENT-INTAKE.md), [AGENT-COLLABORATION.md](https://github.com/wjhuang88/talos/blob/main/docs/sop/AGENT-COLLABORATION.md), START-ITERATION / LOCAL-DEV / DOC-CHECK / EVOLUTION-FEEDBACK, Cargo.toml / rust-toolchain.toml / Cargo.lock, .github/workflows, scripts/release_preflight.sh, scripts/classify_ci_changes.py, existing TEST-001/002/003/004 owners and linked evidence, current Board/backlog/iteration/active claim inventory, ADR-071 (scope-aware remote gates), ADR-091 (Windows handle evidence) and relevant security/permission ADRs.

State ownership: 正式 owner 文档为 scope/status 权威，Issue 为需求/协调及失败证据入口，Board/backlog/iteration indexes 为派生视图；产品缺陷进入原模块 owner 或新治理任务。User-facing documentation: 测试基础设施本身无产品行为交付；更新开发/测试 SOP、CI troubleshooting 和验收说明；如发现产品缺陷，则其独立 owner 更新相关产品文档。

本 Issue 不授权重复完成 #1054 / I338，不抢占 #316 / #717 / #768 / #919 等现有任务，不改变现有 release/security gate 或正在推进的其他工作。

B–G remain separately owned child scopes. A / #1070 completed in I342; its owner-first closeout merged via #1094 after evidence publication through #1090. B / #1092 is a separate claimed read-only audit in I343 via merged #1093; its findings were published in #1096 and B is Complete / Closed on closeout publication. C / #1097 is registered as Complete / Closed on closeout publication; its SOP and review criteria were published by #1101. G / #1113 completed I348 on closeout publication with implementation #1119. The historical baseline is `4e41e6bf8bc10ec88b62e5d7f60e20ae4e4fd627`; refresh for any future audit or implementation. This Epic registration authorizes no implementation, gate change, or closure.

The [D owner](TEST-005-D-shared-test-infrastructure.md) records I345 completion at 8bad1c0f (#1105).

The [E owner](TEST-005-E-prioritized-test-remediation.md) records #1106 scope, prioritized cases and I346 acceptance.

The [F owner](TEST-005-F-test-reproducibility-qualification.md) records #1111 and I347 completion evidence from #1116.

The [G owner](TEST-005-G-continuous-ci-quality.md) records I348, #1113 and operational acceptance.

### 2026-12-04 acceptance evidence

| Condition | Evidence |
|---|---|
| A/B scope and dispositions | A published the CI attempt ledger at 972137e5c. B published the workspace oracle and platform inventories at 5138771cf. The four historical native observations have their recurrence criteria recorded at 708dfa066. |
| C/D contracts and shared fixtures | The testing contract reached main at b79880e06. The bounded HTTP fixture and its tool tests reached main at 8bad1c0f0. |
| High-priority findings | F published revision-specific qualification at c9fb72407. The maintainer accepted separate tracking for Git discovery in #919. E records the individual checkpoint, fork and shutdown results. |
| Race and refusal coverage | 71bafd4b7 exercises shutdown subscription ordering with a controlled broadcast. 13213ce71 tests the inclusive fork byte boundary and verifies the on-disk digest after refusal. |
| Pinned validation and independent review | The F reproducibility record links the native jobs and preserves the Windows first-attempt failure on #1171. Attempt 2 passed on the same head. #1171 merged at 7188a74d5. |
| G metrics and reporting | c5659ed7d implements the CI quality report. The G owner links the two daily ledgers and documents the missing attempt records and comparable-retry denominators. |
