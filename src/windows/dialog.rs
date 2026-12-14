use super::*;
const KEY: &str = r"Software\Matrix Rain";
pub(super) unsafe fn load() -> Options {
    let mut value = 0u32;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        wide(KEY).as_ptr(),
        wide("Settings").as_ptr(),
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut value as *mut u32).cast(),
        &mut 4,
    ) == 0
    {
        Options::decode(value)
    } else {
        Options::DEFAULT
    }
}
unsafe fn save(o: Options) -> bool {
    let bits = o.encode();
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        wide(KEY).as_ptr(),
        wide("Settings").as_ptr(),
        4,
        (&bits as *const u32).cast(),
        4,
    ) == 0
}
unsafe fn select(h: HWND, o: Options) {
    for i in 0..7 {
        SendDlgItemMessageW(h, 100 + i as i32, CB_SETCURSEL, o.0[i], 0);
    }
    CheckDlgButton(h, 107, o.0[7] as u32);
}
unsafe fn read(h: HWND) -> Options {
    let mut result = Options::DEFAULT;
    for i in 0..7 {
        let index = SendDlgItemMessageW(h, 100 + i as i32, CB_GETCURSEL, 0, 0) as usize;
        if index < LABELS[i].len() {
            result.0[i] = index
        }
    }
    result.0[7] = (IsDlgButtonChecked(h, 107) == 1) as usize;
    result
}
struct Preview {
    renderer: Option<Renderer>,
    scene: Scene,
}
impl Preview {
    unsafe fn tick(&mut self, h: HWND) {
        let o = read(h);
        if self.renderer.is_none() {
            let child = GetDlgItem(h, 99);
            let mut rc: RECT = zeroed();
            GetClientRect(child, &mut rc);
            self.renderer = None;
            self.renderer = Renderer::new(child, rc.right as u32, rc.bottom as u32, FOV);
            if self.renderer.is_none() {
                KillTimer(h, 1);
                SetWindowTextW(h, wide("Matrix Settings (preview unavailable)").as_ptr());
                return;
            }
        }
        self.scene.options = o;
        self.scene.advance();
        if let Some(renderer) = &mut self.renderer {
            if !renderer.draw(&self.scene) {
                self.renderer = None
            }
        }
    }
}
unsafe extern "system" fn dialog(h: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => {
            SetWindowLongPtrW(h, GWLP_USERDATA, l);
            for (i, list) in LABELS.iter().enumerate() {
                for label in *list {
                    SendDlgItemMessageW(
                        h,
                        100 + i as i32,
                        CB_ADDSTRING,
                        0,
                        wide(label).as_ptr() as isize,
                    );
                }
            }
            select(h, load());
            SetTimer(h, 1, 24, None);
            1
        }
        WM_TIMER if w == 1 => {
            // A D3D call can dispatch messages. Ignore nested timer callbacks.
            let ptr = SetWindowLongPtrW(h, GWLP_USERDATA, 0) as *mut Preview;
            if !ptr.is_null() {
                (*ptr).tick(h);
                SetWindowLongPtrW(h, GWLP_USERDATA, ptr as isize);
            }
            1
        }
        WM_COMMAND => {
            match (w & 65535) as i32 {
                IDOK => {
                    if save(read(h)) {
                        EndDialog(h, 1);
                    } else {
                        MessageBoxW(
                            h,
                            wide("Windows could not save these settings.").as_ptr(),
                            wide("Matrix").as_ptr(),
                            MB_ICONERROR,
                        );
                    }
                }
                IDCANCEL => {
                    EndDialog(h, 0);
                }
                110 => {
                    let mut rnd = Random(
                        SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .subsec_nanos(),
                    );
                    let mut o = read(h);
                    for (i, len) in LABELS.iter().map(|l| l.len()).enumerate() {
                        o.0[i] = (rnd.next() * len as f32) as usize
                    }
                    select(h, o);
                }
                111 => select(h, Options::DEFAULT),
                112 | 113 => {
                    let mut preset = if w & 65535 == 112 {
                        Options::RED
                    } else {
                        Options::BLUE
                    };
                    preset.0[7] = read(h).0[7];
                    select(h, preset);
                }
                _ => return 0,
            }
            1
        }
        WM_CLOSE => {
            EndDialog(h, 0);
            1
        }
        WM_DESTROY => {
            KillTimer(h, 1);
            0
        }
        _ => 0,
    }
}
pub(super) unsafe fn show(owner: HWND) {
    let seed = 17;
    let mut state = Preview {
        scene: Scene::configured(seed, load()),
        renderer: None,
    };
    if DialogBoxParamW(
        GetModuleHandleW(null()),
        MAKEINTRESOURCEW(101),
        owner,
        Some(dialog),
        &mut state as *mut Preview as isize,
    ) == -1
    {
        MessageBoxW(
            owner,
            wide("Windows could not open the settings dialog.").as_ptr(),
            wide("Matrix").as_ptr(),
            MB_ICONERROR,
        );
    }
}
