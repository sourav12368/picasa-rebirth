use std::path::Path;
use std::process::Command;

pub fn show_in_folder(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg("-R").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let target = path.parent().unwrap_or(path);
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn();
    }
}

pub fn open_with_system(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("rundll32")
            .args(["shell32.dll,OpenAs_RunDLL", &path.to_string_lossy()])
            .spawn();
    }
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("rundll32").args(["url.dll,FileProtocolHandler",url]).spawn();
    }
}

pub fn set_desktop_wallpaper(path: &Path) -> Result<(), String> {
    #[cfg(not(windows))]
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"System Events\" to tell every desktop to set picture to \"{}\"",
            abs.display().to_string().replace('"', "\\\"")
        );
        let status = Command::new("osascript")
            .arg("-e")
            .arg(&script)
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Failed to set macOS desktop wallpaper".into())
        }
    }
    #[cfg(target_os = "linux")]
    {
        let uri = format!("file://{}", abs.display());
        let s1 = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
            .status();
        let _ = Command::new("gsettings")
            .args([
                "set",
                "org.gnome.desktop.background",
                "picture-uri-dark",
                &uri,
            ])
            .status();
        match s1 {
            Ok(st) if st.success() => Ok(()),
            _ => Err("Could not set GNOME/Ubuntu wallpaper via gsettings".into()),
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW,SPI_SETDESKWALLPAPER,SPIF_UPDATEINIFILE,SPIF_SENDCHANGE};
        let mut wide:Vec<_>=path.as_os_str().encode_wide().chain([0]).collect();
        // The OS consumes this null-terminated filename during the synchronous call.
        unsafe{SystemParametersInfoW(SPI_SETDESKWALLPAPER,0,Some(wide.as_mut_ptr().cast()),SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)}.map_err(|e|e.to_string())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux",windows)))]
    {
        let _ = abs;
        Err("Wallpaper setting not supported on this OS".into())
    }
}

pub fn print_image_file(path: &Path) -> Result<(), String> {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let status = Command::new("lpr")
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Printer command `lpr` failed (is a default printer configured?)".into())
        }
    }
    #[cfg(windows)]
    {
        let status=Command::new("mspaint.exe").arg("/p").arg(path).status().map_err(|e|e.to_string())?;
        if status.success(){Ok(())}else{Err("Windows printing failed".into())}
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux",windows)))]
    {
        let _ = path;
        Err("Printing via lpr is only available on macOS and Linux".into())
    }
}

#[cfg(target_os = "macos")]
mod macos_topmost {
    use std::ffi::c_void;
    use std::os::raw::c_char;
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::OnceLock;
    use std::time::{SystemTime, UNIX_EPOCH};

    pub static TARGET_NS_WINDOW: AtomicUsize = AtomicUsize::new(0);
    pub static TARGET_NS_VIEW: AtomicUsize = AtomicUsize::new(0);
    pub static TOP_MOST_ENABLED: AtomicBool = AtomicBool::new(false);
    pub static NATIVE_FS_ACTIVE: AtomicBool = AtomicBool::new(false);
    pub static MODAL_PAUSE_DEPTH: AtomicUsize = AtomicUsize::new(0);
    pub static ORIG_COLLECTION_BEHAVIOR: AtomicUsize = AtomicUsize::new(usize::MAX);
    pub static LAST_TRANSPARENT: AtomicUsize = AtomicUsize::new(usize::MAX);
    pub static CLICK_THROUGH_ENABLED: AtomicBool = AtomicBool::new(false);
    pub static PASSTHROUGH_RETURN_REQ: AtomicBool = AtomicBool::new(false);
    pub static PASSTHROUGH_ARM_AFTER_MS: AtomicU64 = AtomicU64::new(0);
    pub static HOTKEY_ARMED: AtomicBool = AtomicBool::new(false);
    static HOTKEY_REF_PRIMARY: AtomicUsize = AtomicUsize::new(0);
    static HOTKEY_REF_BACKUP: AtomicUsize = AtomicUsize::new(0);
    static HOTKEY_HANDLER_INIT: OnceLock<()> = OnceLock::new();
    static WATCHDOG_INIT: OnceLock<()> = OnceLock::new();

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct EventTypeSpec {
        event_class: u32,
        event_kind: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct EventHotKeyID {
        signature: u32,
        id: u32,
    }

    #[link(name = "AppKit", kind = "framework")]
    #[link(name = "CoreFoundation", kind = "framework")]
    #[link(name = "Carbon", kind = "framework")]
    #[link(name = "objc")]
    extern "C" {
        static kCFRunLoopCommonModes: *const c_void;
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
        fn CFRunLoopGetMain() -> *mut c_void;
        fn CFAbsoluteTimeGetCurrent() -> f64;
        fn CFRunLoopTimerCreate(
            allocator: *mut c_void,
            fire_date: f64,
            interval: f64,
            flags: usize,
            order: isize,
            callout: extern "C" fn(*mut c_void, *mut c_void),
            context: *mut c_void,
        ) -> *mut c_void;
        fn CFRunLoopAddTimer(rl: *mut c_void, timer: *mut c_void, mode: *const c_void);
        fn GetApplicationEventTarget() -> *mut c_void;
        fn InstallEventHandler(
            in_target: *mut c_void,
            in_handler: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
            in_num_types: u32,
            in_list: *const EventTypeSpec,
            in_user_data: *mut c_void,
            out_ref: *mut *mut c_void,
        ) -> i32;
        fn RegisterEventHotKey(
            in_hot_key_code: u32,
            in_hot_key_modifiers: u32,
            in_hot_key_id: EventHotKeyID,
            in_target: *mut c_void,
            in_options: u32,
            out_ref: *mut *mut c_void,
        ) -> i32;
        fn UnregisterEventHotKey(in_hot_key: *mut c_void) -> i32;
    }

    pub fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    extern "C" fn carbon_hotkey_handler(
        _call_ref: *mut c_void,
        _event: *mut c_void,
        _user_data: *mut c_void,
    ) -> i32 {
        if CLICK_THROUGH_ENABLED.load(Ordering::SeqCst) {
            CLICK_THROUGH_ENABLED.store(false, Ordering::SeqCst);
            PASSTHROUGH_RETURN_REQ.store(true, Ordering::SeqCst);
            unsafe {
                unregister_passthrough_hotkeys();
                set_ignores_mouse_events_now(false);
            }
        }
        0 // noErr
    }

    pub unsafe fn set_ignores_mouse_events_now(ignore: bool) {
        let win_ptr = TARGET_NS_WINDOW.load(Ordering::SeqCst) as *mut c_void;
        if win_ptr.is_null() {
            return;
        }
        let send1_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, u8) =
            std::mem::transmute(objc_msgSend as *const ());
        let send0_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        send1_bool(
            win_ptr,
            sel_registerName(c"setIgnoresMouseEvents:".as_ptr()),
            u8::from(ignore),
        );
        if !ignore {
            send0_void(win_ptr, sel_registerName(c"orderFrontRegardless".as_ptr()));
        }
    }

    pub unsafe fn maybe_arm_passthrough_hotkeys() {
        if !CLICK_THROUGH_ENABLED.load(Ordering::SeqCst) || HOTKEY_ARMED.load(Ordering::SeqCst) {
            return;
        }
        let arm_at = PASSTHROUGH_ARM_AFTER_MS.load(Ordering::SeqCst);
        if arm_at == 0 || now_ms() < arm_at {
            return;
        }
        HOTKEY_HANDLER_INIT.get_or_init(|| {
            let spec = EventTypeSpec {
                event_class: u32::from_be_bytes(*b"keyb"), // kEventClassKeyboard
                event_kind: 5,                            // kEventHotKeyPressed
            };
            let target = GetApplicationEventTarget();
            if !target.is_null() {
                let mut h_ref: *mut c_void = std::ptr::null_mut();
                let _ = InstallEventHandler(
                    target,
                    carbon_hotkey_handler,
                    1,
                    &spec,
                    std::ptr::null_mut(),
                    &mut h_ref,
                );
            }
        });
        let target = GetApplicationEventTarget();
        if !target.is_null() {
            let sig = u32::from_be_bytes(*b"PRBH");
            let mut r1: *mut c_void = std::ptr::null_mut();
            // kVK_ANSI_Backslash (0x2A), plain single key
            if RegisterEventHotKey(
                0x2A,
                0,
                EventHotKeyID { signature: sig, id: 1 },
                target,
                0,
                &mut r1,
            ) == 0
                && !r1.is_null()
            {
                HOTKEY_REF_PRIMARY.store(r1 as usize, Ordering::SeqCst);
            }
            let mut r2: *mut c_void = std::ptr::null_mut();
            // Option + Backslash backup
            if RegisterEventHotKey(
                0x2A,
                0x0800,
                EventHotKeyID { signature: sig, id: 2 },
                target,
                0,
                &mut r2,
            ) == 0
                && !r2.is_null()
            {
                HOTKEY_REF_BACKUP.store(r2 as usize, Ordering::SeqCst);
            }
            if !r1.is_null()||!r2.is_null(){HOTKEY_ARMED.store(true, Ordering::SeqCst);}else{
CLICK_THROUGH_ENABLED.store(false, Ordering::SeqCst);
set_ignores_mouse_events_now(false);
PASSTHROUGH_RETURN_REQ.store(true,Ordering::SeqCst);
}
        }
    }

    pub unsafe fn unregister_passthrough_hotkeys() {
        HOTKEY_ARMED.store(false, Ordering::SeqCst);
        PASSTHROUGH_ARM_AFTER_MS.store(0, Ordering::SeqCst);
        let r1 = HOTKEY_REF_PRIMARY.swap(0, Ordering::SeqCst) as *mut c_void;
        if !r1.is_null() {
            let _ = UnregisterEventHotKey(r1);
        }
        let r2 = HOTKEY_REF_BACKUP.swap(0, Ordering::SeqCst) as *mut c_void;
        if !r2.is_null() {
            let _ = UnregisterEventHotKey(r2);
        }
    }

    pub unsafe fn apply_macos_window_state(
        ns_view: *mut c_void,
        ns_win: *mut c_void,
        always_on_top: bool,
        native_fullscreen: bool,
        transparent_window: bool,
        window_alpha: f32,
        reorder: bool,
    ) {
        if ns_win.is_null() {
            return;
        }
        let send0_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let send0_bool: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u8 =
            std::mem::transmute(objc_msgSend as *const ());
        let send0_isize: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
            std::mem::transmute(objc_msgSend as *const ());
        let send0_usize: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
            std::mem::transmute(objc_msgSend as *const ());
        let send1_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
            std::mem::transmute(objc_msgSend as *const ());
        let send1_usize: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
            std::mem::transmute(objc_msgSend as *const ());
        let send1_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, u8) =
            std::mem::transmute(objc_msgSend as *const ());
        let send1_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) =
            std::mem::transmute(objc_msgSend as *const ());
        let send1_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        let send0_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());

        let paused = MODAL_PAUSE_DEPTH.load(Ordering::SeqCst) > 0;
        let elevated = always_on_top && !native_fullscreen && !paused;

        // NSApplicationActivationPolicyAccessory (1) lets the overlay live inside 3rd-party fullscreen Spaces.
        let app_cls = objc_getClass(c"NSApplication".as_ptr());
        if !app_cls.is_null() {
            let ns_app = send0_ptr(app_cls, sel_registerName(c"sharedApplication".as_ptr()));
            if !ns_app.is_null() {
                let target_policy: isize = if elevated { 1 } else { 0 };
                let cur_policy =
                    send0_isize(ns_app, sel_registerName(c"activationPolicy".as_ptr()));
                if cur_policy != target_policy {
                    let send_set_policy: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        isize,
                    ) -> u8 = std::mem::transmute(objc_msgSend as *const ());
                    let _ = send_set_policy(
                        ns_app,
                        sel_registerName(c"setActivationPolicy:".as_ptr()),
                        target_policy,
                    );
                }
            }
        }

        let sel_col = sel_registerName(c"collectionBehavior".as_ptr());
        let sel_set_col = sel_registerName(c"setCollectionBehavior:".as_ptr());
        let sel_level = sel_registerName(c"level".as_ptr());
        let sel_set_level = sel_registerName(c"setLevel:".as_ptr());
        let sel_set_hides = sel_registerName(c"setHidesOnDeactivate:".as_ptr());
        let sel_set_can_hide = sel_registerName(c"setCanHide:".as_ptr());
        let sel_set_opaque = sel_registerName(c"setOpaque:".as_ptr());
        let sel_set_shadow = sel_registerName(c"setHasShadow:".as_ptr());
        let sel_set_bg = sel_registerName(c"setBackgroundColor:".as_ptr());
        let sel_set_alpha = sel_registerName(c"setAlphaValue:".as_ptr());
        let sel_invalidate_shadow = sel_registerName(c"invalidateShadow".as_ptr());
        let sel_content_view = sel_registerName(c"contentView".as_ptr());
        let sel_layer = sel_registerName(c"layer".as_ptr());
        let sel_is_on_active_space = sel_registerName(c"isOnActiveSpace".as_ptr());
        let sel_order_out = sel_registerName(c"orderOut:".as_ptr());
        let sel_order = sel_registerName(c"orderFrontRegardless".as_ptr());

        let cur_col = send0_usize(ns_win, sel_col);
        let _ = ORIG_COLLECTION_BEHAVIOR.compare_exchange(
            usize::MAX,
            cur_col,
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
        let orig_col = ORIG_COLLECTION_BEHAVIOR.load(Ordering::SeqCst);

        // Native WindowServer compositing alpha + non-opaque NSView/CALayer for true live video underneath
        let target_alpha = if transparent_window {
            (window_alpha as f64).clamp(0.10, 1.0)
        } else {
            1.0
        };
        send1_f64(ns_win, sel_set_alpha, target_alpha);

        let trans_flag = usize::from(transparent_window);
        let prev_trans = LAST_TRANSPARENT.swap(trans_flag, Ordering::SeqCst);
        if transparent_window {
            send1_bool(ns_win, sel_set_opaque, 0);
            send1_bool(ns_win, sel_set_shadow, 0);
            let color_cls = objc_getClass(c"NSColor".as_ptr());
            if !color_cls.is_null() {
                let clear_col = send0_ptr(color_cls, sel_registerName(c"clearColor".as_ptr()));
                if !clear_col.is_null() {
                    send1_ptr(ns_win, sel_set_bg, clear_col);
                }
            }
            if !ns_view.is_null() {
                let layer = send0_ptr(ns_view, sel_layer);
                if !layer.is_null() {
                    send1_bool(layer, sel_set_opaque, 0);
                }
            }
            let cview = send0_ptr(ns_win, sel_content_view);
            if !cview.is_null() {
                let clayer = send0_ptr(cview, sel_layer);
                if !clayer.is_null() {
                    send1_bool(clayer, sel_set_opaque, 0);
                }
            }
            if prev_trans != trans_flag {
                send0_void(ns_win, sel_invalidate_shadow);
            }
        } else if prev_trans != trans_flag {
            send1_bool(ns_win, sel_set_shadow, 1);
            send0_void(ns_win, sel_invalidate_shadow);
        }

        // CanJoinAllSpaces (1 << 0) | IgnoresCycle (1 << 6) | FullScreenAuxiliary (1 << 8) | CanJoinAllApplications (1 << 18)
        // Level 2000 (> kCGAssistiveTechHighWindowLevel 1500) floats strictly above fullscreen browsers & video players.
        if elevated {
            let target_col: usize = (1 << 0) | (1 << 6) | (1 << 8) | (1 << 18);
            let target_level: isize = 2000;
            let col_changed = cur_col != target_col;
            if col_changed {
                send1_usize(ns_win, sel_set_col, target_col);
            }
            if send0_isize(ns_win, sel_level) != target_level {
                send1_isize(ns_win, sel_set_level, target_level);
            }
            send1_bool(ns_win, sel_set_hides, 0);
            send1_bool(ns_win, sel_set_can_hide, 0);
            let on_active = send0_bool(ns_win, sel_is_on_active_space);
            if on_active == 0 {
                // Re-home WindowServer entry cleanly onto the newly active browser fullscreen Space
                send1_ptr(ns_win, sel_order_out, std::ptr::null_mut());
                send0_void(ns_win, sel_order);
            } else if reorder || col_changed {
                send0_void(ns_win, sel_order);
            }
        } else {
            let target_level: isize = if always_on_top && !paused { 3 } else { 0 };
            if cur_col != orig_col && orig_col != usize::MAX {
                send1_usize(ns_win, sel_set_col, orig_col);
            }
            if send0_isize(ns_win, sel_level) != target_level {
                send1_isize(ns_win, sel_set_level, target_level);
            }
            send1_bool(ns_win, sel_set_can_hide, 1);
        }
    }

    extern "C" fn macos_topmost_timer_cb(_timer: *mut c_void, _info: *mut c_void) {
        if !TOP_MOST_ENABLED.load(Ordering::SeqCst)
            || NATIVE_FS_ACTIVE.load(Ordering::SeqCst)
            || MODAL_PAUSE_DEPTH.load(Ordering::SeqCst) > 0
        {
            return;
        }
        let win_ptr = TARGET_NS_WINDOW.load(Ordering::SeqCst) as *mut c_void;
        let view_ptr = TARGET_NS_VIEW.load(Ordering::SeqCst) as *mut c_void;
        if win_ptr.is_null() {
            return;
        }
        unsafe {
            let send0_isize: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
                std::mem::transmute(objc_msgSend as *const ());
            let send0_usize: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
                std::mem::transmute(objc_msgSend as *const ());
            let send1_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
                std::mem::transmute(objc_msgSend as *const ());
            let send1_usize: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
                std::mem::transmute(objc_msgSend as *const ());
            let send1_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, u8) =
                std::mem::transmute(objc_msgSend as *const ());
            let send0_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let send0_bool: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u8 =
                std::mem::transmute(objc_msgSend as *const ());
            let send1_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());
            let send0_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
                std::mem::transmute(objc_msgSend as *const ());

            let app_cls = objc_getClass(c"NSApplication".as_ptr());
            if !app_cls.is_null() {
                let ns_app = send0_ptr(app_cls, sel_registerName(c"sharedApplication".as_ptr()));
                if !ns_app.is_null() {
                    let cur_policy =
                        send0_isize(ns_app, sel_registerName(c"activationPolicy".as_ptr()));
                    if cur_policy != 1 {
                        let send_set_policy: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            isize,
                        ) -> u8 = std::mem::transmute(objc_msgSend as *const ());
                        let _ = send_set_policy(
                            ns_app,
                            sel_registerName(c"setActivationPolicy:".as_ptr()),
                            1,
                        );
                    }
                }
            }

            let target_col: usize = (1 << 0) | (1 << 6) | (1 << 8) | (1 << 18);
            let sel_col = sel_registerName(c"collectionBehavior".as_ptr());
            let col_changed = send0_usize(win_ptr, sel_col) != target_col;
            if col_changed {
                send1_usize(
                    win_ptr,
                    sel_registerName(c"setCollectionBehavior:".as_ptr()),
                    target_col,
                );
            }
            if send0_isize(win_ptr, sel_registerName(c"level".as_ptr())) != 2000 {
                send1_isize(win_ptr, sel_registerName(c"setLevel:".as_ptr()), 2000);
            }
            send1_bool(
                win_ptr,
                sel_registerName(c"setHidesOnDeactivate:".as_ptr()),
                0,
            );
            send1_bool(win_ptr, sel_registerName(c"setCanHide:".as_ptr()), 0);
            if LAST_TRANSPARENT.load(Ordering::SeqCst) == 1 && !view_ptr.is_null() {
                let layer = send0_ptr(view_ptr, sel_registerName(c"layer".as_ptr()));
                if !layer.is_null() {
                    send1_bool(layer, sel_registerName(c"setOpaque:".as_ptr()), 0);
                }
            }
            let on_active = send0_bool(win_ptr, sel_registerName(c"isOnActiveSpace".as_ptr()));
            if on_active == 0 || col_changed {
                send1_ptr(
                    win_ptr,
                    sel_registerName(c"orderOut:".as_ptr()),
                    std::ptr::null_mut(),
                );
            }
            send0_void(
                win_ptr,
                sel_registerName(c"orderFrontRegardless".as_ptr()),
            );
            maybe_arm_passthrough_hotkeys();
            let ign = CLICK_THROUGH_ENABLED.load(Ordering::SeqCst);
            send1_bool(
                win_ptr,
                sel_registerName(c"setIgnoresMouseEvents:".as_ptr()),
                u8::from(ign),
            );
        }
    }

    pub fn ensure_watchdog_started() {
        WATCHDOG_INIT.get_or_init(|| unsafe {
            let main_rl = CFRunLoopGetMain();
            if !main_rl.is_null() {
                let timer = CFRunLoopTimerCreate(
                    std::ptr::null_mut(),
                    CFAbsoluteTimeGetCurrent() + 0.15,
                    0.15,
                    0,
                    0,
                    macos_topmost_timer_cb,
                    std::ptr::null_mut(),
                );
                if !timer.is_null() {
                    CFRunLoopAddTimer(main_rl, timer, kCFRunLoopCommonModes);
                }
            }
        });
    }

    pub unsafe fn set_level_for_modal_pause(paused: bool) {
        let win_ptr = TARGET_NS_WINDOW.load(Ordering::SeqCst) as *mut c_void;
        if win_ptr.is_null() {
            return;
        }
        let send1_isize: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
            std::mem::transmute(objc_msgSend as *const ());
        let send0_void: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            std::mem::transmute(objc_msgSend as *const ());
        let sel_set_level = sel_registerName(c"setLevel:".as_ptr());
        if paused {
            send1_isize(win_ptr, sel_set_level, 0);
        } else if TOP_MOST_ENABLED.load(Ordering::SeqCst) && !NATIVE_FS_ACTIVE.load(Ordering::SeqCst)
        {
            send1_isize(win_ptr, sel_set_level, 2000);
            send0_void(win_ptr, sel_registerName(c"orderFrontRegardless".as_ptr()));
        }
    }
}

#[cfg(target_os = "windows")]
mod win32 {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicUsize, Ordering};
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOPMOST: isize = 0x0000_0008;
    const WS_EX_TRANSPARENT: isize = 0x0000_0020;
    const WS_EX_LAYERED: isize = 0x0008_0000;
    const HWND_TOPMOST: isize = -1;
    const HWND_NOTOPMOST: isize = -2;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const VK_OEM_5: i32 = 0xDC;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: WinRect,
        rc_work: WinRect,
        dw_flags: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongPtrW(hwnd: *mut c_void, n_index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: *mut c_void, n_index: i32, dw_new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: *mut c_void,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn GetAsyncKeyState(v_key: i32) -> i16;
        fn GetWindowRect(hwnd: *mut c_void, lp_rect: *mut WinRect) -> i32;
        fn MonitorFromWindow(hwnd: *mut c_void, dw_flags: u32) -> *mut c_void;
        fn GetMonitorInfoW(h_monitor: *mut c_void, lpmi: *mut MonitorInfo) -> i32;
    }

    static WIN_HWND: AtomicIsize = AtomicIsize::new(0);
    static WIN_TOP_MOST: AtomicBool = AtomicBool::new(false);
    static WIN_PASSTHROUGH: AtomicBool = AtomicBool::new(false);
    static WIN_PREV_LAYERED: AtomicBool = AtomicBool::new(false);
    static WIN_PREV_DOWN: AtomicBool = AtomicBool::new(false);
    static WIN_ARM_AT: AtomicU64 = AtomicU64::new(0);
    pub static MODAL_PAUSE_DEPTH: AtomicUsize = AtomicUsize::new(0);
    static PREV_BOUNDS: Mutex<Option<WinRect>> = Mutex::new(None);

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    pub fn hwnd(frame: &gpui::Window) -> Option<*mut c_void> {
        match HasWindowHandle::window_handle(frame).ok()?.as_raw() {
            RawWindowHandle::Win32(w) => {
                let ptr = w.hwnd.get() as *mut c_void;
                WIN_HWND.store(ptr as isize, Ordering::SeqCst);
                Some(ptr)
            }
            _ => None,
        }
    }

    fn effective_insert_after() -> isize {
        if WIN_TOP_MOST.load(Ordering::SeqCst) && MODAL_PAUSE_DEPTH.load(Ordering::SeqCst) == 0 {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        }
    }

    pub fn set_modal_pause(paused: bool) {
        let raw = WIN_HWND.load(Ordering::SeqCst);
        if raw == 0 || !WIN_TOP_MOST.load(Ordering::SeqCst) {
            return;
        }
        let insert_after = if paused { HWND_NOTOPMOST } else { HWND_TOPMOST };
        unsafe {
            SetWindowPos(
                raw as *mut c_void,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_click_through(frame: &gpui::Window, enable: bool) -> Result<(), &'static str> {
        let hwnd = hwnd(frame).ok_or("Native window handle unavailable")?;
        unsafe {
            let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next = if enable {
                WIN_PREV_LAYERED.store((cur & WS_EX_LAYERED) != 0, Ordering::SeqCst);
                cur | WS_EX_LAYERED | WS_EX_TRANSPARENT
            } else {
                let mut cleared = cur & !WS_EX_TRANSPARENT;
                if !WIN_PREV_LAYERED.load(Ordering::SeqCst) {
                    cleared &= !WS_EX_LAYERED;
                }
                cleared
            };
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            SetWindowPos(
                hwnd,
                effective_insert_after(),
                0,
                0,
                0,
                0,
                SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            let actual = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if ((actual & WS_EX_TRANSPARENT) != 0) != enable {
                WIN_PASSTHROUGH.store(false, Ordering::SeqCst);
                WIN_ARM_AT.store(0, Ordering::SeqCst);
                return Err("OS rejected click-through window style");
            }
        }
        WIN_PASSTHROUGH.store(enable, Ordering::SeqCst);
        WIN_ARM_AT.store(if enable { now_ms() + 180 } else { 0 }, Ordering::SeqCst);
        if enable {
            // Drain any press-edge bit from the enabling `\` chord.
            let _ = unsafe { GetAsyncKeyState(VK_OEM_5) };
            WIN_PREV_DOWN.store(true, Ordering::SeqCst);
        } else {
            WIN_PREV_DOWN.store(false, Ordering::SeqCst);
        }
        Ok(())
    }

    pub fn poll_passthrough_return() -> bool {
        let state = unsafe { GetAsyncKeyState(VK_OEM_5) as u16 };
        let down = (state & 0x8000) != 0;
        let pressed_since_last = (state & 0x0001) != 0;
        let prev = WIN_PREV_DOWN.swap(down, Ordering::SeqCst);
        if !WIN_PASSTHROUGH.load(Ordering::SeqCst) || now_ms() < WIN_ARM_AT.load(Ordering::SeqCst) {
            return false;
        }
        pressed_since_last || (down && !prev)
    }

    pub fn apply_topmost(frame: &gpui::Window, always_on_top: bool, native_fullscreen: bool, reorder: bool) {
        let Some(hwnd) = hwnd(frame) else {
            return;
        };
        let want_top = always_on_top && !native_fullscreen;
        WIN_TOP_MOST.store(want_top, Ordering::SeqCst);
        if !reorder && want_top {
            return;
        }
        let insert_after = if want_top && MODAL_PAUSE_DEPTH.load(Ordering::SeqCst) == 0 {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            SetWindowPos(
                hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    pub fn apply_overlay_fullscreen_bounds(frame: &gpui::Window, enable: bool) {
        let Some(hwnd) = hwnd(frame) else {
            return;
        };
        unsafe {
            if enable {
                let mut cur = WinRect { left: 0, top: 0, right: 0, bottom: 0 };
                if GetWindowRect(hwnd, &mut cur) != 0 {
                    if let Ok(mut guard) = PREV_BOUNDS.lock() {
                        if guard.is_none() {
                            *guard = Some(cur);
                        }
                    }
                }
                let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                let mut info = MonitorInfo {
                    cb_size: std::mem::size_of::<MonitorInfo>() as u32,
                    rc_monitor: WinRect { left: 0, top: 0, right: 0, bottom: 0 },
                    rc_work: WinRect { left: 0, top: 0, right: 0, bottom: 0 },
                    dw_flags: 0,
                };
                if !mon.is_null() && GetMonitorInfoW(mon, &mut info) != 0 {
                    let r = info.rc_monitor;
                    SetWindowPos(
                        hwnd,
                        effective_insert_after(),
                        r.left,
                        r.top,
                        (r.right - r.left).max(120),
                        (r.bottom - r.top).max(120),
                        SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }
            } else if let Ok(mut guard) = PREV_BOUNDS.lock() {
                if let Some(r) = guard.take() {
                    SetWindowPos(
                        hwnd,
                        effective_insert_after(),
                        r.left,
                        r.top,
                        (r.right - r.left).max(120),
                        (r.bottom - r.top).max(120),
                        SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }
            }
        }
    }

    pub fn clear_state() {
        WIN_PASSTHROUGH.store(false, Ordering::SeqCst);
        WIN_ARM_AT.store(0, Ordering::SeqCst);
        WIN_TOP_MOST.store(false, Ordering::SeqCst);
        WIN_HWND.store(0, Ordering::SeqCst);
    }

    #[allow(dead_code)]
    pub fn ex_flags(frame: &gpui::Window) -> Option<(bool, bool)> {
        let hwnd = hwnd(frame)?;
        let cur = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
        Some(((cur & WS_EX_TOPMOST) != 0, (cur & WS_EX_TRANSPARENT) != 0))
    }
}

#[cfg(all(test, target_os = "windows"))]
mod win_tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn modal_elevation_guard_refcounts() {
        assert_eq!(win32::MODAL_PAUSE_DEPTH.load(Ordering::SeqCst), 0);
        let g1 = ModalElevationGuard::pause();
        assert_eq!(win32::MODAL_PAUSE_DEPTH.load(Ordering::SeqCst), 1);
        let g2 = ModalElevationGuard::pause();
        assert_eq!(win32::MODAL_PAUSE_DEPTH.load(Ordering::SeqCst), 2);
        drop(g1);
        assert_eq!(win32::MODAL_PAUSE_DEPTH.load(Ordering::SeqCst), 1);
        drop(g2);
        assert_eq!(win32::MODAL_PAUSE_DEPTH.load(Ordering::SeqCst), 0);
    }
}

pub fn is_wayland() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("WAYLAND_DISPLAY").is_some()
            || std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

pub fn passthrough_supported() -> Result<(), &'static str> {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        if is_wayland() {
            return Err("Click-through is unavailable on Wayland");
        }
        Err("Click-through recovery hotkey is unavailable on this desktop")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Err("Click-through is unavailable on this platform")
    }
}

/// Temporarily lowers always-on-top elevation while native OS file open/save dialogs are visible
/// so modal dialogs never get trapped behind the `1500` overlay.
pub struct ModalElevationGuard;

impl ModalElevationGuard {
    pub fn pause() -> Self {
        #[cfg(target_os = "macos")]
        {
            use std::sync::atomic::Ordering;
            if macos_topmost::MODAL_PAUSE_DEPTH.fetch_add(1, Ordering::SeqCst) == 0 {
                unsafe { macos_topmost::set_level_for_modal_pause(true) };
            }
        }
        #[cfg(target_os = "windows")]
        {
            use std::sync::atomic::Ordering;
            if win32::MODAL_PAUSE_DEPTH.fetch_add(1, Ordering::SeqCst) == 0 {
                win32::set_modal_pause(true);
            }
        }
        Self
    }
}

impl Drop for ModalElevationGuard {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        {
            use std::sync::atomic::Ordering;
            if macos_topmost::MODAL_PAUSE_DEPTH.fetch_sub(1, Ordering::SeqCst) == 1 {
                unsafe { macos_topmost::set_level_for_modal_pause(false) };
            }
        }
        #[cfg(target_os = "windows")]
        {
            use std::sync::atomic::Ordering;
            if win32::MODAL_PAUSE_DEPTH.fetch_sub(1, Ordering::SeqCst) == 1 {
                win32::set_modal_pause(false);
            }
        }
    }
}

pub fn clear_macos_topmost_window() {
    #[cfg(target_os = "macos")]
    {
        use std::sync::atomic::Ordering;
        macos_topmost::CLICK_THROUGH_ENABLED.store(false, Ordering::SeqCst);
        unsafe { macos_topmost::unregister_passthrough_hotkeys() };
        macos_topmost::TOP_MOST_ENABLED.store(false, Ordering::SeqCst);
        macos_topmost::TARGET_NS_WINDOW.store(0, Ordering::SeqCst);
        macos_topmost::TARGET_NS_VIEW.store(0, Ordering::SeqCst);
    }
    #[cfg(target_os = "windows")]
    {
        win32::clear_state();
    }
}

/// Enables or disables native click-through screen control handover so clicks go directly
/// to the app underneath (e.g. YouTube fullscreen) while Picasa Rebirth floats above.
pub fn set_click_through_passthrough(frame: &gpui::Window, enable: bool) -> Result<(), &'static str> {
    #[cfg(target_os = "macos")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::ffi::c_void;
        use std::os::raw::c_char;
        use std::sync::atomic::Ordering;

        #[link(name = "objc")]
        extern "C" {
            fn sel_registerName(name: *const c_char) -> *mut c_void;
            fn objc_msgSend();
        }

        let handle = HasWindowHandle::window_handle(frame)
            .map_err(|_| "Native window handle unavailable")?;
        if let RawWindowHandle::AppKit(appkit) = handle.as_raw() {
            let ns_view = appkit.ns_view.as_ptr();
            if !ns_view.is_null() {
                unsafe {
                    let send0_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                        std::mem::transmute(objc_msgSend as *const ());
                    let ns_win = send0_ptr(ns_view, sel_registerName(c"window".as_ptr()));
                    if !ns_win.is_null() {
                        macos_topmost::TARGET_NS_WINDOW.store(ns_win as usize, Ordering::SeqCst);
                    }
                }
            }
        }
        macos_topmost::ensure_watchdog_started();
        macos_topmost::CLICK_THROUGH_ENABLED.store(enable, Ordering::SeqCst);
        unsafe {
            if enable {
                macos_topmost::PASSTHROUGH_RETURN_REQ.store(false, Ordering::SeqCst);
                macos_topmost::PASSTHROUGH_ARM_AFTER_MS
                    .store(macos_topmost::now_ms() + 180, Ordering::SeqCst);
                macos_topmost::set_ignores_mouse_events_now(true);
            } else {
                macos_topmost::PASSTHROUGH_RETURN_REQ.store(false, Ordering::SeqCst);
                macos_topmost::unregister_passthrough_hotkeys();
                macos_topmost::set_ignores_mouse_events_now(false);
            }
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        win32::set_click_through(frame, enable)
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = (frame, enable);
        passthrough_supported()
    }
}

/// Polls whether the global return-control key (`\`) was pressed while passthrough is active.
pub fn poll_passthrough_return() -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::sync::atomic::Ordering;
        unsafe { macos_topmost::maybe_arm_passthrough_hotkeys() };
        macos_topmost::PASSTHROUGH_RETURN_REQ.swap(false, Ordering::SeqCst)
    }

    #[cfg(target_os = "windows")]
    {
        win32::poll_passthrough_return()
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        false
    }
}

/// Promotes (or restores) the native window so that `Always on top` stays visible even
/// above fullscreen video players and macOS/Linux fullscreen Spaces without stealing focus.
/// Also configures native window transparency (`setOpaque: NO`, clearColor, CALayer non-opaque,
/// no shadow, hardware WindowServer alphaValue) and runs a main-RunLoop keep-on-top watchdog.
pub fn apply_always_on_top_over_fullscreen(
    frame: &gpui::Window,
    always_on_top: bool,
    native_fullscreen: bool,
    transparent_window: bool,
    window_alpha: f32,
    reorder: bool,
) {
    #[cfg(target_os = "macos")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::ffi::c_void;
        use std::os::raw::c_char;
        use std::sync::atomic::Ordering;

        #[link(name = "objc")]
        extern "C" {
            fn sel_registerName(name: *const c_char) -> *mut c_void;
            fn objc_msgSend();
        }

        let Ok(handle) = HasWindowHandle::window_handle(frame) else {
            return;
        };
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return;
        };

        unsafe {
            let ns_view = appkit.ns_view.as_ptr();
            if ns_view.is_null() {
                return;
            }
            let send0_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let ns_win = send0_ptr(ns_view, sel_registerName(c"window".as_ptr()));
            if ns_win.is_null() {
                return;
            }

            macos_topmost::TARGET_NS_VIEW.store(ns_view as usize, Ordering::SeqCst);
            macos_topmost::TARGET_NS_WINDOW.store(ns_win as usize, Ordering::SeqCst);
            macos_topmost::TOP_MOST_ENABLED.store(always_on_top, Ordering::SeqCst);
            macos_topmost::NATIVE_FS_ACTIVE.store(native_fullscreen, Ordering::SeqCst);
            macos_topmost::ensure_watchdog_started();

            macos_topmost::apply_macos_window_state(
                ns_view,
                ns_win,
                always_on_top,
                native_fullscreen,
                transparent_window,
                window_alpha,
                reorder,
            );
        }
    }

    #[cfg(target_os = "linux")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let _ = (transparent_window, window_alpha);
        if native_fullscreen || !reorder || is_wayland() {
            return;
        }
        let Ok(handle) = HasWindowHandle::window_handle(frame) else {
            return;
        };
        let win_id = match handle.as_raw() {
            RawWindowHandle::Xlib(h) => Some(h.window as u64),
            RawWindowHandle::Xcb(h) => Some(h.window.get() as u64),
            _ => None,
        };
        if let Some(id) = win_id {
            let hex_id = format!("0x{id:x}");
            let _ = Command::new("wmctrl")
                .args([
                    "-i",
                    "-r",
                    &hex_id,
                    "-b",
                    if always_on_top {
                        "add,above"
                    } else {
                        "remove,above"
                    },
                ])
                .spawn();
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = (transparent_window, window_alpha);
        win32::apply_topmost(frame, always_on_top, native_fullscreen, reorder);
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = (
            frame,
            always_on_top,
            native_fullscreen,
            transparent_window,
            window_alpha,
            reorder,
        );
    }
}

/// Expands window to full active screen bounds WITHOUT creating an opaque macOS Fullscreen Space,
/// so transparent overlays keep showing the video/desktop underneath.
pub fn apply_overlay_fullscreen_bounds(frame: &gpui::Window, enable: bool) {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::ffi::c_void;
        use std::os::raw::c_char;
        use std::sync::Mutex;

        #[repr(C)]
        #[derive(Clone, Copy)]
        struct NSPoint {
            x: f64,
            y: f64,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct NSSize {
            width: f64,
            height: f64,
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct NSRect {
            origin: NSPoint,
            size: NSSize,
        }

        static SAVED_FRAME: Mutex<Option<NSRect>> = Mutex::new(None);

        #[link(name = "objc")]
        extern "C" {
            fn sel_registerName(name: *const c_char) -> *mut c_void;
            fn objc_msgSend();
        }

        let Ok(handle) = HasWindowHandle::window_handle(frame) else {
            return;
        };
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return;
        };

        unsafe {
            let ns_view = appkit.ns_view.as_ptr();
            if ns_view.is_null() {
                return;
            }
            let send0_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            let send0_rect: unsafe extern "C" fn(*mut c_void, *mut c_void) -> NSRect =
                std::mem::transmute(objc_msgSend as *const ());
            let send_set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, NSRect, u8) =
                std::mem::transmute(objc_msgSend as *const ());

            let ns_win = send0_ptr(ns_view, sel_registerName(c"window".as_ptr()));
            if ns_win.is_null() {
                return;
            }

            let sel_frame = sel_registerName(c"frame".as_ptr());
            let sel_set_frame = sel_registerName(c"setFrame:display:".as_ptr());

            if enable {
                if let Ok(mut guard) = SAVED_FRAME.lock() {
                    if guard.is_none() {
                        *guard = Some(send0_rect(ns_win, sel_frame));
                    }
                }
                let screen = send0_ptr(ns_win, sel_registerName(c"screen".as_ptr()));
                if !screen.is_null() {
                    let sframe = send0_rect(screen, sel_frame);
                    send_set_frame(ns_win, sel_set_frame, sframe, 1);
                }
            } else if let Ok(mut guard) = SAVED_FRAME.lock() {
                if let Some(prev) = guard.take() {
                    send_set_frame(ns_win, sel_set_frame, prev, 1);
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        win32::apply_overlay_fullscreen_bounds(frame, enable);
    }

    #[cfg(not(any(all(target_os = "macos", target_arch = "aarch64"), target_os = "windows")))]
    {
        let _ = (frame, enable);
    }
}

#[cfg(target_os = "windows")]
#[allow(dead_code)]
pub fn window_ex_flags(frame: &gpui::Window) -> Option<(bool, bool)> {
    win32::ex_flags(frame)
}
