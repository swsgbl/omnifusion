// OmniFusion Desktop companion:
// - 网关进程管理（spawn/kill，仅管理自己拉起的实例；外部实例只观测）
// - /healthz 健康探测（纯 std TcpStream，零 HTTP 依赖）
// - `ofd gateway-key` 读取网关 key；`ofd connect/disconnect` 应用内执行
// - 设置持久化（app_config_dir/settings.json）
// - 系统托盘（macOS 菜单栏应用范式）：左键直达（显示/收起），右键分组
//   菜单；关闭按钮按设置收进托盘 / 退出 / 每次询问；最小化收托盘；
//   开机自启（HKCU Run 键，静默启动带 --tray：不出窗、不占前台）；
//   托盘图标自动常驻任务栏可见区（NotifyIconSettings IsPromoted）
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

/// 壳的生命周期日志（data/shell.log，与 gateway.log 同目录）：启动、自启
/// 登记、托盘点击、唤起/收起、关闭请求各落一行。壳没有任何可见的控制台，
/// 用户报「点了托盘没反应」时这是唯一能还原现场的物证。只追加不刷屏：
/// 鼠标悬停类的托盘事件不记。
fn trace(line: &str) {
    use std::io::Write;
    let Ok(log) = gateway_log_path() else { return };
    let path = log.with_file_name("shell.log");
    let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) else {
        return;
    };
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let _ = writeln!(f, "{ms} {line}");
}

/// 启动时给 shell.log 封顶（超过 512KB 清空）：排障只需最近的现场。
fn trace_trim() {
    if let Ok(log) = gateway_log_path() {
        let path = log.with_file_name("shell.log");
        if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) > 512 * 1024 {
            let _ = std::fs::write(&path, b"");
        }
    }
}

/// 发给壳页面的事件只投递给壳 webview（标签 main）。不用 emit 广播：
/// 广播会连仪表盘子 webview 一起 eval 一段 JS——那是另一套文档，从不监听
/// 这些事件；而子 webview 收起/隐藏期间从主线程碰它是死锁红线区。
fn emit_shell<S: serde::Serialize + Clone>(app: &AppHandle, event: &str, payload: S) {
    use tauri::Emitter;
    let _ = app.emit_to(tauri::EventTarget::webview("main"), event, payload);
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
    trace(&format!("autostart toggle -> {next}"));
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

/// redact_token 把输出里的网关令牌打码：`ofg-` 后面跟一串够长的令牌
/// 字符才算（短于 8 个的不是令牌）。不引入正则依赖，手写扫描。
fn redact_token(s: &str) -> String {
    const PREFIX: &str = "ofg-";
    const MIN_LEN: usize = 8;
    let is_token_char = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.';
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(PREFIX) {
        out.push_str(&rest[..i]);
        let tail = &rest[i + PREFIX.len()..];
        // 前缀后面那串令牌字符有多长（都是 ASCII，字节数即字符数）。
        let run = tail
            .char_indices()
            .find(|(_, c)| !is_token_char(*c))
            .map_or(tail.len(), |(b, _)| b);
        out.push_str(PREFIX);
        if run >= MIN_LEN {
            out.push_str("\u{2022}\u{2022}\u{2022}\u{2022}");
            rest = &tail[run..];
        } else {
            rest = tail; // 不是令牌：原样保留
        }
    }
    out.push_str(rest);
    out
}

/// ofd connect/disconnect 的应用内执行结果（壳原样显示 output）。
#[derive(Serialize)]
struct ConnectResult {
    ok: bool,
    output: String,
}

/// client_connect 在**应用内**运行 `ofd connect <cli>`（disconnect=true 时
/// 为 `ofd disconnect <cli>`）并等待结束：把网关地址与令牌确定性写入目标
/// CLI 的标准配置（备份原文件）。无窗口，输出交给壳的设置页显示——v0.1.43
/// 及之前是弹一个控制台窗口，写没写成功得自己去那扇窗里找。async（线程
/// 池）：ofd 要开密钥环、写文件，个别目标还会 setx，不该占着主线程。
#[tauri::command]
async fn client_connect(
    app: AppHandle,
    bin: String,
    config: String,
    cli: String,
    disconnect: bool,
) -> Result<ConnectResult, String> {
    let cli = cli.trim().to_string();
    if !["claude", "codex", "gemini", "opencode", "pi"].contains(&cli.as_str()) {
        return Err("client_connect_invalid".into());
    }
    let bin = resolve_bin(&app, &bin);
    let mut cmd = Command::new(&bin);
    // 全局 flag（-config）在子命令之前，与 gateway_start 的参数序一致。
    if !config.trim().is_empty() {
        cmd.arg("-config").arg(config.trim());
    }
    cmd.arg(if disconnect { "disconnect" } else { "connect" }).arg(&cli);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd
        .output()
        .map_err(|e| format!("spawn_failed: {bin} connect: {e}"))?;
    let mut text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !err.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&err);
    }
    Ok(ConnectResult { ok: out.status.success(), output: redact_token(&text) })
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
    dash_create_inner(&app, url, x, y, w, h, false)?;
    Ok(())
}

/// dash_create 幂等创建子 webview（Windows 在同步命令/事件回调里创建
/// 会死锁——官方要求 async 命令，故本命令为 async）。`show`：以可见状态
/// 创建——静默启动后被唤起、网关早已在运行时，壳一创建就需要它可见。
#[tauri::command]
async fn dash_create(
    app: AppHandle,
    url: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    show: bool,
) -> Result<(), String> {
    dash_create_inner(&app, url, x, y, w, h, show)
}

fn dash_create_inner(
    app: &AppHandle,
    url: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    show: bool,
) -> Result<(), String> {
    if let Some(win) = app.get_window("main") {
        if app.get_webview("dash").is_none() {
            let parsed: tauri::Url = url.parse().map_err(|e| format!("parse url: {e}"))?;
            let wv = win
                .add_child(
                    // 子 webview 一经创建就是可见的（构建器没有「初始不可见」
                    // 开关）。`show` 为真时不要再压一次 hide()：「创建完先
                    // 隐藏、马上再显示」实测（v0.1.44）会让壳的整条 IPC
                    // 永久失效。不该可见的创建后立即隐藏，之后由状态轮询在
                    // 几秒外显示它（一直如此，没问题）。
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
            // 不可见创建时再压一次：可见性以 refresh() 的结论为唯一真相。
            if !show {
                let _ = wv.hide();
            }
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
    if !focus_allowed(clickthrough::main_state()) {
        return Ok(());
    }
    if let Some(wv) = app.get_webview("dash") {
        return wv.set_focus().map_err(|e| format!("focus: {e}"));
    }
    Ok(())
}

/// 现在能不能把焦点交给子 webview。MoveFocus 会把子 webview 的顶层窗口
/// 激活成系统前台——**哪怕那个窗口看不见**。所以收起中（不可见 / 最小化）
/// 一律不调：实测（v0.1.44）窗口收起后壳的补焦点定时器照常触发，隐藏的
/// 主窗口两次抢回前台，用户正开着的托盘菜单被关掉、别的窗口失去键盘。
/// 壳那一侧的 `ofd://tucked` 是异步事件，赶不上定时器，以这里为准。
fn focus_allowed(state: Option<clickthrough::MainWindowState>) -> bool {
    state.is_some_and(|s| s.visible && !s.minimized)
}

/// 子 webview 此刻是否显示着（壳内页面/浮层打开时它被藏起来）。
fn dash_shown(app: &AppHandle) -> bool {
    app.try_state::<DashShown>()
        .map(|s| s.0.load(std::sync::atomic::Ordering::Relaxed))
        .unwrap_or(false)
}

/// 主窗口前台变化时该做的事。
#[derive(Debug, PartialEq)]
enum FocusEffect {
    /// 记下失焦时刻：托盘点击判断「刚才是不是在前台」要用。
    RecordLostFocus,
    /// 回到前台：让壳把键盘焦点交给子 webview（延时，不在事件派发点调）。
    RefocusDashboard,
    Nothing,
}

/// 只在**重新获得**前台、且子 webview 显示着时才补焦点。失焦时不补：
/// 用户刚切去别的应用，反过来 MoveFocus 等于跟用户抢焦点（v0.1.44 重构
/// 时这个条件丢过一回）。
fn focus_effect(gained: bool, dashboard_shown: bool) -> FocusEffect {
    match (gained, dashboard_shown) {
        (false, _) => FocusEffect::RecordLostFocus,
        (true, true) => FocusEffect::RefocusDashboard,
        (true, false) => FocusEffect::Nothing,
    }
}

/// dash_visible 网关未运行或壳内页面激活时隐藏子 webview（露出壳的页面）。
/// 注意：显示时**不**在这里立即 set_focus。实测（v0.1.44，全新实例逐点计时）：
/// 控制器隐藏再显示之后，对子 webview MoveFocus 会让主线程停 1–4 秒，
/// 30–300ms 内调用则整条 IPC 永久失效、只能重启；要到约 12 秒之后才回到
/// 10ms 以内。重显本身、重显后导航、重显后改布局都不受影响。所以补焦点
/// 一律由壳在「苏醒期」之外择机调用 dash_focus（见 index.html 的
/// noteDashShown），这里不给任何「N 毫秒后就恢复了」的承诺。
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

/// 壳的命令表、共享状态与单实例插件。窗口/事件的装配在 run 里——两边
/// 分开，各自一眼读完。
fn shell_builder() -> tauri::Builder<tauri::Wry> {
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
            tray_gateway,
            tuck_window,
            quit_app,
            shell_ready
        ])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    bust_stale_shell_cache();
    // 趁还没建任何窗口先记下系统前台（静默启动后要还回去，见
    // clickthrough::release_foreground）。
    clickthrough::remember_foreground();
    trace_trim();
    trace(&format!(
        "launch version={} args={:?}",
        env!("CARGO_PKG_VERSION"),
        std::env::args().skip(1).collect::<Vec<_>>()
    ));
    shell_builder()
        .setup(setup_shell)
        .on_window_event(on_window_event)
        .build(tauri::generate_context!())
        .expect("error while building OmniFusion Desktop")
        .run(on_run_event)
}

/// 启动装配：托盘、自启登记、兜底与看门狗线程。窗口在配置里默认不可见，
/// 由壳页面画好后调 shell_ready 放出来（静默启动则一直不放），所以这里
/// 不需要、也不能靠「先显示再藏」——窗口登记进框架的表有时晚于 setup，
/// 那一刀会落空。
fn setup_shell(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    build_tray(app)?;
    // 开机自启登记（默认开）：启动时自愈 Run 键——路径变化/用户手动删过
    // 都会被重写回设置里的状态。幂等，失败不阻塞启动。
    autostart_ensure(app.handle());
    // 兜底只在非静默启动时需要：静默启动本来就不该出窗口。
    if !quiet_start() {
        spawn_launch_fallback(app.handle().clone());
    }
    tray_icon_promote();
    spawn_window_watcher(app.handle().clone(), quiet_start());
    trace("setup: done (tray, autostart, icon promote)");
    Ok(())
}

/// 启动兜底：壳页面没能报就绪（脚本异常等）时 5 秒后仍把窗口放出来——
/// 宁可白屏，也不让用户以为「点了没反应」。壳报过就绪就不再插手（见
/// fallback_reveal）。
fn spawn_launch_fallback(handle: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        let h = handle.clone();
        let _ = handle.run_on_main_thread(move || reveal_if_shell_never_ready(&h));
    });
}

fn reveal_if_shell_never_ready(app: &AppHandle) {
    let visible = clickthrough::main_state().map(|s| s.visible).unwrap_or(false);
    if fallback_reveal(shell_reported_ready(), visible) {
        trace("fallback reveal: shell never reported ready");
        reveal_main_window(app);
    }
}

/// 后台看门狗，每 500ms 一拍。最小化→托盘必须是纯 Win32 探测（见
/// clickthrough::tuck_minimized）——后台线程直调 tauri 窗口 API 实测探测
/// 不到最小化。
fn spawn_window_watcher(watcher: AppHandle, quiet: bool) {
    std::thread::spawn(move || {
        for tick in 0u32.. {
            std::thread::sleep(Duration::from_millis(500));
            watch_tick(&watcher, tick, quiet);
        }
    });
}

fn watch_tick(app: &AppHandle, tick: u32, quiet: bool) {
    // 首次启动时资源管理器的图标记录还没建：4 秒后补做一次托盘图标常驻。
    if tick == 8 {
        tray_icon_promote();
    }
    // 最小化收拢也要告诉壳：收起期间它不能动子 webview。
    if clickthrough::tuck_minimized() > 0 {
        emit_shell(app, "ofd://tucked", ());
    }
    // 静默启动：壳页面/子 webview 建好时可能又把不可见的主窗口激活成
    // 前台，头 10 秒持续盯着还回去。
    if quiet && tick < 20 && clickthrough::release_foreground() {
        trace(&format!("quiet start: foreground returned at tick {tick}"));
    }
}

fn on_window_event(window: &tauri::Window, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } => on_close_requested(window.app_handle(), api),
        WindowEvent::Focused(gained) => on_focus_gained(window.app_handle(), *gained),
        _ => {}
    }
}

/// 关闭按钮：按设置收进托盘 / 问一句 / 真退出。
fn on_close_requested(app: &AppHandle, api: &tauri::CloseRequestApi) {
    let action = close_action(&settings_read(app).unwrap_or(Value::Null));
    trace(&format!("window close-requested -> {action:?}"));
    match action {
        // 收进托盘：网关是给别的应用调用的服务，关窗口不停它。
        CloseAction::Tray => {
            tuck_main_window(app);
            api.prevent_close();
        }
        // 问一句：窗口先留着，由壳弹选择（收进托盘 / 退出）。
        CloseAction::Ask => {
            api.prevent_close();
            emit_shell(app, "ofd://close-asked", ());
        }
        // 真退出：不拦。网关子进程在 RunEvent::Exit 里统一收尾。
        CloseAction::Quit => {}
    }
}

/// 主窗口前台变化。回到前台时把键盘焦点归还给可见中的子 webview
/// （alt-tab/任务栏/托盘唤起）。不在这里直接调 set_focus：窗口事件处理器里
/// 内联 MoveFocus（COM 同步调用）会在 WM_ACTIVATE 的派发点重入事件循环
/// ——用户拖拽缩放窗口即挂死（v0.1.14 实录 2026-09-24 AppHang）。改为发
/// 事件给壳，由壳在安全泵点延时调 dash_focus。
fn on_focus_gained(app: &AppHandle, gained: bool) {
    match focus_effect(gained, dash_shown(app)) {
        FocusEffect::RecordLostFocus => {
            FOCUS_LOST_AT.store(clock_ms(), std::sync::atomic::Ordering::Relaxed);
        }
        FocusEffect::RefocusDashboard => emit_shell(app, "ofd://activ", ()),
        FocusEffect::Nothing => {}
    }
}

/// 退出收尾的唯一出口（托盘「退出」、Ctrl+Q、关最后一个窗口都汇到这里）。
fn on_run_event(app: &AppHandle, event: tauri::RunEvent) {
    match event {
        tauri::RunEvent::Exit => {
            stop_managed_gateway(app);
            trace("exit");
        }
        tauri::RunEvent::ExitRequested { .. } => trace("exit requested"),
        _ => {}
    }
}

/// 停掉本应用拉起的网关子进程，否则留下孤儿 ofd.exe 占着端口，下次启动
/// 显示「外部启动」且停止按钮不可用。只动自己管理的实例（外部/CLI 启动
/// 的网关不属于本应用生命周期）。
fn stop_managed_gateway(app: &AppHandle) {
    if let Some(state) = app.try_state::<GatewayProc>() {
        if let Ok(mut guard) = state.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

/// 点击窗口关闭按钮时的行为（设置 → 通用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CloseAction {
    /// 收进托盘，网关继续服务（缺省）。
    Tray,
    /// 直接退出。
    Quit,
    /// 每次弹选择。
    Ask,
}

fn close_action(settings: &Value) -> CloseAction {
    match settings.get("close_action").and_then(|v| v.as_str()) {
        Some("quit") => CloseAction::Quit,
        Some("ask") => CloseAction::Ask,
        _ => CloseAction::Tray,
    }
}

/// 托盘左键的动作。只有「窗口可见、未最小化、且点击前就在前台」才收起；
/// 其余一律唤起——被别的窗口挡住时用户点托盘是想把它提到前面，不是想藏。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrayAction {
    Hide,
    Reveal,
    Noop,
}

/// 失焦不超过这么久就算「点击时还在前台」。实测点托盘时窗口失焦到
/// 处理器跑起来约 10–60ms（观察线程按事件记时刻，没有轮询延迟），600ms
/// 留足余量；代价是「切走后不到一秒又点托盘」会被当成还在前台。
const JUST_LOST_FOCUS_MS: u64 = 600;

/// `lost_focus_ms_ago`：主窗口失去前台距今多久（None = 从没失过焦）。
/// **不能只看 `state.foreground`**：点托盘图标时任务栏先成为系统前台
///（真实点击实测，见 tray-e2e.ps1），到处理器跑起来时窗口必然不是前台。
fn tray_click_action(
    state: Option<clickthrough::MainWindowState>,
    lost_focus_ms_ago: Option<u64>,
) -> TrayAction {
    match state {
        None => TrayAction::Noop,
        Some(s) if !s.visible || s.minimized => TrayAction::Reveal,
        Some(s)
            if s.foreground
                || lost_focus_ms_ago.is_some_and(|ms| ms <= JUST_LOST_FOCUS_MS) =>
        {
            TrayAction::Hide
        }
        Some(_) => TrayAction::Reveal,
    }
}

/// 进程启动后的毫秒数（给「多久之前」用）。
fn clock_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// 主窗口最近一次失去前台的时刻（clock_ms；0 = 没失过焦）。由窗口的
/// Focused(false) 事件写入——主线程，先于托盘点击事件派发。
static FOCUS_LOST_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn lost_focus_ms_ago() -> Option<u64> {
    let at = FOCUS_LOST_AT.load(std::sync::atomic::Ordering::Relaxed);
    (at != 0).then(|| clock_ms().saturating_sub(at))
}

fn toggle_main_window(app: &AppHandle) {
    let action = tray_click_action(clickthrough::main_state(), lost_focus_ms_ago());
    trace(&format!("tray-left -> {action:?}"));
    match action {
        TrayAction::Hide => tuck_main_window(app),
        TrayAction::Reveal => reveal_main_window(app),
        TrayAction::Noop => {}
    }
}

/// 收进托盘（关闭按钮 / 托盘再点一下 / 「收进托盘」选择）。走 tauri 的
/// hide 让它的可见性标志保持同步；取不到窗口时退回 Win32。
fn tuck_main_window(app: &AppHandle) {
    if let Some(w) = app.get_window("main") {
        let _ = w.hide();
    } else {
        clickthrough::hide_main();
    }
    trace(&format!("tucked {:?}", clickthrough::main_state()));
    // 通知壳：收起期间不动子 webview（隐藏态建/挪子 webview 是死锁红线），
    // 等唤起后再补。壳的 document.hidden 在窗口被藏起来时并不会翻成
    // hidden（实测），不能靠它。
    emit_shell(app, "ofd://tucked", ());
}

/// Windows 11 默认把新应用的托盘图标埋进「隐藏图标」溢出面板，用户得先
/// 点开箭头才看得到——而点开箭头本身会抢走前台，左键开/收的体验全毁。
/// 资源管理器给每个图标在 NotifyIconSettings 下留一条记录，带
/// IsPromoted=1 的才常驻任务栏可见区。图标首次出现后把本程序的那条标
/// 上（**仅当用户没表过态**：值已存在就一字不改，关掉的权利在用户）。
/// 首次启动时记录还没建，所以观察线程 4 秒后补一次；下次启动起生效。
#[cfg(windows)]
fn tray_icon_promote() {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};
    use winreg::RegKey;
    let Ok(exe) = std::env::current_exe() else { return };
    let exe = exe.to_string_lossy().to_lowercase();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    // KEY_READ 必须带：只开 QUERY_VALUE 时枚举子项每项都回「拒绝访问」，
    // 而 winreg 出错时不前进迭代器——配上会吞错误的循环就是死循环
    //（v0.1.44 实测把主线程卡死在启动阶段）。
    let Ok(settings) = hkcu.open_subkey_with_flags(
        r"Control Panel\NotifyIconSettings",
        KEY_READ | KEY_SET_VALUE,
    ) else {
        return;
    };
    let mut keys = settings.enum_keys();
    loop {
        // 只要不是干净地读到一项就收工：绝不在同一个错误上打转。
        let id = match keys.next() {
            Some(Ok(id)) => id,
            _ => break,
        };
        let Ok(entry) = settings.open_subkey_with_flags(&id, KEY_READ | KEY_SET_VALUE) else {
            continue;
        };
        let path: String = entry.get_value("ExecutablePath").unwrap_or_default();
        if path.trim().to_lowercase() != exe {
            continue;
        }
        if entry.get_value::<u32, _>("IsPromoted").is_err() {
            let _ = entry.set_value::<u32, _>("IsPromoted", &1);
        }
    }
}

#[cfg(not(windows))]
fn tray_icon_promote() {}

/// 菜单项触发的唤起要**等菜单关完再做**：TrackPopupMenu 返回时系统会把
/// 前台还给菜单之前的窗口，在菜单的命令处理里直接抢前台会被它盖回去
///（窗口到了最前，键盘焦点却还留在别的应用）。挪到 120ms 之后。
fn reveal_after_menu(app: &AppHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        let h = handle.clone();
        let _ = handle.run_on_main_thread(move || reveal_main_window(&h));
    });
}

/// 唤起主窗口。状态判断与前台切换全在 Win32（clickthrough::bring_to_front：
/// 解收起态 + 破前台锁）；tauri 那一遍 show 只为让它的可见性标志跟上真实
/// 状态。**取窗口必须用 get_window**：主窗口挂上子 webview 之后
/// get_webview_window 恒为 None——v0.1.43 托盘左键「点了没反应」的根因。
fn reveal_main_window(app: &AppHandle) {
    let before = clickthrough::main_state();
    clickthrough::bring_to_front();
    if let Some(w) = app.get_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
    trace(&format!("reveal {before:?} -> {:?}", clickthrough::main_state()));
    // 壳在收起期间不创建/不挪子 webview（隐藏态操作是死锁红线），此刻窗口
    // 已可见，通知它补上布局。
    emit_shell(app, "ofd://revealed", ());
}

#[tauri::command]
fn tuck_window(app: AppHandle) -> Result<(), String> {
    tuck_main_window(&app);
    Ok(())
}

/// 登录自启的静默模式（Run 键带 `--tray`）：不出窗口，驻留托盘。
fn quiet_start() -> bool {
    static QUIET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *QUIET.get_or_init(|| std::env::args().skip(1).any(|a| a == "--tray"))
}

/// 壳页面首屏画好后调用：此刻才把窗口放出来（启动不闪空白窗）。静默
/// 自启不响应——登录后不打扰，左键点托盘才出窗。**返回窗口此刻是否已经
/// 显示**：壳在拿到这个答案之前一律按「窗口收起中」处理，不碰子 webview
///（窗口隐藏时 document.hidden 实测是 false，靠它判断会让子 webview 在
/// 隐藏的窗口里被创建出来；而「收起中」事件是异步的，赶不上初始化）。
#[tauri::command]
fn shell_ready(app: AppHandle) -> bool {
    SHELL_READY.store(true, std::sync::atomic::Ordering::Relaxed);
    if quiet_start() {
        // 静默自启不响应——登录后不打扰，左键点托盘才出窗。但要把系统
        // 前台还回去：此刻不可见的主窗口很可能正占着它。
        if clickthrough::release_foreground() {
            trace("quiet start: foreground returned on shell ready");
        }
        // 告诉壳「窗口收起中」：静默启动期间它不能动子 webview。
        emit_shell(&app, "ofd://tucked", ());
        return false;
    }
    reveal_main_window(&app);
    true
}

/// 壳是否报过就绪（shell_ready）。
static SHELL_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn shell_reported_ready() -> bool {
    SHELL_READY.load(std::sync::atomic::Ordering::Relaxed)
}

/// 启动兜底要不要把窗口放出来。只在壳**从没报过就绪**、且窗口不可见时
/// 才放：壳报过就绪之后窗口不可见只有一个来源——用户自己关的/最小化的，
/// 这时再放就是「关掉的窗口 5 秒后自己弹回来」。
fn fallback_reveal(shell_ready: bool, visible: bool) -> bool {
    !shell_ready && !visible
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    trace("quit requested by shell");
    app.exit(0)
}

/// 托盘菜单的八项文字（按语言与网关状态取）。
struct TrayLabels {
    show: &'static str,
    chat: &'static str,
    gateway: &'static str,
    autostart: &'static str,
    settings: &'static str,
    update: &'static str,
    about: &'static str,
    quit: &'static str,
}

fn tray_labels(zh: bool, gateway_up: bool) -> TrayLabels {
    if zh {
        TrayLabels {
            show: "显示 OmniFusion",
            chat: "打开对话",
            gateway: if gateway_up { "停止网关" } else { "启动网关" },
            autostart: "登录时启动",
            settings: "设置…",
            update: "检查更新…",
            about: "关于 OmniFusion",
            quit: "退出 OmniFusion",
        }
    } else {
        TrayLabels {
            show: "Show OmniFusion",
            chat: "Open Chat",
            gateway: if gateway_up { "Stop Gateway" } else { "Start Gateway" },
            autostart: "Launch at Login",
            settings: "Settings…",
            update: "Check for Updates…",
            about: "About OmniFusion",
            quit: "Quit OmniFusion",
        }
    }
}

/// 提示语说出当前状态和两种点击各干什么——新用户对托盘图标的条件反射是
/// 「左键弹出」，这里替它把右键菜单也讲明白。
fn tray_tooltip(zh: bool, gateway_up: bool) -> &'static str {
    match (zh, gateway_up) {
        (true, true) => "OmniFusion · 网关运行中\n左键：显示 / 收起窗口　右键：菜单",
        (true, false) => "OmniFusion · 网关未运行\n左键：显示 / 收起窗口　右键：菜单",
        (false, true) => "OmniFusion · gateway running\nLeft-click: show / hide window   Right-click: menu",
        (false, false) => "OmniFusion · gateway stopped\nLeft-click: show / hide window   Right-click: menu",
    }
}

/// 组装菜单：窗口动作 / 网关动作 ｜ 偏好（自启勾选、设置、更新、关于）｜ 退出。
/// 项的 id 是 on_tray_menu_action 的分发键，顺序即菜单顺序。
fn tray_menu(app: &AppHandle, l: &TrayLabels) -> Result<Menu<tauri::Wry>, Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", l.show, true, None::<&str>)?;
    let chat = MenuItem::with_id(app, "chat", l.chat, true, None::<&str>)?;
    let gw = MenuItem::with_id(app, "gateway", l.gateway, true, None::<&str>)?;
    let auto = CheckMenuItem::with_id(app, "autostart", l.autostart, true, autostart_enabled(app), None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", l.settings, true, None::<&str>)?;
    let update = MenuItem::with_id(app, "update", l.update, true, None::<&str>)?;
    let about = MenuItem::with_id(app, "about", l.about, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", l.quit, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let items: [&dyn tauri::menu::IsMenuItem<tauri::Wry>; 11] =
        [&show, &chat, &sep1, &gw, &sep2, &auto, &settings, &update, &about, &sep3, &quit];
    Ok(Menu::with_items(app, &items)?)
}

/// 托盘菜单（zh/en）：macOS 菜单栏应用的分组惯例。勾选态的唯一真相是
/// settings.json（rebuild 每次现读，改了设置立刻反映）。
fn rebuild_tray_menu(app: &AppHandle, lang: &str) -> Result<(), Box<dyn std::error::Error>> {
    let gateway_up = app
        .try_state::<GatewayUp>()
        .map(|s| s.0.load(std::sync::atomic::Ordering::Relaxed))
        .unwrap_or(false);
    let zh = lang.starts_with("zh");
    let menu = tray_menu(app, &tray_labels(zh, gateway_up))?;
    let tray = app.tray_by_id("omnifusion-tray").ok_or("tray not found")?;
    tray.set_menu(Some(menu))?;
    let _ = tray.set_tooltip(Some(tray_tooltip(zh, gateway_up)));
    trace(&format!("tray menu: rebuilt (gateway up = {gateway_up})"));
    Ok(())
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
        // 菜单栏应用的惯例：左键直达（在前=收起，否则唤起），完整菜单给右键。
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            // 只认抬起：按下就动作的话，双击会「唤起→收起」来回跳一次。
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| on_tray_menu_action(app, event.id.as_ref()))
        .build(app)?;
    rebuild_tray_menu(&app.handle(), &initial_lang(&app.handle()))?;
    Ok(())
}

/// 托盘菜单项的分发。唤起类的项都走 reveal_after_menu（等菜单关完再抢
/// 前台）；其余动作不在 Rust 侧重复实现——发给壳（ofd://tray 事件），由壳
/// 走既有页面切换/启停/更新逻辑（它掌握真实状态，含外部网关实例）。
fn on_tray_menu_action(app: &AppHandle, id: &str) {
    match id {
        "show" => reveal_after_menu(app),
        "chat" => reveal_and_tell(app, "open-chat"),
        "about" => reveal_and_tell(app, "open-about"),
        "settings" => reveal_and_tell(app, "open-settings"),
        "gateway" => reveal_and_tell(app, "gateway-toggle"),
        "update" => reveal_and_tell(app, "check-update"),
        "autostart" => {
            let _ = autostart_toggle(app);
        }
        "quit" => {
            // 网关子进程在 RunEvent::Exit 里收尾（所有退出路径共用）。
            app.exit(0)
        }
        _ => {}
    }
}

/// 唤起窗口并让壳执行一个动作（菜单项 payload：`action:arg`）。
fn reveal_and_tell(app: &AppHandle, action: &str) {
    reveal_after_menu(app);
    emit_shell(app, "ofd://tray", action);
}

#[cfg(test)]
mod tests {
    use super::*;
    use clickthrough::MainWindowState;

    fn st(visible: bool, minimized: bool, foreground: bool) -> Option<MainWindowState> {
        Some(MainWindowState { visible, minimized, foreground })
    }
    /// 点托盘图标那一刻：任务栏刚抢走前台，窗口几十毫秒前还在前台。
    const JUST_LOST: Option<u64> = Some(40);
    /// 早就切到别的应用去了。
    const LONG_AGO: Option<u64> = Some(90_000);

    #[test]
    fn tray_left_click_hides_when_window_is_in_front() {
        assert_eq!(tray_click_action(st(true, false, true), None), TrayAction::Hide);
        assert_eq!(tray_click_action(st(true, false, true), LONG_AGO), TrayAction::Hide);
    }

    /// 回归（v0.1.44 真实点击实测）：点托盘图标时任务栏先成为系统前台，
    /// 处理器里「窗口此刻是前台」恒为假——按它判断，已在前台的窗口永远
    /// 收不起来，左键只剩唤起一种结果。
    #[test]
    fn tray_left_click_hides_when_the_taskbar_just_took_the_foreground() {
        assert_eq!(tray_click_action(st(true, false, false), JUST_LOST), TrayAction::Hide);
    }

    #[test]
    fn tray_left_click_reveals_when_hidden() {
        assert_eq!(tray_click_action(st(false, false, false), None), TrayAction::Reveal);
        assert_eq!(tray_click_action(st(false, false, false), JUST_LOST), TrayAction::Reveal);
    }

    #[test]
    fn tray_left_click_reveals_when_minimized() {
        assert_eq!(tray_click_action(st(false, true, false), None), TrayAction::Reveal);
        assert_eq!(tray_click_action(st(true, true, true), None), TrayAction::Reveal);
    }

    #[test]
    fn tray_left_click_brings_a_covered_window_to_front_instead_of_hiding() {
        assert_eq!(tray_click_action(st(true, false, false), None), TrayAction::Reveal);
        assert_eq!(tray_click_action(st(true, false, false), LONG_AGO), TrayAction::Reveal);
    }

    #[test]
    fn tray_left_click_does_nothing_without_a_window() {
        assert_eq!(tray_click_action(None, None), TrayAction::Noop);
    }

    /// 回归（v0.1.44 托盘 E2E 实录）：窗口收起后 0.3 秒和 1.8 秒，隐藏的
    /// 主窗口两次抢回系统前台——壳在收起状态下仍给子 webview 补焦点，
    /// MoveFocus 把看不见的顶层窗口激活成前台。用户正开着的托盘菜单被
    /// 关掉；静默启动的头 10 秒之外没有看门狗，键盘就落进一个看不见的
    /// 窗口。收起中（不可见 / 最小化 / 还没有窗口）一律不许调焦点。
    #[test]
    fn dash_focus_needs_a_window_that_is_on_screen() {
        assert!(!focus_allowed(st(false, false, false)), "tucked in the tray");
        assert!(!focus_allowed(st(true, true, false)), "minimized, not tucked yet");
        assert!(!focus_allowed(None), "no window yet");
        assert!(focus_allowed(st(true, false, false)), "visible, behind another window");
        assert!(focus_allowed(st(true, false, true)), "visible and in front");
    }

    /// 回归（v0.1.44 重构引入）：为记录失焦时刻把 `Focused(true)` 改成了
    /// `Focused(gained)`，却把「获得」这个条件丢了——用户切去别的应用的
    /// 那一刻，壳反过来给子 webview 抢一次焦点。
    #[test]
    fn losing_the_foreground_never_refocuses_the_dashboard() {
        assert_eq!(focus_effect(false, true), FocusEffect::RecordLostFocus);
        assert_eq!(focus_effect(false, false), FocusEffect::RecordLostFocus);
    }

    #[test]
    fn regaining_the_foreground_refocuses_a_shown_dashboard_only() {
        assert_eq!(focus_effect(true, true), FocusEffect::RefocusDashboard);
        assert_eq!(focus_effect(true, false), FocusEffect::Nothing);
    }

    /// 托盘的网关项随真实状态换词（外部实例运行中时写「停止」）；提示语
    /// 把左键与右键各干什么都说出来，并区分网关状态。
    #[test]
    fn tray_words_follow_the_gateway_state_and_the_language() {
        assert_eq!(tray_labels(true, true).gateway, "停止网关");
        assert_eq!(tray_labels(true, false).gateway, "启动网关");
        assert_eq!(tray_labels(false, true).gateway, "Stop Gateway");
        assert!(tray_tooltip(true, true).contains("左键") && tray_tooltip(true, true).contains("右键"));
        assert!(tray_tooltip(false, false).contains("Left-click") && tray_tooltip(false, false).contains("Right-click"));
        assert_ne!(tray_tooltip(true, true), tray_tooltip(true, false));
    }

    #[test]
    fn close_action_defaults_to_tray() {
        assert_eq!(close_action(&Value::Null), CloseAction::Tray);
        assert_eq!(close_action(&serde_json::json!({})), CloseAction::Tray);
        assert_eq!(close_action(&serde_json::json!({ "close_action": "nonsense" })), CloseAction::Tray);
        assert_eq!(close_action(&serde_json::json!({ "close_action": 7 })), CloseAction::Tray);
    }

    #[test]
    fn close_action_reads_quit_and_ask() {
        assert_eq!(close_action(&serde_json::json!({ "close_action": "quit" })), CloseAction::Quit);
        assert_eq!(close_action(&serde_json::json!({ "close_action": "ask" })), CloseAction::Ask);
    }

    /// 回归（v0.1.44 真实点击实测）：启动后 5 秒内把窗口关进托盘，兜底
    /// 在第 5 秒把它弹了回来——它只看到「窗口不可见」，分不清是壳页面
    /// 没就绪还是用户自己关的。壳报过就绪之后兜底必须闭嘴。
    #[test]
    fn launch_fallback_never_reopens_a_window_the_user_closed() {
        assert!(!fallback_reveal(true, false));
        assert!(!fallback_reveal(true, true));
    }

    #[test]
    fn launch_fallback_shows_a_window_when_the_shell_never_reported_ready() {
        assert!(fallback_reveal(false, false));
        assert!(!fallback_reveal(false, true));
    }

    /// ofd connect 的个别失败分支会把「手动片段」连令牌一起打印；这段
    /// 输出要原样显示在设置页里，令牌必须先打码。
    #[test]
    fn redact_token_masks_gateway_keys_only() {
        assert_eq!(redact_token("手动片段: OMNIFUSION_API_KEY=ofg-abc123DEF456xyz"), "手动片段: OMNIFUSION_API_KEY=ofg-••••");
        assert_eq!(redact_token("ofg-a"), "ofg-a"); // 太短，不是令牌
        assert_eq!(redact_token("已写入 C:\\Users\\wu\\.codex\\config.toml（重启 codex 生效）"), "已写入 C:\\Users\\wu\\.codex\\config.toml（重启 codex 生效）");
    }
}

#[cfg(test)]
mod tray_icon_promote_tests {
    // 回归：枚举出错时 winreg 的迭代器不前进，循环必须在非干净结果上停下。
    // 这个测试曾在旧实现上永远不结束。
    #[test]
    #[cfg(windows)]
    fn promote_terminates() {
        super::tray_icon_promote();
    }
}
