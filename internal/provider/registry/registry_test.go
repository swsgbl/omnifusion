package registry

import (
	"context"
	"sort"
	"strings"
	"testing"

	"github.com/swsgbl/omnifusion/internal/core/schema"
)

var expectedIDs = []string{
	"agnes", "ai21", "aionlabs", "amd", "anthropic", "ark", "cerebras", "chutes", "cloudflare", "cohere",
	"deepseek", "gemini", "glhf", "gonka", "groq", "huggingface", "hunyuan", "kilo", "llm7",
	"mimo", "mistral", "moark", "modelscope", "nebius", "nscale", "nvidia", "ollama", "ollama-cloud",
	"opencode-zen", "openrouter", "ovhcloud", "qianfan", "qwen", "qwen-intl", "requesty", "sambanova", "siliconflow", "spark",
	"together", "vercel", "xai", "zhipu",
}

// expectedKinds 声明非 openai_compat 的原生适配器。
var expectedKinds = map[string]string{
	"anthropic": KindAnthropic,
	"gemini":    KindGemini,
}

func TestLoadBuiltins(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	var ids []string
	for _, e := range entries {
		ids = append(ids, e.ID)
	}
	sort.Strings(ids)
	if strings.Join(ids, ",") != strings.Join(expectedIDs, ",") {
		t.Errorf("ids = %v, want %v", ids, expectedIDs)
	}
	for _, e := range entries {
		wantKind, native := expectedKinds[e.ID]
		if !native {
			wantKind = KindOpenAICompat
		}
		if e.Kind != wantKind {
			t.Errorf("%s: kind = %q, want %q", e.ID, e.Kind, wantKind)
		}
		if e.DisplayName == "" {
			t.Errorf("%s: missing display_name", e.ID)
		}
	}
}

func TestBuildAllWithDummyCreds(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	for _, e := range entries {
		creds := Credentials{Key: "dummy-key", Vars: map[string]string{"account_id": "acct123"}}
		if e.OptionalKey {
			creds.Key = ""
		}
		p, err := Build(e, creds)
		if err != nil {
			t.Errorf("Build(%s): %v", e.ID, err)
			continue
		}
		if p.Name() != e.ID {
			t.Errorf("%s: Name() = %q", e.ID, p.Name())
		}
		if p.HTTPClient() == nil {
			t.Errorf("%s: nil HTTP client", e.ID)
		}
	}
}

func TestBuildRejectsMissingKey(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	for _, e := range entries {
		if e.OptionalKey {
			continue
		}
		if _, err := Build(e, Credentials{}); err == nil {
			t.Errorf("Build(%s) with empty key should fail", e.ID)
		}
	}
}

func TestBuildCloudflareURLSubstitution(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	var e Entry
	found := false
	for _, cand := range entries {
		if cand.ID == "cloudflare" {
			e, found = cand, true
		}
	}
	if !found {
		t.Fatal("cloudflare entry not found")
	}

	if _, err := Build(e, Credentials{Key: "k"}); err == nil {
		t.Error("Build without account_id should fail")
	}

	p, err := Build(e, Credentials{Key: "k", Vars: map[string]string{"account_id": "acct123"}})
	if err != nil {
		t.Fatalf("Build: %v", err)
	}
	call, err := p.Translate(context.Background(), &schema.UnifiedRequest{
		Model:    "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
		Messages: []schema.Message{{Role: "user", Content: schema.NewTextContent("hi")}},
	})
	if err != nil {
		t.Fatalf("Translate: %v", err)
	}
	want := "https://api.cloudflare.com/client/v4/accounts/acct123/ai/v1/chat/completions"
	if call.URL != want {
		t.Errorf("URL = %q, want %q", call.URL, want)
	}
}

func TestBuildOpenRouterHeaders(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	var e Entry
	for _, cand := range entries {
		if cand.ID == "openrouter" {
			e = cand
		}
	}
	p, err := Build(e, Credentials{Key: "sk-or-test"})
	if err != nil {
		t.Fatalf("Build: %v", err)
	}
	call, err := p.Translate(context.Background(), &schema.UnifiedRequest{
		Model:    "openrouter/auto",
		Messages: []schema.Message{{Role: "user", Content: schema.NewTextContent("hi")}},
	})
	if err != nil {
		t.Fatalf("Translate: %v", err)
	}
	if got := call.Header.Get("Authorization"); got != "Bearer sk-or-test" {
		t.Errorf("Authorization = %q", got)
	}
	if got := call.Header.Get("HTTP-Referer"); got == "" {
		t.Error("HTTP-Referer missing")
	}
	if got := call.Header.Get("X-Title"); got != "OmniFusion" {
		t.Errorf("X-Title = %q", got)
	}
}

func TestStaticModels(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	counts := map[string]int{}
	for _, e := range entries {
		counts[e.ID] = len(e.StaticModels())
	}
	if counts["groq"] == 0 {
		t.Error("groq should declare static models")
	}
	if counts["ollama"] != 0 {
		t.Errorf("ollama static models = %d, want 0 (dynamic local catalog)", counts["ollama"])
	}
}

// TestAMDTokenFactoryContract 钉住 AMD Token Factory 的登记面。模型 id
// 大小写混排（DeepSeek-V4.1-Flash、Qwen3.8-Flash-Next…），必须与官方
// /models 逐字一致——改错一个字母路由就是 404；全部按每日免费额度登记
// 显式 0/0；它不是聚合面（429 是本账号限额，不该收敛到模型）。
func TestAMDTokenFactoryContract(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	var amd *Entry
	for i := range entries {
		if entries[i].ID == "amd" {
			amd = &entries[i]
		}
	}
	if amd == nil {
		t.Fatal("amd not declared")
	}
	wantCtx := map[string]int64{
		"DeepSeek-V4.1-Flash":   1048576,
		"DeepSeek-V4-Flash":     1048576,
		"Qwen3.8-27B":           262144,
		"Qwen4-35B-A3B":         1048576,
		"Qwen3.8-Flash-Next":    262144,
		"GLM-5.3-Flash":         262144,
		"Gemma-4-31B-IT":        262144,
		"MiMo-V2.6-Flash":       1048576,
		"Hy4-flash":             1048320,
		"MiniCPM-V-4.7-35B-A3B": 262144,
	}
	prices := amd.PriceIndex()
	gotCtx := map[string]int64{}
	for _, m := range amd.StaticModels() {
		gotCtx[m.ID] = m.ContextWindow
		if p, ok := prices[m.ID]; !ok || p.In != 0 || p.Out != 0 {
			t.Errorf("amd %s price = %+v ok=%v, want explicit free", m.ID, p, ok)
		}
	}
	if len(gotCtx) != len(wantCtx) {
		t.Errorf("amd declares %d models, want %d: %v", len(gotCtx), len(wantCtx), gotCtx)
	}
	for id, ctx := range wantCtx {
		if gotCtx[id] != ctx {
			t.Errorf("amd %s context = %d, want %d (missing = 0)", id, gotCtx[id], ctx)
		}
	}
	if amd.Aggregator {
		t.Error("amd must not be an aggregator: its 429 is the account's own limit")
	}
	if amd.KeyEnv != "AMD_API_KEY" || amd.BaseURL != "https://developer.amd.com.cn/radeon/api/v1" {
		t.Errorf("amd key_env/base_url = %q / %q", amd.KeyEnv, amd.BaseURL)
	}
}

// TestMoarkContract 钉住模力方舟（Gitee AI / moark.com）的登记面。模型 id
// 大小写混排（DeepSeek-V4.1-Flash-1214、qwen3.8-max…）来自官方公开
// /v1/models，必须逐字一致；全部按官方文档的每日 100 次免费额度登记显式
// 0/0；它不是聚合面（429 是本账号的每日限额，不该收敛到模型）。
func TestMoarkContract(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	var moark *Entry
	for i := range entries {
		if entries[i].ID == "moark" {
			moark = &entries[i]
		}
	}
	if moark == nil {
		t.Fatal("moark not declared")
	}
	want := map[string]bool{
		"DeepSeek-V4.1-Flash-1214": true,
		"DeepSeek-V4-Pro":          true,
		"GLM-5.4":                 true,
		"GLM-5.3-Flash":           true,
		"qwen3.8-flash":           true,
		"qwen3.8-max":             true,
		"kimi-k3.1-pro":           true,
		"MiniMax-M4":              true,
		"gemma-4-26B-A4B-it":      true,
		"hy4-flash":               true,
		"step-5":                  true,
	}
	prices := moark.PriceIndex()
	got := map[string]bool{}
	for _, m := range moark.StaticModels() {
		got[m.ID] = true
		if p, ok := prices[m.ID]; !ok || p.In != 0 || p.Out != 0 {
			t.Errorf("moark %s price = %+v ok=%v, want explicit free", m.ID, p, ok)
		}
	}
	if len(got) != len(want) {
		t.Errorf("moark declares %d models, want %d: %v", len(got), len(want), got)
	}
	for id := range want {
		if !got[id] {
			t.Errorf("moark missing model %s", id)
		}
	}
	if moark.Aggregator {
		t.Error("moark must not be an aggregator: its 429 is the account daily quota")
	}
	if moark.KeyEnv != "MOARK_API_KEY" || moark.BaseURL != "https://api.moark.com/v1" {
		t.Errorf("moark key_env/base_url = %q / %q", moark.KeyEnv, moark.BaseURL)
	}
}

// TestPriceIndex 验证登记定价的指针语义：显式 0/0 = 免费声明可查到，
// 省略 = 未登记（索引不含该模型）。
func TestPriceIndex(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	byID := map[string]Entry{}
	for _, e := range entries {
		byID[e.ID] = e
	}

	// 国内三件套：免费模型显式登记 0 价。
	if p, ok := byID["zhipu"].PriceIndex()["glm-4.5-flash"]; !ok || p.In != 0 || p.Out != 0 {
		t.Errorf("zhipu glm-4.5-flash price = %+v ok=%v, want explicit free", p, ok)
	}
	// anthropic：登记公开单价；未核实费率（opus-4-6）不登记。
	if p, ok := byID["anthropic"].PriceIndex()["claude-sonnet-4-5"]; !ok || p.In != 3 || p.Out != 15 {
		t.Errorf("anthropic sonnet-4-5 price = %+v ok=%v, want 3/15", p, ok)
	}
	// qwen4-max：官方百炼价格文档核对的北京地域牌价（USD/1M）。
	if p, ok := byID["qwen"].PriceIndex()["qwen4-max"]; !ok || p.In != 1.413 || p.Out != 4.24 {
		t.Errorf("qwen qwen4-max price = %+v ok=%v, want 1.413/4.24", p, ok)
	}
	if _, ok := byID["anthropic"].PriceIndex()["claude-opus-4-6"]; ok {
		t.Error("anthropic opus-4-6 should be unpriced (rate unverified)")
	}
	// openrouter/auto 是聚合路由，单价不定，不登记。
	if len(byID["openrouter"].PriceIndex()) != 0 {
		t.Error("openrouter should declare no prices (auto routing, variable)")
	}
}

func TestCapabilitiesPropagate(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatalf("Load: %v", err)
	}
	for _, e := range entries {
		p, err := Build(e, Credentials{Key: "k", Vars: map[string]string{"account_id": "a"}})
		if err != nil {
			t.Fatalf("Build(%s): %v", e.ID, err)
		}
		caps := p.Capabilities()
		if len(caps.InputModalities) == 0 {
			t.Errorf("%s: no input modalities declared", e.ID)
		}
		if !caps.SupportsInput("text") {
			t.Errorf("%s: text input not declared", e.ID)
		}
		// Interface assignability check against the frozen surface.
		var _ = p
	}
}

// TestSparkDeclaresNoTools 讯飞 Lite 不声明 tools（上游文档仅
// Ultra/Max 系支持 system/工具面）——注册表不夸大能力。
func TestSparkDeclaresNoTools(t *testing.T) {
	entries, err := Load()
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		if e.ID != "spark" {
			continue
		}
		for _, f := range e.Capabilities.Features {
			if f == "tools" {
				t.Error("spark must not declare tools (Lite tier)")
			}
		}
	}
}
