use crate::pose::{Act, Prim, Uniforms};
use glam::Vec2;
use windows::Win32::{
    Foundation::{COLORREF, HMODULE, HWND, POINT},
    Graphics::Direct3D::{
        D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, ID3DBlob,
    },
    Graphics::Direct3D11::*,
    Graphics::Direct3D::Fxc::D3DCompile,
    Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow},
};
use windows::core::PCSTR;

const SHADER: &str = include_str!("cat.hlsl");
const PRIM_CAP: usize = 100;
static SHADER_BC: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> = std::sync::OnceLock::new();

fn shader_bytecode() -> &'static (Vec<u8>, Vec<u8>) {
    SHADER_BC.get_or_init(|| {
        let vs = compile(SHADER, "vs", "vs_4_0");
        let ps = compile(SHADER, "fs", "ps_4_0");
        unsafe {
            let vb = std::slice::from_raw_parts(vs.GetBufferPointer() as *const u8, vs.GetBufferSize()).to_vec();
            let pb = std::slice::from_raw_parts(ps.GetBufferPointer() as *const u8, ps.GetBufferSize()).to_vec();
            (vb, pb)
        }
    })
}

pub struct Renderer {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    rt: ID3D11RenderTargetView,
    rtex: ID3D11Texture2D,
    tex: ID3D11Texture2D,
    prim_cb: ID3D11Buffer,
    uni_cb: ID3D11Buffer,
    hdc: HDC,
    old_obj: HGDIOBJ,
    hbitmap: HBITMAP,
    bits: *mut core::ffi::c_void,
    rt_w: u32,
    rt_h: u32,
}

fn compile(src: &str, entry: &str, target: &str) -> ID3DBlob {
    let entry_c = std::ffi::CString::new(entry).unwrap();
    let target_c = std::ffi::CString::new(target).unwrap();
    let mut blob: Option<ID3DBlob> = None;
    let mut err: Option<ID3DBlob> = None;
    unsafe {
        let _ = D3DCompile(
            src.as_ptr() as *const core::ffi::c_void,
            src.len(),
            None, None, None,
            PCSTR(entry_c.as_ptr() as *const u8), PCSTR(target_c.as_ptr() as *const u8), 0, 0,
            &mut blob, Some(&mut err),
        );
        if blob.is_none() {
            let msg = err.as_ref().map(|e| {
                let bytes = std::slice::from_raw_parts(e.GetBufferPointer() as *const u8, e.GetBufferSize());
                String::from_utf8_lossy(bytes).into_owned()
            }).unwrap_or_else(|| "D3DCompile failed".into());
            panic!("{msg}");
        }
    }
    blob.expect("D3DCompile failed")
}

fn make_targets(device: &ID3D11Device, w: u32, h: u32) -> (ID3D11Texture2D, ID3D11Texture2D, ID3D11RenderTargetView) {
    unsafe {
        let mut td = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        let mut rtex = None;
        device.CreateTexture2D(&td, None, Some(&mut rtex)).expect("CreateRTTexture");
        let rtex = rtex.unwrap();
        let mut rt = None;
        device.CreateRenderTargetView(&rtex, None, Some(&mut rt)).expect("CreateRTV");
        td.Usage = D3D11_USAGE_STAGING;
        td.BindFlags = 0;
        td.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut tex = None;
        device.CreateTexture2D(&td, None, Some(&mut tex)).expect("CreateTexture2D");
        (rtex, tex.unwrap(), rt.unwrap())
    }
}

fn make_dib(hdc: HDC, w: i32, h: i32) -> (HBITMAP, *mut core::ffi::c_void, HGDIOBJ) {
    unsafe {
        let bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let hbitmap = CreateDIBSection(Some(hdc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).expect("CreateDIBSection");
        let prev = SelectObject(hdc, HGDIOBJ(hbitmap.0));
        (hbitmap, bits, prev)
    }
}

impl Renderer {
    pub fn new() -> Self {
        unsafe {
            let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
            let mut device = None;
            let mut ctx = None;
            let hw = D3D11CreateDevice(
                None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), flags, None, D3D11_SDK_VERSION,
                Some(&mut device), None, Some(&mut ctx),
            );
            if hw.is_err() {
                device = None;
                ctx = None;
                D3D11CreateDevice(
                    None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), flags, None, D3D11_SDK_VERSION,
                    Some(&mut device), None, Some(&mut ctx),
                ).expect("D3D11CreateDevice");
            }
            let device = device.unwrap();
            let ctx = ctx.unwrap();
            let (rtex, tex, rt) = make_targets(&device, 240, 220);

            let mut bd = D3D11_BUFFER_DESC {
                ByteWidth: (std::mem::size_of::<Prim>() * PRIM_CAP) as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let mut prim_cb = None;
            device.CreateBuffer(&bd, None, Some(&mut prim_cb)).expect("prim_cb");
            let prim_cb = prim_cb.unwrap();
            bd.ByteWidth = std::mem::size_of::<Uniforms>() as u32;
            let mut uni_cb = None;
            device.CreateBuffer(&bd, None, Some(&mut uni_cb)).expect("uni_cb");
            let uni_cb = uni_cb.unwrap();

            let (vs_bytes, ps_bytes) = shader_bytecode();
            let mut vs = None;
            device.CreateVertexShader(vs_bytes, None, Some(&mut vs)).expect("vs");
            let vs = vs.unwrap();
            let mut ps = None;
            device.CreatePixelShader(ps_bytes, None, Some(&mut ps)).expect("ps");
            let ps = ps.unwrap();

            let mut bd2 = D3D11_BLEND_DESC::default();
            bd2.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
            let mut blend = None;
            device.CreateBlendState(&bd2, Some(&mut blend)).expect("blend");
            let blend = blend.unwrap();

            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.VSSetShader(&vs, None);
            ctx.PSSetShader(&ps, None);
            ctx.PSSetConstantBuffers(0, Some(&[Some(uni_cb.clone()), Some(prim_cb.clone())]));
            ctx.OMSetBlendState(&blend, None, 0xffffffff);

            let hdc = CreateCompatibleDC(None);
            let (hbitmap, bits, old_obj) = make_dib(hdc, 240, 220);
            Self { device, ctx, rt, rtex, tex, prim_cb, uni_cb, hdc, old_obj, hbitmap, bits, rt_w: 240, rt_h: 220 }
        }
    }

    fn ensure_size(&mut self, w: u32, h: u32) {
        if w == self.rt_w && h == self.rt_h { return; }
        let (rtex, tex, rt) = make_targets(&self.device, w, h);
        // Select the new DIB before deleting the old one (GDI refuses to delete a selected bitmap).
        let (hbitmap, bits, prev) = make_dib(self.hdc, w as i32, h as i32);
        unsafe {
            if !prev.0.is_null() { let _ = DeleteObject(prev); }
        }
        self.rtex = rtex;
        self.tex = tex;
        self.rt = rt;
        self.hbitmap = hbitmap;
        self.bits = bits;
        self.rt_w = w;
        self.rt_h = h;
    }

    pub fn draw(&mut self, prims: &[Prim], uni: &Uniforms, w: u32, h: u32, scale: f32) {
        if w == 0 || h == 0 { return; }
        self.ensure_size(w, h);
        let n = prims.len().min(PRIM_CAP);
        let mut uni = *uni;
        uni.view[0] = scale;
        uni.view[1] = h as f32;
        uni.view[2] = n as f32;
        unsafe {
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(&self.prim_cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut map)).is_ok() {
                if !map.pData.is_null() && n > 0 {
                    let dst = std::slice::from_raw_parts_mut(map.pData as *mut Prim, n);
                    dst.copy_from_slice(&prims[..n]);
                }
                self.ctx.Unmap(&self.prim_cb, 0);
            }
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(&self.uni_cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut map)).is_ok() {
                if !map.pData.is_null() {
                    std::ptr::copy_nonoverlapping(&uni as *const Uniforms as *const u8, map.pData as *mut u8, std::mem::size_of::<Uniforms>());
                }
                self.ctx.Unmap(&self.uni_cb, 0);
            }

            let vp = D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w as f32, Height: h as f32, MinDepth: 0.0, MaxDepth: 1.0 };
            self.ctx.RSSetViewports(Some(&[vp]));
            let clear = [0.0f32; 4];
            self.ctx.ClearRenderTargetView(&self.rt, &clear);
            self.ctx.OMSetRenderTargets(Some(&[Some(self.rt.clone())]), None);
            self.ctx.Draw(3, 0);
            self.ctx.OMSetRenderTargets(None, None);
            self.ctx.CopyResource(&self.tex, &self.rtex);

            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(&self.tex, 0, D3D11_MAP_READ, 0, Some(&mut map)).is_ok() {
                if !map.pData.is_null() {
                    let dst = self.bits as *mut u8;
                    let row_bytes = w as usize * 4;
                    let pitch = map.RowPitch as usize;
                    if pitch == row_bytes {
                        std::ptr::copy_nonoverlapping(map.pData as *const u8, dst, row_bytes * h as usize);
                    } else {
                        for row in 0..h as usize {
                            std::ptr::copy_nonoverlapping((map.pData as *const u8).add(row * pitch), dst.add(row * row_bytes), row_bytes);
                        }
                    }
                }
                self.ctx.Unmap(&self.tex, 0);
            }
        }
    }

    pub fn draw_taps(&mut self, act: Act, t: f32, heading: f32, paw: Vec2, scale: f32) {
        if !matches!(act, Act::LeftPaw | Act::RightPaw | Act::BothPaws) {
            return;
        }
        let start = if act == Act::BothPaws { 0.27 } else { 0.09 };
        let k = (t - start) / 0.3;
        if k <= 0.0 || k >= 1.0 || scale <= 0.0 {
            return;
        }
        let w = self.rt_w as i32;
        let h = self.rt_h as i32;
        let dst = unsafe { std::slice::from_raw_parts_mut(self.bits as *mut u8, (w * h * 4) as usize) };
        let way = (heading.sin() * 0.42).atan2(heading.cos());
        let px = paw.x * scale;
        let py = h as f32 - paw.y * scale;
        let halo_a = (0.8 * (1.0 - k) * 255.0) as u8;
        let core = (0.1 * 255.0) as u8;
        let core_a = ((1.0 - k) * 255.0) as u8;
        let halo_r = (2.05 * scale).max(1.2);
        let core_r = (0.85 * scale).max(0.8);
        for i in -2..=2 {
            let q = way + i as f32 * 0.5;
            let r0 = 9.0 + 7.0 * k;
            let r1 = r0 + 7.0 * (1.0 - k * 0.6);
            let ux = q.cos();
            let uy = q.sin() * 0.75;
            let p0 = Vec2::new(px + ux * r0 * scale, py - uy * r0 * scale);
            let p1 = Vec2::new(px + ux * r1 * scale, py - uy * r1 * scale);
            stroke_behind(dst, (w, h), p0, p1, halo_r, [250, 250, 247, halo_a]);
            stroke_behind(dst, (w, h), p0, p1, core_r, [core, core, core, core_a]);
        }
    }

    pub fn draw_fx(&mut self, act: Act, t: f32, time: f32, head_xy: Vec2, accent_hex: &str, scale: f32) {
        if !matches!(act, Act::Purr | Act::Fall) || scale <= 0.0 || self.bits.is_null() || self.rt_w == 0 || self.rt_h == 0 {
            return;
        }
        let w = self.rt_w as i32;
        let h = self.rt_h as i32;
        let dst = unsafe { std::slice::from_raw_parts_mut(self.bits as *mut u8, (w * h * 4) as usize) };
        let acc = crate::model::hex_to_rgba(accent_hex);
        let fill_rgb = [
            (acc[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (acc[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (acc[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        ];
        let hx = head_xy.x * scale;
        let hy = h as f32 - head_xy.y * scale;
        let ow = (1.35 * scale).max(1.0);

        match act {
            Act::Purr => {
                let x_off = [-14.0_f32, 2.0, 15.0];
                let sizes = [6.4_f32, 5.2, 5.8];
                for i in 0..3 {
                    let p = ((t - i as f32 * 0.25) / 2.1).clamp(0.0, 1.0);
                    let fade = crate::pose::smooth(p / 0.2) * (1.0 - crate::pose::smooth((p - 0.68) / 0.32));
                    if fade <= 0.01 { continue; }
                    let sway = (time * 3.2 + i as f32 * 2.1).sin() * 3.5;
                    let cx = hx + (x_off[i] + sway) * scale;
                    let cy = hy - (28.0 + p * 34.0) * scale;
                    let rad = sizes[i] * (0.75 + 0.25 * crate::pose::smooth(p / 0.2)) * scale;
                    let rgba = [fill_rgb[0], fill_rgb[1], fill_rgb[2], (fade * 255.0).round() as u8];
                    draw_sdf_sprite(dst, (w, h), Vec2::new(cx, cy), rad, ow, rgba, |d| sd_heart(d, rad));
                }
            }
            Act::Fall => {
                let fade = crate::pose::smooth(t / 0.25) * (1.0 - crate::pose::smooth((t - 2.9) / 0.7));
                if fade <= 0.01 { return; }
                let rx = 22.0 * scale;
                let ry = 7.5 * scale;
                let oy = hy - 34.0 * scale;
                let rgba = [fill_rgb[0], fill_rgb[1], fill_rgb[2], (fade * 255.0).round() as u8];
                for i in 0..3 {
                    let ang = time * 4.2 + i as f32 * std::f32::consts::TAU / 3.0;
                    let cx = hx + ang.cos() * rx;
                    let cy = oy + ang.sin() * ry;
                    let rad = (5.8 + 1.2 * ang.sin()) * scale;
                    draw_sdf_sprite(dst, (w, h), Vec2::new(cx, cy), rad, ow, rgba, |d| sd_star4(d, rad));
                }
            }
            _ => {}
        }
    }

    pub fn hdc(&self) -> windows::Win32::Graphics::Gdi::HDC { self.hdc }
    pub fn pixel_size(&self) -> (i32, i32) { (self.rt_w as i32, self.rt_h as i32) }
    pub fn pixels(&self) -> &[u8] {
        if self.bits.is_null() { return &[]; }
        unsafe { std::slice::from_raw_parts(self.bits as *const u8, (self.rt_w * self.rt_h * 4) as usize) }
    }

    pub fn present(&mut self, hwnd: HWND, x: i32, y: i32, w: i32, h: i32, opacity: f64) {
        if w <= 0 || h <= 0 { return; }
        unsafe {
            let dst = POINT { x, y };
            let size = windows::Win32::Foundation::SIZE { cx: w, cy: h };
            let src = POINT { x: 0, y: 0 };
            let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
            let bf = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8, BlendFlags: 0 };
            let _ = UpdateLayeredWindow(hwnd, None, Some(&dst), Some(&size), Some(self.hdc), Some(&src), COLORREF(0), Some(&bf), ULW_ALPHA);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            if !self.hdc.0.is_null() && !self.old_obj.0.is_null() {
                let _ = SelectObject(self.hdc, self.old_obj);
            }
            if !self.hbitmap.0.is_null() { let _ = DeleteObject(HGDIOBJ(self.hbitmap.0)); }
            if !self.hdc.0.is_null() { let _ = DeleteDC(self.hdc); }
        }
    }
}

fn put(dst: &mut [u8], (w, h): (i32, i32), x: i32, y: i32, [r, g, b, a]: [u8; 4]) {
    if x < 0 || y < 0 || x >= w || y >= h || a == 0 {
        return;
    }
    let i = ((y * w + x) * 4) as usize;
    let ia = 255 - a as u16;
    dst[i] = ((b as u16 * a as u16) / 255 + (dst[i] as u16 * ia) / 255) as u8;
    dst[i + 1] = ((g as u16 * a as u16) / 255 + (dst[i + 1] as u16 * ia) / 255) as u8;
    dst[i + 2] = ((r as u16 * a as u16) / 255 + (dst[i + 2] as u16 * ia) / 255) as u8;
    dst[i + 3] = (a as u16 + (dst[i + 3] as u16 * ia) / 255).min(255) as u8;
}

fn stroke_behind(dst: &mut [u8], size: (i32, i32), p0: Vec2, p1: Vec2, rad: f32, rgba: [u8; 4]) {
    let (w, h) = size;
    let d = p1 - p0;
    let n = d.length().ceil().max(1.0) as i32;
    let ir = rad.ceil() as i32;
    for s in 0..=n {
        let t = s as f32 / n as f32;
        let c = p0 + d * t;
        for oy in -ir..=ir {
            for ox in -ir..=ir {
                if (ox as f32).hypot(oy as f32) <= rad {
                    let x = c.x.round() as i32 + ox;
                    let y = c.y.round() as i32 + oy;
                    if x >= 0 && y >= 0 && x < w && y < h && dst[((y * w + x) * 4 + 3) as usize] > 28 {
                        continue;
                    }
                    put(dst, size, x, y, rgba);
                }
            }
        }
    }
}

fn draw_sdf_sprite(
    dst: &mut [u8],
    size: (i32, i32),
    center: Vec2,
    rad: f32,
    ow: f32,
    rgba: [u8; 4],
    sdf: impl Fn(Vec2) -> f32,
) {
    if rgba[3] == 0 || rad <= 0.0 {
        return;
    }
    let (w, h) = size;
    let bound = (rad + ow + 2.0).ceil() as i32;
    let x0 = (center.x.floor() as i32 - bound).max(0);
    let x1 = (center.x.ceil() as i32 + bound).min(w - 1);
    let y0 = (center.y.floor() as i32 - bound).max(0);
    let y1 = (center.y.ceil() as i32 + bound).min(h - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = sdf(Vec2::new(x as f32 - center.x, y as f32 - center.y));
            let rim = (0.5 - (d - ow)).clamp(0.0, 1.0);
            if rim <= 0.0 {
                continue;
            }
            let fill = (0.5 - d).clamp(0.0, 1.0);
            let r = (rgba[0] as f32 * fill + 255.0 * (1.0 - fill)).round() as u8;
            let g = (rgba[1] as f32 * fill + 255.0 * (1.0 - fill)).round() as u8;
            let b = (rgba[2] as f32 * fill + 255.0 * (1.0 - fill)).round() as u8;
            let a = (rim * rgba[3] as f32).round() as u8;
            put(dst, size, x, y, [r, g, b, a]);
        }
    }
}

fn sd_heart(delta: Vec2, rad: f32) -> f32 {
    let s = rad / 0.6;
    let px = delta.x.abs() / s;
    let py = -delta.y / s + 0.55;
    let d = if py + px > 1.0 {
        Vec2::new(px - 0.25, py - 0.75).length() - std::f32::consts::FRAC_1_SQRT_2 * 0.5
    } else {
        let d1 = Vec2::new(px, py - 1.0).length_squared();
        let m = 0.5 * (px + py).max(0.0);
        let d2 = Vec2::new(px - m, py - m).length_squared();
        d1.min(d2).sqrt() * if px >= py { 1.0 } else { -1.0 }
    };
    d * s
}

fn sd_star4(delta: Vec2, rad: f32) -> f32 {
    let ax = delta.x.abs();
    let ay = delta.y.abs();
    let a = ax.max(ay);
    let b = ax.min(ay);
    let w = rad * 0.28;
    let ab = Vec2::new(w - rad, w);
    let ap = Vec2::new(a - rad, b);
    let t = (ap.dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
    let closest = Vec2::new(rad, 0.0) + ab * t;
    let dist = (Vec2::new(a, b) - closest).length();
    let side = ap.x * w + ap.y * (rad - w);
    if side > 0.0 { dist } else { -dist }
}
