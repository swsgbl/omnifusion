//! 与窗口样式/状态相关的纯 Win32 操作（不经 tauri 派发）。
//!
//! 为什么全走 user32（v0.1.41–43 的教训）：
//! - tauri 的可见/最小化标志只记它自己发出的调用；外部 Win32 改过窗口
//!   （本文件的收拢、别的工具的注入）之后那些标志会失真。
//! - 后台线程直调 tauri 窗口 getter 探测不到最小化。
//! - **主窗口挂上仪表盘子 webview 之后，`get_webview_window("main")` 永远
//!   返回 None**（它不再是「单 webview 窗口」）——v0.1.43 托盘左键没反应
//!   的根因就是处理函数靠它取窗口、取到 None 后静默跳过。要窗口用
//!   `get_window("main")`，要状态用本文件。

#[link(name = "user32")]
extern "system" {
    fn GetWindowLongW(h: isize, index: i32) -> i32;
    fn SetWindowLongW(h: isize, index: i32, value: i32) -> i32;
    fn EnumWindows(cb: isize, lparam: isize) -> i32;
    fn GetWindowThreadProcessId(h: isize, pid: *mut u32) -> u32;
    fn GetCurrentProcessId() -> u32;
    fn ShowWindow(h: isize, cmd: i32) -> i32;
    fn GetWindowTextW(h: isize, buf: *mut u16, max: i32) -> i32;
    fn GetClassNameW(h: isize, buf: *mut u16, max: i32) -> i32;
    fn IsWindowVisible(h: isize) -> i32;
    fn IsIconic(h: isize) -> i32;
    fn GetForegroundWindow() -> isize;
    fn SetForegroundWindow(h: isize) -> i32;
    fn SetWindowPos(h: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn IsWindow(h: isize) -> i32;
    fn GetShellWindow() -> isize;
}
const GWL_EXSTYLE: i32 = -20;
const GWL_STYLE: i32 = -16;
const WS_EX_TRANSPARENT: i32 = 0x0000_0020;
const WS_EX_NOACTIVATE: i32 = 0x0800_0000;
const WS_ICONIC: i32 = 0x2000_0000;
const SW_HIDE: i32 = 0;
const SW_RESTORE: i32 = 9;
const HWND_TOPMOST: isize = -1;
const HWND_NOTOPMOST: isize = -2;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;
const MAIN_TITLE: &str = "OmniFusion Desktop";
/// tray-icon 库给托盘消息窗起的类名。
const TRAY_CLASS: &str = "tray_icon_app";
const FIND_MAIN: u32 = 0;
const FIND_TRAY: u32 = 1;

static HEALED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static TUCKED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static FOUND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static FIND_WHAT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe fn is_mine(h: isize) -> bool {
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(h, &mut pid);
    pid != 0 && pid == GetCurrentProcessId()
}

unsafe fn text_of(h: isize, get: unsafe extern "system" fn(isize, *mut u16, i32) -> i32) -> Option<String> {
    let mut buf = [0u16; 96];
    let n = get(h, buf.as_mut_ptr(), buf.len() as i32) as usize;
    if n == 0 || n > buf.len() {
        return None;
    }
    Some(String::from_utf16_lossy(&buf[..n]))
}

unsafe extern "system" fn on_window(h: isize, _l: isize) -> i32 {
    if is_mine(h) {
        let ex = GetWindowLongW(h, GWL_EXSTYLE);
        if ex & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) != 0 {
            SetWindowLongW(h, GWL_EXSTYLE, ex & !(WS_EX_TRANSPARENT | WS_EX_NOACTIVATE));
            HEALED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        // 最小化→托盘：任务栏的最小化转隐藏（与关闭同待遇）。
        if GetWindowLongW(h, GWL_STYLE) & WS_ICONIC != 0 {
            ShowWindow(h, SW_HIDE);
            TUCKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    1
}

unsafe extern "system" fn on_find(h: isize, _l: isize) -> i32 {
    if is_mine(h) {
        let hit = if FIND_WHAT.load(std::sync::atomic::Ordering::Relaxed) == FIND_TRAY {
            text_of(h, GetClassNameW).as_deref() == Some(TRAY_CLASS)
        } else {
            text_of(h, GetWindowTextW).as_deref() == Some(MAIN_TITLE)
        };
        if hit {
            FOUND.store(h, std::sync::atomic::Ordering::Relaxed);
            return 0; // 找到即停
        }
    }
    1
}

fn find(what: u32) -> Option<isize> {
    unsafe {
        FOUND.store(0, std::sync::atomic::Ordering::Relaxed);
        FIND_WHAT.store(what, std::sync::atomic::Ordering::Relaxed);
        EnumWindows(on_find as *const () as isize, 0);
        let h = FOUND.load(std::sync::atomic::Ordering::Relaxed);
        if h == 0 { None } else { Some(h) }
    }
}

/// 部分覆盖层/截图/游戏工具会给其它窗口挂点击穿透样式（实测主窗口被
/// 加 WS_EX_TRANSPARENT|LAYERED|NOACTIVATE——鼠标整窗穿透、键盘正常）。
/// 启动时干净、属运行中注入；每轮状态轮询枚举本进程顶层窗口剥掉。
/// 顺带把已最小化的窗口收进托盘。返回本轮剥掉穿透样式的窗口数。
pub fn heal() -> usize {
    unsafe {
        HEALED.store(0, std::sync::atomic::Ordering::Relaxed);
        EnumWindows(on_window as *const () as isize, 0);
        HEALED.load(std::sync::atomic::Ordering::Relaxed) as usize
    }
}

/// 最小化→托盘的收拢步（500ms 观察线程调用；heal 也会顺带做）。返回
/// 本轮收拢的窗口数（诊断用）。
pub fn tuck_minimized() -> usize {
    unsafe {
        TUCKED.store(0, std::sync::atomic::Ordering::Relaxed);
        EnumWindows(on_window as *const () as isize, 0);
        TUCKED.load(std::sync::atomic::Ordering::Relaxed) as usize
    }
}

/// 按标题找到本进程的主窗口句柄（隐藏态同样能找到）。
pub fn main_hwnd() -> Option<isize> {
    find(FIND_MAIN)
}

/// 主窗口此刻的真实状态（问 user32，不信 tauri 的缓存标志）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainWindowState {
    pub visible: bool,
    pub minimized: bool,
    /// 主窗口就是系统前台窗口——「真的弹到了最前」的唯一判据（可见
    /// 不等于在前：被别的窗口挡住时它同样可见）。
    pub foreground: bool,
}

pub fn main_state() -> Option<MainWindowState> {
    let h = main_hwnd()?;
    unsafe {
        Some(MainWindowState {
            visible: IsWindowVisible(h) != 0,
            minimized: IsIconic(h) != 0,
            foreground: GetForegroundWindow() == h,
        })
    }
}

pub fn hide_main() -> bool {
    main_hwnd().map(|h| unsafe { ShowWindow(h, SW_HIDE) }).is_some()
}

static PREV_FOREGROUND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// 进程刚启动、还没建任何窗口时调用：记下此刻的系统前台窗口，静默启动
/// 收尾时还回去（见 release_foreground）。
pub fn remember_foreground() {
    unsafe { PREV_FOREGROUND.store(GetForegroundWindow(), std::sync::atomic::Ordering::Relaxed) }
}

/// 静默启动的收尾。WebView2 建 webview 时的 MoveFocus 会把**还不可见**的
/// 主窗口激活成系统前台（实测 `--tray` 启动后 GetForegroundWindow 一直是
/// 它）：一个看不见的窗口占着前台，用户开机后的头几次按键全被它吞掉。
/// 主窗口此刻是前台且不可见时，把前台还给启动前的窗口（那个窗口已经
/// 没了就还给桌面）。返回是否做了归还。
pub fn release_foreground() -> bool {
    let Some(main) = main_hwnd() else { return false };
    unsafe {
        if GetForegroundWindow() != main || IsWindowVisible(main) != 0 {
            return false;
        }
        let prev = PREV_FOREGROUND.load(std::sync::atomic::Ordering::Relaxed);
        let target = if prev != 0 && IsWindow(prev) != 0 { prev } else { GetShellWindow() };
        SetForegroundWindow(target) != 0
    }
}

/// 把主窗口真正带到最前并激活。SW_RESTORE 先解掉「最小化」「隐藏」与
/// 「最小化后被收进托盘」三种收起态（tauri 的 unminimize 对最后那种
/// 唤不回）。随后处理 Windows 的前台锁：托盘点击的输入属于资源管理器，
/// 本进程没有前台权，直接切前台会被系统拒绝——窗口只是显示出来、留在
/// 别的窗口后面。先把本进程的托盘消息窗切到前台（tray-icon 弹菜单前用
/// 的同一招），本进程由此成为前台进程，再切主窗口；仍不行则置顶一拍
/// 兜底。返回主窗口此刻是否为前台。
pub fn bring_to_front() -> bool {
    let Some(main) = main_hwnd() else { return false };
    unsafe {
        let is_front = || GetForegroundWindow() == main;
        ShowWindow(main, SW_RESTORE);
        if SetForegroundWindow(main) != 0 && is_front() {
            return true;
        }
        if let Some(tray) = find(FIND_TRAY) {
            SetForegroundWindow(tray);
        }
        if SetForegroundWindow(main) != 0 && is_front() {
            return true;
        }
        let pos = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        SetWindowPos(main, HWND_TOPMOST, 0, 0, 0, 0, pos);
        SetWindowPos(main, HWND_NOTOPMOST, 0, 0, 0, 0, pos);
        is_front()
    }
}
