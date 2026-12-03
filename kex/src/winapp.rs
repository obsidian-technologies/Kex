use crate::error::{error, Signal};
use crate::runtime::Runtime;
use crate::value::KexValue;

// ============================================================================
// MODULE 9: MAGIC WAND - native Windows desktop applications
// ============================================================================
//
// The magicwand package exposes these builtins through a thin `.kx` wrapper.
// They talk straight to user32/gdi32, so a Kex script can open a real Win32
// window without Node, a browser or any third party crate.

fn arg(args: &[KexValue], index: usize) -> KexValue {
    args.get(index).cloned().unwrap_or(KexValue::Null)
}

fn need_num(args: &[KexValue], index: usize, who: &str) -> Result<f64, Signal> {
    match arg(args, index) {
        KexValue::Number(n) => Ok(n),
        KexValue::Boolean(b) => Ok(if b { 1.0 } else { 0.0 }),
        other => Err(error(format!(
            "{}() expects a number in slot {} but received a {}",
            who,
            index + 1,
            other.type_name()
        ))),
    }
}

fn need_str(args: &[KexValue], index: usize, who: &str) -> Result<String, Signal> {
    match arg(args, index) {
        KexValue::String(s) => Ok(s),
        other => Err(error(format!(
            "{}() expects a string in slot {} but received a {}",
            who,
            index + 1,
            other.type_name()
        ))),
    }
}

fn need_id(args: &[KexValue], index: usize, who: &str) -> Result<u64, Signal> {
    let raw = need_num(args, index, who)?;
    if raw < 0.0 || raw.fract() != 0.0 {
        return Err(error(format!(
            "{}() expects a whole control id in slot {}",
            who,
            index + 1
        )));
    }
    Ok(raw as u64)
}

#[cfg(windows)]
pub use platform::{
    button, checkbox, close, field, get_text, group, label, message, multiline, new_window,
    on_click, ready, run, set_text, set_title, show,
};

#[cfg(not(windows))]
mod fallback {
    use super::*;

    fn unsupported() -> Result<KexValue, Signal> {
        Err(error(
            "magicwand: native Windows apps are only available on Windows",
        ))
    }

    pub fn ready(_rt: &mut Runtime, _args: Vec<KexValue>) -> Result<KexValue, Signal> {
        Ok(KexValue::Boolean(false))
    }

    macro_rules! define_stubs {
        ($($name:ident),* $(,)?) => {
            $(
                pub fn $name(_rt: &mut Runtime, _args: Vec<KexValue>) -> Result<KexValue, Signal> {
                    unsupported()
                }
            )*
        };
    }

    define_stubs!(
        new_window, label, button, field, multiline, checkbox, group, on_click, set_text,
        get_text, set_title, show, run, close, message,
    );
}

#[cfg(not(windows))]
pub use fallback::{
    button, checkbox, close, field, get_text, group, label, message, multiline, new_window,
    on_click, ready, run, set_text, set_title, show,
};

#[cfg(windows)]
mod platform {
    use super::*;
    use std::cell::RefCell;
    use std::collections::{HashMap, VecDeque};
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    type Hinstance = *mut c_void;
    type Hbrush = *mut c_void;

    #[repr(C)]
    struct WndClassW {
        style: u32,
        lpfn_wnd_proc: Option<extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Hinstance,
        h_icon: *mut c_void,
        h_cursor: *mut c_void,
        hbr_background: Hbrush,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
    }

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
        pt: Point,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(class: *const WndClassW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: *mut c_void,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn PostQuitMessage(code: i32);
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn SendMessageW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
        fn GetWindowTextW(hwnd: Hwnd, buffer: *mut u16, max: i32) -> i32;
        fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
        fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
        fn LoadCursorW(instance: Hinstance, name: *const u16) -> *mut c_void;
        fn GetSysColorBrush(index: i32) -> Hbrush;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strikeout: u32,
            charset: u32,
            out_precision: u32,
            clip_precision: u32,
            quality: u32,
            pitch_and_family: u32,
            face: *const u16,
        ) -> *mut c_void;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
    }

    const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const WS_VSCROLL: u32 = 0x0020_0000;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const ES_MULTILINE: u32 = 0x0004;
    const ES_AUTOVSCROLL: u32 = 0x0040;
    const BS_AUTOCHECKBOX: u32 = 0x0003;
    const BS_GROUPBOX: u32 = 0x0007;

    const WM_DESTROY: u32 = 0x0002;
    const WM_CLOSE: u32 = 0x0010;
    const WM_COMMAND: u32 = 0x0111;
    const WM_SETFONT: u32 = 0x0030;
    const SW_SHOW: i32 = 5;
    const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
    const BN_CLICKED: u32 = 0;
    const MB_ICONINFORMATION: u32 = 0x0000_0040;
    const COLOR_WINDOW: i32 = 5;
    const IDC_ARROW: *const u16 = 32512usize as *const u16;

    struct AppState {
        windows: HashMap<u64, Hwnd>,
        controls: HashMap<u64, Hwnd>,
        handlers: HashMap<u64, KexValue>,
        queue: VecDeque<u64>,
        next_window: u64,
        next_control: u64,
        font: *mut c_void,
        closed: bool,
    }

    impl AppState {
        fn new() -> Self {
            AppState {
                windows: HashMap::new(),
                controls: HashMap::new(),
                handlers: HashMap::new(),
                queue: VecDeque::new(),
                next_window: 1,
                next_control: 1000,
                font: std::ptr::null_mut(),
                closed: false,
            }
        }
    }

    thread_local! {
        static STATE: RefCell<AppState> = RefCell::new(AppState::new());
    }

    fn wide(text: &str) -> Vec<u16> {
        let mut buffer: Vec<u16> = text.encode_utf16().collect();
        buffer.push(0);
        buffer
    }

    fn class_name() -> Vec<u16> {
        wide("KexMagicWandWindow")
    }

    fn ensure_class() {
        static CLASS: std::sync::Once = std::sync::Once::new();
        CLASS.call_once(|| unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let name = class_name();
            let class = WndClassW {
                style: 0x0001 | 0x0002,
                lpfn_wnd_proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: instance,
                h_icon: std::ptr::null_mut(),
                h_cursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                hbr_background: GetSysColorBrush(COLOR_WINDOW),
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: name.as_ptr(),
            };
            RegisterClassW(&class);
        });
    }

    fn font_handle() -> *mut c_void {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.font.is_null() {
                let face = wide("Segoe UI");
                unsafe {
                    state.font = CreateFontW(
                        -16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr(),
                    );
                }
            }
            state.font
        })
    }

    extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize {
        match msg {
            WM_COMMAND => {
                let id = (w_param & 0xffff) as u64;
                let code = ((w_param >> 16) & 0xffff) as u32;
                if code == BN_CLICKED {
                    STATE.with(|state| {
                        let mut state = state.borrow_mut();
                        if state.handlers.contains_key(&id) {
                            state.queue.push_back(id);
                        }
                    });
                }
                0
            }
            WM_CLOSE => {
                unsafe {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_DESTROY => {
                let closed = STATE.with(|state| {
                    let mut state = state.borrow_mut();
                    let id = state
                        .windows
                        .iter()
                        .find(|(_, window)| **window == hwnd)
                        .map(|(id, _)| *id);
                    match id {
                        Some(id) => {
                            state.windows.remove(&id);
                            state.handlers.remove(&id);
                            state.closed = true;
                            true
                        }
                        None => false,
                    }
                });
                if closed {
                    unsafe {
                        PostQuitMessage(0);
                    }
                }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }

    pub fn ready(_rt: &mut Runtime, _args: Vec<KexValue>) -> Result<KexValue, Signal> {
        Ok(KexValue::Boolean(true))
    }

    pub fn new_window(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let title = need_str(&args, 0, "winapp_new")?;
        let width = need_num(&args, 1, "winapp_new")?.max(200.0) as i32;
        let height = need_num(&args, 2, "winapp_new")?.max(150.0) as i32;

        ensure_class();
        let class = class_name();
        let title_w = wide(&title);
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title_w.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                width,
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null_mut(),
            )
        };
        if hwnd.is_null() {
            return Err(error("winapp_new: the window could not be created"));
        }
        let font = font_handle();
        if !font.is_null() {
            unsafe {
                SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
            }
        }

        let id = STATE.with(|state| {
            let mut state = state.borrow_mut();
            let id = state.next_window;
            state.next_window += 1;
            state.windows.insert(id, hwnd);
            state.closed = false;
            state.queue.clear();
            id
        });
        Ok(KexValue::Number(id as f64))
    }

    fn create_control(
        args: &[KexValue],
        class: &str,
        extra_style: u32,
        who: &str,
    ) -> Result<KexValue, Signal> {
        let parent_id = need_id(args, 0, who)?;
        let text = need_str(args, 1, who)?;
        let x = need_num(args, 2, who)? as i32;
        let y = need_num(args, 3, who)? as i32;
        let width = need_num(args, 4, who)?.max(10.0) as i32;
        let height = need_num(args, 5, who)?.max(10.0) as i32;

        let parent = STATE.with(|state| state.borrow().windows.get(&parent_id).copied());
        let Some(parent) = parent else {
            return Err(error(format!(
                "{}: window {} does not exist",
                who, parent_id
            )));
        };

        let class = wide(class);
        let text = wide(&text);
        let id = STATE.with(|state| {
            let mut state = state.borrow_mut();
            let id = state.next_control;
            state.next_control += 1;
            id
        });

        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | extra_style,
                x,
                y,
                width,
                height,
                parent,
                id as usize as *mut c_void,
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null_mut(),
            )
        };
        if hwnd.is_null() {
            return Err(error(format!("{}: control could not be created", who)));
        }
        let font = font_handle();
        if !font.is_null() {
            unsafe {
                SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
            }
        }
        STATE.with(|state| state.borrow_mut().controls.insert(id, hwnd));
        Ok(KexValue::Number(id as f64))
    }

    pub fn label(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        create_control(&args, "STATIC", 0, "winapp_label")
    }

    pub fn button(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        create_control(&args, "BUTTON", 0, "winapp_button")
    }

    pub fn field(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        create_control(
            &args,
            "EDIT",
            WS_BORDER | ES_AUTOHSCROLL,
            "winapp_field",
        )
    }

    pub fn multiline(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        create_control(
            &args,
            "EDIT",
            WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL,
            "winapp_multiline",
        )
    }

    pub fn checkbox(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        create_control(&args, "BUTTON", BS_AUTOCHECKBOX, "winapp_checkbox")
    }

    pub fn group(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        create_control(&args, "BUTTON", BS_GROUPBOX, "winapp_group")
    }

    pub fn on_click(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let id = need_id(&args, 0, "winapp_on")?;
        let handler = arg(&args, 1);
        if !matches!(handler, KexValue::Func(_) | KexValue::Builtin(_)) {
            return Err(error(
                "winapp_on() expects a function in slot 2 (for example a () => { ... } arrow)",
            ));
        }
        let exists = STATE.with(|state| {
            let state = state.borrow();
            state.controls.contains_key(&id) || state.windows.contains_key(&id)
        });
        if !exists {
            return Err(error(format!("winapp_on: control {} does not exist", id)));
        }
        STATE.with(|state| state.borrow_mut().handlers.insert(id, handler));
        Ok(KexValue::Null)
    }

    fn find_handle(id: u64) -> Option<Hwnd> {
        STATE.with(|state| {
            let state = state.borrow();
            state
                .controls
                .get(&id)
                .or_else(|| state.windows.get(&id))
                .copied()
        })
    }

    pub fn set_text(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let id = need_id(&args, 0, "winapp_set_text")?;
        let text = need_str(&args, 1, "winapp_set_text")?;
        let Some(hwnd) = find_handle(id) else {
            return Err(error(format!(
                "winapp_set_text: control {} does not exist",
                id
            )));
        };
        let text = wide(&text);
        unsafe {
            SetWindowTextW(hwnd, text.as_ptr());
        }
        Ok(KexValue::Null)
    }

    pub fn get_text(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let id = need_id(&args, 0, "winapp_get_text")?;
        let Some(hwnd) = find_handle(id) else {
            return Err(error(format!(
                "winapp_get_text: control {} does not exist",
                id
            )));
        };
        let len = unsafe { GetWindowTextLengthW(hwnd) }.max(0) as usize;
        let mut buffer = vec![0u16; len + 1];
        let written = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
        let written = written.max(0) as usize;
        Ok(KexValue::String(String::from_utf16_lossy(
            &buffer[..written.min(len)],
        )))
    }

    pub fn set_title(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        set_text(_rt, args)
    }

    pub fn show(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let id = need_id(&args, 0, "winapp_show")?;
        let Some(hwnd) = STATE.with(|state| state.borrow().windows.get(&id).copied()) else {
            return Err(error(format!("winapp_show: window {} does not exist", id)));
        };
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
        }
        Ok(KexValue::Null)
    }

    pub fn run(rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let id = need_id(&args, 0, "winapp_run")?;
        let Some(hwnd) = STATE.with(|state| state.borrow().windows.get(&id).copied()) else {
            return Err(error(format!("winapp_run: window {} does not exist", id)));
        };
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
        }

        loop {
            loop {
                let next = STATE.with(|state| state.borrow_mut().queue.pop_front());
                let Some(control) = next else {
                    break;
                };
                let handler =
                    STATE.with(|state| state.borrow().handlers.get(&control).cloned());
                if let Some(handler) = handler {
                    rt.call_value(handler, Vec::new())?;
                }
            }

            if STATE.with(|state| state.borrow().closed) {
                break;
            }

            let mut msg: Msg = unsafe { std::mem::zeroed() };
            let result = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
            if result <= 0 {
                break;
            }
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        Ok(KexValue::Null)
    }

    pub fn close(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let id = need_id(&args, 0, "winapp_close")?;
        let Some(hwnd) = STATE.with(|state| state.borrow().windows.get(&id).copied()) else {
            return Err(error(format!(
                "winapp_close: window {} does not exist",
                id
            )));
        };
        unsafe {
            DestroyWindow(hwnd);
        }
        Ok(KexValue::Null)
    }

    pub fn message(_rt: &mut Runtime, args: Vec<KexValue>) -> Result<KexValue, Signal> {
        let title = need_str(&args, 0, "winapp_message")?;
        let body = need_str(&args, 1, "winapp_message")?;
        let title = wide(&title);
        let body = wide(&body);
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                body.as_ptr(),
                title.as_ptr(),
                MB_ICONINFORMATION,
            );
        }
        Ok(KexValue::Null)
    }
}
