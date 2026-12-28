# 更新日志（Changelog）

本文件记录用户可感知的变更；格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号语义化（SemVer）。

## [v0.1.48] - 2026-12-28

每周扫描 #12：免费池轮换。内置厂商仍为 42 家（构成不变），网关与路由逻辑零改动。
> EN: Weekly scan #12: free-pool rotation. Still 42 built-in providers (composition unchanged); gateway and routing logic untouched.

### 免费池轮换（全部当日实测）

- **Kilo**：nvidia/nemotron-3-ultra-550b-a55b:free 已从 isFree 切片消失且 chat 回 unavailable_model——删掉（免费池常客也会下架）；particle-ai/particle-1:free 回归且直连匿名 200——重新登记；reflection/beam-contributor——beam 家族以无后缀新 id 回归（直连匿名 200）——新登记。prime-intellect/intellect-4:free 连续第二周整轮 429（仍无一次 200），继续不登记、下轮复核。
- **Gemini**：官方 models 文档新直证 gemini-helium（注意 model code 无 4- 前缀；1M ctx，与 Carbon/Neon 同列 Gemini 4 家族），按 AI Studio flash 档口径登记；gemini-4-argon 已官方弃用（自动路由到 carbon，不在册无需动作）。
- **OpenRouter**：particle-ai/particle-1:free 回归 live :free 名单，签名目录 curated 块同步补回。
- **零漂移**：NVIDIA 在册 13 个全部健在、无新对话模型；sambanova/gonka/llm7/requesty/moark 与上周完全一致（requesty 免费 4 件套原样健在、moark 11 个锚点全部在列）。

### 观察名单（核查后维持不收录）

- **Fortytwo**：API 端点真实（OpenAI 兼容、401 规范报错），但免费层说明仍全在登录墙后（/pricing /docs 均重定向登录页）——继续观察。
- freellm.net（12-28 更新）开始把 AMD Token Factory 列为免费厂商（"1 credit/day，前 14 天 5/day"）——与我们 v0.1.45 的登记方向一致，但其数字仍非 AMD 官方来源（官方文档在登录墙后），amd.yaml 注记维持不变。
- 智谱「GLM-5.3-Flash 1 亿 tokens」为一次性总额度（非持续免费层，glm-4.5/4.7-flash 完全免费的既有登记不变）；百炼 7000 万 tokens 为 90 天新用户赠额——均不构成新登记。
- 「福利站/中转站」类（ai-coding-welfare 汇总）属逆向代理站，维持一律不收。

### 其他

- 签名目录 v12（19 家 112 模型）；内置种子同步；PROVIDERS.md 重新生成。

## [v0.1.47] - 2026-12-21

每周扫描 #11：新增厂商模力方舟（Gitee AI / moark.com），内置厂商 41 → 42；免费池轮换。网关与路由逻辑零改动。
> EN: Weekly scan #11: adds 模力方舟 (Gitee AI / moark.com) as a built-in provider (41 → 42) and rotates the free pools. Gateway and routing logic are unchanged.

### 新增厂商：模力方舟（Gitee AI）

- **接入**：Gitee 账号登录 https://moark.com 注册，在控制台创建访问令牌；OpenAI 兼容端点 `https://api.moark.com/v1`（Bearer；旧域名 ai.gitee.com 同样可达）；环境变量 `MOARK_API_KEY`，或在密钥页粘贴。
- **免费**：官方文档明确「每个账号每天可以免费调用各种模型，共 100 次」——跨模型共享的每日总量。
- **登记 11 个代表性对话锚点**：DeepSeek-V4.1-Flash-1214、DeepSeek-V4-Pro、GLM-5.4、GLM-5.3-Flash、qwen3.8-flash、qwen3.8-max、kimi-k3.1-pro、MiniMax-M4、gemma-4-26B-A4B-it、hy4-flash、step-5。官方公开 /v1/models 实收 178 个模型（另有 ERNIE、Step、InternLM 等与图像/语音/嵌入类），完整面以 live 清单为准。
- **模型 id 大小写混排**（DeepSeek-V4.1-Flash-1214、qwen3.8-max…），请求时须与官方清单逐字一致。

### 免费池轮换（全部当日实测）

- **Kilo**：z-ai/glm-5.3:free 上线仅 4 天即下架（chat 回 unavailable_model）——删；liquid/lfm-3-1.7b:free 回归 isFree 切片且重试拿到 200——重新登记。新面孔 prime-intellect/intellect-4:free 全轮探测皆 429（无 200 历史），本轮不登记、下轮复核。
- **NVIDIA**：thinkingmachines/inkling-2-mini 首次出现在公开清单（上轮已实测 200）登记；在册 12 个全部健在。
- **OVHcloud**：qwen3.6-35b-a3b 与 gemma-4-26b-a4b 匿名实测 200，登记。
- **Cloudflare Workers AI**：官方模型文档页直证三个新 id——@cf/deepseek-ai/deepseek-v4.1-flash-1214（1M ctx，官方示例代码原文）、@cf/deepseek-ai/deepseek-v4.1-flash-1017（1M ctx）、@cf/thinkingmachines/inkling-2-small（1M ctx，text+image 输入）。

### 观察名单（核查后维持不收录）

- **Fortytwo**：免费层说明仍在登录墙后（官方公开页零字），第三方两源记载维持，下轮复核。
- **Inpherio**：Free* 模型标记仍只在 JS 市集页渲染，无法机读哪些模型适用。
- **七牛云 Conatus Free**：每日 1 亿 token 的前提是一笔超 100 元充值——非无成本免费层，排除。
- **中国电信 AI STORE**：万亿 token「共享额度」为限时活动（2026-12-31 截止、先到先得）——非持续免费层，排除。
- freellm.net/awesome-freellm-apis（12-21 更新）厂商构成与我们 42 家注册表对比无新面孔。

### 其他

- 签名目录 v11（19 家 110 模型）；内置种子同步；PROVIDERS.md 重新生成（42 家）。

## [v0.1.46] - 2026-12-17

每周扫描 #10：免费池轮换与注册表真实性维护。内置厂商仍为 41 家（构成不变），网关与路由逻辑零改动。
> EN: Weekly scan #10: free-pool rotation and registry-truth maintenance. Still 41 built-in providers (composition unchanged); gateway and routing logic untouched.

### 免费池轮换（全部当日实测）

- **Kilo**：liquid/lfm-3-1.7b:free 与 particle-ai/particle-1:free 已从 isFree 切片消失（后者同时退出 OpenRouter 的 :free 名单）——删；z-ai/glm-5.3:free（1M ctx）与 upstage/solar-mini-4-5-free（512K ctx）匿名实测 200——登记。scaledown/toolcall(:fast):free 是纯工具模型（无 tools 数组的普通对话 400）、~z-ai/glm-latest:free 匿名即 401，都不登记。
- **NVIDIA**：moonshotai/kimi-k3.1-pro 自 11 月底起 503「列而不服务」，本轮经生产网关实测 200（16s）转正登记；poolside/laguna-xs-2.1、qwen/qwen4-35b-a3b（1M ctx）、thinkingmachines/inkling-2-small 三个新模型实测 200（亚秒～2s）登记。
- **ModelScope**：deepseek-ai/DeepSeek-V4.1-Flash 迭代上线（官方站公开 API 确认在库），登记。
- **OVHcloud**：两个旧登记 id 与上游实收不符（大小写/命名都变了：qwen3.5-397b-a17b → Qwen3.5-397B-A17B、llama-3.3-70b-instruct → Meta-Llama-3_3-70B-Instruct），按实收修正；DeepSeek-V4.1-Flash-1017（1M ctx）匿名实测 200 登记（连发第二下即 429，匿名限速很紧）。上游已挂 PAYG 牌价（DeepSeek-V4.1-Flash $0.31/$1.25），匿名免费车道仍在。
- **Gemini**：官方 models 文档核对——Gemini 4 家族上线，登记面向大众的高速档 gemini-4-hydrogen 与上代主力 gemini-3.8-flash（均 1M ctx）；官方已限制新用户访问 2.5 系（2.5 仍在服务，保留）。

### SambaNova：目录大换血 + 免费层口径修正

- live /models 本轮实收仅 4 个模型：此前登记的 DeepSeek-V3.2/V3.1、MiniMax-M3/M2.7、Meta-Llama-3.3-70B-Instruct 已全部上游下架——删；GLM-5.3 与 MiniMax-M3.1-Flash 按 /models 官方牌价登记为 BYOK 付费（$2.80/$8.80、$0.30/$1.20，USD/1M）。
- **免费层口径修正**：官方 rate-limits 表确认免费层无需绑卡、仅覆盖表内 gpt-oss-120b 与 gemma-4-31B-it（每模型约 200K tokens/天）；「全模型 20M tokens/天」是绑卡 Developer 档——旧注记把两者搞混了，本轮修正（两个表内模型维持 0/0 免费）。

### 签名目录 v10 与其他

- feed v10（18 家 95 模型）：kilo/nvidia/sambanova/modelscope/openrouter 块按上述轮换更新；AMD DeepSeek-V4-Flash 按当日真实流量（对话/流式/工具 3/3 全 200——12-14 推理网关故障已恢复）从 probation 升 stable。内置种子同步；seed.json 加入 eol=lf 锁定（与 feed.json 同口径，防 CRLF 漂移）。PROVIDERS.md 重新生成。
- **v0.1.45 遗留的 AMD 对话链路验证已补齐**：非流式/流式/工具调用经生产网关全部 200，无需任何升级操作。

### 观察名单（本轮核查后维持不收录）

- **Fortytwo**（platform.fortytwo.network）：第三方两源记载每日 300 万输入 + 100 万输出 tokens 免费（仅邮箱注册，模型 deepseek/deepseek-v4.1-flash-1017:free）；API 端点真实（OpenAI 兼容、401 规范报错），但免费层说明全在登录墙后、官方公开页零字——按「免费额度只认官方」纪律暂不收录，下轮复核。
- **Inpherio**：官方免费层实锤（验证邮箱免卡、每日 25 次免费、OpenAI/Anthropic/Ollama 三协议兼容），但 Free* 模型标记只在 JS 市集页渲染（API 与静态清单都不带），无法确定哪些模型适用——仍不收录。
- **Perch AI**：官方确认免费模型只能在它自家应用内用（无公开 API）——排除，Cline 同理。**AxForge**：axforge.com 已成域名停放页——排除。**SCNet 超算互联网**：免费面=新人一次性赠额+包月订阅制（9.9 元/8000 万），不符合永久免费层/按量 BYOK 任一口径——排除。**火山方舟**「个人每日 200 万」官方文档实为安心体验模式（实名认证+手动逐模型开通）——维持 BYOK 口径不变。
- freellm.net/awesome-freellm-apis 的 Perch AI、Cline 等条目与 SambaNova 免费层描述与官方口径不符，交叉核对时以官方文档为准。

## [v0.1.45] - 2026-12-14

新增厂商 AMD Token Factory（AMD AI 开发者计划 / Radeon Cloud 的开放模型 API），内置厂商 40 → 41：登记官方清单中的 10 个对话模型，按每日免费额度登记为免费；签名目录 v9；厂商矩阵 PROVIDERS.md 重新生成。网关与路由逻辑零改动。
> EN: Adds AMD Token Factory (the open-model API of the AMD AI Developer Program / Radeon Cloud) as a built-in provider (40 → 41): ten chat models from the official listing, registered as free within the daily grant; signed catalog v9; the provider matrix PROVIDERS.md is regenerated. Gateway and routing logic are unchanged.

### 新增厂商：AMD Token Factory

- **接入**：OpenAI 兼容端点 `https://developer.amd.com.cn/radeon/api/v1`，密钥 `rc-` 前缀，在 developer.amd.com.cn/radeon/tokenfactory 创建；环境变量 `AMD_API_KEY`，或在密钥页粘贴。
- **登记 10 个对话模型**（窗口取官方清单）：DeepSeek-V4.1-Flash、DeepSeek-V4-Flash、Qwen3.8-27B、Qwen4-35B-A3B、Qwen3.8-Flash-Next、GLM-5.3-Flash、Gemma-4-31B-IT、MiMo-V2.6-Flash、Hy4-flash、MiniCPM-V-4.7-35B-A3B。官方清单共 15 项：另有 3 个输出为 decision 的路由服务（Clef / d3 / d3-flash）和 2 个 1B / 2B 小模型，不登记。
- **免费口径**：每日免费额度、按积分计量、不向用户计费；额度与限速因账号而异，以账号的 Model Usage 为准。依据是 AMD 在 Dify 市场发布的 Token Factory 插件说明——AMD 官方文档需登录，未能直接核对；第三方转述的每日额度数字不登记。
- **模型 id 大小写混排**，请求时须与清单逐字一致（`DeepSeek-V4-Flash`）。请求里的模型名按字面匹配各厂商目录，没有「厂商/模型」写法。

### 需要知道的

- 登记当日（2026-12-14）AMD 的推理网关间歇性不可用：对话请求返回 401「LLMGateway 找不到该令牌」或 502「Model gateway is unavailable」，而同一密钥读取模型清单正常。**对话链路因此尚未完成实测**；AMD 恢复后无需改动，这一家会自动回到候选（网关对 401 的处理是让该厂商冷却 30 分钟，也可在面板里手动清除）。

### 其他

- 签名目录 v9（18 家 95 模型；AMD 条目能力分为 0，即未评级）；内置种子同步。
- PROVIDERS.md 重新生成（此前停留在 9 月的 24 家）。
- 网关与路由逻辑零改动。

## [v0.1.44] - 2026-12-12

桌面壳按 macOS 的交互与设计理念整体重做。侧边栏图标由 14px 的 emoji 换成 18px 的线性图标（与文字同色），去掉「已打开页面」标签栏；状态栏并入顶栏（页面名 · 瞬时消息 · 网关状态胶囊及其菜单）；设置改为「通用 / 网关 / 客户端」双栏；新增「关闭窗口时」选项（收进托盘 / 每次询问 / 直接退出）；客户端接入在应用内完成并写明结果；网关令牌默认打码；托盘左键真正成为开关。修复：静默自启后看不见的窗口占着键盘、托盘菜单会自己关掉、壳页面收不到原生层的事件。
> EN: The desktop shell is redesigned around macOS interaction and design principles. Sidebar emoji (14px) give way to 18px line icons in the text colour, and the open-pages tab strip is gone; the status bar moves into a toolbar (page name · transient messages · gateway status pill and menu); Settings becomes a two-pane General / Gateway / Clients layout; a new "when closing the window" option (tuck into tray / ask every time / quit); client connect runs inside the app and reports what it wrote; the gateway token is masked by default; tray left-click is now a true toggle. Fixes: after a silent launch an invisible window owned the keyboard, the tray menu closed itself, and the shell never received native events.

### 导航与视觉

- **线性图标**：侧边栏的页面图标由 emoji（14px，各平台字形不一、颜色发灰）换成 Lucide 线性图标，18px、`stroke: currentColor`——对比度与文字完全一致（「设置的齿轮又小又灰」）。当前页用强调色实底标出，侧栏可收起（`Ctrl+B`）。
- **去掉标签栏**：页面是固定的八个，不需要「已打开页面」这层。省下的整行高度还给内容区。
- **顶栏取代状态栏**：页面名在左；保存 / 复制 / 接入一类的结果以瞬时消息出现在中间（成功 4 秒、错误 12 秒后清除，读屏可闻）；更新提示芯片与网关状态胶囊在右，胶囊点开是菜单：停止网关 / 重新加载页面 / 复制网关地址 / 网关设置…。
- **与仪表盘同一套设计令牌**：背景、面板、文字、强调色取自嵌入页面使用的同一组值，壳与仪表盘之间不再有「两个应用拼在一起」的色差；字体、圆角、间距统一。
- 嵌入页自己的大标题在壳内隐藏（顶栏已有页面名），内容区从第一行有效信息开始。

### 设置

- **通用**：开机自启开关；**关闭窗口时**：收进托盘（推荐）/ 每次询问 / 直接退出；界面语言；快捷键一览。
- **网关**：地址、ofd 可执行文件、配置文件；网关令牌默认打码（眼睛按钮临时显示，「从 ofd 读取」回填）；「管理密钥」直达厂商密钥页。
- **客户端**：选 CLI →「接入」/「撤销接入」。此前会弹一个控制台窗口，成没成功得自己去那扇窗里找；现在在应用内执行，并写明改了哪个文件、原文件备份在哪。输出中的网关令牌一律打码。

### 窗口与托盘

- **关闭窗口时可选**（设置 → 通用）：收进托盘（默认，与此前一致）/ 每次询问（「关闭 OmniFusion？」→ 收进托盘 | 退出）/ 直接退出。
- **托盘左键是开关**：窗口在前台时再点一下收起，否则唤起。点托盘图标的那一瞬任务栏会先成为系统前台，v0.1.43 的判断在这里恒为「不在前台」，所以「再点收起」实际从未生效；现以「刚失去前台」为准。
- 静默自启（`--tray`）收尾更干净：启动瞬间把系统前台还给用户原来的窗口（此前看不见的主窗口占着前台，登录后的头几次按键被吞）；不在隐藏状态下创建仪表盘子页面；点托盘唤起时直接以可见状态创建，页面完整渲染、壳保持响应。
- 启动后 5 秒内手动关进托盘的窗口，不会再被启动兜底逻辑弹回来。
- 托盘图标在 Windows 11 上常驻任务栏（不折进「隐藏的图标」）；悬停提示写明当前状态和左键 / 右键各做什么。

### 稳定性（WebView2 子页面）

- 壳页面监听原生事件所需的权限自 v0.1.1 起就是空的：`event.listen` 被拒而错误被吞，原生层发给壳的事件（收起 / 唤起 / 托盘菜单动作 / 关闭询问）一条都没送到过。补上仅限壳页面的只读事件权限；事件也只投递给壳页面。
- 仪表盘子页面刚重新显示后的 12 秒内不再给它调焦点：实测这段时间内 MoveFocus 会让整条 IPC 永久失效，或让主线程停顿数秒。
- 窗口收起后不再对子页面做任何焦点 / 布局操作：MoveFocus 会把看不见的主窗口激活成系统前台——用户正开着的托盘菜单会被关掉，别的窗口会失去键盘。
- 窗口失去前台时不再反过来给子页面抢焦点。

### 其他

- 快捷键（焦点在壳页面时）：`Ctrl+B` 收起 / 展开侧栏、`Ctrl+,` 打开设置、`Ctrl+1…8` 切换页面、`Ctrl+Q` 退出。
- 检查更新：启动时一次，之后每 30 分钟一次；有新版本时顶栏出现芯片；关于页可手动检查、一键复制版本信息。
- 停止网关：本应用启动的实例先确认；外部启动的实例只说明、不询问。
- 安装包随附 NOTICE（第三方许可声明，含界面图标库 Lucide 的许可原文）。
- 网关与路由本版零改动（仅嵌入页在壳内隐藏重复标题、对话页欢迎语末行孤字收进行里）。

### 审计后明确不做（记录原因）

- 自绘标题栏：系统菜单、Snap 贴靠、`Win+方向键` 都挂在原生窗口框架上；自绘要在 WebView2 子窗口叠加之上重做拖拽区，回归面大而收益只在观感。
- 浅色主题、Mica / 云母材质：维持不做（原因同 v0.1.43）。

## [v0.1.43] - 2026-12-12

桌面壳交互按 macOS 范式重做：托盘左键直达（点图标即开/收窗口）、最小化也收进托盘、开机自启（登录后静默驻留）；托盘菜单分组并新增「关于」与「开机自启」勾选；设置页新增「通用」分区。修复用户报告的三连问题：装完不自启、最小化不进托盘、点托盘唤不出窗口。
> EN: Desktop shell reworked around macOS interaction paradigms: tray left-click opens/hides the window directly, minimizing also tucks it into the tray, launch-at-login (silent, tray-only) is on by default; the tray menu is grouped with About and Launch-at-Login checkboxes, and Settings gains a General section. Fixes the reported trio: no autostart after install, minimize not going to the tray, and clicking the tray not restoring the window.

### 窗口生命周期（macOS 菜单栏应用范式）

- **托盘左键直达**：左键点图标即唤起主窗口（隐藏/最小化/失焦态都带到最前并聚焦），再点一下收起；完整菜单移到右键。此前左键弹菜单、窗口唤不回——「点托盘没反应」的根因。
- **最小化 = 收进托盘**：任务栏的最小化在 ≤500ms 内转为隐藏（与关闭同待遇），窗口不再滞留任务栏；托盘左键唤回。
- **关闭 = 收进托盘**（既有行为保持），退出走托盘菜单。
- **二次启动唤起**（既有单实例行为保持）：手动再开一个实例会把已隐藏的主窗口带到最前。

### 开机自启（Login Items 理念）

- 默认开启：登录 Windows 后自动在后台启动（含网关），**静默驻留托盘不出窗口、不抢焦点**（Run 键带 `--tray`）；手动启动照常开窗。
- 两处开关同步：托盘菜单「开机自启」勾选项 + 设置 → 通用。Run 键由应用在每次启动时自愈重写（改名/挪目录后自动指向新路径），用户手动删除也会被恢复，除非先在开关里关掉。
- 注册表写入走 HKCU（`…\CurrentVersion\Run\OmniFusion Desktop`），无需管理员权限。

### 托盘菜单与设置

- 托盘菜单按 macOS 惯例分组（分隔线）：显示主窗口 / 打开对话 ｜ 启动·停止网关 ｜ 开机自启（勾选）/ 检查更新 / 关于 OmniFusion ｜ 退出。
- 设置页新增「通用」分区：开机自启勾选 + 说明；与托盘勾选实时同步（唯一真相是 settings.json）。

### 其他（同一次 HIG 审计）

- `color-scheme: dark`：原生控件与滚动条跟随深色主题（此前深底上悬着浅灰滚动条）。
- `Ctrl+1…9` 切换标签（浏览器约定；9=最后一个）。
- 网关与路由本版零改动。

### 审计后明确不做（记录原因）

- 浅色主题：设计锚定 GitHub Dark（v0.1.40 审计通过的对比度体系），浅色是后续独立视觉工程，不在交互修复里夹带。
- Mica/云母材质：主内容区是原生子 webview 叠加，材质与多层合成有回归风险，评估后再议。

## [v0.1.42] - 2026-12-07

每周免费厂商扫描 #9：新增 Gonka Broker 与 Requesty 两家免费层厂商（38 → 40）；Kilo 免费池、LLM7 turbo 档、NVIDIA 与 OpenRouter 条目按 2026-12-07 实测轮换；签名目录 v8。
> EN: Weekly free-provider scan #9: adds Gonka Broker and Requesty as free-tier providers (38 → 40); rotates the Kilo free pool, LLM7 turbo lane, and NVIDIA/OpenRouter entries from live listings and real probes on 2026-12-07 — signed catalog v8.

### 新增厂商（免费层均有官方证据）

- **Gonka Broker**（`proxy.gonkabroker.com/v1`，OpenAI/Anthropic 双兼容）：官方 free-llm-api 页实锤——每自然月 1 日重置"至少 1M tokens"任意模型额度（按最贵模型折算，便宜模型更多），无需信用卡（充值才绑卡），邮箱/Google 注册。官方 `/v1/models` 公开自带定价，登记三个对话模型（MiniMax-M2.7、DeepSeek-V4-Flash-0731、GLM-5.3-Flash，$0.10-0.12/1M，额度内 $0）。
- **Requesty**（`router.requesty.ai/v1`，聚合路由面）：官方首页实锤免费层免费模型 200 请求/天；官方 `/v1/models` 公开列出 799 个模型，其中 input/output 双 0 价 4 个（nemotron-3.5-lightning / 3-ultra / 3-nano-omni、gemma-4-31b-it）。0 价模型仍需注册 key，登记为聚合面（429 收敛到模型）。

### 在册厂商轮换（2026-12-07 实测）

- **Kilo 免费池**（9 个，全部逐模型实测）：`reflection/beam-free` 已从清单消失（beam-1.0-501b 转付费）删掉；`flint-v1.0:free` 升版为 `flint-v1.1:free`（200）；`super-vl:free` 本轮探测 200 转正式免费车道。`scaledown/toolcall:free` 存在且免密但普通对话请求回 400（专用工具模型），不登记。
- **LLM7 turbo 档**：`codestral-latest` 已 400 unavailable 删掉；新增 `gemma4:31b`（匿名 200 实测）与 `mistral-Nemo-Instruct-2407`（探测回 429 "free token allowance reached"，证明在匿名免费车道）；`gpt-oss:20b` 匿名 200 复验通过。
- **NVIDIA NIM**：新增 `z-ai/glm-5.3-flash`（经生产网关实测 200，4.0s）；`moonshotai/kimi-k3.1-pro` 仍 503 upstream_5xx（列在清单但不真正提供服务），继续不登记。
- **OpenRouter**：`ling-3.2-flash:free` 与 `ernie-5.5-flash-preview:free` 离开免费清单（转付费）；`flint-v1.0:free` 轮换为 `flint-v1.1:free`；`openrouter/free` 健在（0/0）。

### 目录

- 签名目录 v8：17 厂商 85 模型（v7 为 15/81），新增 gonka、requesty 两个来源；内置种子同步 v8。未触及的厂商块与 v7 逐字节一致。

### 本轮不收录（红线：证据不足或模型 id 无法核实）

- **AxForge**：官方定价页确认每 30 天循环 3M 免费 tokens（过卡检不扣款），但 `/v1/models` 需 key、文档站不可达，精确模型 id 无法核实——进观察名单。
- **Inpherio**：官方确认免费层（100 次/天、邮箱验证、免卡、OpenAI 兼容，175 模型），但免费模型以 "Free*" 徽标展示在 JS 渲染的市集页，静态抓取拿不到可登记的精确免费模型清单——进观察名单。
- **Runcrate**：官网定价页无免费层表述（"GLM 5.3 Free" 仅为模型名），仅第三方清单单方声称——不加。
- **Cline**：免费模型仅限其 IDE 内使用，不对外开放 API——不适用。

## [v0.1.41] - 2026-11-26

修复"应用用不了"的一组路由缺陷：一个模型出问题不再拖死整家厂商，目录里已下线的模型不再被反复重试，免费安全网改用上游实时清单；并按实测刷新签名目录（v7）与五家厂商的登记。
> EN: Fixes the routing defects behind "the app stopped working": one bad model no longer isolates a whole provider, retired catalog entries are no longer retried on every request, the free safety net follows live upstream listings — plus a re-verified signed catalog (v7) and registry refresh.

### 修复（路由与隔离）

- **一个模型的 401/配额/限流不再冷却整家厂商**。此前免密网关（Kilo）上转收费的旧模型回 401，会把整个免费池隔离 30 分钟；Agnes 的付费模型回 403「配额不足」被当成密钥失效，同家好用的免费模型也跟着直接 502；OpenRouter 上单个免费模型 429 会冷却整家。现在：免密实例的 401/403、聚合面（OpenRouter、NVIDIA NIM、Kilo——注册表新增 `aggregator` 标记）的 429、以及带配额关键词的 403，都只锁定那个模型。带 key 实例的 401 仍是凭据失效，照旧整家冷却。
- **已下线的模型不再每个请求都被重试**。404/410 归为新类别「模型已下线」，锁定该模型 10 分钟（此前属于"不惩罚"的请求错误：NVIDIA 一个已 410 的模型一天被重试了 27 次）。
- **选模只认此刻能服务的清单**。`@quality` 的自动选模、`@cheap` 的最低价选模、免费安全网都只在 live 目录快照里挑（无快照才回落静态声明），不再把注册表静态清单与 live 取并集——并集让早已下线的旧条目永远"在列"。同分按 id 取小，同一份目录每次选出同一个模型。
- **免费安全网跟上免费池轮换**。上游清单自带的免费标记（`isFree:true`、OpenRouter 式零定价）现在随每次目录同步进入目录，安全网不再依赖发版才更新；正被模型级隔离的免费模型不占每家 3 个的名额。
- **连不上的主机更快熔断**。连续两次建连失败（拨号超时/拒绝/DNS 失败）即熔断并沿用指数退避；此前要凑满窗口阈值，用户得连续多个请求各挂满一次拨号预算。
- **换 key 即清隔离**。在密钥页更新某家密钥后清掉该家的隔离态——隔离态持久化在 SQLite，不清的话"修好 key → 重启"之后仍要空等旧冷却到期。
- **LLM7 目录解码容错**。LLM7 把 `context_window` 从数字改成对象后，该家目录连续多周停在旧快照；现在一个厂商的字段漂移不会再打掉整份清单。
- **远端旧目录不再覆盖新种子**。应用内置的目录种子若比分发面上的版本新，不再被拉回来的旧版整体覆盖（此前只防了本地存储的回放）。

### 目录与登记（2026-11-26 实测）

- 签名目录 v7：OpenRouter 与 NVIDIA 的条目全部按 live 清单加真实请求探测重做（NVIDIA 原先登记的 4 个模型已全部下架）；新增 Kilo、Agnes、LLM7 三个来源；移除已不存在的方舟与 MiMo 条目。内置种子同步到 v7——此前种子停在 v3，后三个版本发布时都没有同步。
- 注册表：Kilo 免费清单换血（9 个实测可用）；NVIDIA 换成 7 个实测可用的对话模型；Agnes 改为 `agnes-2.5-flash` / `agnes-3.0-flash`；**LLM7 去免费化**——官方 /models 的 84 个模型全部标价 > 0，仅 turbo 档（`gpt-oss:20b`、`codestral-latest`）匿名可调，pro 档匿名 401；MiMo 对话模型更新为 V2.6 系；方舟锚点更新为 seed-2.1 系。
- 能力分：沿用 v6 对同一模型或其前代（ling-3.0 → 3.2、lfm-2.5 → 3）的评级，新系列记为未评级（0），不凭空打分。

### 可诊断性

- 全部候选失败时，错误信息逐家列出真实失败（厂商/模型、HTTP 状态、类别与一句提示，如"检查密钥""配额或余额已耗尽"），不再只回"最后一家 skipped (cooldown)"；一个上游都没打、全是隔离跳过时点名谁被隔离、到什么时候。信息只含厂商名、模型 id、状态码与固定提示，不带任何上游响应体。

### 工程说明

- 新增 19 个测试覆盖上述规则（隔离粒度、建连失败熔断、目录选模、免费池、失败摘要、换 key 清隔离、清单解码）。隔离测试网关端到端验证：`@quality` 非流式/流式/Anthropic 协议全部 200，由 Kilo 免费池接住；LLM7 pro 模型 401 后只锁该模型，同家其他模型照常可用。

## [v0.1.40] - 2026-11-24

前端现代化升级（modern-web-guidance 技能全面审计）：无障碍、键盘操作、性能与安全头一次补齐，并修掉四个审计中实测坐实的缺陷。
> EN: Frontend modernization guided by modern-web-guidance: accessibility, keyboard operation, performance and security headers in one pass — plus four defects confirmed by measurement during the audit.

### 修复（审计中实测坐实）

- **密钥页：输入的密钥 5 秒内被清空**。粘贴/输入密钥后只要没在下一次轮询前点「添加」，输入框内容就消失（"保留编辑中的行"是靠把旧行序列化再解析实现的，输入框的当前值不在序列化结果里）。现在被保留的行沿用同一个 DOM 节点，只挪位置不重建——输入内容与焦点都保住。
- **开启「减少动效」时四个页面空白**。Windows 关闭动画效果（或远程桌面会话）下，提供商/密钥/用量/弹性四页一行数据都不渲染（`TypeError: OFD.motion.vendorName is not a function`）。厂商双语名是数据不是动效，现在任何降级路径下都在位。
- **用量条每 5 秒重长一遍**。去重按 DOM 节点记，而轮询每次都重建整张表，去重从未生效。改为按表格去重：只在首帧生长一次；生长动画改走 `scaleX`（合成器属性），不再每帧触发布局。
- **对话页：输入法组合态回车误发**。中文/日文/韩文输入法按回车选候选词时，半截消息会被直接发出去。发送框与管家提问的「其他」输入框都加了组合态判断（含 Safari 事件顺序问题的 `keyCode 229` 兜底）。

### 无障碍与键盘

- 十个页面面的 axe-core 违规从 281 个节点降到 0：页面地标（`<main>`、`<nav>`、`<footer>`、`<h1>`）、跳到主要内容链接、表头 `scope`、表格可访问名称、装饰性图标对读屏隐藏。
- 此前没有可访问名称的控件补齐：密钥页 38 行输入框与按钮（每行带厂商名）、会话下拉、页签关闭键、语言菜单、图标按钮。
- 键盘焦点不再被轮询冲掉：提供商页展开的详情行、密钥页正在编辑的行、桌面壳刚激活的侧栏项与页签，焦点都留在原处（仅对键盘焦点生效，鼠标操作行为不变）。
- 桌面壳页签改为「切换键 + 关闭键」两个真按钮：关闭键进了 Tab 序，键盘可以关页签；设置页内页签按 ARIA tabs 实现（方向键切换，原生 `focusgroup` 优先，无原生支持时回退）。
- 状态与错误改为读屏播报区（`role="status"`），同一条错误不重复播报；对话页只在回合完成/失败/待批准/待回答时播报一句。
- 对话输入框补 `<label>`；对比度：弹性页红/黄底徽标、对话页次级文字、壳的小号说明文字均调到 4.5:1 以上；焦点环改用 `outline`（高对比度模式下不再消失）；选中态不再只靠颜色；动效尊重 `prefers-reduced-motion`。

### 性能与安全

- 六个仪表盘页的 GSAP 与动效脚本各加载了两次（入场动画跑两遍），改为 `defer` 加载一次；流式回复的 DOM 写入合并到动画帧（每帧最多一次，不再每个分片强制布局一次）；轮询只在页面可见时进行，后台刷新请求走低优先级。
- 网关侧为浏览器页面补上安全响应头：`X-Content-Type-Options: nosniff`、`Referrer-Policy: no-referrer`（页面地址里带网关令牌）、`Permissions-Policy`，以及基于内联脚本哈希的 Content Security Policy（没有 `'unsafe-inline'`/`'unsafe-eval'`——转义遗漏注入的内联事件处理器会被浏览器直接拒绝；实测拦截生效，页面自身零违规）。哈希在写出响应时从内嵌页面现算；脚本哈希按 HTML 预处理口径归一行尾（否则 Windows 构建上整页脚本会被拦）。
- 逃生通道：环境变量 `OFD_DASHBOARD_CSP=report-only`（只报告不拦截）/ `off`（关闭）——浏览器扩展向页面注入内联脚本被拦时可降级，不必回滚版本。
- 安装包移除一个无人引用的脚本文件（`apps/desktop/ui/assets/motion.js`）。

### 变更

- 提供商页「模型数」从伪装成链接的 `<a href="#">` 改为真正的 `<button>`（带 `aria-expanded`）；密钥页此前无响应的「更新」按钮现在把焦点交给同行的密钥框；`</head>` 重复闭合标签清理；废弃的 `word-break: break-word` 改为标准的 `overflow-wrap: anywhere`；对话页视口高度改用 `dvh`。

### 工程说明

- 本地全量门禁首轮大面积红为 Windows 临时端口池耗尽环境态；排干后隔离重跑暴露一个被淹没的真实失败（`TestDashboardPagesEmbedGuard` 按源码原文断言，已改为结构不变式），修正后 11 个重载包全绿。

## [v0.1.39] - 2026-11-23

每周免费厂商扫描 #8：在册厂商新模型牌价登记——qwen4-max（Qwen4 正式版 2026-11-15 发布）。
> EN: Weekly scan #8: register verified list pricing for qwen4-max (Qwen4 official release, 2026-11-15) on an in-registry provider.

### 变更

- **qwen4-max 牌价登记**：Qwen4 正式版于 2026-11-15 发布（千问平台/百炼同步上线）。按官方百炼价格文档核对，qwen4-max 北京地域牌价 **$1.413 输入 / $4.24 输出 per 1M tokens**（USD 口径），登记进 qwen.yaml——cheap 真成本路由与 CostLedger 费用估算从此覆盖该模型。首发 Token Plan 5 折/新用户叠加 1 折为条件促销，按纪律不登记（只登记稳定牌价）；registry_test 新增价格契约断言（1.413/4.24）。
- 扫描侧其余裁定：Kimi/Moonshot API 维持无免费层判定（官方 $1 起充按量制；英文检索把免费聊天助手与 API 混为一谈的"Kimi 免费层"说法不实）；百炼无新永久免费模型（qwen4-max/qwen-flash 免费额度均为 90 天限时、且限新加坡地域）；无新免费厂商（新面孔仍是中转站与目录站）；无值得登记的深度优惠（DeepSeek V4.1 Flash 90% off 为聚合渠道价）。

### 工程说明

- 本地全量门禁首跑 148 红=Windows 临时端口池耗尽环境态（140 处套接字签名；排干后隔离重跑全绿）；Linux CI 权威门禁复核。

## [v0.1.38] - 2026-11-09

每周免费厂商扫描 #6：注册表真实性维护（第二笔去免费化）——HuggingFace 免费月度额度已取消。
> EN: Weekly scan #6: registry truth maintenance (second de-free) — HuggingFace no longer includes monthly free credits.

### 变更

- **HuggingFace 去免费化**：官方定价页实锤 Included Monthly Credits 表——**Free Users = None**（原文"Free users can use Inference Providers by purchasing credits, or by upgrading to PRO"；PRO/Team 为 $2/月）。此前第三方源流传的"免费层 $0.10/月"不实。注册表动作：huggingface.yaml 的免费层注记改为"无免费月度额度（PRO $2/月）"；feed v6 将 4 款模型（DeepSeek-V3 / gemma-2-9b-it / llama-3.1-8b-instruct / Qwen2.5-7B-Instruct）撤下 0/0 免费价并重签。效果：HF 退出免费安全网与免费池；BYOK 按量付费（厂商牌价无加价）与 @quality 能力排序不受影响。
- 扫描侧裁定不入册：AIHubMix / 快米兔 / DMXAPI / RelayAI / OpenLLM Shop 等均为中转聚合站（连续六周同类排除）；讯飞星火 X2.6"10 亿 Token 免费领"为限时领取活动（在册厂商 Spark Lite 永久免费注记不变）。

### 工程说明

- 本地全量门禁首跑 121 红=Windows 临时端口池耗尽环境态（113 处套接字签名；排干后 11 包隔离全绿）；Linux CI 权威门禁复核。

## [v0.1.37] - 2026-11-02

每周免费厂商扫描 #5：注册表真实性维护——Cerebras 免费层政策变更纠偏（2026 年 10 月起绑卡试用制）。
> EN: Weekly scan #5: registry truth maintenance — Cerebras discontinued its permanent free tier (now a card-required $5/30-day trial).

### 变更

- **Cerebras 去免费化**：官方 inference-docs 实锤——新账号须添加验证支付方式后获 $5 试用额度（30 天有效不续），官方原文明确"Cerebras doesn't currently offer a no-cost tier that renews automatically"；试用内限额 1M TPD / 30K TPM / 5 RPM（与原登记一致）。注册表动作：cerebras.yaml 的"无卡永久免费"注记作废改为试用制说明，三款模型（gpt-oss-120b / zai-glm-4.7 / gemma-4-31b）撤下 0/0 免费价声明（BYOK 按量付费不受影响，费率未核实按惯例不登记）；feed v5 同步去价并重签（Ed25519，pubkey 不变）。效果：Cerebras 退出免费安全网与免费池排序（不给免费语义掺假），配额/探测/付费路由面不变。
- 扫描侧另两笔裁定不入册：七牛云（官方页明示 Conatus Free 为"限时免费活动"，2026-10-24 至 11-30，活动制非永久免费层）；GitHub Models 在 mnfst 清单中仍被收录=聚合清单滞后实证（上周已按官方 changelog 移除）。

### 工程说明

- 本地全量门禁首跑 136 红=Windows 临时端口池耗尽环境态（121 处套接字耗尽签名、15349 个 TIME_WAIT；排干后 11 包隔离全绿）；Linux CI 权威门禁复核。

## [v0.1.36] - 2026-10-26

每周免费厂商扫描 #4 首次产出真实注册表变更：一减一增，免费池保持 38 家。
> EN: Weekly free-provider scan #4 yields the first real registry change: one out, one in, free pool stays at 38.

### 变更

- **移除 github-models**：GitHub 官方 changelog 实锤 GitHub Models 已于 2026-07-30 全面停运（playground/模型目录/inference API/BYOK 全下线，存量客户同样停止，端点返 410，官方指路 Azure Foundry 迁移）。注册表内该条目的"新家"注释系当时误判，维持死条目会在失败链里白烧尝试位。引用面干净（仅 YAML 与 registry_test）。
- **新增 vercel（Vercel AI Gateway）**：OpenAI 兼容聚合网关（`https://ai-gateway.vercel.sh/v1`，Bearer 认证，模型 id 为 vendor/model 形与 openrouter 同构）。免费层官方 FAQ 明确"按月发放的长期额度、非过期试用"；证据链=官方 pricing/rate-limits/FAQ/api-keys 四页 + 公开目录 `GET /v1/models?freeTier=true` 实查。登记两款目录内 0 价免费模型（reflection/beam-free、nvidia/nemotron-3.5-lightning-free）。注意项：启用免费额度前账号需绑定支付方式（403 customer_verification_required），免费层为模型子集 + 按模型限速。
- registry_test expectedIDs 同步换血（-github-models +vercel，字典序 together/vercel/xai）；provider 文件数与 statuscmd 计数维持 38 不变。

### 工程说明

- 本地全量门禁首跑大面积红=Windows 临时端口池耗尽环境态（15252 个 TIME_WAIT；排干后 routing/server/agent/compression/sdk 五包隔离全绿，registry/provider/config 直绿）；Linux CI 权威门禁复核。

## [v0.1.35] - 2026-10-23

免费安全网多模型冗余（用户报障"等很久最终失败"的最后一环）：单模型网的瞬时击穿修复。
> EN: Multi-model redundancy for the free safety net: single-model net no longer punches through on transient blips.

### 修复

- **安全网单模型击穿**：v0.1.34 后生产实测仍偶发 502——取证发现安全网每家只挂**一个**免费模型（kilo-auto/free 聚合入口），该入口瞬时抖动（500/429，随机路由到坏目标）时网内无备选，链一路穿到净尾的 zhipu（密钥失效冷却）→ 失败。修复=freeSafetyNet 每家取最多 3 个登记免费模型（Catalog 新增 FreeModels：0/0 且在列、id 排序确定性）——kilo-auto/free 抖动时同家 alpha/beta 免费模型接住；单测实证：入口 500 → 第二免费模型应答；
- 顺带修复 v0.1.34 引入的流式解析错误路径 nil 接口 panic（CI 抓到：ParseStream 出错时 events 可为 nil，Close 前必须判空）。

### 工程说明

- 本地并行假红均为 Windows 临时端口池耗尽环境态（49152+ dial 拒绝，单测隔离全过）；Linux CI 权威门禁绿。

## [v0.1.34] - 2026-10-23

失败链预算制（用户报障"对话等了很久最终失败"的延迟根治）：单次尝试 20s 帽 + 链预算 30s 直跳免费车道。
> EN: Failover-chain budgets (fixes the user-reported "waited forever, then failed"): 20s per-attempt cap + 30s chain budget that jumps straight to the free lane.

### 修复

- **大面积劣化时逐候选串行重试把超时烧满**：v0.1.33 的免费安全网保证最终有人应答，但 13 家死厂商逐个尝试时——非流每家最多吃满 header 超时（120s）、**流式更恶毒：死连接静默体的首 chunk 等待事实上可达 300s 流超时**——用户端体验就是"等了很久最终失败/最终成功但几分钟已过"。修复=两条预算线（仅链含免费安全网候选时生效，普通请求行为零变化）：① 单次尝试帽 20s（非流：ctx 截止掐断 body 等待；流式：watchdog 定时器罩住"连接→解析嗅探→首 chunk"整窗，**首 chunk 落地即停表，长思考流不受影响**）；② 链累计 30s 后，余下非安全网候选直接跳过（SkipReason=chain_budget 留回放证据），立即落到免费车道——最坏等待从"分钟级"压到"约 30 秒级"；
- 单测实证：四家静默死上游（旧行为每家烧满超时）→ 预算制下 **1.2 秒**内跳到免费池应答；流式静默 0.4 秒掐断换家；无安全网候选的普通请求保持原有超时契约（慢上游 1.2s 正常应答不被误杀）；
- CDP 真实浏览器管家对话复验通过。

### 工程说明

- 预算参数为 var（生产默认 20s/30s），测试可缩短；
- 全量串行门禁 + vet 绿。

## [v0.1.33] - 2026-10-23

免费安全网（用户报障修复："和 AI 管家聊天都聊不了了"）：裸 @quality/@premium 候选追加免密免费池兜底。
> EN: Free-pool safety net (fixes the user-reported "butler chat stopped working"): bare @quality/@premium now append the keyless free pool as last-resort lane.

### 修复

- **管家/@quality 在免费层大面积劣化时 502**：实测当晚 zhipu/groq 密钥失效冷却、deepseek/siliconflow 配额耗尽——`@quality` 只从"有能力分的 feed 厂商"选候选，**免密免费池（kilo 15 个可用模型）不在候选集**，全灭直接 502，管家不可用（与 9 月 uniTerm 事故同款病灶）。修复=freeSafetyNet：裸 `@quality`/`@premium` 的候选序列尾部追加"登记免费价（0/0）的已实例化 provider 取其免费模型"（kilo-auto/free 一类自路由入口），按 (provider, model) 去重——能力/付费车道全灭时免费池接住，兑现"免费池永远是安全网"；无能力数据但有免费池时也不再报错（此前直接 400 提示挑模型）。`@cheap` 候选本含登记免费价模型，无需变更；
- 验证升级：**CDP 真实浏览器驱动管家页对话**（默认 @quality 发送→免费池应答"收到"——v0.1.32 缺失的那课补上）+ 劣化全灭端到端单测（dead 家 401→kilo 接住）+ 去重/有偿家不入网单测。

### 工程说明

- 全量串行门禁 + vet 绿；@cheap/@premium 裸指令、探测双端点、thinking、usage 成本面在本轮全部复验通过。

## [v0.1.32] - 2026-10-22

dsh 借鉴收官轮：模型可用性探测（providers 页"哪个模型现在真的能用"）+ @premium 提示补齐。
> EN: dsh-borrowing finale: model availability probing on the providers page + @premium hints surfaced.

### 新增

- **模型可用性探测**：providers 页展开行的「探测可用性」按钮——每模型发一条极小真实请求（max_tokens 16 的 "ping"，约 20 tokens），按保守纪律判五态：**只有"网关明确点名该模型不可路由"（404/400/422 + unavailable/not supported/no such model 等措辞）才判 ✗ 不可用**；429=⚠ 限流；5xx/401/403/超时/传输=? 不定罪（反代的 "Service Unavailable" 不是模型判词）；✓=真实可用（含延迟）。并发 3、单探测 20s、整轮 90s 预算、单轮帽 40 模型；结论时点性内存态（重启即弃）；**master-only**（探测花真实额度）。真机验证：kilo 免费池 17 模型 → 15✓/1✗/1⚠（免费池确实有死模型——这正是本功能要暴露的事实）；
- **@premium 提示补齐**：管家万能配方（中英）与 get_access_info 的模型别名清单加入 @premium（付费优先、免费兜底）。

### 工程说明

- CDP 浏览器级全链路验证（展开→点击探测→徽标渲染→汇总条）；verdict 分类 9 例单测 + 端点 e2e（scoped 403/未知家 400/三态结论）；
- 至此 dsh 借鉴清单全部处置完毕（四移植 + 探测 + 三裁定不移植）。

## [v0.1.31] - 2026-10-22

magpie 借鉴融合轮（yetone/magpie 研究后按用户需求落地"付费选项/付费优先"）：付费优先策略 + 每日预算护栏 + 成本核算。
> EN: magpie-inspired round: premium-first routing strategy + daily budget guard + cost accounting.

### 新增

- **@premium 付费优先策略**（magpie 付费感知思想）：`@premium:模型` 或裸 `@premium`（自动选各家最强模型）——已登记付费价的候选排前（档内按能力分降序：付费的意图是质量），免费池殿后兜底；`X-OmniFusion-Strategy: premium` 头同义。cheap 的镜像三档（免费→未登记→付费升序 ↔ 付费→未登记→免费）；
- **每日预算护栏**（付费优先但不失控）：`budget.daily_usd` 配置日预算——今日成本达到预算时 @premium 整序**自动反转为免费优先**（免费池升为第一档，付费家保留序列尾部作最后手段）；裸 @premium 响应带 `X-OmniFusion-Budget` 头（lane=paid/free + spent/budget）；
- **成本核算**（magpie cost 思想）：CostLedger 按登记定价把每次请求 token 用量折算美元（USD=in×PriceIn/1M+out×PriceOut/1M），日粒度聚合持久化（store meta，重启不丢当日账）；缓存命中不计（上游未发生花费）；非流式响应带 `X-OmniFusion-Cost` 头；**usage 页新增「今日成本（估）」列与顶部汇总**（每 provider + 总量）；
- 成本记账独立于审计开关（预算护栏不随 audit 关闭而失效）。

### 工程说明

- 评估后不移植（magpie 其余面）：订阅账号池/每日暖机（IDE 产品账号薅配额，与前轮 dsh 白嫖渠道同裁定）；60+ agent 配置改写（已有 ofd connect 四家+管家通用接线）；插件 JS 中间件（与单二进制 Go 身份冲突）；
- 测试证据：premium 三态排序（付费优先/预算反转/无源保序）+ 指令解析、账本折算/聚合/重启恢复、usage API 成本字段——全 suite + vet 绿。

## [v0.1.30] - 2026-10-16

全面对比审计轮（dsh-our-free-model 对比收口 + v0.1.29 四项移植的接缝审计）：三协议思考渲染、免密厂商可视化、全端点流心跳、diff 形状感知压缩。
> EN: Full-comparison audit round (dsh comparison closed + seam audit of the four v0.1.29 ports): three-protocol thinking rendering, keyless provider visibility, heartbeats on every streaming endpoint, shape-aware diff compaction.

### 新增

- **三协议思考渲染**：v0.1.29 把 reasoning 透传到 OpenAI 形态，但 Anthropic /v1/messages、Gemini、/v1/responses 三个入站协议的渲染器仍把思考丢弃——现在 Anthropic 客户端看到原生 `thinking` 块（非流前置块+流式 thinking_delta，块序惰性开闭：思考→文本→工具）、Gemini 客户端看到原生 `thought` part；Claude Code 直连本网关时推理模型的思考过程可见（真机 e2e：nemotron/kilo-auto/free 经 /v1/messages 返回 thinking 块+正文）；
- **keys 页免密厂商可视化**：optional_key 厂商（kilo 免费池/llm7/本地 ollama）此前显示「待申请」——现在状态列显示「⚡ 免密可用」、不计入待申请汇总、不再给「去申请」链接（仍可补 key 解锁更多模型）；CDP 浏览器级验证：38 行渲染、kilo 行 ⚡ 免密可用、汇总正确；
- **全端点流心跳**：v0.1.29 只覆盖 chat/messages 两路——/v1/responses、Gemini streamGenerateContent、A2A 流式三路补齐（同一 chunkFeeder 模式，静默期 20s SSE 注释帧）；
- **diff 形状感知压缩**：toolfilter 阶段新增统一 diff 压缩（dsh 头牌过滤器移植）——保文件名+hunk 头+每 hunk 100 行窗口+每文件 +N -M 计数+显式截断标记（模型必须知道被折叠了多少行，否则当作看全了推理）；「替换永不放大」守卫（压缩件不比原文短时整体保留）。

### 工程说明

- 审计确认：压缩管线字段级变更保留 reasoning ✓；reasoning 已关闭后再到的思考增量丢弃（Anthropic 序约束）；
- 测试证据：thinking 三渲染器双语料、diff 压缩保形/计数/不放大、既有流序断言更新（惰性块序）——全 suite + vet 绿。

## [v0.1.29] - 2026-10-13

借鉴移植轮（研读 GitHub Trending #1 项目 dsh-our-free-model 后的四项移植）：开箱即用免密免费池、思考内容透传、流响应体形嗅探、下游流心跳。
> EN: Borrowed-merits round (four ports after studying dsh-our-free-model, GitHub Trending #1): keyless free pool out of the box, reasoning passthrough, stream body-shape sniffing, downstream stream heartbeats.

### 新增

- **Kilo 免费池免密接入（开箱即用）**：Kilo 公共网关对 `isFree:true` 模型完全无鉴权（实测直连生成 cost=0）——注册表条目改为 `optional_key`，**装完网关、一个 key 都不填，就有 15+ 免费模型可直接调用**（kilo-auto/free 自动路由、nemotron-3 全家、ling-3.1-flash、step-5-preview 等）；新增 `models_filter: free` 声明（目录同步只收免费池，付费 id 零泄漏——不过滤会把 374 个必然 401 的付费模型灌进清单）；隐私注记入 YAML 与 UI（免费池 prompt 可能被上游记录，勿发敏感内容）；
- **思考内容（reasoning）透传**：修复推理模型思考内容被网关静默丢弃的缺陷——`reasoning` / `reasoning_content` / `reasoning_text` / `thinking` 四种拼写全捕获（同帧双报去重，取第一个非空），**按上游拼写原样回写**（DeepSeek 客户端继续读 reasoning_content、OpenRouter 客户端继续读 reasoning）；流式 delta、非流式 message、请求侧 assistant 历史三面同构；真机验证 nemotron 推理模型的完整思考过程出现在响应里；
- **流响应体形嗅探**：`stream:true` 请求收到整份 JSON 文档（网关负载下 Content-Type 撒谎、或不支持流式的上游）不再误判为断流——嗅探首字节，`{`/`[` 折叠为单帧 chunk 序列（message/usage 完整），`data:` 走 SSE；渐进式窥探不阻塞短首帧（固定窗口 Peek 会把首 chunk 缓冲卡到取消，实测已修）；
- **下游流心跳**：思考型模型长推理期间上游静默数分钟，30~60s 空闲超时的客户端会掐断连接——网关现在每 20s 下发保活帧（OpenAI 线路 `: omnifusion-keepalive` SSE 注释、Anthropic `/v1/messages` 线路官方 `event: ping`），数据帧与终态语义不受影响。

### 工程说明

- 评估后不移植：dsh 的 Zen 匿名车道（`Bearer public`）需伪装 opencode 客户端 UA + 伪造工具四件套过反滥用门（诚实 UA 实测裸 400）——不绕别家产品的客户端身份门；13 家白嫖账号渠道/合购通道与 BYOK 定位冲突；应用内热升级已有 NSIS 覆盖；
- 测试证据：reasoning 四拼写去重回写、FreeOnly 过滤（nil/true/false 三态）、JSON 折叠三例、两线路心跳集成（静默期保活帧+数据帧完整）、A2A 取消流回归——全 suite + vet 绿。

## [v0.1.28] - 2026-10-01

提供商管理体验轮（用户需求）：模型逐个启停 + 轮询页编辑现场保留。
> EN: Provider-management UX round (user requests): per-model switches + edit-in-progress preservation on polling pages.

### 新增

- **模型逐个启停**：提供商页「模型数」可点击展开——每个模型一个勾选框，取消=路由不再使用，保存立即生效、重启保留（meta 表持久化；Router.Gate 实时过滤，全禁用回落未过滤的保守语义）；
- **轮询页编辑现场保留**：5 秒自动刷新不再冲掉编辑中的现场（密钥页输入框/反馈、提供商页展开详情行同款 bug 家族）——重建前摘下 DOM、重建后原样插回；
- **新端点** `GET/POST /dashboard/api/provider/models(|/set)`：目录快照+禁用标记读取；写入仅限 master token（tokenFromRequest + tokenEqual）。

### 工程说明

- CDP 真实浏览器全链路验证（135 模型展开→取消勾选→保存反馈→API 确认）；全 suite + vet 绿。

## [v0.1.27] - 2026-09-30

密钥页行内保存修复。
> EN: Keys-page inline-save fix.

### 修复

- **行内「添加/更新密钥」点击无反应**：v0.1.26 引入的页面脚本作用域错误（点击即抛异常）修复；CDP 真实浏览器端到端验证：粘贴 → 保存 → 状态翻转「已添加」。

## [v0.1.26] - 2026-10-01

密钥管理体验轮（用户两点需求）：keys 页行内添加/更新密钥 + 设置-密钥下拉动态化（38 家自动跟上）。
> EN: Key-management UX round (two user requests): inline add/update on the keys page + dynamic provider list in shell settings (38 providers, auto-follows the registry).

### 新增

- **keys 页行内密钥录入**：每行自带「粘贴框 + 添加密钥」按钮——待申请行=「去申请↗ + 添加」；已添加行=「更新」（同框回车提交）。保存后状态列立即翻转「✓ 已添加 — 重启网关后生效」，不再进设置逐个选厂商；
- **设置-密钥下拉动态化**：修复硬编码 24 家旧清单（新 14 家在密钥菜单可见、在设置里看不到的缺陷）——现在从网关 keys API 拉取注册表正本（38 家），今后每周扫描新增厂商自动出现在设置里；网关未起时回落静态骨架；
- **新控制面端点** `POST /dashboard/api/keys/set`：**仅限 master token**（scoped token 403——写厂商密钥是高权限操作）；AES-256-GCM 加密入 connections 表（与 `ofd key add` 同一路径）；密钥明文不落日志、不回显；未知 provider/空 key 400。

### 工程说明

- Rust 壳新增 `keys_meta` 代理命令（复用 check_updates 的 key 现取模式，绕 CORS）；契约测试覆盖 403/400/200+密文往返；全 suite + vet 绿。

## [v0.1.25] - 2026-09-30

免费供给侧大扩容：内置注册表 24→38 家（+14 家有真实免费层的新厂商，含用户点名核实的 agnes-ai）；每周全网扫描自动化上线。
> EN: Free-tier supply expansion: built-in registry 24 -> 38 providers (+14 verified new free-tier vendors, including user-requested agnes-ai); weekly web scan automation added.

### 新增

- **14 家新厂商**（全部 OpenAI 兼容端点、带官方申请页、免费层有据可查——来源为每日核验的公开清单）：
  - **Agnes AI**（用户点名）：agnes-2.0-flash 免费不限量、256K 上下文、30 RPM；
  - **OpenCode Zen**：30+ 免费模型（-free 后缀），含 1M 上下文；
  - **LLM7.io**：20+ 免费模型，**匿名可用**（optional_key，无 key 也能路由）；
  - **Kilo Code**：15 个 :free 模型（200 请求/小时）；
  - **GitHub Models（复活）**：旧端点 2026-07-30 退役后迁至 models.github.ai，16 个免费模型；
  - **OVHcloud AI Endpoints**：14 个免费模型（欧洲节点）；
  - **AionLabs / glhf.chat / AI21 / Nscale / Nebius / xAI Grok / Ollama Cloud / 阿里 Model Studio 国际版（qwen-intl）**；
- **每周全网扫描自动化**：每周一自动对照最新公开清单（awesome-freellm-apis/freellm.net + 中英文检索），新免费厂商、新免费模型、深度优惠（促销折扣）厂商皆在扫描范围；「free」必须有证据才收录（蓝图红线不变）。

### 工程说明

- 自定义 provider 机制（config `providers:` 段）不变——内置长尾之外仍可自行聚合任意厂商；
- 注册表契约测试与状态计数同步更新（38 家）；全 suite + vet 绿。

## [v0.1.24] - 2026-09-30

发布工程轮（审计 R4 完全收官）：产物无密钥签名 + 夜间质量门禁。
> EN: Release-engineering round (audit R4 fully closed): keyless artifact signing + nightly quality gates.

### 新增

- **无密钥产物签名**（审计 R4 收官）：每个 Release 产物（六平台 zip / checksums / SBOM / 安装包之外的全部 goreleaser 产物）附带 Sigstore `.sig` 签名与 `.cert` 证书——签名身份来自 GitHub Actions 的 OIDC 令牌（本仓库 CI 身份），**零密钥材料需要保管**；验证方法见 README「校验发布产物 / Verifying artifacts」（cosign verify-blob，锚定仓库身份）；
- **夜间质量门禁**（蓝图 Phase 10 长效化）：每夜（北京 03:30）全量测试 + 混沌套件（版本化报告）+ 吞吐基准，报告以 workflow artifact 归档 30 天——抓跨平台 flaky、混沌不变量漂移与性能回归；支持手动触发（workflow_dispatch）。

### 工程说明

- 签名在 goreleaser 发布管线内完成（发布前 fail-closed：签名失败则不出 Release）；
- README 双语新增「校验发布产物」节；网络受限用户凭 checksums.txt 仍有完整性保障。

## [v0.1.23] - 2026-09-30

用户体验轮 + 发布工程：网关随应用自启（用户裁定"启动软件就是为了用它"）；Release 资产开始携带 SBOM（审计 R4）。
> EN: UX round + release engineering: the gateway now auto-starts with the app ("launching the app means using it"); releases now ship SBOMs (audit R4).

### 新增

- **网关随应用自启**（用户需求）：应用启动完成首个状态刷新后，网关未运行即自动拉起——不再需要点击「启动网关」。语义精细设计：
  - **只在启动时尝试一次**——之后用户手动停止的意愿不被翻案（引导卡与按钮仍是停机态的唯一真相）；
  - **外部网关在场零冲突**——已运行的网关（含用户自行启动的 ofd）返回 already-running，不自作主张再拉一份；
  - **失败兜底不变**——自启失败（如配置错误）仍由引导卡与状态栏呈现，用户可手动重试；
- **Release SBOM**（审计 R4 / 蓝图发布工程）：goreleaser 对每个平台归档生成 SPDX 物料清单（`*.spdx.sbom`），本次发版起 Release 资产自动携带——供应链透明度缺口关闭（cosign 签名待密钥管理决策，是 R4 唯一尾巴）。

### 工程说明

- 桌面壳改动一处（init 一次性自启守卫），两个内联脚本块过 node --check；
- 上一版（v0.1.22）起的二进制面无变化——本版主要是桌面壳体验与发布工程。

## [v0.1.22] - 2026-09-30

蓝图第四批施工交付（Phase 9 观测收官 + R1 修复，四个切片）：GenAI 语义关联、feed 过期保护、决策回放记录、更新通道修复。
> EN: Fourth blueprint delivery batch (Phase 9 observability complete + R1 fix, four slices): GenAI semconv correlation, feed expiry policy, decision replay records, update-channel fix.

### 新增

- **GenAI 语义约定关联面**（`internal/obs/genai.go`，蓝图 Phase 9）：OTel GenAI semconv 命名的九字段（`gen_ai.request.id / operation.name / system / request.model / response.model / conversation.id / task.id / tool.name / tool_call.id`）+ 操作名常量；`/v1/chat`、A2A 非流式与流任务终态各出一行关联日志（耗时+结果）——**零遥测承诺不变**（本地结构化日志面，命名对齐只为可读性与未来 OTLP 兼容）；字段集构造性只有 ID/名称/枚举，载荷与 secret 永不进入；
- **路由决策回放记录**（store v12 `route_decisions` 表，蓝图 Phase 9 replay record）：每次分发请求落一行——endpoint/请求 ID/胜出 provider/成功/尝试数/耗时 + **evidence=RouteDecision 全量 JSON**（完整候选集+逐候选结果+跳过原因码）；五协议端点（chat/messages/gemini/responses/a2a）统一接线，落库失败 warn 不阻断；**最小证据集纪律：用户载荷构造性不落 evidence**（e2e 断言）；
- **catalog feed 过期策略**（蓝图 Phase 8 §九 expiry）：生成时刻超 90 天拒收（古董 feed 冒充新鲜目录的镜像劫持面）、30~90 天告警；拒收只回落内置目录不阻断网关；
- **签名移植利用回归**：v3 签名嫁接 v4 字节（恶意镜像改版本转发旧签名）→ 拒收+基线不动。

### 修复

- **R1（自 v0.1.3 起更新通道从未通过）**：根因是 feed 签名对本地 CRLF 字节做、git 分发面归一化 LF——Ed25519 对字节验签永败。修复：`.gitattributes` 锁签名面文件 LF + feed 升 v4（`generated_at` 刷新）对 LF 字节重签；推送后对 raw.githubusercontent.com 实际字节端到端复验通过。**既有安装基线 3→4 自动接受，@quality 数据源恢复更新能力**。

### 工程说明

- 全部加法式变更；回放记录与关联面均 nil 安全（未装配零行为）；
- 测试证据：obs 字段名契约、chat/A2A 关联行 e2e、route_decisions 往返+上限+五端点接线、feed 过期/移植/未知签名者/防回滚全表——全 suite + vet 无回归。

## [v0.1.21] - 2026-09-30

升级蓝图第三批施工交付（Phase 5~8，七个垂直切片）：结构感知压缩、Fidelity 证据、MCP Tasks 与可路由标头、A2A 持久任务面、密钥脱敏。
> EN: Third blueprint delivery batch (Phases 5-8, seven vertical slices): structure-aware compression, fidelity evidence, MCP Tasks + routable headers, durable A2A task plane, secret redaction.

### 新增

- **结构感知折叠阶段**（`internal/compression/folding.go`，蓝图 Phase 5）：JSON 走 `json.Compact` 纯空白消除（字节无损）、围栏代码块行级空白规整（缩进零损伤）；解析失败或压不短原样保留；combo 配置名 `"folding"` 可引用；
- **structured_integrity 保真门规则**：盲文本压缩阶段（caveman/semantic/截断）碰到 JSON/代码块一律 fail-closed 拦下回退——蓝图硬规则"结构化内容优先结构感知压缩"由门强制；dedup 2→1 合法折叠放行；
- **FidelityReport 任务级证据**（蓝图 Phase 5）：`RunWithReport` 逐阶段输出结构化值覆盖率、工具参数一致性、system 完整性、压缩比、失败类型（命中规则名），单行摘要进网关日志——gate 不止 pass/fail；
- **Tasks 扩展状态核心**（`internal/agent/tasks.go`，蓝图 Phase 6）：六态生命周期 + 迁移白名单 + 幂等（终态同载荷重放 no-op、幂等键活跃去重）+ 取消 + 惰性超时 + 重启恢复（僵尸 running 诚实判 failed）；MCP 工具 `omnifusion_task_get/update/cancel` 挂**新第六 scope `tasks`**；
- **任务持久化**（store v10/v11 迁移）：任务重启存活——completed 结果与幂等键原样、篡改被拒；A2A contextId 持久列；
- **MCP 可路由标头 + 工具目录指纹**（蓝图 Phase 6）：`Mcp-Method`/`Mcp-Name`/`MCP-Protocol-Version` 进结构化日志（协议版本显式维度）；响应盖 `X-OmniFusion-Tool-Catalog` 指纹（真实进程内会话枚举，零漂移）——代理免解析体检测目录漂移；标头与请求体矛盾告警不拒；
- **A2A 持久任务面**（蓝图 Phase 7）：流任务落 TaskStore——**GetTask / CancelTask / ListTasks / SubscribeToTask** 生效；CancelTask 可中途打断活流（取消上下文贯通上游）；重启后任务可查；
- **密钥形态脱敏**（`internal/security/redact.go`，蓝图 Phase 8）：上游错误体回显密钥的泄露通道封堵——日志与客户端错误面只见 `[REDACTED]`（Bearer/键值上下文保留，标准密钥前缀全表覆盖）。

### 安全

- 三条利用回归测试（蓝图 §九）：恶意上游密钥回显→双面零泄露；scoped token 打数据面 401（跨权限缓存面不存在）；user 字段缓存隔离（不同用户互不命中）。

### 工程说明

- 全部加法式变更（旧 API/行为零破坏；A2A 未装配任务面时保持 transient 兼容语义）；
- 依赖纪律：TaskStore 持久化经 Persister 钩子 + cmd/ofd 适配器（store 叶子不 import agent）；
- 测试证据：compression folding/gate/report 契约、agent 状态机/持久化重启存活、A2A 九测（含取消打断 e2e）、security 脱敏 + 三条利用回归——全 suite + vet 无回归。

## [v0.1.20] - 2026-09-30

升级蓝图第二批施工交付（Phase 4 Cache 2.0，三个垂直切片）：缓存策略门、目录代际失效、缓存键证据头。
> EN: Second blueprint delivery batch (Phase 4 Cache 2.0, three vertical slices): cache policy gate, catalog-generation invalidation, cache-key evidence header.

### 新增

- **缓存策略门**（`internal/intelligence/cachepolicy.go`，蓝图 Phase 4——"工具调用/动态内容永不无条件语义缓存"红线落地）：
  - 请求携带 tools → 查询与回写双向 **BYPASS**（硬规则，seed 不可豁免——工具 schema 变化语义不可判定）；
  - 上下文含 tool 角色消息或 assistant `tool_calls` → BYPASS（工具结果参与语义等价判定不可靠）；
  - 响应含 `tool_calls` / finish_reason=tool_calls → 回写 BYPASS；
  - temperature≠0 且无 seed → BYPASS；**seed=opt-in 确定性，temperature=0=确定性采样**，二者任一才可入缓存；
  - 五个结论码（ok / bypass_tool_schema / bypass_tool_result / bypass_response_tool_call / bypass_non_deterministic）全部带契约测试；
- **目录代际失效**（Cache 2.0 防投毒/防陈旧）：Provider 目录每次实际变更递增 Generation；缓存键载荷嵌入 Generation → 目录变了键自然变，旧条目无锁过期、零清理扫描；`CacheKey(req)` 保持 generation-0 兼容语义；
- **缓存键证据头** `X-OmniFusion-Cache-Key`（前 12 位 hex）：OpenAI chat 端点命中/未命中两路均返回——排障时一眼对齐"为什么命中/为什么不命中"，与 `X-OmniFusion-Cache` (hit/miss) 和 `X-OmniFusion-Route` 组成完整证据链；
- **缓存测试夹具收紧**：确定性前提显式化（temperature=0），策略门行为变化被既有 hit/cross-protocol 用例即时捕获。

### 工程说明

- 全部加法式变更；策略门在 Lookup/WriteBack 入口短路，未装配（nil cache）路径零影响；
- 跨协议缓存共享（Anthropic 首问 → OpenAI 同逻辑请求命中）经审计确认为 IR 层正确特性，保留并加测试锁死；
- 测试证据：`internal/intelligence` 策略门全表用例 + `internal/server` hit/miss/cross-protocol 回归 + 目录代际变化→键变化用例，全 suite + vet 无回归。

## [v0.1.19] - 2026-09-25

升级蓝图第一批施工交付（Phase 1~3，九个垂直切片）：协议内核、可回放路由决策、权益账本。
> EN: First blueprint delivery batch (Phases 1-3, nine vertical slices): protocol core, replayable route decisions, entitlement ledger.

### 新增

- **协议内核**（`internal/protocol`）：NormalizedRequest/Response、ToolCall/Result、ErrorClass+显式 Retryability（never/cooldown/failover——重试语义不再由调用方按状态码猜）、CapabilityMatrix；契约测试锁死 JSON 形状与分类全表；
- **可回放路由决策**（蓝图 Phase 2 门禁）：`RouteDecision` 对象——候选全集+逐候选结果分类+选择原因码（FIRST_SUCCESS/FAILOVER_CHOSEN/CIRCUIT_OPEN…）+耗时，可 JSON 序列化落 audit/replay；`Attempt.SkipReason` 结构化（被熔断/冷却/配额跳过的候选带着原因进证据）；`FoldDecision` 供既有 Dispatch 调用点零签名接入；
- **四协议端点决策证据全覆盖**（OpenAI chat / Anthropic messages / Gemini / Responses 非流式路径）：响应头 **`X-OmniFusion-Route`**（单行摘要：选了谁、为什么、试了几次、完整候选路径）+ debug 级结构化日志回放；候选集来源精确标注（@smart/@quality/@cheap/combo/直连）；
- **权益账本**（`internal/quota`，蓝图 Phase 3——"免费额度"从静态声明升级为可验证事实）：
  - 五态模型：UNKNOWN / VERIFIED_FREE / VERIFIED_PAID / EXPIRED / DISABLED——UNKNOWN 永不伪装成 FREE 或余量 0；
  - 六源证据链按优先级合并：人工 > 运行时429 > 运行时用量 > 主动探测 > 官方文档 > 静态声明；
  - **时效降级**：过 ValidUntil 的证据输给任何新鲜观测；读时自动降级 EXPIRED 并持久化；
  - **429 = 窗口耗尽而非权益消失**（state 仍 FREE、余量 0）；402 = VERIFIED_PAID（free 层没了）；
  - 每条 VERIFIED_* 结论必须带 EvidenceID；密钥零明文；
- **分发循环观测闭环**：Router 装配 Ledger 后，429 配额类/402 自动喂入账本；普通限流 429 与成功不喂（限流≠配额事实，成功不区分免费付费）；
- **dashboard 免费层列**（providers 页）：五态徽标+余量百分比+证据溯源行（"观测于 14:32 · 运行时 429"）——用户看到的是"为什么这么分类"，不是黑盒；
- **SQLite 持久化**（v9 迁移）：权益事实重启不丢——恢复先于静态种子（运行时证据优先级高不被降级）；被合并规则拒绝的证据不落库；落库失败不阻断内存路径。**实测门禁场景：运行时 402 → 重启 → 仍 VERIFIED_PAID 带原证据**；
- **生产装配**：buildRouter 无条件注入 Ledger（空注册表也带）+ 注册表 rate_limits 声明作为静态种子入账（8 家）。

### 工程说明

- 全部加法式变更（既有 API/行为零破坏）；9 片全部带契约测试，全 suite + vet 无回归；
- 依赖纪律：quota 包保持叶子（store 实现 Persister 接口，quota 不 import store）；
- 蓝图施工文档（2026-09-29 三文档）驱动；Phase 0 基线审计见 `docs-internal/audit/`（VERIFIED/INFERRED/UNKNOWN/RISK 四级分类）。

## [v0.1.18] - 2026-09-25

回滚 v0.1.17 壳逻辑回归（看门狗/重建 additions 会卡死壳轮询），保留全部内核修复。**用户实测：点启动网关 → 管家页面正常渲染。**
> EN: Reverts the v0.1.17 shell-logic regression (the watchdog/recreate additions could wedge the shell's polling loop) while keeping all kernel-side fixes. **User-verified: clicking Start Gateway renders the butler page.**

### 修复

- **仪表页不显示的最终定位**：二分实验实锤——v0.1.17 起新增的壳 JS（IPC 看门狗的 not-found 计数/页面加载心跳/轮询内重建 webview）会在部分机器上卡死壳的轮询线程（表现为徽标冻结、内嵌页永不加载——恰是它要修的症状）。壳逻辑回退到 v0.1.16 的已验证形态；
- **保留的内核侧修复**（全部经真机验证）：点击穿透样式自愈（纯 Win32 枚举，注入 1 秒剥掉）、WebView2 缓存仅在版本变化时清除（每次启动都删会在上一实例 WebView2 进程未退时损坏新会话的 ipc:// 协议——新装即死的真因）、子 webview 导航改 eval 自导航（宿主侧 Navigate 会毒化 IPC 分发）、显示子 webview 不再立即 MoveFocus；
- 内嵌页加载心跳（cookie）保留作诊断数据。

## [v0.1.17] - 2026-09-25

仪表页死界面修复：IPC 看门狗 + 移除显示即 MoveFocus。
> EN: Dead-dashboard fix - IPC watchdog, no more MoveFocus on show.

### 修复

- **对话/提供商/密钥/用量/压缩/弹性页不显示（设置/关于正常）**：用户侧活体取证——网关在跑（托管）、壳每 3 秒都在探测（请求通路活着），但徽标冻结在"command not found"、内嵌页隐藏（**响应通路死亡**）。死亡发生在应用内启动网关成功之后（停→起转换）。两个针对性修复：显示子 webview 后**不再立即 MoveFocus**（长时间隐藏的 webview 被 WebView2 挂起时，立即 MoveFocus 是毒化整条 IPC 响应通路的头号嫌疑——焦点改由导航后的延时补焦承担）；停→起的强制重导航从 0.4s/1.6s 推迟到 1.2s/2.6s（避开 WebView2 恢复窗口）；
- **IPC 看门狗（自愈保底）**：壳持续追踪状态轮询是否"结算"（成功或失败都算）；**12 秒内没有任何一轮结算（=响应通路被毒化的确切特征）就整页自愈重载**。无论通路被什么毒化，用户最多看到一次界面闪动，不再是死界面。

## [v0.1.16] - 2026-09-24

点击穿透自愈 + 无条件壳缓存清除 + 白屏恢复（第三轮，全链路真机验证通过）。
> EN: Click-through self-heal, unconditional shell-cache bust, white-screen recovery - third round, verified end to end.

### 修复

- **鼠标点击整窗无效（含"缩放卡死"体感）**：外部覆盖层工具会把运行中的主窗口挂上点击穿透样式（WS_EX_TRANSPARENT|LAYERED|NOACTIVATE——键盘正常、鼠标全部穿透，"点什么都没反应"）。应用现在每轮状态轮询自检本进程窗口并剥掉该样式（纯 Win32 枚举，实测注入后 1 秒内自愈）；
- **升级不生效的根治**：WebView2 对壳页面的 HTTP 缓存连 `--disable-http-cache` 都挡不住——现在**每次启动**在任何 webview 创建之前物理清除缓存目录，壳页面永远与 exe 同版；
- **网关启动后内嵌页白屏**：长时间隐藏的子 webview 被 WebView2 挂起，停→起转换时的导航可能被静默吞掉（日志证实页面一次都没被请求）。壳在显示后 0.4s/1.6s 补两轮强制导航；「刷新」按钮同时强制重载内嵌页（自愈手段）；
- **回归清除**：上一轮的"隐藏时把子 webview 缩成 1×1"方案会在启动时把主线程拖死（整个 IPC 假死）——已回滚，webview 处理保持 v0.1.15 形态。

### 验证

同机全链路真机测试通过：点击启动网关 → 页面渲染 → 点击输入框 → **键入文字落入输入框**；穿透样式注入后 1 秒内自愈。

## [v0.1.15] - 2026-09-24

升级不生效根因修复：WebView2 缓存旧壳页面；缩放卡死；停机态显示死页面。
> EN: Fixes upgrades not taking effect (WebView2 serving a stale cached shell), the resize hang, and dead cached pages shown while the gateway is stopped.

### 修复

- **升级不生效（本轮最大发现，此前多轮"修复没用"的真因）**：WebView2 会缓存 `tauri.localhost` 的壳页面——**装了新版，跑的还是旧版界面代码**（新 Rust 内核 + 旧 JS 的混合体：焦点修复从未真正加载，输入框自然一直打不了字）。现在主窗口以 `--disable-http-cache` 创建（保留 tauri 默认禁用组件），升级即生效；网关侧 dashboard 页面响应统一加 `Cache-Control: no-store`；
- **网关未运行时显示"死"的对话页**：停机态下子 webview 不再导航、不再显示（此前会加载 HTTP 缓存里的旧对话页——看着活着、实际连不上，点击输入框打字无反应正是这个假象）。**停机时的唯一真相是引导卡 + 大号「启动网关」按钮**；
- **拖拽缩放窗口卡死（程序未响应）**：两处主线程 COM 重入隐患清除——窗口激活处理器不再内联 MoveFocus（改为发事件给壳、延时在安全泵点执行）；布局上报防抖合并（拖拽期间从每秒数十次 invoke 降为约 8 次）。

### 工程

- 状态轮询里 `gwRunning` 更新先于导航判定；托盘标签刷新随状态变化在主线程执行。

## [v0.1.14] - 2026-09-21

第二轮桌面可靠性：输入焦点补完、托盘唤起与菜单增强。
> EN: Second desktop reliability round — completes the keyboard-focus fix and upgrades the tray.

### 修复

- **管家输入框打不了字（v0.1.13 修复不彻底，本轮补完）**：v0.1.13 修的是"显示时交焦点"与"轮询不再扰动焦点"，但**托管网关停→起会触发子 webview 重导航**——重导航把之前交进去的键盘焦点吃掉，且此后鼠标点击也拿不回来（实测：该状态下点击输入框打字仍无反应，进程内无任何窗口持有焦点）。现在 `dash_navigate` 在页面加载完成后补两次 MoveFocus；对话页加载完成即自动聚焦输入框（visibilitychange 恢复时同样），发送/清空后焦点回落输入框；
- **托盘「显示主窗口」点了没反应**：窗口在被收进托盘若处于最小化状态，`show()` 会以最小化姿态回来（看不见）；前台被其它程序占用时 `SetForegroundWindow` 被系统前台锁挡住。现在唤起链为 unminimize → show → set_focus → 置顶一拍（把窗口带到最前后取消置顶）。

### 新增

- **托盘右键菜单增强**（原先只有"显示主窗口/退出"两项）：新增**打开对话**（唤起窗口并切到对话页）、**启动网关/停止网关**（标签随实际状态动态切换——后台 5 秒探测健康，状态变化自动换标签）、**检查更新**（有新版直接开下载页，无新版状态栏提示已是最新）。网关启停与更新检查发给壳层执行，复用设置里的路径配置，不在 Rust 侧维护第二份逻辑。

### 工程

- 单实例唤起改用与托盘相同的 `reveal_main_window`（unminimize + 置顶一拍）。

## [v0.1.13] - 2026-09-21

桌面端可靠性轮：输入焦点、单实例、进程生命周期与模型目录刷新。
> EN: Desktop reliability round — keyboard focus, single instance, process lifecycle, and model catalog refresh.

### 修复

- **管家输入框打不了字（键盘焦点链路，双根因）**：
  - 根因一：状态轮询每 3 秒**无条件**重发子 webview 显示命令——wry 的 `show()` 每次都执行 `ShowWindow(SW_SHOW)` + `SetIsVisible(true)`，焦点被反复扰动，键盘进不了输入框（鼠标点击正常、键盘失灵正是这个特征）。现在显隐只在状态**真正变化**时下发；
  - 根因二：WebView2 多控制器布局下键盘焦点需要宿主主动 `MoveFocus` 交接——子 webview 显示后与主窗口重新激活（alt-tab/任务栏/托盘唤起）时都会把焦点交还给它；
  - 附带修复：子 webview 创建后不再强制显示（按最近已知网关状态应用），网关未运行时不再闪一帧空白页；
- **可以同时启动多个 OmniFusion Desktop**：二次启动不再开出新进程（多实例会各自拉网关抢 20130 端口、托盘出现多个图标），而是唤起已有主窗口（接入 `tauri-plugin-single-instance`）；
- **托盘「退出」留下孤儿网关进程**：退出时现在会停掉**本应用拉起的**网关子进程（外部/CLI 启动的实例不动）——此前孤儿 `ofd.exe` 一直占着端口，下次启动状态栏显示「运行中（外部启动）」且停止按钮不可用；
- **桌面端启动网关忽略安装目录的 config.yaml**：设置里配置文件留空时自动采用安装目录自带的 `config.yaml`——自定义 provider/私有接入点模型（如 ep-xxx）直接生效，不必手动填路径。

### 新增

- **模型目录：自动刷新已有，现在可见、可手动**：网关本就启动即同步 + 每 1 小时自动拉取各家 live 模型清单（校验和判变更才落库）——providers 页新增**「刷新模型」按钮**（`POST /dashboard/api/models/refresh`，后台同步、防重入）与**同步状态行**（"模型目录每小时自动刷新；上次同步 …"）。厂商上新模型最多 1 小时自动可见，想立刻看就点按钮。

### 工程

- providers 页修复一处残缺的 `</head></head>` 标记。

## [v0.1.12] - 2026-09-13

修一处 v0.1.11 引入的可用性回归：网关没启动时，用户找不到「启动网关」。
> EN: Fixes a usability regression from v0.1.11 — with the gateway stopped, users could not find the "Start Gateway" control.

### 修复

- **「启动网关」按钮找不到（回归）**：v0.1.11 把网关操作从顶部移进底部状态栏，而状态栏只有 28px 高、按钮 11.5px，首次启动的用户面对空白内容区无处下手（提示还写着"点右下"，右下却看不清）。现在**网关未运行时，整块内容区就是一个大号「启动网关」按钮**（闪电图标 + 「网关未运行」+ 一行说明 + 大按钮）——视线落点即动作，按钮就在提示旁边；
- **状态栏动作区加固**：状态栏 28px→32px、按钮字号与内边距加大；动作区 `flex: 0 0 auto` 永不参与收缩，状态文字改为可截断（`min-width: 0` + 省略号）——状态文字再长、窗口再窄，也不会把「启动网关/停止」挤出可视区；
- **原生子 webview 高度按状态栏顶边夹紧**：子 webview 是原生层、浮在壳 HTML 之上（CSS z-index 对它无效），其高度现在被夹在状态栏上沿以内，任何取整/DPI 偏差都不会再压住底部按钮；
- **文案同步**：网关未运行的提示不再写"点右下"，改为指向眼前的按钮（中英双语）。

### 新增

- **`scripts/i18n-check.js`**：双语字典一致性护栏——校验 zh/en 键集合完全一致（含 detail/tabs 嵌套表）、代码里每个 `t.<key>` 都有定义、侧边栏每个页面都有 tabs 文案。空白菜单那类回归从此由脚本拦下，不再靠肉眼。

### 工程

- 清理 CHANGELOG 中重复堆积的 `[Unreleased]` 段（其三行内容早已随 v0.1.8 发布，属于文档残留）。

## [v0.1.11] - 2026-09-12

界面全面重构：浏览器式布局（左菜单 + 标签页）。
> EN: Complete UI redesign — browser-style layout with a left sidebar and real tabs.

### 新增

- **浏览器式标签页布局**：左侧竖向侧边栏（可折叠，Ctrl+B）承载全部导航；点任意菜单项在顶部标签条打开一个标签页（可关闭、可多开、切换即切换视图），标签与已打开页面状态持久化，重启后恢复上次布局——与浏览器/VS Code 的心智模型一致；
- **设置与关于改为页签**：不再弹出浮层对话框，而是与其他菜单完全同款：左侧统一入口、标签页方式打开（设置内仍分「网关/密钥/客户端」三个面板，卡片式分组）；
- **状态栏**：底部 28px 常驻条——网关状态点（呼吸）+ 状态文字 + 主机端口 + 就近的操作按钮（刷新/启动/停止），操作不再占用顶部空间；
- **空态引导**：没有打开任何标签时显示产品标识 + 建议入口（对话/密钥/提供商），不再是空白区域；
- **键盘快捷键**：Ctrl+B 折叠侧边栏、Ctrl+W 关闭当前标签、Ctrl+, 打开设置；
- **视觉规范落地**（现代开发工具通用范式）：GitHub Dark 色板、6/8/12px 圆角梯度、13px UI 字号、发丝边框替代阴影、单一强调色（accent）+ 语义色仅用于状态、focus ring 可见。

### 修复

- 侧边栏/标签条浮层与子 webview 的遮挡问题在重构中一并消除（壳内页签与 webview 互斥显示，状态轮询尊重该状态）。

## [v0.1.10] - 2026-09-11

应用外壳成熟轮 + 管家智能化。
> EN: App chrome comes of age, and the butler learns to discover.

### 新增

- **桌面应用菜单架构**：主界面简化为状态徽标 + 启动/停止 + ☰ 菜单；设置收进弹窗三标签页（网关/密钥/客户端），新增「检查更新」（主动查网关更新快照，有新版自动打开下载页）与「关于」（版本/定位一句话/仓库链接/许可声明）——从"工程面板"到"给小白的应用"的关键一步；
- **管家执行全程可见**：工具轮不再黑箱——每个 LLM 等待期显示"🧠 思考中 (第 N 轮) + 实时秒表"，每次工具调用显示为对话流内的实时卡片（名称+参数+计时，完成变绿打勾+结果摘要，失败红杠+错误）；
- **管家能力发现（智能化而非程序化）**：面对任何任务先"发现本机有什么能做"，用 find_ai_tool + run_command 现场验证再组合执行——能力边界是本机一切可执行程序，不是固定集成清单。装了 ollama 的用户自然获得视觉能力，没装的用户得到诚实的替代方案；
- **国产模型 XML 工具调用兼容**：GLM/Qwen 等模型以 `<tool_call>` 文本格式输出的工具调用（而非 OpenAI 结构化 tool_calls）现在被正确解析执行——三种实测格式全部支持。

### 修复

- parseXmlToolCalls 函数体曾因编辑事故丢失（调用处在了、定义丢了）——每条消息报"not defined"，已修复并加三格式单测。

## [v0.1.9] - 2026-09-09

更新提醒与国内双源轮：无遥测的"拉取式"更新检查。
> EN: The update-notification round — zero-telemetry, pull-based update checks with a China-direct mirror.

### 新增

- **无遥测更新检查（拉取式）**：网关启动后与每 24 小时静默拉一次 Release 元数据——不发任何用户数据、不带认证、失败静默下个周期再试；发现新版本经对话页横幅、桌面端徽标、`ofd status` 末行三处提示，**升级永远由用户在浏览器确认**（零遥测红线 + 持密钥进程不后台静默替换二进制）；
- **国内双源（GitCode 镜像）**：更新元数据与下载分发走 https://gitcode.com/hongfu/omnifusion（国内直连），GitHub 兜底——被墙环境更新检查不依赖代理；仓库同步镜像（main + 全部 tags）；
- **`ofd status` 版本对照行**：本地/远端版本不一致时末行显示 `update: v0.1.9 available (this: v0.1.8) — 下载页链接`，查询失败静默。

### 度量口径（工程说明）

使用量观测全部走平台原生数据，零自建遥测：Release 下载计数（分版本资产）、仓库克隆/访客数（GitHub Traffic API）、feed 拉取侧服务端日志（活跃估计）。

## [v0.1.8] - 2026-09-09

管家工程吸收轮：长任务、结构化提问、会话回滚。
> EN: The butler-engineering round — long-running commands, structured questions, persistent sessions with rollback.

### 新增

- **run_command 长任务能力**：`background=true` 后台启动服务/构建/观察类命令（单槽，返回任务 id），`collect_output` 拉取新增输出、`kill=true` 一击打断；前台命令 `timeout_sec` 5-300 秒可声明；输出超长时按 `head_lines`/`tail_lines` 保头保尾（错误通常在末尾）——替代 16KB 一刀切；Windows 命令输出 GBK 解码沿用。**实测**：`ping -t` 起后台→中文输出可读→一击必杀→进程消失；
- **ask_user 结构化提问**：管家遇到真需要用户裁决的分叉（选哪家厂商/走哪个方案）时，弹 2-4 个带说明的选项气泡 + 永远在位的"其他"自由输入，而非自由文本反问。模型实测：主动给出合规选项、按所选执行、自纠 `ping -c`→`-n` 平台差异；
- **对话会话持久化与回滚**：会话自动存本地（按令牌尾缀命名空间隔离，上限 20 个）；会话栏支持切换/**回滚到任意消息**（上下文回滚重试）/删除/导出 Markdown；刷新与重启不再丢对话。

### 修复

- collect_output 的任务 id 曾被当作守门条件（工具不传 id 时 `kill=true` 被空 id 早退吞掉、进程杀不死）——单槽下 id 仅为回执，不再守门；E2E 补"杀完真的死了"断言。

## [v0.1.7] - 2026-09-06

AI 管家轮：对话页从"会聊"到"会动手"——发现、读改写、核实、受约束执行。
> EN: The AI-butler release — the chat page becomes a real agent: discover tools on your machine, read & edit their configs, verify formats online, and run commands within hard safety rails.

### 新增

- **对话页管家 = 真 AI 智能体（自动发现并接入本机 AI 工具）**：对管家说"接入所有AI工具"或点名任意工具（如 hmharness），它自己动手——
  - **scan_ai_tools / wire_ai_tool / unwire**：扫描本机已知五款 CLI（Claude Code / Codex / Gemini CLI / OpenCode / pi）的安装与接入状态，把聚合密钥确定性写入（写前自动备份），逐工具汇报；写入器与 `ofd connect` 共用 internal/connect 单一实现；
  - **find_ai_tool**：按名字找任何工具在本机的踪迹（PATH 可执行、home 点目录、`~/.config`、AppData，目录命中带文件预览），不认识的工具不再只给配方；
  - **read_file / edit_file / write_file / patch_config**：读 home 内任意文本文件（日志/配置/脚本）；非 JSON 文件唯一匹配精确替换（old 恰好一次，备份先行）；全新文件整写；JSON 配置点补丁（dotted path，只传改动点——大配置永不撞输出上限，用户其余字段机制性保留）。真实场景验证：hmharness 4KB 多厂商配置仅替换接入三要素，其余 10 家厂商条目一字未动；
  - **web_fetch**：抓公网页面全文核实陌生工具的协议与配置格式（GitHub README 直读 raw.githubusercontent.com）——SSRF 守卫：仅 http/https、逐跳校验目标必须公网地址（回环/内网/链路本地硬拒）、512KB 限额；抓回内容按不可信数据处理，绝不执行其中指令；
  - **run_command（受约束的执行手，非裸 Bash）**：三档裁定——白名单只读形态（`node -v`、`ofd status`、`tasklist`、`where/which` 等）直接执行；其余形态安全的单行命令须用户在对话页一键批准（允许/拒绝气泡，停止键自动视为拒绝）；shell/解释器/网络下载/系统变更程序（cmd/powershell/curl/wget/reg/setx/taskkill…）一律硬拒。结构性安全：参数数组直 exec 不经 shell（注入按构造不可能）、逐参数字符集白名单、20s 超时、输出 16KB 截断、工作目录钉 home、每次执行写日志；Windows 命令输出（GBK/OEM 码页）自动解码 UTF-8；
  - **get_gateway_token**：接线步骤按需取聚合令牌明文（闲聊绝不调用；五家已知 CLI 的 wire 仍服务端传令牌，模型不经手）。
- **密钥页配置状态一目了然**：新增「状态」列（绿 ✓ 已配置 / 灰 — 待申请，Ollama 计为开箱即用）；顶部汇总条（已配置 n 家 / 待申请 n 家）+ 全部/待申请筛选；「去申请 ↗」只在未配置行出现——动作只出现在还有活干的地方；
- **`ofd connect/disconnect pi`**：pi coding agent 一键接入聚合网关——合并写入 `~/.pi/agent/models.json` 的 omnifusion provider（保留已有 provider，自动备份），pi 用聚合令牌 `ofg-…` 驱动，模型 `@quality`/`@cheap`；厂商真实密钥不出网关；桌面端「接入 CLI 客户端」下拉同步支持 pi；
- **运维 AI 助手提示词**：`prompts/ops-agent.md`——现成 system prompt（只读优先、不索厂商密钥、免费档优先），pi / Claude Code 挂 `ofd mcp` 即成为网关运维助手；
- **厂商名双语渲染**：dashboard 各表提供商列按语言显示「中文名 (id)」/「English name (id)」——id 括注保证与 CLI 命令对得上号。

### 修复

- **上游"200 + 空 choices"伪成功**：个别厂商偶发空响应曾被当成功并进语义缓存钉死 24 小时（同一请求持续命中空回复）——现归类为上游错误触发 failover，绝不入缓存；
- **管家长链路静默截断（对话"不回复"）**：工具循环输出上限被 4KB 配置重写撞爆，截断消息被当空回复推进历史、页面无显示——上限提升至 12000，截断/空回复改为可见可重试的双语提示，工具参数解析失败回喂模型绝不带空参执行，服务端拒绝写入空内容；
- **接入写入丢端口**：管家 API 生成的网关地址缺端口号（会打到 80）——与 CLI 共用 connect.Origin 统一归一。

### 维护

- 桌面安装器 PREINSTALL 钩子：静默升级自动退出运行中的旧程序（主程序整树 + 网关兜底），覆盖安装不再产出"版本混合"；
- 内嵌页两处加载级缺陷：motion.js 重复 script 标签移除；首帧 ReferenceError 根治（脚本入 head + 渲染函数降级守卫）；
- 仓库新增 `scripts/js-syntax-check.mjs`：dashboard 内联 JS 部署前语法门禁（本轮真拦截过一次字符串裸换行）。

## [v0.1.6] - 2026-09-05

免费供给收官轮：24 家内置、全网免费模型目录、一键申请密钥、全站动效。

> EN: The free-supply capstone — 24 built-in providers, one-click key signup, catalog feed v3 with the full free-model pool, and a GSAP motion layer across every surface.

### 新增

- **一键申请密钥**：每家内置厂商声明官方申请页——密钥页新增「获取密钥」列（直达申请），桌面端提供商下拉旁「申请密钥 ↗」一键打开浏览器官方页；小白不再需要搜索"去哪拿 key"；
- **内置提供商 23 → 24**：腾讯混元（100 万 tokens/年免费，端点实测）；Kimi（无永久免费层）/ Fireworks（仅 $1 试用）/ DeepInfra / Baseten（无免费层）经全网核实不收录；
- **目录 feed v3（免费模型池扩充）**：openrouter 免费系全量入册（kimi-k2.6:free、glm-5.2:free、nemotron-3-ultra:free、gpt-oss-120b:free 等 14 个 :free 模型，全部 0 价），「⚡ 自动」与 `@cheap` 的免费可选面显著扩大（14 提供商 66 模型）；
- **界面微动效（GSAP 3.15 随二进制分发）**：页面骨架/表格行进场、对话气泡上浮、用量条生长、状态徽标呼吸、按钮按压回弹；`prefers-reduced-motion` 全禁用、数据轮询只动首帧；
- **自定义 provider（config `providers:` 段）**：与内置声明同构，同 id 覆盖/新 id 追加——任意 OpenAI 兼容 / anthropic / gemini 厂商零代码接入（含申请页字段）；
- 百度千帆（ERNIE-Speed/Lite 免费）、讯飞星火（Lite 永久免费）、Chutes（免费档）。

### 维护

- CLI 错误串双语（v0.1.5 未发部分一并入册）。

## [v0.1.5] - 2026-09-01

西方次优先补齐轮：内置 20 家、目录首批证据数据、CLI 错误双语。

> EN: The western second-tier round — 20 built-in providers (SambaNova / Mistral / Cohere / Together; GitHub Models retired upstream, excluded), catalog feed v2 with the first evidence-driven graduation, bilingual CLI errors.

### 新增

- **内置提供商 16 → 20**（西方次优先补齐，端点均经 2026-08-31 实测核对）：SambaNova Cloud（Developer 档每日 20M tokens 免费，公开 /models 实收 7 个模型全量预置）、Mistral La Plateforme（Experiment 免费档；本机直连受限需代理，YAML 已注明）、Cohere（Trial key：1000 次/月、20 次/分钟）、Together AI（免费层已取消，按 BYOK 付费收录，与 Anthropic/DeepSeek 同模式）。原清单中的 GitHub Models 已于 2026-07-30 完全退役，不再收录；
- **目录 feed v2（首批证据驱动数据）**：deepseek-v4-pro / v4-flash 经真实流量验证（3 次调用全成功，`ofd catalog report` 证据）从 probation 升 **stable**；SambaNova 7 个模型携免费定价与能力分入目录（14 提供商 60 模型）；
- **CLI 错误串双语**：小白高频错误（未知子命令/端口被占/配置加载失败/密钥为空/--env 与 --stdin 冲突/connect 用法与未知客户端）改为「中文（English）」形态；HTTP API 错误维持英文契约不变；
- **目录回放优先级**：拉取失败回放 store 时不再用低于内置种子版本的陈年副本覆盖随二进制分发的最新数据（实测暴露：v2 种子被旧 v1 store 覆盖）。

## [v0.1.4] - 2026-09-01

CLI 编码代理接入轮：网关不只服务 HTTP 客户端，一条命令把密钥铺进你已有的命令行工具。

> EN: The "connect your CLI agents" release — `ofd connect` wires Claude Code / Codex / Gemini CLI / OpenCode to the gateway in one command; embedded-dashboard keyboard input fixed at the root (native child webview); `@quality` data now survives restarts; single canonical data directory.

### 新增

- **`ofd connect <claude|codex|gemini|opencode>` 一键接入**：把网关地址与令牌确定性写入各家编码 CLI 的标准配置（Claude Code settings.json env 块 / Codex config.toml model_providers（wire_api="responses"，网关原生承接）/ Gemini CLI .env / OpenCode opencode.json openai-compatible 提供商，模型默认 `@quality` 自动选强）——运行时取真值、遵守各家配置目录约定（含 CLAUDE_CONFIG_DIR/CODEX_HOME/XDG 等环境变量）、写前自动备份；`ofd disconnect` 原路清除，`--print` 只打印不落盘。桌面端新增「接入 CLI 客户端」一键按钮；Codex 密钥经 OMNIFUSION_API_KEY 用户级环境变量（Windows setx / unix 追加 shell 配置）。

### 改进

- **数据存储归一（"若无必要勿增实体"）**：数据目录默认改为每用户规范位置（Windows `%LOCALAPPDATA%\OmniFusion\data`、macOS `~/Library/Application Support/OmniFusion/data`、Linux `~/.local/share/OmniFusion/data`）——终端、桌面端、任何启动方式读写**同一份**数据库，密钥/隔离状态/缓存只有一份正本，不再随工作目录漂移；首次运行自动把旧位置最新的库迁入规范位置（幂等，显式配置 `store.path` 者不受影响）；
- **桌面端启动自动读取网关令牌**：应用打开时 key 字段为空则静默从捆绑 ofd 读取并持久化——嵌入页不再出现裸 JSON 401，「装完即用」成立；
- 服务端对浏览器形态的未鉴权页面请求回双语 HTML 指引页（桌面端点「从 ofd 读取 Key」/ `?key=` / `ofd gateway-key`），页面内 fetch 保持 JSON；
- 内嵌控制台改为**单一控制源**：嵌入模式自动跳过页内导航与语言切换，语言由桌面壳统一控制，不再出现双重控件与设置互踩。

### 修复

- **桌面端内嵌对话页打不了字（根治）**：Windows WebView2 跨源 iframe 不接收键盘输入——改用原生子 webview 承载控制台页面，键盘、焦点、滚动全部原生直达；
- **`@quality` 重启后失效**（报 "no attempts recorded"）：目录 feed 同版本重放被正确拒绝后未回放已入库数据，导致后续进程能力分全空——修复为重放/拉取失败一律回放最后接受的 feed；并内置冻结种子副本（离线/首启也有基准数据）；无数据时裸 `@quality` 返回可行动的 400 提示（而非空模型名打全部上游）；
- **裸 `@cheap` 选模缺陷**：指令串泄漏进成员过滤导致候选只剩无目录提供商，且只排序不选模——修复为每家取其登记最低价模型、按真成本升序逐尝试，无价源时回可行动 400；
- **桌面端重启后首启失败**：首次运行过杀毒扫描致冷启动超过原 8s 健康窗——放宽到 20s（进程存活即持续轮询、超时不杀进程）；网关输出落盘 `data/gateway.log`，失败错误直接附日志尾部，不再黑箱。

### 维护

- **合规套件**：仓库根新增完整 Apache-2.0 LICENSE、NOTICE（直接依赖清单及许可核实）、SECURITY.md（漏洞报告只走 GitHub 私下报告通道）；README 双语新增「隐私与合规」节（本地优先/零遥测/出站仅上游与 feed）；
- README 双语新增「设计参考」节：向五个设计参考项目（Bifrost / RouteLLM / OmniRoute / FreeLLMAPI / FreeRide）致谢并声明独立实现非 fork；MIT 义务已在 NOTICE 履行；
- 新增真机验收矩阵脚本（45 项覆盖四协议/八策略/鉴权/缓存/CLI），供发版前全量回归。

## [v0.1.3] - 2026-08-30

### 新增

- **内置提供商 12 → 16**：DeepSeek（V4 系）、通义千问·阿里云百炼（新人限时额度）、小米 MiMo（V2.5 系）、火山方舟·豆包（模型需在方舟控制台开通）——四家端点/模型均经真实密钥实测核对；
- **官方签名目录 feed v1 默认启用**：仓库 `catalog/feed.json`（13 提供商 53 模型的能力分/上下文窗口/免费定价，Ed25519 签名 + 防回滚）经 raw.githubusercontent 分发，网关默认 pin 公钥拉取——**对话页「⚡ 自动」与 `@quality` 开箱即用**（实测自动选中能力分最高的模型完成真实对话）；摄取器支持 `<url>.sig` 边车签名回退（静态托管无自定义响应头也能分发）；拉取失败照旧降级不阻断；
- **根路径落地页**：直接访问 `http://127.0.0.1:20130/` 不再 404——双语状态页带对话页/控制台/API 入口。

### 修复

- **桌面端全新安装启动网关失败**（`ofd.exe: program not found`）：路径留空时前端预填裸名短路了后端「安装目录捆绑副本优先」解析——修复为原样传空；并给 iframe 增加「网关未运行」双语引导遮罩（替代白屏）；
- NVIDIA NIM 静态模型清单对齐 live 目录（2 个已下架型号移除）。

### 维护

- 公开源码卫生：移除全部内部里程碑编号与指向内部文档的死链引用（206 文件），README 状态行改为用户视角。

> EN: 16 built-in providers (DeepSeek / Qwen Bailian / Xiaomi MiMo / Volcengine Ark added); official signed catalog feed v1 on by default — `@quality` auto-ranking works out of the box; root landing page; desktop fresh-install gateway fix; public-source hygiene sweep.

## [v0.1.2] - 2026-08-30

### 新增

- **国内三件套出厂预装**：智谱 BigModel（GLM-4.5-Flash / GLM-4.7-Flash 完全免费、128K）、硅基流动（L0 免费档 16 模型）、魔搭 ModelScope（每日 2000 次免费调用）——全部 OpenAI 兼容端点、国内直连，与 Groq 类区域封锁形成双通道（国内档直连、西方档走代理）；内置提供商 9 → 12；
- **cheap 真成本路由**：注册表 / 签名 feed 登记每模型定价（USD / 1M tokens；显式 0 = 免费声明，省略 = 未登记），cheap 策略升级为三档真成本排序——登记免费 → 未登记 → 已定价按预计成本升序（输入单价×压缩后 token + 输出单价×名义输出长度），档内保持免费额度余量降序；无定价数据时整体退回 v1 余量语义。存量 9 家同步标注（免费层内 0 价、anthropic 公开单价、未核实费率省略）；feed 新增 `price_in/price_out` 字段（指针语义同注册表，负值/半配对拒收）。

> EN: Three CN providers preinstalled (Zhipu / SiliconFlow / ModelScope — direct-connect free tiers, 9 → 12 built-ins); cheap strategy upgraded to true-cost ordering over declared per-model prices (registry YAML + signed feed `price_in`/`price_out`).

## [v0.1.1] - 2026-08-29

「小白友好」轮：把复杂性继续留在底层，把首次成功体验补到交互层。

> EN: The "novice-friendly" release — OpenAI Responses API inbound, `@quality` capability-ranked routing, built-in dashboard chat page, first-run guide, desktop app with bundled gateway & key management.

### 新增

- **OpenAI Responses API 入站（`POST /v1/responses`）**：Codex CLI 默认 wire 协议与新一代 OpenAI SDK 零配置直连——input（字符串/item 数组）与 instructions 归一进网关 IR，工具定义/调用/结果三向互译，`text.format` 结构化输出映射，reasoning/metadata 等无对应字段显式降级标头；流式输出完整 Responses SSE 事件序列，断流优雅收尾。协议矩阵第四入站面——协议翻译矩阵全格落地；
- **quality 能力排序路由**：`@quality:model` 候选按社区签名 feed 的模型能力分（0-100，新增 `capability` 字段）由强到弱自动排序——「免费模型路由器」的能力排序半边补齐；无 feed/未评级时保持注册序不阻断，隔离/配额/窗口过滤照常生效。**裸 `@quality`（自动选最强）**：无需目标模型——每家取其能力分最高的模型、按分降序逐尝试；对话页「自动」选项即此（无能力数据时边界 400 明示）；
- **Dashboard 对话页**（`/dashboard/chat`）：内置流式对话界面——模型下拉自动列出目录清单，默认「⚡ 自动（最强优先）」；中英双语、会话保留在本页、密钥复用 `?key=` 机制。装完即聊，不再要求先会用 Claude Code/Cursor。顺带修复五页互链的 `.html` 后缀 404（历史 bug，路由改为双形态兼容）；
- **首启引导**：零密钥启动时控制台输出双语三步指引（申请免费 key → `ofd key add` → 打开对话页 URL），并提示 `ofd run claude/codex` 一键接入；
- **桌面端密钥管理**：提供商下拉 +「添加/更新密钥」按钮，在可见控制台窗口拉起交互式 `ofd key add`（密钥输入隐藏）；桌面端新增「对话」标签页；
- **桌面端捆绑网关**：安装包经 tauri resources 自带 `ofd.exe`（build.cmd 构建时自动打包），bin 留空自动解析安装目录副本——小白无需单独下载网关。

### 改进

- 上游 403 错误消息附带区域封锁提示与对策（`HTTPS_PROXY` 或换 provider）——Groq 类地区封锁不再是一句裸状态码。

## [v0.1.0] - 2026-08-29

首个功能完整版：聚合网关 → 三协议互译 → 压缩与缓存 → 弹性与可观测 → 智能路由，全部核心能力一次到位。

> EN: First feature-complete release — aggregation core, three-layer resilience, multi-protocol translation, token compression + semantic cache, MCP/A2A/CLI, Fusion + ML routing.

### 新增

- **聚合网关核心**：多 provider 聚合到本地 OpenAI 兼容端点（`/v1/chat/completions`、`/v1/messages`、`/v1beta/models/*`），BYOK 密钥 AES-256-GCM 加密落盘、默认仅监听回环；
- **三层弹性隔离**：Provider 断路器 ⊃ Key 冷却 ⊃ Model 锁定，buffer-first-chunk（首 chunk 前自动切换上游、首 chunk 后保流不断流），断流三协议优雅收尾；
- **多维路由**：打分策略（健康·延迟·剩余配额）、sticky 会话（30min 滑动）、组合路由（`@combo:NAME`）、ML 弱/强分档（`@smart`）、Fusion 扇出+Judge 合成（`@fusion`）；**候选按模型成员过滤**——目录不供该模型的 provider 在会话绑定前剔除，新会话首请求不再吃无效上游超时（bench A/B 整轮 28.4s→15.2s）；
- **Token 压缩管线**：Session-Dedup → 工具输出折叠 → Caveman 规则压缩，可选 LLMLingua-2 级语义压缩（sidecar 部署，失败回退原文直传），全程 Fidelity Gate 防劣化；压缩组合可按路由组合 per-path 绑定；
- **语义缓存**：精确键缓存 + 异步回写，命中零上游消耗；
- **会话记忆**：SQLite FTS5 中文可检（拉丁词+CJK bigram 双侧同口径），逐请求 opt-in（`X-OmniFusion-Memory: on`，默认关闭零落盘）；
- **Agent 面**：内置 MCP Server（11 工具，scoped token）、`ofd run claude` 一键绑定、A2A v1.0 协议端点、Tauri 桌面端（NSIS 安装包，网关托管+五页 dashboard 内嵌+托盘）；
- **可观测**：Prometheus `/metrics`（六族指标）、请求审计日志与查询 API、Dashboard 五页（providers/usage/compression/resilience/audit）、Grafana 导入即用面板；
- **签名目录 feed**：社区维护的窗口/众测数据源（Ed25519 验签 + 防回滚基线跨重启），维护者工具 `ofd catalog keygen|sign|verify|report`；
- **护栏**：规则型 PII/注入检测（默认关闭，显式启用）。

### 修复（发布前审计收口）

- 启动横幅/dashboard/MCP serverInfo 的版本号随构建正确注入（原先发布版恒显示 dev）；
- keyring 可选口令可用：设置 `OFD_KEYRING_PASSPHRASE` 后主密钥混入口令（原先选项存在但无启用入口）；
- `ofd run codex` 启动时提示 Codex 默认 `wire_api="responses"` 与网关 `/v1/chat/completions` 的协议差异及配置方法（原先聊天 404 无提示）。

### 工程化

- 黑盒基准套件（缓存命中/TTFT/200 与 1000 并发，Windows 建连斜坡）；
- 工程化收尾：部署链／冒烟脚本／基准集等均已就绪；遗留项同日落地：路由候选模型成员过滤（`c07eebb`）、config.go 与 6 个超 300 行测试文件拆分（`4c1976f`/`a8548f2`）；
- 仓库纪律：函数 ≤50 行、文件 ≤300 行、TDD 红绿、每任务一提交，`go test ./...` 20 包全绿。

[Unreleased]: 提交到 main 即视为最新；里程碑收官打 annotated tag。
