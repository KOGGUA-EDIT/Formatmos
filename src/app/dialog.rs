//! 原生 Windows 文件 / 目录选择对话框。
//!
//! - [`pick_media`]：多选打开文件对话框，底层为 comdlg32.dll 的 `GetOpenFileNameW`。
//! - [`pick_folder`]：浏览文件夹对话框，底层为 shell32.dll 的 `SHBrowseForFolderW` +
//!   `SHGetPathFromIDListW`。
//!
//! ## 本地 FFI 声明说明
//!
//! windows-sys 0.61.2 中 `SHBrowseForFolderW`、`SHGetPathFromIDListW`、`BROWSEINFOW`、
//! `ITEMIDLIST` 受 `Win32_UI_Shell_Common` feature 门控；本项目 `Cargo.toml` 仅启用
//! `Win32_UI_Shell`（启用 Shell 不会自动带上 Shell_Common），且不允许修改依赖配置，因此本
//! 文件内部以等价 ABI 的 `unsafe extern "system"` 块直接链接 shell32。`CoTaskMemFree` 未被
//! 门控，仍直连 windows-sys 的 combase.dll 导出。若将来把 `Win32_UI_Shell_Common` 加入
//! features，可将这批符号简化回 windows-sys 直连。

// Win32 结构体的字段名按 registry 原样书写，避免与文档对不上。
#![allow(non_snake_case)]

use std::path::PathBuf;

// 注意：本 crate 根下存在 `mod core;`，写成 `use core::ffi::c_void;` 会与 extern crate
// `core` 构成 E0659 歧义，故统一走 std 的同名类型。
use std::ffi::c_void;

use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_ALLOWMULTISELECT, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY,
    OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

// ---------------------------------------------------------------------------
// 本地 FFI：Win32_UI_Shell_Common 未启用，以下类型 / 函数按 registry ABI 镜像声明。
// ---------------------------------------------------------------------------

/// Shell 项 ID 列表的不透明句柄；本模块只持有其指针，从不解引用内部字节。
#[repr(C)]
struct ITEMIDLIST {
    _opaque: [u8; 0],
}

/// 文件夹浏览回调签名（与 registry 的 `BFFCALLBACK` 一致）；本模块始终传 `None`。
type BffCallback = Option<unsafe extern "system" fn(*mut c_void, u32, isize, isize) -> i32>;

/// 与 windows-sys 0.61.2 `BROWSEINFOW` 字段顺序 / 类型一一对应的本地 ABI 镜像
/// （x86_64：HWND 等句柄为 `*mut c_void`，LPARAM 为 `isize`）。
/// 字段名刻意保留 Win32 原始写法，便于与 registry 源码逐字段对照。
#[allow(non_snake_case)]
#[repr(C)]
struct BROWSEINFOW {
    hwndOwner: *mut c_void,
    pidlRoot: *mut ITEMIDLIST,
    pszDisplayName: *mut u16,
    lpszTitle: *const u16,
    ulFlags: u32,
    lpfn: BffCallback,
    lParam: isize,
    iImage: i32,
}

/// 取自 registry：`BIF_RETURNONLYFSDIRS = 1`，`BIF_NEWDIALOGSTYLE = 64`。
const BIF_RETURNONLYFSDIRS: u32 = 1;
const BIF_NEWDIALOGSTYLE: u32 = 64;

#[link(name = "shell32")]
unsafe extern "system" {
    /// 弹出树形目录浏览框，返回需要由 `CoTaskMemFree` 释放的 PIDL；取消时返回空指针。
    fn SHBrowseForFolderW(lpbi: *const BROWSEINFOW) -> *mut ITEMIDLIST;

    /// 把 PIDL 转换为文件系统路径（UTF-16 写入 `pszpath`，容量 MAX_PATH）；失败返回 0。
    fn SHGetPathFromIDListW(pidl: *const ITEMIDLIST, pszpath: *mut u16) -> i32;
}

/// 多选打开文件对话框。
///
/// 返回每个被选中文件的完整路径；用户取消时返回空 `Vec`。`initial_dir` 经
/// `lpstrInitialDir` 传入对话框作为起始目录；传入 `None` 时由系统决定初始位置。
///
/// 过滤器顺序：媒体文件（视频 + 音频 + 图片合并）、视频文件、音频文件、图片文件、所有文件。
pub fn pick_media(initial_dir: Option<&str>) -> Vec<PathBuf> {
    const VIDEO: &str = "*.mp4;*.mkv;*.mov;*.avi;*.webm;*.m4v;*.mpg;*.mpeg;*.ts;*.m2ts;*.m2v;*.flv;*.wmv;*.ogv;*.rmvb;*.mts;*.3gp;*.vob";
    const AUDIO: &str = "*.mp3;*.wav;*.flac;*.aac;*.ogg;*.opus;*.m4a;*.wma;*.ape;*.aiff;*.aif;*.au;*.mka";
    const IMAGE: &str = "*.jpg;*.jpeg;*.png;*.gif;*.bmp;*.webp;*.tiff;*.tif;*.svg;*.ico;*.heic;*.avif";

    // 过滤器：每项 "描述\0通配\0"，整串以 "\0\0" 结尾。该 Vec 在 GetOpenFileNameW 调用
    // 期间必须存活，故先绑定到局部变量，结构体里只存裸指针。
    let filter: Vec<u16> = format!(
        "媒体文件\0{VIDEO};{AUDIO};{IMAGE}\0视频文件\0{VIDEO}\0音频文件\0{AUDIO}\0图片文件\0{IMAGE}\0所有文件\0*.*\0\0"
    )
    .encode_utf16()
    .collect();

    // 对话框标题，同样需在调用期间存活。
    let title: Vec<u16> = "选择媒体文件\0".encode_utf16().collect();

    // 起始目录（UTF-16 且带结尾 NUL）；为空时传空指针。Vec 存活到本次调用结束。
    let initial_dir_utf16: Vec<u16> = initial_dir
        .map(|s| s.encode_utf16().chain([0u16]).collect())
        .unwrap_or_default();
    let lpstr_initial_dir: *const u16 = if initial_dir_utf16.is_empty() {
        core::ptr::null()
    } else {
        initial_dir_utf16.as_ptr()
    };

    // 文件路径缓冲；nMaxFile 与缓冲长度保持一致，避免 API 写入越界。
    let mut file_buf = vec![0u16; 32 * 1024];

    let mut ofn: OPENFILENAMEW = unsafe { core::mem::zeroed() };
    ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = core::ptr::null_mut();
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrInitialDir = lpstr_initial_dir;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_EXPLORER
        | OFN_FILEMUSTEXIST
        | OFN_PATHMUSTEXIST
        | OFN_HIDEREADONLY
        | OFN_NOCHANGEDIR
        | OFN_ALLOWMULTISELECT;

    // SAFETY: ofn 为栈上零初始化结构体；filter / title / initial_dir_utf16 / file_buf
    // 均在本次调用期间存活；nMaxFile 与 file_buf 容量一致；hwndOwner 为空句柄。
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        // 用户取消或对话框创建失败。
        return Vec::new();
    }

    // 多选缓冲格式：目录\0文件1\0文件2\0…\0\0；单选时整段即完整路径。
    let mut parts: Vec<String> = Vec::new();
    let mut start = 0usize;
    for i in 0..file_buf.len() {
        if file_buf[i] == 0 {
            if i == start {
                // 连续 NUL（或缓冲为空）→ 解析结束；空串不产生条目。
                break;
            }
            parts.push(String::from_utf16_lossy(&file_buf[start..i]));
            start = i + 1;
        }
    }

    if parts.is_empty() {
        return Vec::new();
    }
    if parts.len() == 1 {
        return vec![PathBuf::from(parts.remove(0))];
    }

    let dir = PathBuf::from(parts.remove(0));
    parts.into_iter().map(|name| dir.join(name)).collect()
}

/// 浏览文件夹对话框。
///
/// 返回用户选中的文件系统目录；取消选择或取回路径失败时返回 `None`。
///
/// `initial_dir` 参数保留以对齐调用方接口，但 `SHBrowseForFolderW` 本身没有初始目录
/// 入参（`pidlRoot` 固定留空），当前实现忽略该参数；如需指定起始目录，需另行引入
/// COM / `SHGetKnownFolderIDList` 等代码，本模块不为此扩展依赖。
pub fn pick_folder(initial_dir: Option<&str>) -> Option<PathBuf> {
    // 保留参数位；当前忽略，见函数文档注释。
    let _ = initial_dir;

    // 标题字符串在对话框调用期间存活，先绑定到局部 Vec。
    let title: Vec<u16> = "选择文件夹\0".encode_utf16().collect();
    // pszDisplayName 缓冲：容纳选中项的显示名，MAX_PATH 长度足够。
    let mut display_name = [0u16; 260];

    let mut bi: BROWSEINFOW = unsafe { core::mem::zeroed() };
    // SAFETY: bi 为栈上零初始化结构体；title / display_name 在本次调用期间存活。
    bi.hwndOwner = core::ptr::null_mut();
    bi.pidlRoot = core::ptr::null_mut();
    bi.pszDisplayName = display_name.as_mut_ptr();
    bi.lpszTitle = title.as_ptr();
    bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
    bi.lpfn = None;
    bi.lParam = 0;
    bi.iImage = 0;

    // SAFETY: bi 指针有效；lpfn 为空回调；hwndOwner / pidlRoot 均为空。
    let pidl = unsafe { SHBrowseForFolderW(&bi) };
    if pidl.is_null() {
        // 用户取消。
        return None;
    }

    // 路径缓冲 MAX_PATH；SHGetPathFromIDListW 写入到第一个 NUL 为止。
    let mut path_buf = [0u16; 260];
    // SAFETY: pidl 非空且由 shell32 分配；path_buf 容量为 260 个 u16。
    let ok = unsafe { SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) };

    // 释放 PIDL；本函数内此后不再使用该指针，故只释放一次、不重复置空。
    // SAFETY: pidl 来自 SHBrowseForFolderW，必须且只能用 CoTaskMemFree 释放一次；
    // CoTaskMemFree 形参为 *const c_void，故做一次指针转型。
    unsafe {
        CoTaskMemFree(pidl as *const c_void);
    }

    if ok == 0 {
        return None;
    }

    let len = path_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(path_buf.len());
    if len == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&path_buf[..len]);
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}
