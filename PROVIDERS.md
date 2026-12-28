# Built-in Provider Matrix

Last regenerated: 2026-12-28

OmniFusion currently ships 42 built-in provider declarations and accepts custom OpenAI-compatible, Anthropic, and Gemini provider declarations. The goal is continuous global free-provider aggregation; the table below describes what this repository currently ships. Upstream quotas and model availability change frequently, so always confirm the provider's current terms before production use.

Regenerate this page after changing a declaration:

```bash
go run ./scripts/provider-matrix -date YYYY-MM-DD -out PROVIDERS.md
```

| Provider | Protocol | Declared free tier / billing boundary | Declared window limits | Models | Capabilities | Key signup |
|---|---|---|---|---|---|---|
| Agnes AI | OpenAI-compatible | Flash 系列免费（agnes-2.5-flash、agnes-3.0-flash）；Pro 系列按量计费 | Provider/account-specific | 2 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://agnes-ai.com) |
| AI21 Labs | OpenAI-compatible | 2 个模型免费（jamba-large-1.7 等，需注册） | Provider/account-specific | 1 declared / 1 explicit-free | in: text; out: text | [keys](https://platform.ai21.com) |
| AionLabs | OpenAI-compatible | 11 个模型免费（15 RPM、20K tokens/天） | Provider/account-specific | 1 declared / 1 explicit-free | in: text; out: text | [keys](https://www.aionlabs.ai) |
| AMD Token Factory | OpenAI-compatible | 每日免费额度（积分计、不计费；额度与限速因账号而异，以账号的 Model Usage 为准） | Provider/account-specific | 10 declared / 10 explicit-free | in: text; out: text; tools | [keys](https://developer.amd.com.cn/radeon/tokenfactory) |
| Anthropic | Anthropic | 无免费层（BYOK 付费） | Provider/account-specific | 4 declared / 0 explicit-free | in: text/image; out: text; tools | [keys](https://console.anthropic.com/settings/keys) |
| 火山方舟（豆包） | OpenAI-compatible | 无固定免费层（部分模型限时有赠额，BYOK 为主） | Provider/account-specific | 3 declared / 0 explicit-free | in: text; out: text; tools | [keys](https://console.volcengine.com/ark) |
| Cerebras | OpenAI-compatible | 无永久免费层；绑卡送 $5 试用额度（30 天，不续） | 5 RPM, 30K TPM, 1M TPD | 3 declared / 0 explicit-free | in: text; out: text; tools | [keys](https://cloud.cerebras.ai) |
| Chutes | OpenAI-compatible | 免费档（速率受限，超限 429；部分模型永久免费） | Provider/account-specific | - | in: text; out: text; tools | [keys](https://chutes.ai) |
| Cloudflare Workers AI | OpenAI-compatible | 10K neurons/天（约 150 次 LLM 响应） | 150 RPD | 7 declared / 7 explicit-free | in: text/image; out: text; tools | [keys](https://dash.cloudflare.com) |
| Cohere | OpenAI-compatible | Trial key 免费：1000 次/月、20 次/分钟（禁生产用途） | 20 RPM | - | in: text; out: text; tools | [keys](https://dashboard.cohere.com/api-keys) |
| DeepSeek | OpenAI-compatible | 无免费层（BYOK 付费，充值计费） | Provider/account-specific | 2 declared / 0 explicit-free | in: text; out: text; tools | [keys](https://platform.deepseek.com/api_keys) |
| Google Gemini | Gemini | AI Studio 免费层（按模型配额） | Provider/account-specific | 6 declared / 6 explicit-free | in: text/image/audio; out: text; tools | [keys](https://aistudio.google.com/app/apikey) |
| glhf.chat | OpenAI-compatible | :free 后缀模型不限量免费（需注册） | Provider/account-specific | 1 declared / 1 explicit-free | in: text; out: text | [keys](https://glhf.chat) |
| Gonka Broker | OpenAI-compatible | 每自然月重置 ≥1M tokens（任意模型，按最贵模型折算）；充值才需绑卡 | Provider/account-specific | 3 declared / 3 explicit-free | in: text; out: text | [keys](https://app.gonkabroker.com/signup) |
| Groq | OpenAI-compatible | 免费层 30 RPM / 14.4K RPD（无卡） | 30 RPM, 14400 RPD | 6 declared / 6 explicit-free | in: text/image; out: text; tools | [keys](https://console.groq.com/keys) |
| HuggingFace Router | OpenAI-compatible | 无免费月度额度（PRO $2/月）；按量需购Credits | Provider/account-specific | 4 declared / 0 explicit-free | in: text/image; out: text; tools | [keys](https://huggingface.co/settings/tokens) |
| 腾讯混元 | OpenAI-compatible | 100 万 tokens/年（控制台口径） | Provider/account-specific | - | in: text; out: text; tools | [keys](https://console.cloud.tencent.com/hunyuan/api-key) |
| Kilo Code | OpenAI-compatible | 免密免费池（isFree 模型实时拉取，无 key 可用；勿发敏感内容） | Provider/account-specific | 10 declared / 10 explicit-free | in: text; out: text; tools | [keys](https://kilo.ai) |
| LLM7.io | OpenAI-compatible | 匿名可调 turbo 档（gpt-oss:20b、gemma4:31b、mistral-Nemo-Instruct-2407）；pro 档需 key，按 token 计费 | Provider/account-specific | 3 declared / 3 explicit-free | in: text; out: text | [keys](https://llm7.io) |
| 小米 MiMo | OpenAI-compatible | 按量付费（注册赠 ¥10 体验金；官方限免活动另计） | Provider/account-specific | 3 declared / 0 explicit-free | in: text; out: text; tools | [keys](https://mimo.mi.com) |
| Mistral La Plateforme | OpenAI-compatible | Experiment 免费档（低速率，控制台激活） | Provider/account-specific | 2 declared / 0 explicit-free | in: text; out: text; tools | [keys](https://console.mistral.ai/api-keys) |
| 模力方舟（Gitee AI） | OpenAI-compatible | 每日 100 次免费调用（官方文档，跨模型共享总量；Gitee 账号登录） | 100 RPD | 11 declared / 11 explicit-free | in: text; out: text | [keys](https://moark.com) |
| 魔搭 ModelScope | OpenAI-compatible | 每日 2000 次免费调用（6 万+ 模型可选） | 2K RPD | 3 declared / 3 explicit-free | in: text; out: text; tools | [keys](https://modelscope.cn/my/tokens) |
| Nebius AI Studio | OpenAI-compatible | 1 个模型免费（qwen3-235b）；其余按量（新人有赠金） | Provider/account-specific | 1 declared / 1 explicit-free | in: text; out: text | [keys](https://studio.nebius.com) |
| Nscale | OpenAI-compatible | fair-use 免费层（2 个模型） | Provider/account-specific | 1 declared / 1 explicit-free | in: text; out: text | [keys](https://www.nscale.com) |
| NVIDIA NIM | OpenAI-compatible | 免费开发者额度约 40 RPM（build.nvidia.com，按账户积分） | 40 RPM | 13 declared / 13 explicit-free | in: text/image; out: text; tools | [keys](https://build.nvidia.com) |
| Ollama (本地) | OpenAI-compatible | 本地推理，无配额限制 | Provider/account-specific | - | in: text/image; out: text; tools | - |
| Ollama Cloud (托管) | OpenAI-compatible | 17 个模型免费（会话/每周限额） | Provider/account-specific | 2 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://ollama.com) |
| OpenCode Zen | OpenAI-compatible | 30+ 免费模型（-free 后缀），含 1M 上下文（免费、无卡） | Provider/account-specific | 3 declared / 3 explicit-free | in: text; out: text; tools | [keys](https://opencode.ai/zen) |
| OpenRouter | OpenAI-compatible | :free 后缀模型 $0；未累计购买 10 credits 时 20 RPM / 50 RPD | 20 RPM, 50 RPD | 1 declared / 0 explicit-free | in: text/image; out: text; tools | [keys](https://openrouter.ai/keys) |
| OVHcloud AI Endpoints | OpenAI-compatible | 匿名免费车道（实测 200、约 2 RPM 限速）；超出走 PAYG 牌价 | Provider/account-specific | 5 declared / 5 explicit-free | in: text; out: text | [keys](https://endpoints.ai.cloud.ovh.net) |
| 百度千帆 | OpenAI-compatible | ERNIE-Speed / ERNIE-Lite 系免费（控制台开通；RPM/TPM 见控制台） | Provider/account-specific | - | in: text; out: text; tools | [keys](https://console.bce.baidu.com/qianfan) |
| 通义千问（阿里云百炼） | OpenAI-compatible | 新人限时额度：每模型 100 万 tokens / 90 天（非持续免费层） | Provider/account-specific | 4 declared / 0 explicit-free | in: text; out: text; tools | [keys](https://bailian.console.aliyun.com) |
| Alibaba Model Studio (国际) | OpenAI-compatible | 5 个模型免费（qwen-flash 含 1M 上下文；新用户赠金） | Provider/account-specific | 2 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://www.alibabacloud.com/en/product/modelstudio) |
| Requesty | OpenAI-compatible | 免费模型 200 请求/天（免费层，需注册 key，官方口径） | Provider/account-specific | 4 declared / 4 explicit-free | in: text; out: text | [keys](https://app.requesty.ai/sign-up) |
| SambaNova Cloud | OpenAI-compatible | 免费层无需绑卡（表内两模型每模型约 200K tokens/天）；绑卡 Developer 档 20M tokens/天 | 20 RPD, 200K TPD | 4 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://cloud.sambanova.ai) |
| 硅基流动 SiliconFlow | OpenAI-compatible | L0 免费档 16 模型（账户级按模型限速，实名解锁） | Provider/account-specific | 2 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://cloud.siliconflow.cn/account/ak) |
| 讯飞星火 | OpenAI-compatible | Spark Lite 永久免费（并发/速率受限） | Provider/account-specific | 1 declared / 1 explicit-free | in: text; out: text | [keys](https://console.xfyun.cn) |
| Together AI | OpenAI-compatible | 无免费层（BYOK 按量付费） | Provider/account-specific | - | in: text; out: text; tools | [keys](https://api.together.ai/settings/api-keys) |
| Vercel AI Gateway | OpenAI-compatible | 每月含免费额度（免费子集模型、按模型限速；需绑支付方式） | Provider/account-specific | 2 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://vercel.com/ai-gateway) |
| xAI Grok | OpenAI-compatible | 3 个模型免费/每月赠金额度（需绑卡） | Provider/account-specific | 1 declared / 1 explicit-free | in: text/image; out: text; tools | [keys](https://console.x.ai) |
| 智谱 BigModel | OpenAI-compatible | GLM-4.5-Flash / GLM-4.7-Flash 完全免费（并发限速） | Provider/account-specific | 2 declared / 2 explicit-free | in: text; out: text; tools | [keys](https://open.bigmodel.cn/usercenter/apikeys) |

The source of truth is `internal/provider/registry/providers/`. A row is a routing declaration, not a promise that every account, region, or model is currently usable. Providers without a recurring free tier remain useful for BYOK routing and custom fallback chains.
