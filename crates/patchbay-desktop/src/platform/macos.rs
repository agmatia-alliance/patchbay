use std::ffi::{CString, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

type Id = *mut c_void;
type Sel = *mut c_void;

pub const CMD_OPEN_SETTINGS: u8 = 1 << 0;
pub const CMD_RELOAD_PROVIDERS: u8 = 1 << 1;
pub const CMD_SHOW_OVERVIEW: u8 = 1 << 2;
pub const CMD_CLOSE_TAB: u8 = 1 << 3;
pub const CMD_OPEN_ABOUT: u8 = 1 << 4;

static MENU_FLAGS: AtomicU8 = AtomicU8::new(0);
static MENU_READY: AtomicBool = AtomicBool::new(false);

pub fn take_menu_flags() -> u8 {
    MENU_FLAGS.swap(0, Ordering::AcqRel)
}

extern "C" fn on_open_settings(_self: Id, _cmd: Sel, _sender: Id) {
    MENU_FLAGS.fetch_or(CMD_OPEN_SETTINGS, Ordering::Release);
}

extern "C" fn on_reload_providers(_self: Id, _cmd: Sel, _sender: Id) {
    MENU_FLAGS.fetch_or(CMD_RELOAD_PROVIDERS, Ordering::Release);
}

extern "C" fn on_show_overview(_self: Id, _cmd: Sel, _sender: Id) {
    MENU_FLAGS.fetch_or(CMD_SHOW_OVERVIEW, Ordering::Release);
}

extern "C" fn on_close_tab(_self: Id, _cmd: Sel, _sender: Id) {
    MENU_FLAGS.fetch_or(CMD_CLOSE_TAB, Ordering::Release);
}

extern "C" fn on_open_about(_self: Id, _cmd: Sel, _sender: Id) {
    MENU_FLAGS.fetch_or(CMD_OPEN_ABOUT, Ordering::Release);
}

#[link(name = "objc", kind = "dylib")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra_bytes: usize) -> Id;
    fn objc_registerClassPair(cls: Id);
    fn class_addMethod(cls: Id, name: Sel, imp: *const c_void, types: *const c_char) -> i8;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_msgSend();
}

unsafe fn sel(name: &str) -> Sel {
    let c = CString::new(name).unwrap();
    unsafe { sel_registerName(c.as_ptr()) }
}

unsafe fn ns_string(text: &str) -> Id {
    let c = CString::new(text).unwrap();
    unsafe {
        let cls = objc_getClass(b"NSString\0".as_ptr() as *const c_char);
        let msg: extern "C" fn(Id, Sel, *const c_char) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        msg(cls, sel("stringWithUTF8String:"), c.as_ptr())
    }
}

pub fn apply_window_and_menu() {
    unsafe {
        let msg_id: extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        let msg_usize: extern "C" fn(Id, Sel) -> usize =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_id_usize: extern "C" fn(Id, Sel, usize) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_id_id: extern "C" fn(Id, Sel, Id) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_init_item: extern "C" fn(Id, Sel, Id, Sel, Id) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_void: extern "C" fn(Id, Sel) = std::mem::transmute(objc_msgSend as *const ());
        let msg_void_id: extern "C" fn(Id, Sel, Id) =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_void_usize: extern "C" fn(Id, Sel, usize) =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_void_bool: extern "C" fn(Id, Sel, i8) =
            std::mem::transmute(objc_msgSend as *const ());
        let msg_void_isize: extern "C" fn(Id, Sel, isize) =
            std::mem::transmute(objc_msgSend as *const ());

        let ns_app_cls = objc_getClass(b"NSApplication\0".as_ptr() as *const c_char);
        if ns_app_cls.is_null() {
            return;
        }
        let app = msg_id(ns_app_cls, sel("sharedApplication"));
        if app.is_null() {
            return;
        }

        let windows = msg_id(app, sel("windows"));
        if !windows.is_null() {
            let count = msg_usize(windows, sel("count"));
            const NS_WINDOW_STYLE_MASK_FULL_SIZE_CONTENT_VIEW: usize = 1 << 15;
            const NS_WINDOW_TITLE_HIDDEN: isize = 1;
            const NS_WINDOW_TOOLBAR_STYLE_UNIFIED: isize = 3;

            for i in 0..count {
                let win = msg_id_usize(windows, sel("objectAtIndex:"), i);
                if win.is_null() {
                    continue;
                }
                let mask = msg_usize(win, sel("styleMask"));
                if (mask & NS_WINDOW_STYLE_MASK_FULL_SIZE_CONTENT_VIEW) == 0 {
                    msg_void_usize(
                        win,
                        sel("setStyleMask:"),
                        mask | NS_WINDOW_STYLE_MASK_FULL_SIZE_CONTENT_VIEW,
                    );
                }
                msg_void_bool(win, sel("setTitlebarAppearsTransparent:"), 1);
                msg_void_isize(win, sel("setTitleVisibility:"), NS_WINDOW_TITLE_HIDDEN);

                if msg_id(win, sel("toolbar")).is_null() {
                    let ns_tb_cls = objc_getClass(b"NSToolbar\0".as_ptr() as *const c_char);
                    if !ns_tb_cls.is_null() {
                        let ident = ns_string("PatchbayUnifiedToolbar");
                        let toolbar = msg_id_id(
                            msg_id(ns_tb_cls, sel("alloc")),
                            sel("initWithIdentifier:"),
                            ident,
                        );
                        if !toolbar.is_null() {
                            msg_void_bool(toolbar, sel("setShowsBaselineSeparator:"), 0);
                            msg_void_id(win, sel("setToolbar:"), toolbar);
                            msg_void(toolbar, sel("release"));
                        }
                    }
                }
                msg_void_isize(
                    win,
                    sel("setToolbarStyle:"),
                    NS_WINDOW_TOOLBAR_STYLE_UNIFIED,
                );
            }
        }

        if MENU_READY.swap(true, Ordering::SeqCst) {
            return;
        }

        let ns_obj = objc_getClass(b"NSObject\0".as_ptr() as *const c_char);
        let target_cls =
            objc_allocateClassPair(ns_obj, b"PatchbayMenuTarget\0".as_ptr() as *const c_char, 0);
        if target_cls.is_null() {
            return;
        }

        let sig = b"v@:@\0".as_ptr() as *const c_char;
        class_addMethod(
            target_cls,
            sel("onOpenSettings:"),
            on_open_settings as *const c_void,
            sig,
        );
        class_addMethod(
            target_cls,
            sel("onReloadProviders:"),
            on_reload_providers as *const c_void,
            sig,
        );
        class_addMethod(
            target_cls,
            sel("onShowOverview:"),
            on_show_overview as *const c_void,
            sig,
        );
        class_addMethod(
            target_cls,
            sel("onCloseTab:"),
            on_close_tab as *const c_void,
            sig,
        );
        class_addMethod(
            target_cls,
            sel("onOpenAbout:"),
            on_open_about as *const c_void,
            sig,
        );
        objc_registerClassPair(target_cls);

        let target = msg_id(msg_id(target_cls, sel("alloc")), sel("init"));
        let ns_menu_cls = objc_getClass(b"NSMenu\0".as_ptr() as *const c_char);
        let ns_item_cls = objc_getClass(b"NSMenuItem\0".as_ptr() as *const c_char);

        let add_item = |menu: Id,
                        title: &str,
                        action: Option<Sel>,
                        key: &str,
                        custom_target: bool,
                        opt_mod: bool| {
            let item = msg_init_item(
                msg_id(ns_item_cls, sel("alloc")),
                sel("initWithTitle:action:keyEquivalent:"),
                ns_string(title),
                action.unwrap_or(std::ptr::null_mut()),
                ns_string(key),
            );
            if custom_target {
                msg_void_id(item, sel("setTarget:"), target);
            }
            if opt_mod {
                msg_void_usize(
                    item,
                    sel("setKeyEquivalentModifierMask:"),
                    (1 << 20) | (1 << 19),
                );
            }
            msg_void_id(menu, sel("addItem:"), item);
            msg_void(item, sel("release"));
        };

        let add_sep = |menu: Id| {
            let sep = msg_id(ns_item_cls, sel("separatorItem"));
            msg_void_id(menu, sel("addItem:"), sep);
        };

        let attach_submenu = |main_menu: Id, title: &str, submenu: Id| {
            let holder = msg_init_item(
                msg_id(ns_item_cls, sel("alloc")),
                sel("initWithTitle:action:keyEquivalent:"),
                ns_string(title),
                std::ptr::null_mut(),
                ns_string(""),
            );
            msg_void_id(holder, sel("setSubmenu:"), submenu);
            msg_void_id(main_menu, sel("addItem:"), holder);
            msg_void(holder, sel("release"));
            msg_void(submenu, sel("release"));
        };

        let main_menu = msg_id(msg_id(ns_menu_cls, sel("alloc")), sel("init"));

        let app_menu = msg_id_id(
            msg_id(ns_menu_cls, sel("alloc")),
            sel("initWithTitle:"),
            ns_string("Patchbay"),
        );
        add_item(
            app_menu,
            "About Patchbay",
            Some(sel("onOpenAbout:")),
            "",
            true,
            false,
        );
        add_sep(app_menu);
        add_item(
            app_menu,
            "Settings…",
            Some(sel("onOpenSettings:")),
            ",",
            true,
            false,
        );
        add_item(
            app_menu,
            "Reload Providers",
            Some(sel("onReloadProviders:")),
            "r",
            true,
            false,
        );
        add_sep(app_menu);
        add_item(
            app_menu,
            "Hide Patchbay",
            Some(sel("hide:")),
            "h",
            false,
            false,
        );
        add_item(
            app_menu,
            "Hide Others",
            Some(sel("hideOtherApplications:")),
            "h",
            false,
            true,
        );
        add_item(
            app_menu,
            "Show All",
            Some(sel("unhideAllApplications:")),
            "",
            false,
            false,
        );
        add_sep(app_menu);
        add_item(
            app_menu,
            "Quit Patchbay",
            Some(sel("terminate:")),
            "q",
            false,
            false,
        );
        attach_submenu(main_menu, "Patchbay", app_menu);

        let ws_menu = msg_id_id(
            msg_id(ns_menu_cls, sel("alloc")),
            sel("initWithTitle:"),
            ns_string("Workspace"),
        );
        add_item(
            ws_menu,
            "Home / Overview",
            Some(sel("onShowOverview:")),
            "0",
            true,
            false,
        );
        add_item(
            ws_menu,
            "Close Active Tab",
            Some(sel("onCloseTab:")),
            "w",
            true,
            false,
        );
        attach_submenu(main_menu, "Workspace", ws_menu);

        let win_menu = msg_id_id(
            msg_id(ns_menu_cls, sel("alloc")),
            sel("initWithTitle:"),
            ns_string("Window"),
        );
        add_item(
            win_menu,
            "Minimize",
            Some(sel("performMiniaturize:")),
            "m",
            false,
            false,
        );
        add_item(
            win_menu,
            "Zoom",
            Some(sel("performZoom:")),
            "",
            false,
            false,
        );
        msg_void_id(app, sel("setWindowsMenu:"), win_menu);
        attach_submenu(main_menu, "Window", win_menu);

        msg_void_id(app, sel("setMainMenu:"), main_menu);
    }
}
