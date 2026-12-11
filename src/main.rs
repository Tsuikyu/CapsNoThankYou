#![windows_subsystem = "windows"]

use std::{
    ffi::c_void,
    mem::{self, size_of},
    ptr,
};

use std::os::windows::ffi::OsStrExt;

type Handle = *mut c_void;
type Hwnd = Handle;
type Hinstance = Handle;
type Hhook = Handle;
type Hicon = Handle;
type Hmenu = Handle;
type Hkey = Handle;
type Bool = i32;
type Lresult = isize;
type Wndproc = Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> Lresult>;
type Hookproc = Option<unsafe extern "system" fn(i32, usize, isize) -> Lresult>;

const VK_CAPITAL: u32 = 0x14;
const VK_ESCAPE: u32 = 0x1B;
const VK_LCONTROL: u32 = 0xA2;
const VK_LSHIFT: u32 = 0xA0;
const VK_LMENU: u32 = 0xA4;
const VK_TAB: u32 = 0x09;
const VK_BACK: u32 = 0x08;
const VK_RETURN: u32 = 0x0D;
const VK_SPACE: u32 = 0x20;
const VK_DELETE: u32 = 0x2E;
const VK_F1: u32 = 0x70;

const WH_KEYBOARD_LL: i32 = 13;
const HC_ACTION: i32 = 0;
const LLKHF_INJECTED: u32 = 0x10;

const WM_KEYDOWN: usize = 0x0100;
const WM_KEYUP: usize = 0x0101;
const WM_SYSKEYDOWN: usize = 0x0104;
const WM_SYSKEYUP: usize = 0x0105;
const WM_DESTROY: u32 = 0x0002;
const WM_TIMER: u32 = 0x0113;
const WM_APP: u32 = 0x8000;
const WM_TRAY: u32 = WM_APP + 1;
const WM_KEY_CAPTURED: u32 = WM_APP + 2;
const WM_LBUTTONUP: isize = 0x0202;
const WM_RBUTTONUP: isize = 0x0205;

const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 0x01;
const NIF_ICON: u32 = 0x02;
const NIF_TIP: u32 = 0x04;

const MF_STRING: u32 = 0x0000;
const MF_GRAYED: u32 = 0x0001;
const MF_CHECKED: u32 = 0x0008;
const MF_POPUP: u32 = 0x0010;
const MF_SEPARATOR: u32 = 0x0800;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;

const ID_MAP_DISABLED: u32 = 1100;
const ID_MAP_ESCAPE: u32 = 1101;
const ID_MAP_CONTROL: u32 = 1102;
const ID_MAP_SHIFT: u32 = 1103;
const ID_MAP_ALT: u32 = 1104;
const ID_MAP_TAB: u32 = 1105;
const ID_MAP_BACKSPACE: u32 = 1106;
const ID_MAP_ENTER: u32 = 1107;
const ID_MAP_SPACE: u32 = 1108;
const ID_MAP_DELETE: u32 = 1109;
const ID_MAP_F1: u32 = 1120;
const ID_MAP_F12: u32 = 1131;
const ID_MAP_CUSTOM: u32 = 1140;
const ID_LANG_SYSTEM: u32 = 1200;
const ID_LANG_JAPANESE: u32 = 1201;
const ID_LANG_ENGLISH: u32 = 1202;
const ID_LANG_KOREAN: u32 = 1203;
const ID_STARTUP: u32 = 1300;
const ID_QUIT: u32 = 1301;

const TIMER_ID: usize = 1;
const TIMER_INTERVAL_MS: u32 = 500;
const ERROR_ALREADY_EXISTS: u32 = 183;
const OWN_INPUT_TAG: usize = 0x434E_5459;
const CORRECTION_IDLE: u8 = 0;
const CORRECTION_TOGGLE_PENDING: u8 = 1;
const CORRECTION_RELEASE_PENDING: u8 = 2;

const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;
const KEY_QUERY_VALUE: u32 = 0x0001;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_OPTION_NON_VOLATILE: u32 = 0;
const APP_NAME: &str = "CapsNoThankYou";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const SETTINGS_KEY: &str = "Software\\CapsNoThankYou";
const MUTEX_NAME: &str = "Local\\CapsNoThankYou-05EA6B0E-1736-44E2-913B-871C57710B41";

#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
enum Language {
    Japanese = 1,
    English = 2,
    Korean = 3,
}

#[derive(Copy, Clone)]
enum Text {
    StatusDisabled,
    StatusAssigned,
    AssignMenu,
    MapDisabled,
    MapEscape,
    MapControl,
    MapShift,
    MapAlt,
    MapTab,
    MapBackspace,
    MapEnter,
    MapSpace,
    MapDelete,
    AnyKey,
    LanguageMenu,
    FollowWindows,
    Japanese,
    English,
    Korean,
    StartupEnable,
    StartupDisable,
    Exit,
    CapturePrompt,
    CaptureCancelled,
    CaptureSaved,
    StartupEnabled,
    StartupDisabled,
    SettingsError,
    StartupSetError,
    StartupOpenError,
    StartupRemoveError,
    ExecutablePathError,
    MutexError,
    IconError,
    WindowRegisterError,
    WindowCreateError,
    HookError,
    TrayError,
    TimerError,
    MessageLoopError,
}

static mut APP_ICON: Hicon = ptr::null_mut();
static mut APP_WINDOW: Hwnd = ptr::null_mut();
static mut KEYBOARD_HOOK: Hhook = ptr::null_mut();
static mut CURRENT_LANGUAGE: Language = Language::Japanese;
static mut LANGUAGE_PREFERENCE: u32 = 0;
static mut CURRENT_MAPPING: u32 = 0;
static mut CAPTURE_NEXT_KEY: bool = false;
static mut CAPTURED_KEY_UP: u32 = 0;
static mut CORRECTION_STATE: u8 = CORRECTION_IDLE;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    point: Point,
}

#[repr(C)]
struct Kbdllhookstruct {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    extra_info: usize,
}

#[repr(C)]
struct Wndclassw {
    style: u32,
    lpfn_wnd_proc: Wndproc,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Hicon,
    h_cursor: Handle,
    hbr_background: Handle,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct NotifyIconDataw {
    cb_size: u32,
    hwnd: Hwnd,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: Hicon,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: [u8; 16],
    h_balloon_icon: Hicon,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct KeyboardInput {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct MouseInput {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct HardwareInput {
    u_msg: u32,
    w_param_l: u16,
    w_param_h: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
union InputData {
    ki: KeyboardInput,
    mi: MouseInput,
    hi: HardwareInput,
}

#[repr(C)]
struct Input {
    input_type: u32,
    data: InputData,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn AppendMenuW(menu: Hmenu, flags: u32, item_id: usize, item: *const u16) -> Bool;
    fn CallNextHookEx(hhk: Hhook, n_code: i32, w_param: usize, l_param: isize) -> Lresult;
    fn CreateIconFromResourceEx(pres_bits: *mut u8, size: u32, is_icon: Bool, version: u32, cx: i32, cy: i32, flags: u32) -> Hicon;
    fn CreatePopupMenu() -> Hmenu;
    fn CreateWindowExW(ex_style: u32, class_name: *const u16, window_name: *const u16, style: u32, x: i32, y: i32, width: i32, height: i32, parent: Hwnd, menu: Hmenu, instance: Hinstance, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> Lresult;
    fn DestroyIcon(icon: Hicon) -> Bool;
    fn DestroyMenu(menu: Hmenu) -> Bool;
    fn DestroyWindow(hwnd: Hwnd) -> Bool;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn GetCursorPos(point: *mut Point) -> Bool;
    fn GetKeyState(virtual_key: i32) -> i16;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn GetUserDefaultUILanguage() -> u16;
    fn KillTimer(hwnd: Hwnd, timer_id: usize) -> Bool;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
    fn PostMessageW(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> Bool;
    fn PostQuitMessage(exit_code: i32);
    fn RegisterClassW(class: *const Wndclassw) -> u16;
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    fn SetTimer(hwnd: Hwnd, timer_id: usize, interval: u32, callback: Option<unsafe extern "system" fn(Hwnd, u32, usize, u32)>) -> usize;
    fn SetWindowsHookExW(id_hook: i32, hook_proc: Hookproc, instance: Hinstance, thread_id: u32) -> Hhook;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> Bool;
    fn TrackPopupMenu(menu: Hmenu, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Hwnd, rect: *const c_void) -> u32;
    fn TranslateMessage(msg: *const Msg) -> Bool;
    fn UnhookWindowsHookEx(hook: Hhook) -> Bool;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *mut NotifyIconDataw) -> Bool;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CloseHandle(handle: Handle) -> Bool;
    fn CreateMutexW(attributes: *mut c_void, initial_owner: Bool, name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCloseKey(key: Hkey) -> i32;
    fn RegCreateKeyExW(key: Hkey, sub_key: *const u16, reserved: u32, class: *mut u16, options: u32, desired: u32, security_attributes: *mut c_void, result: *mut Hkey, disposition: *mut u32) -> i32;
    fn RegDeleteValueW(key: Hkey, value_name: *const u16) -> i32;
    fn RegOpenKeyExW(key: Hkey, sub_key: *const u16, options: u32, desired: u32, result: *mut Hkey) -> i32;
    fn RegQueryValueExW(key: Hkey, value_name: *const u16, reserved: *mut u32, value_type: *mut u32, data: *mut u8, data_size: *mut u32) -> i32;
    fn RegSetValueExW(key: Hkey, value_name: *const u16, reserved: u32, value_type: u32, data: *const u8, data_size: u32) -> i32;
}

fn tr(language: Language, text: Text) -> &'static str {
    use Text::*;
    match language {
        Language::Japanese => match text {
            StatusDisabled => "CapsLockキー: 無効",
            StatusAssigned => "CapsLock → ",
            AssignMenu => "CapsLockの割り当て",
            MapDisabled => "無効化",
            MapEscape => "Esc",
            MapControl => "左Ctrl",
            MapShift => "左Shift",
            MapAlt => "左Alt",
            MapTab => "Tab",
            MapBackspace => "Backspace",
            MapEnter => "Enter",
            MapSpace => "Space",
            MapDelete => "Delete",
            AnyKey => "任意のキーを割り当て…",
            LanguageMenu => "表示言語",
            FollowWindows => "Windowsの言語に合わせる",
            Japanese => "日本語",
            English => "English",
            Korean => "한국어",
            StartupEnable => "ログオン時に自動起動",
            StartupDisable => "ログオン時の自動起動を解除",
            Exit => "終了",
            CapturePrompt => "この画面を閉じてから、CapsLockに割り当てるキーを一度押してください。Escを押すとキャンセルします。",
            CaptureCancelled => "キーの割り当てをキャンセルしました。",
            CaptureSaved => "CapsLockの割り当てを更新しました: ",
            StartupEnabled => "ログオン時の自動起動を有効にしました。",
            StartupDisabled => "ログオン時の自動起動を解除しました。",
            SettingsError => "設定を保存できませんでした。",
            StartupSetError => "ログオン時起動の設定に失敗しました。",
            StartupOpenError => "ログオン時起動の設定を開けませんでした。",
            StartupRemoveError => "ログオン時起動の解除に失敗しました。",
            ExecutablePathError => "実行ファイルの場所を取得できませんでした。",
            MutexError => "多重起動防止の初期化に失敗しました。",
            IconError => "アイコンを読み込めませんでした。",
            WindowRegisterError => "常駐ウィンドウを登録できませんでした。",
            WindowCreateError => "常駐ウィンドウを作成できませんでした。",
            HookError => "キーボードフックを開始できませんでした。",
            TrayError => "通知領域にアイコンを追加できませんでした。",
            TimerError => "CapsLockをオフにする入力を再試行できませんでした。",
            MessageLoopError => "Windowsのメッセージ待機に失敗しました。",
        },
        Language::English => match text {
            StatusDisabled => "CapsLock: disabled",
            StatusAssigned => "CapsLock → ",
            AssignMenu => "Assign CapsLock to",
            MapDisabled => "Disabled",
            MapEscape => "Esc",
            MapControl => "Left Ctrl",
            MapShift => "Left Shift",
            MapAlt => "Left Alt",
            MapTab => "Tab",
            MapBackspace => "Backspace",
            MapEnter => "Enter",
            MapSpace => "Space",
            MapDelete => "Delete",
            AnyKey => "Choose any key…",
            LanguageMenu => "Language",
            FollowWindows => "Use Windows language",
            Japanese => "日本語",
            English => "English",
            Korean => "한국어",
            StartupEnable => "Start automatically at sign-in",
            StartupDisable => "Disable automatic start",
            Exit => "Exit",
            CapturePrompt => "Close this message, then press the key to assign to CapsLock. Press Esc to cancel.",
            CaptureCancelled => "Key assignment cancelled.",
            CaptureSaved => "CapsLock is now assigned to ",
            StartupEnabled => "Automatic start at sign-in is enabled.",
            StartupDisabled => "Automatic start at sign-in is disabled.",
            SettingsError => "Could not save the setting.",
            StartupSetError => "Could not enable automatic start.",
            StartupOpenError => "Could not open the automatic start setting.",
            StartupRemoveError => "Could not disable automatic start.",
            ExecutablePathError => "Could not find the app's executable path.",
            MutexError => "Could not initialize the single-instance guard.",
            IconError => "Could not load the app icon.",
            WindowRegisterError => "Could not register the background window.",
            WindowCreateError => "Could not create the background window.",
            HookError => "Could not start the keyboard hook.",
            TrayError => "Could not add the tray icon.",
            TimerError => "Could not retry the CapsLock correction.",
            MessageLoopError => "Windows message processing failed.",
        },
        Language::Korean => match text {
            StatusDisabled => "CapsLock: 사용 안 함",
            StatusAssigned => "CapsLock → ",
            AssignMenu => "CapsLock 키 할당",
            MapDisabled => "사용 안 함",
            MapEscape => "Esc",
            MapControl => "왼쪽 Ctrl",
            MapShift => "왼쪽 Shift",
            MapAlt => "왼쪽 Alt",
            MapTab => "Tab",
            MapBackspace => "Backspace",
            MapEnter => "Enter",
            MapSpace => "Space",
            MapDelete => "Delete",
            AnyKey => "임의의 키 선택…",
            LanguageMenu => "표시 언어",
            FollowWindows => "Windows 언어 사용",
            Japanese => "日本語",
            English => "English",
            Korean => "한국어",
            StartupEnable => "로그인 시 자동 시작",
            StartupDisable => "자동 시작 끄기",
            Exit => "종료",
            CapturePrompt => "이 메시지를 닫은 다음 CapsLock에 할당할 키를 한 번 누르세요. 취소하려면 Esc를 누르세요.",
            CaptureCancelled => "키 할당이 취소되었습니다.",
            CaptureSaved => "CapsLock 할당 키: ",
            StartupEnabled => "로그인 시 자동 시작을 켰습니다.",
            StartupDisabled => "로그인 시 자동 시작을 껐습니다.",
            SettingsError => "설정을 저장하지 못했습니다.",
            StartupSetError => "자동 시작을 켜지 못했습니다.",
            StartupOpenError => "자동 시작 설정을 열지 못했습니다.",
            StartupRemoveError => "자동 시작을 끄지 못했습니다.",
            ExecutablePathError => "앱 실행 파일 경로를 찾지 못했습니다.",
            MutexError => "중복 실행 방지 기능을 초기화하지 못했습니다.",
            IconError => "앱 아이콘을 불러오지 못했습니다.",
            WindowRegisterError => "백그라운드 창을 등록하지 못했습니다.",
            WindowCreateError => "백그라운드 창을 만들지 못했습니다.",
            HookError => "키보드 후크를 시작하지 못했습니다.",
            TrayError => "알림 영역에 아이콘을 추가하지 못했습니다.",
            TimerError => "CapsLock 끄기를 다시 시도하지 못했습니다.",
            MessageLoopError => "Windows 메시지 처리가 실패했습니다.",
        },
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn fill_wide<const N: usize>(destination: &mut [u16; N], value: &str) {
    for (out, unit) in destination.iter_mut().zip(value.encode_utf16()) {
        *out = unit;
    }
}

fn show_message(text: &str, is_error: bool) {
    let text_wide = wide(text);
    let title_wide = wide(APP_NAME);
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            text_wide.as_ptr(),
            title_wide.as_ptr(),
            if is_error { 0x10 } else { 0x40 },
        );
    }
}

fn hkey_current_user() -> Hkey {
    0x8000_0001usize as Hkey
}

fn read_setting(name: &str, default: u32) -> u32 {
    let sub_key = wide(SETTINGS_KEY);
    let value_name = wide(name);
    let mut key = ptr::null_mut();
    if unsafe { RegOpenKeyExW(hkey_current_user(), sub_key.as_ptr(), 0, KEY_QUERY_VALUE, &mut key) } != 0 {
        return default;
    }
    let mut value_type = 0;
    let mut value = default;
    let mut data_size = size_of::<u32>() as u32;
    let result = unsafe {
        RegQueryValueExW(
            key,
            value_name.as_ptr(),
            ptr::null_mut(),
            &mut value_type,
            (&mut value as *mut u32).cast(),
            &mut data_size,
        )
    };
    unsafe { RegCloseKey(key) };
    if result == 0 && value_type == REG_DWORD && data_size == size_of::<u32>() as u32 {
        value
    } else {
        default
    }
}

fn write_setting(name: &str, value: u32) -> Result<(), u32> {
    let sub_key = wide(SETTINGS_KEY);
    let value_name = wide(name);
    let mut key = ptr::null_mut();
    let opened = unsafe {
        RegCreateKeyExW(
            hkey_current_user(),
            sub_key.as_ptr(),
            0,
            ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            ptr::null_mut(),
            &mut key,
            ptr::null_mut(),
        )
    };
    if opened != 0 {
        return Err(opened as u32);
    }
    let written = unsafe {
        RegSetValueExW(
            key,
            value_name.as_ptr(),
            0,
            REG_DWORD,
            (&value as *const u32).cast(),
            size_of::<u32>() as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    if written == 0 { Ok(()) } else { Err(written as u32) }
}

fn system_language() -> Language {
    let primary = unsafe { GetUserDefaultUILanguage() } & 0x03FF;
    match primary {
        0x11 => Language::Japanese,
        0x12 => Language::Korean,
        _ => Language::English,
    }
}

fn language_from_preference(preference: u32) -> Language {
    match preference {
        1 => Language::Japanese,
        2 => Language::English,
        3 => Language::Korean,
        _ => system_language(),
    }
}

fn startup_is_installed() -> bool {
    let sub_key = wide(RUN_KEY);
    let value_name = wide(APP_NAME);
    let mut key = ptr::null_mut();
    let opened = unsafe { RegOpenKeyExW(hkey_current_user(), sub_key.as_ptr(), 0, KEY_QUERY_VALUE, &mut key) };
    if opened != 0 {
        return false;
    }
    let mut data_size = 0;
    let queried = unsafe {
        RegQueryValueExW(
            key,
            value_name.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut data_size,
        )
    };
    unsafe { RegCloseKey(key) };
    queried == 0
}

fn install_startup(language: Language) -> Result<(), String> {
    let path = std::env::current_exe().map_err(|_| tr(language, Text::ExecutablePathError).to_string())?;
    let mut command: Vec<u16> = std::iter::once(b'"' as u16).collect();
    command.extend(path.as_os_str().encode_wide());
    command.push(b'"' as u16);
    command.push(0);

    let sub_key = wide(RUN_KEY);
    let value_name = wide(APP_NAME);
    let mut key = ptr::null_mut();
    let opened = unsafe {
        RegCreateKeyExW(
            hkey_current_user(),
            sub_key.as_ptr(),
            0,
            ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            ptr::null_mut(),
            &mut key,
            ptr::null_mut(),
        )
    };
    if opened != 0 {
        return Err(format!("{} ({opened})", tr(language, Text::StartupSetError)));
    }
    let bytes = (command.len() * size_of::<u16>()) as u32;
    let written = unsafe { RegSetValueExW(key, value_name.as_ptr(), 0, REG_SZ, command.as_ptr().cast(), bytes) };
    unsafe { RegCloseKey(key) };
    if written != 0 {
        return Err(format!("{} ({written})", tr(language, Text::StartupSetError)));
    }
    Ok(())
}

fn uninstall_startup(language: Language) -> Result<(), String> {
    let sub_key = wide(RUN_KEY);
    let value_name = wide(APP_NAME);
    let mut key = ptr::null_mut();
    let opened = unsafe { RegOpenKeyExW(hkey_current_user(), sub_key.as_ptr(), 0, KEY_SET_VALUE, &mut key) };
    if opened == 2 {
        return Ok(());
    }
    if opened != 0 {
        return Err(format!("{} ({opened})", tr(language, Text::StartupOpenError)));
    }
    let deleted = unsafe { RegDeleteValueW(key, value_name.as_ptr()) };
    unsafe { RegCloseKey(key) };
    if deleted != 0 && deleted != 2 {
        return Err(format!("{} ({deleted})", tr(language, Text::StartupRemoveError)));
    }
    Ok(())
}

fn icon_handle() -> Hicon {
    let ico = include_bytes!("../assets/CapsNoThankYou.ico");
    if ico.len() < 22 {
        return ptr::null_mut();
    }
    let image_size = u32::from_le_bytes([ico[14], ico[15], ico[16], ico[17]]) as usize;
    let image_offset = u32::from_le_bytes([ico[18], ico[19], ico[20], ico[21]]) as usize;
    if image_size == 0 || image_offset > ico.len() || image_offset + image_size > ico.len() {
        return ptr::null_mut();
    }
    unsafe {
        CreateIconFromResourceEx(
            ico[image_offset..].as_ptr() as *mut u8,
            image_size as u32,
            1,
            0x0003_0000,
            64,
            64,
            0,
        )
    }
}

fn key_name(language: Language, vk: u32) -> String {
    match vk {
        0 => tr(language, Text::MapDisabled).to_string(),
        VK_ESCAPE => tr(language, Text::MapEscape).to_string(),
        VK_LCONTROL => tr(language, Text::MapControl).to_string(),
        VK_LSHIFT => tr(language, Text::MapShift).to_string(),
        VK_LMENU => tr(language, Text::MapAlt).to_string(),
        VK_TAB => tr(language, Text::MapTab).to_string(),
        VK_BACK => tr(language, Text::MapBackspace).to_string(),
        VK_RETURN => tr(language, Text::MapEnter).to_string(),
        VK_SPACE => tr(language, Text::MapSpace).to_string(),
        VK_DELETE => tr(language, Text::MapDelete).to_string(),
        VK_F1..=0x7B => format!("F{}", vk - VK_F1 + 1),
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).unwrap_or('?').to_string(),
        _ => format!("VK 0x{vk:02X}"),
    }
}

fn status_text(language: Language, mapping: u32) -> String {
    if mapping == 0 {
        tr(language, Text::StatusDisabled).to_string()
    } else {
        format!("{}{}", tr(language, Text::StatusAssigned), key_name(language, mapping))
    }
}

fn make_notify_data(hwnd: Hwnd, icon: Hicon, language: Language, mapping: u32) -> NotifyIconDataw {
    let mut data: NotifyIconDataw = unsafe { mem::zeroed() };
    data.cb_size = size_of::<NotifyIconDataw>() as u32;
    data.hwnd = hwnd;
    data.u_id = 1;
    data.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.u_callback_message = WM_TRAY;
    data.h_icon = icon;
    fill_wide(&mut data.sz_tip, &format!("CapsNoThankYou | {}", status_text(language, mapping)));
    data
}

fn add_tray_icon(hwnd: Hwnd, icon: Hicon, language: Language, mapping: u32) -> bool {
    let mut data = make_notify_data(hwnd, icon, language, mapping);
    unsafe { Shell_NotifyIconW(NIM_ADD, &mut data) != 0 }
}

fn modify_tray_icon(hwnd: Hwnd, icon: Hicon, language: Language, mapping: u32) {
    let mut data = make_notify_data(hwnd, icon, language, mapping);
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &mut data);
    }
}

fn remove_tray_icon(hwnd: Hwnd, icon: Hicon, language: Language, mapping: u32) {
    let mut data = make_notify_data(hwnd, icon, language, mapping);
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &mut data);
    }
}

fn is_key_down(message: usize) -> bool {
    message == WM_KEYDOWN || message == WM_SYSKEYDOWN
}

fn is_key_up(message: usize) -> bool {
    message == WM_KEYUP || message == WM_SYSKEYUP
}

fn extended_key_flag(vk: u32) -> u32 {
    match vk {
        0x21..=0x2E | 0x5B..=0x5D | 0x6F | 0x90 | 0xA3 | 0xA5 => 0x0001,
        _ => 0,
    }
}

fn key_input(vk: u32, flags: u32) -> Input {
    Input {
        input_type: 1, // INPUT_KEYBOARD
        data: InputData {
            ki: KeyboardInput {
                w_vk: vk as u16,
                w_scan: 0,
                dw_flags: extended_key_flag(vk) | flags,
                time: 0,
                dw_extra_info: OWN_INPUT_TAG,
            },
        },
    }
}

fn send_mapped_key(vk: u32, down: bool) {
    let flags = if down { 0 } else { 0x0002 }; // KEYEVENTF_KEYUP
    let input = key_input(vk, flags);
    unsafe {
        SendInput(1, &input, size_of::<Input>() as i32);
    }
}

unsafe extern "system" fn keyboard_hook(code: i32, w_param: usize, l_param: isize) -> Lresult {
    if code == HC_ACTION && l_param != 0 {
        let key = unsafe { &*(l_param as *const Kbdllhookstruct) };
        let key_up = is_key_up(w_param);
        let key_down = is_key_down(w_param);

        if key.vk_code == VK_CAPITAL {
            // This app's tagged correction may pass; all other CapsLock events are handled here.
            if key.flags & LLKHF_INJECTED != 0 && key.extra_info == OWN_INPUT_TAG {
                return unsafe { CallNextHookEx(ptr::null_mut(), code, w_param, l_param) };
            }
            if !unsafe { CAPTURE_NEXT_KEY } {
                let mapping = unsafe { CURRENT_MAPPING };
                if mapping != 0 {
                    if key_down {
                        send_mapped_key(mapping, true);
                    } else if key_up {
                        send_mapped_key(mapping, false);
                    }
                }
            }
            return 1;
        }

        let captured_release = unsafe { CAPTURED_KEY_UP };
        if captured_release != 0 && key.vk_code == captured_release {
            if key_up {
                unsafe { CAPTURED_KEY_UP = 0 };
            }
            return 1;
        }

        if unsafe { CAPTURE_NEXT_KEY } && key_down && key.flags & LLKHF_INJECTED == 0 {
            let chosen = key.vk_code;
            unsafe {
                CAPTURE_NEXT_KEY = false;
                CAPTURED_KEY_UP = chosen;
                PostMessageW(APP_WINDOW, WM_KEY_CAPTURED, if chosen == VK_ESCAPE { 0 } else { chosen as usize }, 0);
            }
            return 1;
        }
    }
    unsafe { CallNextHookEx(ptr::null_mut(), code, w_param, l_param) }
}

fn correction_input(flags: u32) -> Input {
    Input {
        input_type: 1,
        data: InputData {
            ki: KeyboardInput {
                w_vk: VK_CAPITAL as u16,
                w_scan: 0,
                dw_flags: flags,
                time: 0,
                dw_extra_info: OWN_INPUT_TAG,
            },
        },
    }
}

fn begin_capslock_correction() -> bool {
    let is_on = unsafe { (GetKeyState(VK_CAPITAL as i32) as u16 & 1) != 0 };
    if !is_on {
        return false;
    }
    let inputs = [correction_input(0), correction_input(0x0002)];
    match unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<Input>() as i32) } {
        2 => false,
        1 => {
            unsafe { CORRECTION_STATE = CORRECTION_RELEASE_PENDING };
            true
        }
        _ => {
            unsafe { CORRECTION_STATE = CORRECTION_TOGGLE_PENDING };
            true
        }
    }
}

fn retry_capslock_correction() -> bool {
    let state = unsafe { CORRECTION_STATE };
    match state {
        CORRECTION_TOGGLE_PENDING => {
            let inputs = [correction_input(0), correction_input(0x0002)];
            match unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<Input>() as i32) } {
                2 => {
                    unsafe { CORRECTION_STATE = CORRECTION_IDLE };
                    true
                }
                1 => {
                    unsafe { CORRECTION_STATE = CORRECTION_RELEASE_PENDING };
                    false
                }
                _ => false,
            }
        }
        CORRECTION_RELEASE_PENDING => {
            let release = correction_input(0x0002);
            if unsafe { SendInput(1, &release, size_of::<Input>() as i32) } == 1 {
                unsafe { CORRECTION_STATE = CORRECTION_IDLE };
                true
            } else {
                false
            }
        }
        _ => true,
    }
}

fn append_menu_string(menu: Hmenu, flags: u32, command: usize, label: &str) {
    let label = wide(label);
    unsafe {
        AppendMenuW(menu, flags, command, label.as_ptr());
    }
}

fn append_mapping_item(menu: Hmenu, command: u32, target: u32, language: Language, label: &str, current_mapping: u32) {
    let checked = if target == current_mapping { MF_CHECKED } else { 0 };
    append_menu_string(menu, MF_STRING | checked, command as usize, label);
    let _ = language; // Labels are already localized by the caller.
}

fn show_tray_menu(hwnd: Hwnd) {
    let language = unsafe { CURRENT_LANGUAGE };
    let mapping = unsafe { CURRENT_MAPPING };
    let preference = unsafe { LANGUAGE_PREFERENCE };
    unsafe {
        let menu = CreatePopupMenu();
        let mapping_menu = CreatePopupMenu();
        let language_menu = CreatePopupMenu();
        if menu.is_null() || mapping_menu.is_null() || language_menu.is_null() {
            if !menu.is_null() {
                DestroyMenu(menu);
            }
            if !mapping_menu.is_null() {
                DestroyMenu(mapping_menu);
            }
            if !language_menu.is_null() {
                DestroyMenu(language_menu);
            }
            return;
        }

        append_menu_string(menu, MF_STRING | MF_GRAYED, 0, &status_text(language, mapping));
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());

        append_mapping_item(mapping_menu, ID_MAP_DISABLED, 0, language, tr(language, Text::MapDisabled), mapping);
        AppendMenuW(mapping_menu, MF_SEPARATOR, 0, ptr::null());
        append_mapping_item(mapping_menu, ID_MAP_ESCAPE, VK_ESCAPE, language, tr(language, Text::MapEscape), mapping);
        append_mapping_item(mapping_menu, ID_MAP_CONTROL, VK_LCONTROL, language, tr(language, Text::MapControl), mapping);
        append_mapping_item(mapping_menu, ID_MAP_SHIFT, VK_LSHIFT, language, tr(language, Text::MapShift), mapping);
        append_mapping_item(mapping_menu, ID_MAP_ALT, VK_LMENU, language, tr(language, Text::MapAlt), mapping);
        append_mapping_item(mapping_menu, ID_MAP_TAB, VK_TAB, language, tr(language, Text::MapTab), mapping);
        append_mapping_item(mapping_menu, ID_MAP_BACKSPACE, VK_BACK, language, tr(language, Text::MapBackspace), mapping);
        append_mapping_item(mapping_menu, ID_MAP_ENTER, VK_RETURN, language, tr(language, Text::MapEnter), mapping);
        append_mapping_item(mapping_menu, ID_MAP_SPACE, VK_SPACE, language, tr(language, Text::MapSpace), mapping);
        append_mapping_item(mapping_menu, ID_MAP_DELETE, VK_DELETE, language, tr(language, Text::MapDelete), mapping);
        AppendMenuW(mapping_menu, MF_SEPARATOR, 0, ptr::null());
        for number in 0..12 {
            let target = VK_F1 + number;
            let label = format!("F{}", number + 1);
            append_mapping_item(mapping_menu, ID_MAP_F1 + number, target, language, &label, mapping);
        }
        AppendMenuW(mapping_menu, MF_SEPARATOR, 0, ptr::null());
        append_menu_string(mapping_menu, MF_STRING, ID_MAP_CUSTOM as usize, tr(language, Text::AnyKey));
        append_menu_string(menu, MF_POPUP, mapping_menu as usize, tr(language, Text::AssignMenu));

        let system_checked = if preference == 0 { MF_CHECKED } else { 0 };
        let ja_checked = if preference == Language::Japanese as u32 { MF_CHECKED } else { 0 };
        let en_checked = if preference == Language::English as u32 { MF_CHECKED } else { 0 };
        let ko_checked = if preference == Language::Korean as u32 { MF_CHECKED } else { 0 };
        append_menu_string(language_menu, MF_STRING | system_checked, ID_LANG_SYSTEM as usize, tr(language, Text::FollowWindows));
        append_menu_string(language_menu, MF_STRING | ja_checked, ID_LANG_JAPANESE as usize, tr(language, Text::Japanese));
        append_menu_string(language_menu, MF_STRING | en_checked, ID_LANG_ENGLISH as usize, tr(language, Text::English));
        append_menu_string(language_menu, MF_STRING | ko_checked, ID_LANG_KOREAN as usize, tr(language, Text::Korean));
        append_menu_string(menu, MF_POPUP, language_menu as usize, tr(language, Text::LanguageMenu));

        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        let startup_text = if startup_is_installed() {
            tr(language, Text::StartupDisable)
        } else {
            tr(language, Text::StartupEnable)
        };
        append_menu_string(menu, MF_STRING, ID_STARTUP as usize, startup_text);
        append_menu_string(menu, MF_STRING, ID_QUIT as usize, tr(language, Text::Exit));

        let mut point = Point { x: 0, y: 0 };
        GetCursorPos(&mut point);
        SetForegroundWindow(hwnd);
        let selected = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, point.x, point.y, 0, hwnd, ptr::null());
        DestroyMenu(menu);
        handle_menu_command(hwnd, selected);
    }
}

fn mapping_from_command(command: u32) -> Option<u32> {
    match command {
        ID_MAP_DISABLED => Some(0),
        ID_MAP_ESCAPE => Some(VK_ESCAPE),
        ID_MAP_CONTROL => Some(VK_LCONTROL),
        ID_MAP_SHIFT => Some(VK_LSHIFT),
        ID_MAP_ALT => Some(VK_LMENU),
        ID_MAP_TAB => Some(VK_TAB),
        ID_MAP_BACKSPACE => Some(VK_BACK),
        ID_MAP_ENTER => Some(VK_RETURN),
        ID_MAP_SPACE => Some(VK_SPACE),
        ID_MAP_DELETE => Some(VK_DELETE),
        ID_MAP_F1..=ID_MAP_F12 => Some(VK_F1 + command - ID_MAP_F1),
        _ => None,
    }
}

fn update_tray(hwnd: Hwnd) {
    let icon = unsafe { APP_ICON };
    let language = unsafe { CURRENT_LANGUAGE };
    let mapping = unsafe { CURRENT_MAPPING };
    modify_tray_icon(hwnd, icon, language, mapping);
}

fn apply_mapping(hwnd: Hwnd, target: u32) {
    let language = unsafe { CURRENT_LANGUAGE };
    match write_setting("TargetKey", target) {
        Ok(()) => {
            unsafe { CURRENT_MAPPING = target };
            update_tray(hwnd);
            show_message(&format!("{}{}", tr(language, Text::CaptureSaved), key_name(language, target)), false);
        }
        Err(code) => show_message(&format!("{} ({code})", tr(language, Text::SettingsError)), true),
    }
}

fn apply_language(hwnd: Hwnd, preference: u32) {
    let old_language = unsafe { CURRENT_LANGUAGE };
    if let Err(code) = write_setting("Language", preference) {
        show_message(&format!("{} ({code})", tr(old_language, Text::SettingsError)), true);
        return;
    }
    let language = language_from_preference(preference);
    unsafe {
        LANGUAGE_PREFERENCE = preference;
        CURRENT_LANGUAGE = language;
    }
    update_tray(hwnd);
}

fn handle_menu_command(hwnd: Hwnd, command: u32) {
    let language = unsafe { CURRENT_LANGUAGE };
    if let Some(target) = mapping_from_command(command) {
        apply_mapping(hwnd, target);
        return;
    }
    match command {
        ID_MAP_CUSTOM => {
            show_message(tr(language, Text::CapturePrompt), false);
            unsafe {
                CAPTURE_NEXT_KEY = true;
                CAPTURED_KEY_UP = 0;
            }
            update_tray(hwnd);
        }
        ID_LANG_SYSTEM => apply_language(hwnd, 0),
        ID_LANG_JAPANESE => apply_language(hwnd, Language::Japanese as u32),
        ID_LANG_ENGLISH => apply_language(hwnd, Language::English as u32),
        ID_LANG_KOREAN => apply_language(hwnd, Language::Korean as u32),
        ID_STARTUP => {
            let result = if startup_is_installed() { uninstall_startup(language) } else { install_startup(language) };
            match result {
                Ok(()) => {
                    update_tray(hwnd);
                    let text = if startup_is_installed() { Text::StartupEnabled } else { Text::StartupDisabled };
                    show_message(tr(language, text), false);
                }
                Err(error) => show_message(&error, true),
            }
        }
        ID_QUIT => unsafe {
            DestroyWindow(hwnd);
        },
        _ => {}
    }
}

fn finish_key_capture(hwnd: Hwnd, target: u32) {
    let language = unsafe { CURRENT_LANGUAGE };
    if target == 0 {
        update_tray(hwnd);
        show_message(tr(language, Text::CaptureCancelled), false);
        return;
    }
    if target == VK_CAPITAL || target > 0xFF {
        return;
    }
    apply_mapping(hwnd, target);
}

unsafe extern "system" fn window_proc(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> Lresult {
    match message {
        WM_TRAY if l_param == WM_LBUTTONUP || l_param == WM_RBUTTONUP => {
            show_tray_menu(hwnd);
            0
        }
        WM_KEY_CAPTURED => {
            finish_key_capture(hwnd, w_param as u32);
            0
        }
        WM_TIMER if w_param == TIMER_ID => {
            if retry_capslock_correction() {
                KillTimer(hwnd, TIMER_ID);
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            remove_tray_icon(hwnd, APP_ICON, CURRENT_LANGUAGE, CURRENT_MAPPING);
            if !KEYBOARD_HOOK.is_null() {
                UnhookWindowsHookEx(KEYBOARD_HOOK);
                KEYBOARD_HOOK = ptr::null_mut();
            }
            if !APP_ICON.is_null() {
                DestroyIcon(APP_ICON);
                APP_ICON = ptr::null_mut();
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, w_param, l_param),
    }
}

unsafe fn create_hidden_window(icon: Hicon, language: Language) -> Result<Hwnd, String> {
    let class_name = wide("CapsNoThankYouHiddenWindow");
    let instance = GetModuleHandleW(ptr::null());
    let class = Wndclassw {
        style: 0,
        lpfn_wnd_proc: Some(window_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: instance,
        h_icon: icon,
        h_cursor: ptr::null_mut(),
        hbr_background: ptr::null_mut(),
        lpsz_menu_name: ptr::null(),
        lpsz_class_name: class_name.as_ptr(),
    };
    if RegisterClassW(&class) == 0 {
        return Err(format!("{} ({})", tr(language, Text::WindowRegisterError), GetLastError()));
    }
    let title = wide(APP_NAME);
    let hwnd = CreateWindowExW(
        0,
        class_name.as_ptr(),
        title.as_ptr(),
        0,
        0,
        0,
        0,
        0,
        ptr::null_mut(),
        ptr::null_mut(),
        instance,
        ptr::null_mut(),
    );
    if hwnd.is_null() {
        return Err(format!("{} ({})", tr(language, Text::WindowCreateError), GetLastError()));
    }
    ShowWindow(hwnd, 0);
    Ok(hwnd)
}

fn run(language: Language, preference: u32) -> Result<(), String> {
    unsafe {
        CURRENT_LANGUAGE = language;
        LANGUAGE_PREFERENCE = preference;
        CURRENT_MAPPING = read_setting("TargetKey", 0).min(0xFF);
        if CURRENT_MAPPING == VK_CAPITAL {
            CURRENT_MAPPING = 0;
        }
        CAPTURE_NEXT_KEY = false;
        CAPTURED_KEY_UP = 0;
    }

    let mutex_name = wide(MUTEX_NAME);
    let mutex = unsafe { CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr()) };
    if mutex.is_null() {
        return Err(format!("{} ({})", tr(language, Text::MutexError), unsafe { GetLastError() }));
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { CloseHandle(mutex) };
        return Ok(());
    }

    let icon = icon_handle();
    if icon.is_null() {
        unsafe { CloseHandle(mutex) };
        return Err(tr(language, Text::IconError).to_string());
    }
    let hwnd = match unsafe { create_hidden_window(icon, language) } {
        Ok(hwnd) => hwnd,
        Err(error) => {
            unsafe {
                DestroyIcon(icon);
                CloseHandle(mutex);
            }
            return Err(error);
        }
    };
    unsafe {
        APP_ICON = icon;
        APP_WINDOW = hwnd;
    }

    let instance = unsafe { GetModuleHandleW(ptr::null()) };
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), instance, 0) };
    if hook.is_null() {
        let error = format!("{} ({})", tr(language, Text::HookError), unsafe { GetLastError() });
        unsafe {
            DestroyWindow(hwnd);
            CloseHandle(mutex);
        }
        return Err(error);
    }
    unsafe { KEYBOARD_HOOK = hook };

    let mapping = unsafe { CURRENT_MAPPING };
    if !add_tray_icon(hwnd, icon, language, mapping) {
        unsafe {
            DestroyWindow(hwnd);
            CloseHandle(mutex);
        }
        return Err(tr(language, Text::TrayError).to_string());
    }

    if begin_capslock_correction() && unsafe { SetTimer(hwnd, TIMER_ID, TIMER_INTERVAL_MS, None) } == 0 {
        unsafe {
            DestroyWindow(hwnd);
            CloseHandle(mutex);
        }
        return Err(tr(language, Text::TimerError).to_string());
    }

    let mut message: Msg = unsafe { mem::zeroed() };
    loop {
        let result = unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) };
        if result == 0 {
            break;
        }
        if result == -1 {
            unsafe {
                DestroyWindow(hwnd);
                CloseHandle(mutex);
            }
            return Err(format!("{} ({})", tr(language, Text::MessageLoopError), unsafe { GetLastError() }));
        }
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    unsafe { CloseHandle(mutex) };
    Ok(())
}

fn main() {
    let preference = read_setting("Language", 0);
    let language = language_from_preference(preference);
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--install-startup") => {
            match install_startup(language) {
                Ok(()) => show_message(tr(language, Text::StartupEnabled), false),
                Err(error) => show_message(&error, true),
            }
        }
        Some("--uninstall-startup") => {
            match uninstall_startup(language) {
                Ok(()) => show_message(tr(language, Text::StartupDisabled), false),
                Err(error) => show_message(&error, true),
            }
        }
        _ => {
            if let Err(error) = run(language, preference) {
                show_message(&error, true);
            }
        }
    }
}

