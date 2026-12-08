# I324：顶层 Checkout / Commit 的 GLOBAL 输入契约评审

评审范围为证据分支在 `207ade4780731131d673b674bd1eb2aef22015b0` 的源码。以下是代码评审结论，尚未启用生产替代。

| 输入 | 现有入口 | 候选可使用的条件与缺口 |
|---|---|---|
| 生效的 core.attributesFile | prepared_add.rs 的 inspect_config_at 用冻结环境运行 config --show-origin --null --list --includes；capture_host 消费结果；configured_path 取最后一项 | 合法绝对值直接提名，不应为了这个 GLOBAL 值单独要求 HOME。`~/` 值须有已核实的绝对 HOME。相对值在现有辅助路径集合中按 workdir 拼接；独立替代前要验证与最终 Git 的解释一致，否则拒绝。配置未解析或读取未经批准时拒绝。 |
| 无显式值，非空 XDG_CONFIG_HOME | config_state.rs:886 起的顶层路径计算已使用冻结 XDG | 若 XDG 是有效绝对路径，GLOBAL 单项可提名其 git/attributes。组合测试候选还为 global config 等其他输出要求 HOME；这个条件不能直接移植为 GLOBAL 单项的必要条件。 |
| 无显式值，XDG 空或缺失 | 同一分支回退到冻结 HOME/.config/git/attributes | 需要有效、与最终 Git 一致的 HOME。不能把辅助路径集合中没有该项当作已证明文件不存在。 |
| 环境边界 | prepared_add.rs:521 调用 scoop::prepare；scoop.rs:48 在匹配的 Scoop 分支提取 GIT_INSTALL_ROOT 并保留独立绑定，供重新验证 | 输入应来自计划的 self.environment，不应使用原始进程环境或额外静默过滤变量。Scoop 绑定本身不证明 SYSTEM 安装前缀的可信性。 |
| 读取与复核 | prepared_add.rs:1418 的查询把路径加入 auxiliary 和 stable_auxiliary，内容读取等待后续许可 | 提名路径不授予 Read。需要绑定配置来源、存在或缺失及身份，在执行前复核；不得通过捕获环境或 gix 自动发现额外读取。 |

结论：可复用现有顶层 GLOBAL 提名语义；尚未证明普通 Scoop 的生产替代已获授权。SYSTEM 在同一循环中先执行，仍缺与最终写入 Git 绑定的可信前缀。GLOBAL 算法正确性可单独评审，不能据此宣告 17 MiB 产品验收通过。本次不修改产品代码，不重跑产品测试。

## SYSTEM：Scoop 绑定的可证明范围

- `prepared_add/scoop.rs::target_for` 从独立选出的 shim 验证安装目录拼写，仅接受同一 Scoop 树的 `apps/git/current/cmd/git.exe`。不从该变量任取可执行文件。
- `prepared_add.rs` 的绑定分支获得 mapping 与 target 的读取授权，捕获规范路径及文件身份，将 Commit 和 Checkout 的 sender 改绑到此目标，随后重新请求 sender 执行授权。`Installation::bind` 校验 shim、映射文件、target 与打开的文件句柄。`revalidate_environment` 和计划复核检查环境、路径身份及 sender 文件变化。
- 这些字段给出可复核的启动器身份和安装目录候选。没有字段记录该构建选择系统属性的编译默认值、运行时前缀算法或委派执行后的来源。`etc/gitattributes` 的读权也不由可执行文件绑定派生。
- 结论：现有绑定可用于定位候选安装，但不满足路线 A 对 SYSTEM 的生产替代。决策仅涉及是否能提供经审查的 writer→系统属性来源契约、维持到写入的约束及单独的读取授权。现有独立 ETW 是该机器的行为对照。不重新启动产品测试。
