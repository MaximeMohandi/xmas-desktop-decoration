//! Icône de la zone de notification, menu et fenêtre de l'Overlay.
use crate::prelude::*;

pub(crate) const WM_TRAY: u32 = WM_APP + 1;

// Demande de reconstruction des overlays (écran branché, débranché ou réorganisé).
thread_local! { pub(crate) static REBUILD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
// Message « TaskbarCreated »: diffusé quand l'explorateur redémarre (l'icône de la zone de notification a disparu).
thread_local! { pub(crate) static TASKBAR_CREATED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
pub(crate) const ID_TOGGLE: usize = 1001;
pub(crate) const ID_QUIT: usize = 1002;
pub(crate) const ID_SANTA: usize = 1003;
pub(crate) const ID_SLEIGH: usize = 1004;
pub(crate) const ID_SNOW0: usize = 1010; // 1010..=1013: aucune, légère, normale, forte
pub(crate) const ID_DECOR: usize = 1020;
pub(crate) const ID_AUTO: usize = 1021;
pub(crate) const ID_STARTUP: usize = 1022;
pub(crate) const ID_FREQ0: usize = 1030; // 1030..=1032: rare, normal, fréquent
pub(crate) const ID_RUN0: usize = 1050; // 1050..=1052: cheminée, renne, chasse-neige
pub(crate) const ID_PILE0: usize = 1040; // 1040..=1042: fine, normale, épaisse

/// Enregistre les classes (overlays + fenêtre cachée de l'icône) et crée la fenêtre cachée qui reçoit l'icône et ses messages.
pub(crate) unsafe fn create_main_window(hinst: HINSTANCE) -> Result<HWND> {
    // Classe des overlays (une fenêtre par écran, créées par l'application).
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(overlay_proc), hInstance: hinst, lpszClassName: w!("SneakyXmasOverlay"), ..Default::default() });
    TASKBAR_CREATED.with(|m| m.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
    let main_class = w!("SneakyXmasMain");
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: hinst, lpszClassName: main_class, ..Default::default() });
    CreateWindowExW(WS_EX_TOOLWINDOW, main_class, w!("sneakyXmas"), WS_POPUP, 0, 0, 0, 0, None, None, hinst, None)
}

pub(crate) fn add_tray(hwnd: HWND) {
    unsafe {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: house_icon().unwrap_or_else(|| LoadIconW(None, IDI_APPLICATION).unwrap_or_default()),
            ..Default::default()
        };
        for (i, c) in "sneakyXmas".encode_utf16().enumerate() {
            nid.szTip[i] = c;
        }
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub(crate) fn remove_tray(hwnd: HWND) {
    unsafe {
        let nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

/// Sous-menu à choix unique (case ronde sur l'option active).
unsafe fn radio_items(menu: HMENU, first_id: usize, names: &[windows::core::PCWSTR], current: usize) {
    for (i, n) in names.iter().enumerate() {
        let _ = AppendMenuW(menu, MF_STRING, first_id + i, *n);
    }
    let _ = CheckMenuRadioItem(menu, first_id as u32, (first_id + names.len() - 1) as u32, (first_id + current) as u32, MF_BYCOMMAND.0);
}

unsafe fn header(menu: HMENU, text: windows::core::PCWSTR) {
    let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED | MF_DISABLED, 0, text);
}

pub(crate) fn show_menu(hwnd: HWND, cfg: Settings) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let Ok(now) = CreatePopupMenu() else { return };
        let Ok(snow) = CreatePopupMenu() else { return };
        let Ok(auto) = CreatePopupMenu() else { return };
        let chk = |on: bool| if on { MF_STRING | MF_CHECKED } else { MF_STRING };

        // Racine : interrupteur principal, actions immédiates, puis réglages rangés par thème.
        let _ = AppendMenuW(menu, chk(cfg.active), ID_TOGGLE, w!("Mode Noël activé"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_POPUP, now.0 as usize, w!("Lancer maintenant"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_POPUP, snow.0 as usize, w!("Neige"));
        let _ = AppendMenuW(menu, MF_POPUP, auto.0 as usize, w!("Passages automatiques"));
        let _ = AppendMenuW(menu, chk(cfg.decor), ID_DECOR, w!("Décorations (guirlandes, sapin…)"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, chk(startup_enabled()), ID_STARTUP, w!("Démarrer avec Windows"));
        let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, w!("Quitter"));

        // Lancer maintenant
        let _ = AppendMenuW(now, MF_STRING, ID_SANTA, w!("Père Noël"));
        let _ = AppendMenuW(now, MF_STRING, ID_SLEIGH, w!("Traîneau"));
        let _ = AppendMenuW(now, MF_STRING, ID_RUN0, w!("Père Noël dans la cheminée"));
        let _ = AppendMenuW(now, MF_STRING, ID_RUN0 + 1, w!("Renne"));
        let _ = AppendMenuW(now, MF_STRING, ID_RUN0 + 2, w!("Chasse-neige"));

        // Neige : intensité des flocons, puis épaisseur du tas au sol
        header(snow, w!("Quantité de flocons"));
        radio_items(snow, ID_SNOW0, &[w!("Aucune"), w!("Légère"), w!("Normale"), w!("Forte")], cfg.snow);
        let _ = AppendMenuW(snow, MF_SEPARATOR, 0, None);
        header(snow, w!("Épaisseur de neige au sol"));
        radio_items(snow, ID_PILE0, &[w!("Fine"), w!("Normale"), w!("Épaisse")], cfg.pile);

        // Passages automatiques : activation, puis fréquence
        let _ = AppendMenuW(auto, chk(cfg.auto_chars), ID_AUTO, w!("Père Noël et traîneau"));
        let _ = AppendMenuW(auto, MF_SEPARATOR, 0, None);
        header(auto, w!("Fréquence"));
        radio_items(auto, ID_FREQ0, &[w!("Rare"), w!("Normale"), w!("Fréquente")], cfg.freq);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, None);
        let _ = DestroyMenu(menu);
    }
}

/// Icône de la zone de notification : petite maison de Noël (toit enneigé, fenêtre éclairée, sapin) dessinée en code.
fn house_icon() -> Option<HICON> {
    const N: usize = 32;
    let mut px = [0u32; N * N]; // ARGB prémultiplié (opaque ou transparent)
    let put = |px: &mut [u32; N * N], x: i32, y: i32, c: u32| {
        if (0..N as i32).contains(&x) && (0..N as i32).contains(&y) {
            px[y as usize * N + x as usize] = 0xFF00_0000 | c;
        }
    };
    let rect = |px: &mut [u32; N * N], x0: i32, y0: i32, x1: i32, y1: i32, c: u32| {
        for y in y0..y1 {
            for x in x0..x1 {
                put(px, x, y, c);
            }
        }
    };
    // Murs
    rect(&mut px, 6, 16, 26, 29, 0xB5532F);
    // Toit rouge (triangle) avec bord de neige
    for y in 5..17 {
        let half = (y - 5) * 14 / 11 + 1;
        for x in (16 - half - 3)..(16 + half + 3) {
            put(&mut px, x, y, 0xC62828);
        }
    }
    for y in 5..9 {
        let half = (y - 5) * 14 / 11 + 1;
        for x in (16 - half - 2)..(16 + half + 2) {
            put(&mut px, x, y, 0xFFFFFF);
        }
    }
    rect(&mut px, 3, 15, 29, 17, 0xFFFFFF); // neige sur le bord du toit
    // Cheminée
    rect(&mut px, 21, 5, 25, 11, 0x7A3B22);
    rect(&mut px, 20, 4, 26, 6, 0xFFFFFF);
    // Porte et fenêtre éclairée
    rect(&mut px, 8, 21, 13, 29, 0x4E2A14);
    rect(&mut px, 17, 20, 23, 26, 0xFFD54F);
    rect(&mut px, 19, 20, 20, 26, 0x7A3B22);
    rect(&mut px, 17, 22, 23, 23, 0x7A3B22);
    // Guirlande de petites lumières sous le toit
    for (i, x) in (5..28).step_by(3).enumerate() {
        put(&mut px, x, 18, [0x66BB6A, 0xFFEB3B, 0x42A5F5][i % 3]);
    }
    // Sol enneigé
    rect(&mut px, 2, 29, 30, 31, 0xFFFFFF);
    // Masque monochrome (ignoré car l'icône est en 32 bits avec alpha, mais requis)
    let mask = [0u8; N * N / 8];
    unsafe {
        let color = CreateBitmap(N as i32, N as i32, 1, 32, Some(px.as_ptr() as *const _));
        let mono = CreateBitmap(N as i32, N as i32, 1, 1, Some(mask.as_ptr() as *const _));
        let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mono, hbmColor: color };
        let icon = CreateIconIndirect(&info).ok();
        let _ = DeleteObject(color);
        let _ = DeleteObject(mono);
        icon
    }
}

/// Vrai si `msg` est le message « TaskbarCreated » enregistré (`registered` = 0: pas encore enregistré).
pub(crate) fn is_taskbar_created(msg: u32, registered: u32) -> bool {
    registered != 0 && msg == registered
}

/// Accès à l'application depuis un message, sans jamais paniquer: faux si elle est occupée (emprunt en cours dans `tick()`).
/// Une panique ici traverserait la frontière `extern "system"` et tuerait l'application sans trace.
fn with_app(f: impl FnOnce(&mut App)) -> bool {
    APP.with(|a| match a.try_borrow_mut() {
        Ok(mut g) => {
            if let Some(app) = g.as_mut() {
                f(app);
            }
            true
        }
        Err(_) => false,
    })
}

/// Commandes du menu qui agissent sur l'application.
fn handle_command(app: &mut App, id: usize) {
    match id {
        ID_TOGGLE => {
            app.active = !app.active;
            app.cfg.active = app.active;
            app.cfg.save();
            app.apply_visibility();
        }
        ID_DECOR => {
            app.cfg.decor = !app.cfg.decor;
            app.cfg.save();
        }
        ID_AUTO => {
            app.cfg.auto_chars = !app.cfg.auto_chars;
            app.cfg.save();
        }
        ID_FREQ0..=1032 => {
            app.cfg.freq = id - ID_FREQ0;
            app.cfg.save();
        }
        ID_PILE0..=1042 => {
            app.cfg.pile = id - ID_PILE0;
            app.cfg.save();
        }
        ID_SNOW0..=1013 => {
            app.cfg.snow = id - ID_SNOW0;
            app.cfg.save();
        }
        ID_RUN0..=1052 => app.pending = Some([ActKind::Chimney, ActKind::Reindeer, ActKind::Plow][id - ID_RUN0]),
        ID_SANTA => app.next_santa = 0.0,
        ID_SLEIGH => app.next_sleigh = 0.0,
        _ => {}
    }
}

pub(crate) unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // L'explorateur a redémarré (plantage, « Redémarrer l'explorateur »): on remet l'icône, sinon plus de menu ni de « Quitter ».
    if is_taskbar_created(msg, TASKBAR_CREATED.with(|m| m.get())) {
        add_tray(hwnd);
        return LRESULT(0);
    }
    match msg {
        WM_TRAY => {
            if (lp.0 as u32) == WM_RBUTTONUP || (lp.0 as u32) == WM_CONTEXTMENU {
                let mut cfg = None;
                with_app(|app| cfg = Some(app.cfg));
                if let Some(cfg) = cfg {
                    show_menu(hwnd, cfg);
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match wp.0 & 0xFFFF {
                ID_STARTUP => set_startup(!startup_enabled()),
                ID_QUIT => {
                    let _ = DestroyWindow(hwnd);
                }
                id => {
                    // Application occupée (message reçu pendant `tick()`): on remet la commande en file, elle sera traitée juste après.
                    if !with_app(|app| handle_command(app, id)) {
                        let _ = PostMessageW(hwnd, msg, wp, lp);
                    }
                }
            }
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            REBUILD.with(|r| r.set(true));
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_DESTROY => {
            remove_tray(hwnd);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Fenêtre d'un overlay: ne fait rien (insensible aux clics); sa destruction ne quitte pas l'application.
pub(crate) unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Écrans de DPI différents: sans cela Windows redimensionne l'overlay (rectangle « suggéré »), qui ne couvre plus son écran.
    if msg == WM_DPICHANGED {
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taskbar_created_detection() {
        assert!(is_taskbar_created(0xC123, 0xC123));
        assert!(!is_taskbar_created(0xC123, 0xC124));
        assert!(!is_taskbar_created(0, 0), "message 0 jamais confondu avec un message non enregistré");
    }
}
