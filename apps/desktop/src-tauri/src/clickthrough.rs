#[link(name = "user32")]
extern "system" {
    fn GetWindowLongW(h: isize, index: i32) -> i32;
    fn SetWindowLongW(h: isize, index: i32, value: i32) -> i32;
    fn EnumWindows(cb: isize, lparam: isize) -> i32;
    fn GetWindowThreadProcessId(h: isize, pid: *mut u32) -> u32;
    fn GetCurrentProcessId() -> u32;
    fn ShowWindow(h: isize, cmd: i32) -> i32;
    fn GetWindowTextW(h: isize, buf: *mut u16, max: i32) -> i32;
}
const GWL_EXSTYLE: i32 = -20;
const GWL_STYLE: i32 = -16;
const WS_EX_TRANSPARENT: i32 = 0x0000_0020;
const WS_EX_NOACTIVATE: i32 = 0x0800_0000;
const WS_ICONIC: i32 = 0x2000_0000;
const SW_HIDE: i32 = 0;
const SW_RESTORE: i32 = 9;
static mut HEALED: i32 = 0;
static mut TUCKED: i32 = 0;
static mut MYPID: u32 = 0;

unsafe extern "system" fn on_window(h: isize, _l: isize) -> i32 {
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid == MYPID {
        let ex = GetWindowLongW(h, GWL_EXSTYLE);
        if ex & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) != 0 {
            SetWindowLongW(h, GWL_EXSTYLE, ex & !(WS_EX_TRANSPARENT | WS_EX_NOACTIVATE));
            HEALED += 1;
        }
        // 最小化→托盘：任务栏的最小化转隐藏（与关闭同待遇）。在枚举回调
        // 里顺手做——SW_HIDE 是幂等 fire-and-forget，不依赖 tauri 派发
        //（后台线程直调窗口 API 实测不生效；主线程闭包里的 getter 实测
        // 自锁，均见 v0.1.43 验收）。
        if GetWindowLongW(h, GWL_STYLE) & WS_ICONIC != 0 {
            ShowWindow(h, SW_HIDE);
            TUCKED += 1;
        }
    }
    1
}

/// 部分覆盖层/截图/游戏工具会给其它窗口挂点击穿透样式（实测主窗口被
/// 加 WS_EX_TRANSPARENT|LAYERED|NOACTIVATE——鼠标整窗穿透、键盘正常）。
/// 启动时干净、属运行中注入；每轮状态轮询用纯 Win32 枚举本进程顶层
/// 窗口自检剥掉（不依赖 tauri 的 hwnd 派发——实测该路径拿不到句柄）。
pub fn heal() -> usize {
    unsafe {
        HEALED = 0;
        MYPID = GetCurrentProcessId();
        EnumWindows(on_window as *const () as isize, 0);
        HEALED as usize
    }
}

/// 最小化→托盘的收拢步（heal 同一次枚举顺带完成；单独入口给观察线程）。
/// 返回本轮收拢的窗口数（诊断用）。
pub fn tuck_minimized() -> usize {
    unsafe {
        TUCKED = 0;
        MYPID = GetCurrentProcessId();
        EnumWindows(on_window as *const () as isize, 0);
        TUCKED as usize
    }
}

/// 唤起主窗口的 Win32 前置步：SW_RESTORE 一并处理「最小化」与「隐藏」，
/// 尤其是最小化后被观察线程转隐藏的组合态——tauri 的 unminimize 对该
/// 态实测唤不回（窗口以图标态留在原地）。按窗口标题锁定主窗口（托盘
/// 的 siw 消息窗标题不同，不会误中）。返回是否找到并恢复。
pub fn restore_main() -> bool {
    unsafe {
        MYPID = GetCurrentProcessId();
        FOUND.store(0, std::sync::atomic::Ordering::Relaxed);
        EnumWindows(on_restore as *const () as isize, 0);
        FOUND.load(std::sync::atomic::Ordering::Relaxed) != 0
    }
}

static FOUND: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

unsafe extern "system" fn on_restore(h: isize, _l: isize) -> i32 {
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid != MYPID {
        return 1;
    }
    let mut buf = [0u16; 64];
    let n = GetWindowTextW(h, buf.as_mut_ptr(), 64) as usize;
    if n > 0 && buf[..n].iter().copied().eq("OmniFusion Desktop".encode_utf16()) {
        ShowWindow(h, SW_RESTORE);
        FOUND.store(1, std::sync::atomic::Ordering::Relaxed);
    }
    1
}
