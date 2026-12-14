use super::*;
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::{SystemTime, UNIX_EPOCH},
};
use winapi::shared::d3d9caps::D3DPRESENT_INTERVAL_ONE;
use winapi::{
    shared::{d3d9::*, d3d9types::*, minwindef::*, windef::*},
    um::{libloaderapi::GetModuleHandleW, winreg::*, winuser::*},
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
mod dialog;
unsafe extern "system" fn proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        WM_SETCURSOR if GetParent(hwnd).is_null() => {
            SetCursor(null_mut());
            1
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
pub unsafe fn run() {
    SetProcessDPIAware();
    let a = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let mut args = a
        .trim_start_matches(['-', '/'])
        .split([' ', ':'])
        .filter(|s| !s.is_empty());
    let mode = args.next().unwrap_or("c");
    let handle = args
        .next()
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0) as HWND;
    let name = wide("Matrix");
    let preview = mode == "p" || mode == "l";
    if !preview && mode != "s" {
        dialog::show(handle);
        return;
    }
    let options = dialog::load();
    let mut rc: RECT = zeroed();
    let (x, y, w, h, parent, style, ex) = if preview {
        if handle.is_null() || GetClientRect(handle, &mut rc) == 0 {
            return;
        }
        (0, 0, rc.right, rc.bottom, handle, WS_CHILD | WS_VISIBLE, 0)
    } else if options.0[7] != 0 {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
            null_mut(),
            WS_POPUP | WS_VISIBLE,
            WS_EX_TOPMOST,
        )
    } else {
        (
            0,
            0,
            GetSystemMetrics(0),
            GetSystemMetrics(1),
            null_mut(),
            WS_POPUP | WS_VISIBLE,
            WS_EX_TOPMOST,
        )
    };
    if w <= 0 || h <= 0 {
        return;
    }
    let instance = GetModuleHandleW(null());
    let mut class: WNDCLASSW = zeroed();
    class.hInstance = instance;
    class.lpszClassName = name.as_ptr();
    class.lpfnWndProc = Some(proc);
    RegisterClassW(&class);
    let hwnd = CreateWindowExW(
        ex,
        name.as_ptr(),
        name.as_ptr(),
        style,
        x,
        y,
        w,
        h,
        parent,
        null_mut(),
        instance,
        null_mut(),
    );
    if hwnd.is_null() {
        return;
    }
    if !preview {
        SetForegroundWindow(hwnd);
        SetCursor(null_mut());
    }
    let mut origin: POINT = zeroed();
    GetCursorPos(&mut origin);
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u32;
    let mut scene = Scene::configured(seed, options);
    let Some(mut renderer) = Renderer::new(hwnd, w as u32, h as u32, FOV) else {
        DestroyWindow(hwnd);
        return;
    };
    'frames: loop {
        let mut msg: MSG = zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'frames;
            }
            if !preview
                && matches!(
                    msg.message,
                    WM_KEYDOWN
                        | WM_SYSKEYDOWN
                        | WM_LBUTTONDOWN
                        | WM_MBUTTONDOWN
                        | WM_RBUTTONDOWN
                        | WM_MOUSEWHEEL
                )
            {
                break 'frames;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if preview {
            if IsWindow(parent) == 0 {
                break;
            }
        } else {
            let mut p: POINT = zeroed();
            GetCursorPos(&mut p);
            if (p.x - origin.x).abs() > 3
                || (p.y - origin.y).abs() > 3
                || GetForegroundWindow() != hwnd
            {
                break;
            }
        }
        scene.advance();
        if !renderer.draw(&scene) {
            break;
        }
    }
    drop(renderer);
    DestroyWindow(hwnd);
}

struct Renderer {
    device: *mut IDirect3DDevice9,
    atlas: *mut IDirect3DTexture9,
    aspect: f32,
    vertices: Vec<Vertex>,
}
impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            if !self.atlas.is_null() {
                (*self.atlas).Release();
            }
            (*self.device).Release();
        }
    }
}
impl Renderer {
    unsafe fn new(hwnd: HWND, w: u32, h: u32, fov: f32) -> Option<Self> {
        let api = Direct3DCreate9(D3D_SDK_VERSION);
        if api.is_null() {
            return None;
        }
        let mut pp: D3DPRESENT_PARAMETERS = zeroed();
        pp.Windowed = 1;
        pp.hDeviceWindow = hwnd;
        pp.BackBufferWidth = w;
        pp.BackBufferHeight = h;
        pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
        pp.PresentationInterval = D3DPRESENT_INTERVAL_ONE;
        let mut device = null_mut();
        for flags in [
            D3DCREATE_HARDWARE_VERTEXPROCESSING,
            D3DCREATE_SOFTWARE_VERTEXPROCESSING,
        ] {
            if (*api).CreateDevice(0, D3DDEVTYPE_HAL, hwnd, flags, &mut pp, &mut device) >= 0 {
                break;
            }
        }
        (*api).Release();
        if device.is_null() {
            return None;
        }
        let d = &*device;
        let mut r = Self {
            device,
            atlas: null_mut(),
            aspect: w as f32 / h as f32,
            vertices: Vec::new(),
        };
        let mut size = atlas::SIDE;
        let mut data = atlas::raster();
        // Pre-filter each atlas level so distant columns stay legible in motion.
        if d.CreateTexture(
            size as u32,
            size as u32,
            4,
            0,
            D3DFMT_A8R8G8B8,
            D3DPOOL_MANAGED,
            &mut r.atlas,
            null_mut(),
        ) < 0
        {
            return None;
        }
        for level in 0..4 {
            let mut lock: D3DLOCKED_RECT = zeroed();
            if (*r.atlas).LockRect(level, &mut lock, null(), 0) < 0 {
                return None;
            }
            for (y, row) in data.chunks_exact(size).enumerate() {
                let p = lock
                    .pBits
                    .cast::<u8>()
                    .add(y * lock.Pitch as usize)
                    .cast::<u32>();
                for (x, &a) in row.iter().enumerate() {
                    *p.add(x) = 0xff000000 | u32::from(a) * 0x10101;
                }
            }
            (*r.atlas).UnlockRect(level);
            let mut smaller = Vec::with_capacity(size * size / 4);
            for y in (0..size).step_by(2) {
                for x in (0..size).step_by(2) {
                    let i = y * size + x;
                    smaller.push(
                        ([i, i + 1, i + size, i + size + 1]
                            .map(|n| data[n] as u32)
                            .iter()
                            .sum::<u32>()
                            / 4) as u8,
                    );
                }
            }
            data = smaller;
            size /= 2;
        }
        let sy = 1. / (fov * 0.5).tan();
        let q = 300. / (0.1 - 300.);
        d.SetTransform(
            D3DTS_PROJECTION,
            &D3DMATRIX {
                m: [
                    [sy * h as f32 / w as f32, 0., 0., 0.],
                    [0., sy, 0., 0.],
                    [0., 0., q, -1.],
                    [0., 0., 0.1 * q, 0.],
                ],
            },
        );
        for (state, value) in [
            (D3DRS_LIGHTING, 0),
            (D3DRS_CULLMODE, D3DCULL_NONE),
            (D3DRS_ZENABLE, 0),
            (D3DRS_ZWRITEENABLE, 0),
            (D3DRS_ALPHABLENDENABLE, 1),
            (D3DRS_SRCBLEND, D3DBLEND_SRCALPHA),
            (D3DRS_DESTBLEND, D3DBLEND_ONE),
            (D3DRS_ALPHATESTENABLE, 1),
            (D3DRS_ALPHAREF, 1),
            (D3DRS_ALPHAFUNC, D3DCMP_GREATEREQUAL),
        ] {
            d.SetRenderState(state, value);
        }
        for (s, v) in [
            (D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP),
            (D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP),
            (D3DSAMP_MAGFILTER, D3DTEXF_LINEAR),
            (D3DSAMP_MINFILTER, D3DTEXF_LINEAR),
            (D3DSAMP_MIPFILTER, D3DTEXF_LINEAR),
        ] {
            d.SetSamplerState(0, s, v);
        }
        d.SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
        Some(r)
    }
    unsafe fn draw(&mut self, s: &Scene) -> bool {
        s.mesh(self.aspect, &mut self.vertices);
        let d = &*self.device;
        if d.BeginScene() < 0 {
            return false;
        }
        d.Clear(0, null(), D3DCLEAR_TARGET, 0xff000000, 1., 0);
        d.SetTexture(0, self.atlas.cast());
        d.SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_MODULATE);
        d.SetTextureStageState(0, D3DTSS_COLORARG2, D3DTA_DIFFUSE);
        d.SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_SELECTARG1);
        d.SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_DIFFUSE);
        d.SetFVF(0x142);
        for batch in self.vertices.chunks(60000) {
            d.DrawPrimitiveUP(
                D3DPT_TRIANGLELIST,
                (batch.len() / 3) as u32,
                batch.as_ptr().cast(),
                size_of::<Vertex>() as u32,
            );
        }
        d.EndScene();
        d.Present(null(), null(), null_mut(), null()) >= 0
    }
}
