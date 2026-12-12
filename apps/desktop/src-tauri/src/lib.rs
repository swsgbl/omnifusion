// OmniFusion Desktop companion:
// - 网关进程管理（spawn/kill，仅管理自己拉起的实例；外部实例只观测）
// - /healthz 健康探测（纯 std TcpStream，零 HTTP 依赖）
// - `ofd gateway-key` 读取网关 key
// - 设置持久化（app_config_dir/settings.json）
// - 系统托盘：关闭/最小化都收托盘，左键直达（开/收窗口），菜单在右键；
//   开机自启（HKCU Run 键，静默启动带 --tray 不抢焦点）
// - i18n：detail/错误串输出中性码（managed/external/stopped/spawn_failed/early_exit/
//   health_timeout/not_managed/gateway_key_*），前端按语言映射；托盘文案经 set_language 切换

use serde::Serialize;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WindowEvent};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{NewWindowResponse, WebviewBuilder};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

mod clickthrough;

/// 本应用拉起的网关子进程句柄（None = 未管理任何实例）。
#[derive(Default)]
struct GatewayProc {
    child: Mutex<Option<Child>>,
}

#[derive(Serialize)]
struct StatusResult {
    running: bool,
    managed: bool,
    detail: String,
}

/// settings.json 路径（app_config_dir/omnifusion-desktop/settings.json）。
fn settings_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("app config dir: {e}"))?;
    Ok(dir.join("settings.json"))
}

/// 读 settings.json 并解析。容忍 UTF-8 BOM（外部工具常带——PowerShell 5.1
/// 的 `-Encoding UTF8` 就写 BOM，实测会让 serde 拒解析、设置整体回落默认）。
fn settings_read(app: &AppHandle) -> Option<Value> {
    let raw = std::fs::read_to_string(settings_path(app).ok()?).ok()?;
    let raw = raw.trim_start_matches('\u{feff}');
    serde_json::from_str(raw).ok()
}

/// 极简 HTTP GET（仅面向 127.0.0.1 明文端点）：返回响应体或 None。
fn http_get(base: &str, path: &str) -> Option<String> {
    let hostport = base
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/');
    let hostport = if hostport.contains(':') {
        hostport.to_string()
    } else {
        format!("{hostport}:80")
    };
    let mut stream = TcpStream::connect(&hostport).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {hostport}\r\nAccept: */*\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).ok()?;
    let ok = raw.starts_with("HTTP/1.1 200") || raw.starts_with("HTTP/1.0 200");
    if !ok {
        return None;
    }
    Some(raw.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default())
}

/// gateway_log_path 解析网关日志文件（安装目录 data/gateway.log）：
/// spawn 的网关 stdout/stderr 重定向到这里——无窗口进程的失败只有
/// 落盘才可见（冷启动早期退出排障的唯一线索）。
fn gateway_log_path() -> Result<std::path::PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let dir = exe
        .parent()
        .ok_or("current_exe has no parent")?
        .join("data");
    std::fs::create_dir_all(&dir).map_err(|e| format!("mkdir {dir:?}: {e}"))?;
    Ok(dir.join("gateway.log"))
}

/// 读取日志尾部（early_exit/超时错误里附上，排障关键）。
fn log_tail(path: &std::path::Path, max: usize) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else {
        return String::new();
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let start = len.saturating_sub(max as u64);
    if f.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut buf = String::new();
    let _ = f.read_to_string(&mut buf);
    buf.trim().to_string()
}

/// 无窗口启动辅助：stdout/stderr 重定向到日志文件（无窗口进程的
/// 失败只有落盘才可见）。
fn spawn_no_window(bin: &str, args: &[String], log: Option<&std::path::Path>) -> Result<Child, String> {
    let mut cmd = Command::new(bin);
    cmd.args(args).stdin(Stdio::null());
    match log {
        Some(path) => {
            let f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("open log {path:?}: {e}"))?;
            let err = f.try_clone().map_err(|e| format!("clone log fd: {e}"))?;
            cmd.stdout(Stdio::from(f)).stderr(Stdio::from(err));
        }
        None => {
            cmd.stdout(Stdio::null()).stderr(Stdio::null());
        }
    }
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map_err(|e| format!("spawn_failed: {bin}: {e}"))
}

/// resolve_bin 解析 ofd 可执行路径：用户设置优先；为空时先找安装目录
/// 捆绑副本（tauri resources 的 bin/ofd.exe——桌面安装包自带网关，小白
/// 无需单独下载），再回落 PATH 解析。
fn resolve_bin(app: &AppHandle, bin: &str) -> String {
    let bin = bin.trim();
    if !bin.is_empty() {
        return bin.to_string();
    }
    if let Ok(dir) = app.path().resource_dir() {
        let bundled = dir.join(if cfg!(windows) { "bin/ofd.exe" } else { "bin/ofd" });
        if bundled.is_file() {
            return bundled.to_string_lossy().to_string();
        }
    }
    if cfg!(windows) { "ofd.exe".into() } else { "ofd".into() }
}

#[tauri::command]
fn gateway_status(
    base: String,
    state: tauri::State<GatewayProc>,
) -> StatusResult {
    // 点击穿透自愈：外部覆盖层工具可能给本进程窗口挂 WS_EX_TRANSPARENT
    // （鼠标整窗穿透、键盘正常——"点什么都没反应"）。每轮轮询剥一次。
    if cfg!(windows) {
        clickthrough::heal();
    }
    let mut managed = false;
    if let Ok(mut guard) = state.child.lock() {
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(Some(_)) => *guard = None, // 已退出：回收句柄
                Ok(None) => managed = true,
                Err(_) => *guard = None,
            }
        }
    }
    let running = http_get(&base, "/healthz").is_some();
    StatusResult {
        running,
        managed,
        detail: match (running, managed) {
            (true, true) => "managed".into(),
            (true, false) => "external".into(),
            (false, _) => "stopped".into(),
        },
    }
}

// async（线程池执行）而非同步命令：健康等待最长 20s，同步命令会占住
// 主线程——期间整个窗口事件与其余 invoke 全部冻结（状态栏假死）。
#[tauri::command]
async fn gateway_start(
    app: AppHandle,
    bin: String,
    config: String,
    base: String,
    state: tauri::State<'_, GatewayProc>,
) -> Result<String, String> {
    let bin = resolve_bin(&app, &bin);
    if http_get(&base, "/healthz").is_some() {
        return Ok("already-running".into());
    }
    // config 留空时默认吃安装目录自带的 config.yaml（若有）：用户把自定义
    // provider/模型写在那里即可被桌面端启动的网关识别，不必进设置填路径。
    let config = if !config.trim().is_empty() {
        config.trim().to_string()
    } else {
        let mut eff = String::new();
        if let Ok(dir) = app.path().resource_dir() {
            let def = dir.join("config.yaml");
            if def.is_file() {
                eff = def.to_string_lossy().to_string();
            }
        }
        eff
    };
    let mut args: Vec<String> = Vec::new();
    if !config.is_empty() {
        args.push("-config".into());
        args.push(config);
    }
    // 网关日志落盘（安装目录 data/gateway.log）：无窗口进程的失败
    // 只有在这里才可见；早退/超时错误附尾部原文。
    let log_path = gateway_log_path()?;
    let _ = std::fs::write(&log_path, b""); // 每次启动截断，尾部即本次
    let child = spawn_no_window(&bin, &args, Some(&log_path))?;
    let pid = child.id();
    {
        let mut guard = state.child.lock().map_err(|e| e.to_string())?;
        *guard = Some(child);
    }
    // 早退检测：300ms 内即退出多半是二进制/配置路径问题。
    std::thread::sleep(Duration::from_millis(300));
    {
        let mut guard = state.child.lock().map_err(|e| e.to_string())?;
        if let Some(c) = guard.as_mut() {
            if let Ok(Some(status)) = c.try_wait() {
                *guard = None;
                return Err(format!(
                    "early_exit: code={} {}",
                    status.code().unwrap_or(-1),
                    log_tail(&log_path, 600)
                ));
            }
        }
    }
    // 健康等待：20s——重启后首次运行要过杀毒扫描，冷启动可能远超
    // 之前 8s 的窗口（进程活着就继续等；超时不杀，状态栏会自行追上）。
    for _ in 0..100 {
        if http_get(&base, "/healthz").is_some() {
            return Ok(format!("started (pid={pid})"));
        }
        // 等待期间若进程退出，立即报早退而非干等满窗。
        {
            let mut guard = state.child.lock().map_err(|e| e.to_string())?;
            if let Some(c) = guard.as_mut() {
                if let Ok(Some(status)) = c.try_wait() {
                    *guard = None;
                    return Err(format!(
                        "early_exit: code={} {}",
                        status.code().unwrap_or(-1),
                        log_tail(&log_path, 600)
                    ));
                }
            }
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(format!("health_timeout: {}", log_tail(&log_path, 600)))
}

#[tauri::command]
fn gateway_stop(state: tauri::State<GatewayProc>) -> Result<String, String> {
    let mut guard = state.child.lock().map_err(|e| e.to_string())?;
    match guard.take() {
        Some(mut child) => {
            let pid = child.id();
            child.kill().map_err(|e| format!("kill: {e}"))?;
            let _ = child.wait();
            Ok(format!("stopped (pid={pid})"))
        }
        None => Err("not_managed".into()),
    }
}

/// check_updates 代理网关的更新检查快照（壳与网关跨源，JS 不可直
/// fetch——8f1b5e2 教训）。任何失败返回 Ok(None) 让徽标静默（内嵌页
/// 横幅是主提醒面）。
#[tauri::command]
fn check_updates(app: AppHandle, base: String) -> Result<Option<Value>, String> {
    let bin = resolve_bin(&app, "");
    let mut cmd = Command::new(&bin);
    cmd.arg("gateway-key")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = match cmd.output() {
        Ok(o) => o,
        Err(_) => return Ok(None),
    };
    let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if key.is_empty() {
        return Ok(None);
    }
    let path = format!("/dashboard/api/update?key={key}");
    let raw = match http_get(&base, &path) {
        Some(r) => r,
        None => return Ok(None),
    };
    Ok(serde_json::from_str::<Value>(&raw).ok())
}

/// app_info 返回真实版本信息供「关于」页展示：桌面端版本取自 Tauri
/// 打包元数据（compile-time），网关版本由捆绑的 ofd --version 实时读取
///（读不到则为 null，例如二进制缺失）。
#[tauri::command]
fn app_info(app: AppHandle) -> Value {
    let desktop = app.package_info().version.to_string();
    let bin = resolve_bin(&app, "");
    let mut cmd = Command::new(&bin);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let gateway = cmd
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty());
    serde_json::json!({
        "desktop": desktop,
        "gateway": gateway,
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    })
}

#[tauri::command]
fn fetch_gateway_key(app: AppHandle, bin: String) -> Result<String, String> {
    let bin = resolve_bin(&app, &bin);
    let mut cmd = Command::new(&bin);
    cmd.arg("gateway-key")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().map_err(|e| format!("spawn_failed: {bin} gateway-key: {e}"))?;
    if !out.status.success() {
        return Err(format!("gateway_key_failed: code={}", out.status.code().unwrap_or(-1)));
    }
    let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if key.is_empty() {
        return Err("gateway_key_empty".into());
    }
    Ok(key)
}

#[tauri::command]
fn load_settings(app: AppHandle) -> Result<Value, String> {
    // 文件缺失或解析失败都回 Null（前端用默认值 + 自愈重读 key）；
    // 解析失败不再把错误抛给 UI 当故障吓人。
    Ok(settings_read(&app).unwrap_or(Value::Null))
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Value) -> Result<(), String> {
    let path = settings_path(&app)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("mkdir {dir:?}: {e}"))?;
    }
    let body = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, body).map_err(|e| format!("write {path:?}: {e}"))
}

/// settings_bool 读布尔旗标。缺省即 default——「用户没表过态」与「明确选
/// 了否」是两回事：自启默认开，但用户关掉后永不翻案（下次启动不再自启）。
fn settings_bool(app: &AppHandle, key: &str, default: bool) -> bool {
    settings_read(app)
        .and_then(|v| v.get(key).and_then(|b| b.as_bool()))
        .unwrap_or(default)
}

/// settings_put_bool 只改一个键、合并写回（save_settings 整体替换是壳
/// 前端的入口；Rust 侧的旗标走合并，避免盖掉前端存的 bin/base/key）。
/// 现文件解析失败时**报错不写**——不能让一次开关把用户设置整个冲掉。
fn settings_put_bool(app: &AppHandle, key: &str, value: bool) -> Result<(), String> {
    let path = settings_path(app)?;
    let mut root: Value = match std::fs::read_to_string(&path) {
        Ok(raw) => {
            let raw = raw.trim_start_matches('\u{feff}');
            match serde_json::from_str(raw) {
                Ok(v) => v,
                Err(e) => return Err(format!("settings unparsable; not overwriting: {e}")),
            }
        }
        Err(_) => serde_json::json!({}), // 首次：空对象起步
    };
    if !root.is_object() {
        return Err("settings is not an object; not overwriting".into());
    }
    root[key] = Value::Bool(value);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("mkdir {dir:?}: {e}"))?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {path:?}: {e}"))
}

// --- 开机自启（macOS Login Items 理念）---
//
// 默认开、两处可关（托盘勾选项 + 设置页通用卡）；Run 键由应用在每次
// 启动时自愈重写（改名/挪目录后自动指向新路径），不由安装器硬编码。
// 自启拉起带 --tray：静默驻留托盘不出窗口，不抢登录后的焦点（登录项
// 惯例）；手动启动（无 --tray）照常开窗。

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const RUN_VALUE: &str = "OmniFusion Desktop";

fn autostart_enabled(app: &AppHandle) -> bool {
    settings_bool(app, "autostart", true)
}

/// autostart_ensure 让 Run 键与设置一致（幂等）：开→写入带 --tray 的
/// 引用路径；关→删除残留（手动加过的旧条目也一并清）。
fn autostart_ensure(app: &AppHandle) {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE};
        let hkcu = winreg::RegKey::predef(HKEY_CURRENT_USER);
        let Ok(key) = hkcu.open_subkey_with_flags(RUN_KEY, KEY_QUERY_VALUE | KEY_SET_VALUE) else {
            return;
        };
        if autostart_enabled(app) {
            let Ok(exe) = std::env::current_exe() else { return };
            let val = format!("\"{}\" --tray", exe.display());
            let _ = key.set_value(RUN_VALUE, &val);
        } else {
            let _ = key.delete_value(RUN_VALUE); // 本就不存在=已是期望态
        }
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// autostart_toggle 翻转并持久化，返回新状态。托盘勾选项与设置页共用
/// 这一条路径（勾选态的唯一真相是 settings.json）。
fn autostart_toggle(app: &AppHandle) -> Result<bool, String> {
    let next = !autostart_enabled(app);
    settings_put_bool(app, "autostart", next)?;
    autostart_ensure(app);
    rebuild_tray_menu(app, &initial_lang(app)).map_err(|e| e.to_string())?;
    Ok(next)
}

#[tauri::command]
fn autostart_get(app: AppHandle) -> bool {
    autostart_enabled(&app)
}

#[tauri::command]
fn autostart_set(app: AppHandle, enable: bool) -> Result<bool, String> {
    settings_put_bool(&app, "autostart", enable)?;
    autostart_ensure(&app);
    rebuild_tray_menu(&app, &initial_lang(&app)).map_err(|e| e.to_string())?;
    Ok(enable)
}

/// key_add 在一个可见控制台窗口里运行 `ofd key add <provider>`（密钥
/// 录入是交互式隐藏输入，必须让用户看见终端；与网关进程无关——落盘
/// 即持久，网关下次取 key 时生效）。fire-and-forget：不等待退出，控制
/// 台由用户完成输入后自行关闭。全局 flag（-config）在子命令之前，
/// 与 gateway_start 的参数序一致。
#[tauri::command]
fn key_add(app: AppHandle, bin: String, config: String, provider: String) -> Result<(), String> {
    if provider.trim().is_empty() {
        return Err("key_add_provider_empty".into());
    }
    let bin = resolve_bin(&app, &bin);
    let mut cmd = Command::new(&bin);
    if !config.trim().is_empty() {
        cmd.arg("-config").arg(config.trim());
    }
    cmd.arg("key").arg("add").arg(provider.trim());
    #[cfg(windows)]
    cmd.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE：可见交互控制台（密钥隐藏输入）
    cmd.spawn().map_err(|e| format!("spawn_failed: {bin} key add: {e}"))?;
    Ok(())
}

/// keys_meta 代理网关 /dashboard/api/keys（38 家注册表清单+申请页）：
/// 壳的设置-密钥下拉据此动态填充（旧版硬编码 24 家已退役——新厂商
/// 不再漏）。网关 key 由 fetch_gateway_key 同款路径现取；网关未起
/// 返回空数组，壳侧 fallback 到静态骨架。
#[tauri::command]
fn keys_meta(app: AppHandle, bin: String, base: String) -> Value {
    let bin = resolve_bin(&app, &bin);
    let mut cmd = Command::new(&bin);
    cmd.arg("gateway-key")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let key = match cmd.output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => String::new(),
    };
    if key.is_empty() {
        return serde_json::json!({ "keys": [] });
    }
    let path = format!("/dashboard/api/keys?key={key}");
    match http_get(&base, &path) {
        Some(raw) => serde_json::from_str::<Value>(&raw)
            .unwrap_or_else(|_| serde_json::json!({ "keys": [] })),
        None => serde_json::json!({ "keys": [] }),
    }
}

/// client_connect 在可见控制台窗口运行 `ofd connect <cli>`：把网关
/// 地址与令牌确定性写入目标 CLI 的标准配置（备份原文件，控制台显示
/// 写到哪了）。fire-and-forget，同 key_add 的形态。
#[tauri::command]
fn client_connect(app: AppHandle, bin: String, config: String, cli: String) -> Result<(), String> {
    let cli = cli.trim().to_string();
    if !["claude", "codex", "gemini", "opencode", "pi"].contains(&cli.as_str()) {
        return Err("client_connect_invalid".into());
    }
    let bin = resolve_bin(&app, &bin);
    let mut cmd = Command::new(&bin);
    if !config.trim().is_empty() {
        cmd.arg("-config").arg(config.trim());
    }
    cmd.arg("connect").arg(&cli);
    #[cfg(windows)]
    cmd.creation_flags(0x0000_0010); // CREATE_NEW_CONSOLE：可见控制台（展示写入结果与备份路径）
    cmd.spawn().map_err(|e| format!("spawn_failed: {bin} connect: {e}"))?;
    Ok(())
}

// --- dashboard 子 webview：替代 iframe 的内嵌方案 ---
//
// WebView2 已知缺陷：跨源 iframe（tauri.localhost 壳 × 127.0.0.1 网关）
// 不接收键盘输入——键击留在壳文档，输入框"打不了字"。子 webview 是
// 独立的原生 WebView2 实例（与壳同级的键盘/IME 焦点通道），从根本上
// 绕开该缺陷。坐标为壳 CSS 逻辑像素（frameWrap 的 getBoundingClientRect
// 直传）；Tauri 的 Logical 类型内部按 scale factor 折算。

/// open_signup 在系统默认浏览器打开该厂商的"申请密钥"官方页（注册表
/// signup_url 声明；一键抵达，免用户搜官网）。
#[tauri::command]
fn open_signup(url: String) -> Result<(), String> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("open_signup_bad_url".into());
    }
    #[cfg(windows)]
    let out = Command::new("cmd").args(["/C", "start", "", url]).creation_flags(CREATE_NO_WINDOW).output();
    #[cfg(not(windows))]
    let out = Command::new("xdg-open").arg(url).output();
    match out {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("open_signup: {e}")),
    }
}

/// dash_recreate 销毁并重建子 webview（停→起转换的首选路径）。长时间
/// 隐藏的 webview 会被 WebView2 挂起：对它 eval 自导航无响应（实测页面
/// 一次都不加载）、宿主侧 Navigate 又会毒化 IPC 分发。新建控制器在
/// 创建时原生加载 URL——这是被反复验证可靠的唯一加载路径。
#[tauri::command]
async fn dash_recreate(app: AppHandle, url: String, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    if let Some(old) = app.get_webview("dash") {
        let _ = old.close();
    }
    // close 的实际清理在事件循环上异步完成，稍等再建，避免同名冲突。
    std::thread::sleep(Duration::from_millis(150));
    dash_create_inner(&app, url, x, y, w, h)?;
    Ok(())
}

/// dash_create 幂等创建子 webview（Windows 在同步命令/事件回调里创建
/// 会死锁——官方要求 async 命令，故本命令为 async）。
#[tauri::command]
async fn dash_create(app: AppHandle, url: String, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    dash_create_inner(&app, url, x, y, w, h)
}

fn dash_create_inner(app: &AppHandle, url: String, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    if let Some(win) = app.get_window("main") {
        if app.get_webview("dash").is_none() {
            let parsed: tauri::Url = url.parse().map_err(|e| format!("parse url: {e}"))?;
            let wv = win
                .add_child(
                    WebviewBuilder::new("dash", WebviewUrl::External(parsed))
                        // 密钥页「去申请 ↗」等 target=_blank 外链：WebView2 默认
                        // 静默丢弃弹窗请求（点了没反应）。这里接管弹窗事件，
                        // 交给系统默认浏览器打开，再拒绝应用内新窗口。
                        .on_new_window(|url, _features| {
                            let u = url.to_string();
                            #[cfg(windows)]
                            let _ = Command::new("cmd")
                                .args(["/C", "start", "", &u])
                                .creation_flags(CREATE_NO_WINDOW)
                                .spawn();
                            #[cfg(not(windows))]
                            let _ = Command::new("xdg-open").arg(&u).spawn();
                            NewWindowResponse::Deny
                        }),
                    LogicalPosition::new(x, y),
                    LogicalSize::new(w.max(1.0), h.max(1.0)),
                )
                .map_err(|e| format!("add_child: {e}"))?;
            // 创建即隐藏：可见性由 refresh() 按网关状态统一管理。
            let _ = wv.hide();
        }
    }
    dash_layout(app.clone(), x, y, w, h)
}

/// dash_layout 让子 webview 精确覆盖壳的 frameWrap 区域（窗口缩放/
/// 布局变化时由前端 ResizeObserver 驱动）。
#[tauri::command]
fn dash_layout(app: AppHandle, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    if let Some(wv) = app.get_webview("dash") {
        wv.set_position(LogicalPosition::new(x, y))
            .map_err(|e| format!("set_position: {e}"))?;
        wv.set_size(LogicalSize::new(w.max(1.0), h.max(1.0)))
            .map_err(|e| format!("set_size: {e}"))?;
    }
    Ok(())
}

/// dash_navigate 切换子 webview 的页面。**不用宿主侧 load_url/navigate**
/// ——实测在活动 webview 上调 WebView2 的 Navigate 会破坏整条 IPC 命令
/// 分发（所有 invoke 开始被拒"Command ... not found"，壳的点击/轮询全灭
/// 而子页照常；2026-09-25 时间线实锤：healthz 恰死在用户点击页签那一刻）。
/// 改为向子页注入 location.href 自导航——浏览器自己发起的导航不经过宿主
/// 的 Navigate 通道。焦点补交仍由前端延时调 dash_focus。
#[tauri::command]
fn dash_navigate(app: AppHandle, url: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview("dash") {
        let js = format!(
            "(function(){{ try {{ if (location.href !== {u}) location.href = {u}; }} catch(e) {{}} }})()",
            u = serde_json::to_string(&url).unwrap_or_else(|_| format!("\"{url}\""))
        );
        wv.eval(js).map_err(|e| format!("eval navigate: {e}"))?;
    }
    Ok(())
}

/// dash_focus 把键盘焦点交给子 webview（WebView2 多控制器布局需要宿主
/// 主动 MoveFocus）。同步命令天然在主线程执行——与 dash_visible 的
/// set_focus 同一已验证机制。
#[tauri::command]
fn dash_focus(app: AppHandle) -> Result<(), String> {
    if let Some(wv) = app.get_webview("dash") {
        return wv.set_focus().map_err(|e| format!("focus: {e}"));
    }
    Ok(())
}

/// dash_visible 网关未运行时隐藏子 webview（露出壳的引导遮罩）。
/// 注意：显示时**不**在这里立即 set_focus——长时间隐藏的 webview 会被
/// WebView2 挂起，show 后紧接着 MoveFocus 实测会毒化整条 IPC 响应通路
/// （请求活着、响应全部丢失：徽标冻结、页面不显示、"command not found"
/// 表象，2026-09-25 用户侧实录）。焦点交给前端在显示 1.2s/3s 后经
/// dash_focus 补（那时 webview 已恢复）。
#[tauri::command]
fn dash_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    let Some(wv) = app.get_webview("dash") else {
        return Ok(());
    };
    let r = if visible { wv.show() } else { wv.hide() };
    if let Some(state) = app.try_state::<DashShown>() {
        state.0.store(visible, std::sync::atomic::Ordering::Relaxed);
    }
    r.map_err(|e| format!("visible: {e}"))
}

/// 子 webview 当前是否处于显示态（窗口激活事件据此决定是否归还键盘焦点）。
struct DashShown(std::sync::atomic::AtomicBool);

/// bust_stale_shell_cache：**仅当版本变化时**物理清除 WebView2 缓存。
/// 2026-09-25 实测：每次启动都删缓存会在上一实例的 WebView2 进程还占用
/// 时损坏新会话的自定义协议（ipc://localhost）——新装应用连 invoke 分发
/// 都立即失效（"Command ... not found"、轮询/页面全死）。只在升级后清
/// 一次，正常重启不再碰缓存。
fn bust_stale_shell_cache() {
    let Some(ld) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let base = std::path::Path::new(&ld).join("com.omnifusion.desktop");
    let marker = base.join(".shell-version");
    let cur = env!("CARGO_PKG_VERSION");
    if std::fs::read_to_string(&marker).unwrap_or_default() == cur {
        return; // 版本没变：不动缓存
    }
    for sub in [
        "EBWebView/Default/Cache",
        "EBWebView/Default/Code Cache",
        "EBWebView/Cache",
        "EBWebView/Code Cache",
        "EBWebView/Service Worker",
    ] {
        let _ = std::fs::remove_dir_all(base.join(sub));
    }
    let _ = std::fs::create_dir_all(&base);
    let _ = std::fs::write(&marker, cur);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    bust_stale_shell_cache();
    tauri::Builder::default()
        // 单实例：二次启动不再开新进程（多实例会各自拉网关抢端口、多个托盘
        // 图标），而是唤起已有主窗口。
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            reveal_main_window(app);
        }))
        .manage(GatewayProc::default())
        .manage(DashShown(std::sync::atomic::AtomicBool::new(false)))
        .manage(GatewayUp(std::sync::atomic::AtomicBool::new(false)))
        .invoke_handler(tauri::generate_handler![
            gateway_status,
            gateway_start,
            gateway_stop,
            fetch_gateway_key,
            load_settings,
            save_settings,
            set_language,
            key_add,
            keys_meta,
            client_connect,
            dash_create,
            dash_recreate,
            dash_layout,
            dash_navigate,
            dash_visible,
            dash_focus,
            open_signup,
            check_updates,
            app_info,
            autostart_get,
            autostart_set,
            tray_gateway
        ])
        .setup(|app| {
            build_tray(app)?;
            // 开机自启登记（默认开）：启动时自愈 Run 键——路径变化/用户
            // 手动删过都会被重写回设置里的状态。幂等，失败不阻塞启动。
            autostart_ensure(app.handle());
            // 静默启动（Run 键带 --tray）：登录项惯例——开机自动拉起的
            // 应用不出窗口抢焦点，驻留托盘；手动启动（无 --tray）照常开窗。
            if std::env::args().any(|a| a == "--tray") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            // 最小化→托盘：任务栏的最小化在 ≤500ms 内转隐藏（窗口收进
            // 右下角托盘，与关闭同待遇）。纯 Win32（EnumWindows + SW_HIDE，
            // 见 clickthrough::tuck_minimized）——后台线程直调 tauri 窗口
            // API 实测不生效，主线程闭包里调 getter 实测自锁，两个坑都绕开。
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(500));
                clickthrough::tuck_minimized();
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    // 关闭 = 收进托盘；真正退出走托盘菜单「退出」。
                    let _ = window.hide();
                    api.prevent_close();
                }
                // 窗口重新激活（alt-tab/任务栏/托盘唤起）时把键盘焦点归还给
                // 可见中的子 webview。注意不在这里直接调 set_focus：窗口事件
                // 处理器里内联 MoveFocus（COM 同步调用）会在 WM_ACTIVATE 的
                // 派发点重入事件循环——用户拖拽缩放窗口即挂死（v0.1.14 实录
                // 2026-09-24 AppHang）。改为发事件给壳，由壳在安全泵点延时
                // 调 dash_focus。
                WindowEvent::Focused(true) => {
                    let app = window.app_handle().clone();
                    let shown = app
                        .try_state::<DashShown>()
                        .map(|s| s.0.load(std::sync::atomic::Ordering::Relaxed))
                        .unwrap_or(false);
                    if shown {
                        use tauri::Emitter;
                        let _ = app.emit("ofd://activ", ());
                    }
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running OmniFusion Desktop");
}

/// 托盘菜单（zh/en）：macOS 菜单栏应用的分组惯例——窗口动作 / 网关动作 /
/// 偏好（自启勾选、更新、关于）/ 退出，组间分隔线。勾选态的唯一真相是
/// settings.json（rebuild 每次现读，改了设置立刻反映）。
fn rebuild_tray_menu(app: &AppHandle, lang: &str) -> Result<(), Box<dyn std::error::Error>> {
    let gateway_up = app
        .try_state::<GatewayUp>()
        .map(|s| s.0.load(std::sync::atomic::Ordering::Relaxed))
        .unwrap_or(false);
    let zh = lang.starts_with("zh");
    let (l_show, l_chat, l_gw, l_auto, l_update, l_about, l_quit) = if zh {
        (
            "显示主窗口",
            "打开对话",
            if gateway_up { "停止网关" } else { "启动网关" },
            "开机自启",
            "检查更新",
            "关于 OmniFusion",
            "退出",
        )
    } else {
        (
            "Show Main Window",
            "Open Chat",
            if gateway_up { "Stop Gateway" } else { "Start Gateway" },
            "Launch at Login",
            "Check for Updates",
            "About OmniFusion",
            "Quit",
        )
    };
    let show = MenuItem::with_id(app, "show", l_show, true, None::<&str>)?;
    let chat = MenuItem::with_id(app, "chat", l_chat, true, None::<&str>)?;
    let gw = MenuItem::with_id(app, "gateway", l_gw, true, None::<&str>)?;
    let auto = CheckMenuItem::with_id(app, "autostart", l_auto, true, autostart_enabled(app), None::<&str>)?;
    let update = MenuItem::with_id(app, "update", l_update, true, None::<&str>)?;
    let about = MenuItem::with_id(app, "about", l_about, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", l_quit, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let items: [&dyn tauri::menu::IsMenuItem<tauri::Wry>; 10] =
        [&show, &chat, &sep1, &gw, &sep2, &auto, &update, &about, &sep3, &quit];
    let menu = Menu::with_items(app, &items)?;
    app.tray_by_id("omnifusion-tray")
        .ok_or("tray not found")?
        .set_menu(Some(menu))?;
    Ok(())
}

/// 唤起主窗口：先纯 Win32 SW_RESTORE（处理「最小化」与「最小化+已隐藏」
/// 组合态——tauri 的 unminimize 对组合态实测唤不回），再走 tauri 链补
/// show/focus。前台被其它进程占着时 SetForegroundWindow 会被锁，用置顶
/// 一拍把窗口带到最前。
fn reveal_main_window(app: &AppHandle) {
    clickthrough::restore_main();
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        let _ = w.set_always_on_top(true);
        let _ = w.set_always_on_top(false);
    }
}

/// 启动时从 settings.json 读 lang；缺失/auto 先按 en，前端加载后立刻校正。
fn initial_lang(app: &AppHandle) -> String {
    let lang = settings_read(app)
        .and_then(|v| v.get("lang").and_then(|l| l.as_str()).map(str::to_string));
    match lang.as_deref() {
        Some(l) if l.starts_with("zh") || l.starts_with("en") => l.to_string(),
        _ => "en".into(),
    }
}

/// 网关运行态（托盘菜单标签用）。**不在后台线程探测/重建菜单**——muda 菜单
/// 操作必须发生在主线程，跨线程 set_menu 实测会把主线程拖死（整个 IPC 假
/// 死、状态栏冻结）。状态的唯一来源是壳的 3s 轮询：变化时调 tray_gateway。
struct GatewayUp(std::sync::atomic::AtomicBool);

#[tauri::command]
fn tray_gateway(app: AppHandle, up: bool) -> Result<(), String> {
    let changed = app
        .try_state::<GatewayUp>()
        .map(|s| s.0.swap(up, std::sync::atomic::Ordering::Relaxed) != up)
        .unwrap_or(false);
    if changed {
        rebuild_tray_menu(&app, &initial_lang(&app)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn set_language(app: AppHandle, lang: String) -> Result<(), String> {
    let lang = if lang.starts_with("zh") { "zh" } else { "en" };
    rebuild_tray_menu(&app, lang).map_err(|e| e.to_string())
}

/// 组装系统托盘。网关启停/检查更新不在 Rust 侧重复实现——发给壳
/// （ofd://tray 事件），由壳走既有 startGw/停止/更新徽标逻辑（带 settings）。
fn build_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let icon = app
        .default_window_icon()
        .ok_or("no default window icon")?
        .clone();
    TrayIconBuilder::with_id("omnifusion-tray")
        .icon(icon)
        .tooltip("OmniFusion Desktop")
        // macOS 菜单栏范式：左键直达（开/收主窗口），完整菜单给右键——
        // 用户「点托盘没反应」的根因就是左键被菜单占住。
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(w) = app.get_webview_window("main") {
                    let visible = w.is_visible().unwrap_or(false);
                    let minimized = w.is_minimized().unwrap_or(false);
                    let focused = w.is_focused().unwrap_or(false);
                    if visible && !minimized && focused {
                        let _ = w.hide(); // 对开即合：再点一下=收起
                    } else {
                        reveal_main_window(app); // 隐藏/最小化/失焦→带到最前
                    }
                }
            }
        })
        .on_menu_event(|app, event| {
            use tauri::Emitter;
            match event.id.as_ref() {
                "show" => reveal_main_window(app),
                "chat" => {
                    reveal_main_window(app);
                    let _ = app.emit("ofd://tray", "open-chat");
                }
                "autostart" => {
                    let _ = autostart_toggle(app);
                }
                "about" => {
                    reveal_main_window(app);
                    let _ = app.emit("ofd://tray", "open-about");
                }
                "gateway" => {
                    reveal_main_window(app);
                    // 壳知道真实状态（含外部实例）——由它决定启动还是停止。
                    let _ = app.emit("ofd://tray", "gateway-toggle");
                }
                "update" => {
                    reveal_main_window(app);
                    let _ = app.emit("ofd://tray", "check-update");
                }
                "quit" => {
                    // 退出前停掉本应用拉起的网关子进程：否则留下孤儿 ofd.exe 占着
                    // 端口，下次启动状态栏显示「外部启动」且停止按钮不可用。只动
                    // 自己管理的实例（外部/CLI 启动的网关不属于本应用生命周期）。
                    if let Some(state) = app.try_state::<GatewayProc>() {
                        if let Ok(mut guard) = state.child.lock() {
                            if let Some(mut child) = guard.take() {
                                let _ = child.kill();
                                let _ = child.wait();
                            }
                        }
                    }
                    app.exit(0)
                }
                _ => {}
            }
        })
        .build(app)?;
    rebuild_tray_menu(&app.handle(), &initial_lang(&app.handle()))?;
    Ok(())
}
