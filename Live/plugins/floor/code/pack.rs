//! Pictures and letters. A .pix file holds every picture and font a game's screen needs, already at the size the
//! plugin draws them (art/build_pack.py makes it). The Canvas is the machine's screen: the plugin draws each frame
//! here in ordinary memory and hands the finished picture to the game overlay as one texture.
//!
//! Pixels are 0xAARRGGBB with colour already multiplied by alpha, which is what the overlay takes.

use std::collections::HashMap;

pub struct Image { pub w: i32, pub h: i32, pub px: Vec<u32> }

pub struct Glyph { pub advance: i32, pub bx: i32, pub by: i32, pub w: i32, pub h: i32, pub a: Vec<u8> }
pub struct Font { pub size: i32, pub ascent: i32, pub line: i32, pub glyphs: HashMap<u32, Glyph> }

pub struct Pack { pub images: HashMap<String, Image>, pub fonts: HashMap<String, Font> }

struct Rd<'a> { b: &'a [u8], p: usize }
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> { let s = self.b.get(self.p..self.p + n).ok_or("the pack is cut short")?; self.p += n; Ok(s) }
    fn u32(&mut self) -> Result<u32, String> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    fn i32(&mut self) -> Result<i32, String> { Ok(self.u32()? as i32) }
}

impl Pack {
    pub fn read(bytes: &[u8]) -> Result<Pack, String> {
        let mut r = Rd { b: bytes, p: 0 };
        if r.take(4)? != b"LGPX" || r.u32()? != 1 { return Err("not a version 1 picture pack".into()); }
        let n = r.u32()?;
        let (mut images, mut fonts) = (HashMap::new(), HashMap::new());
        for _ in 0..n {
            let kind = r.take(1)?[0];
            let nl = u16::from_le_bytes(r.take(2)?.try_into().unwrap()) as usize;
            let name = String::from_utf8(r.take(nl)?.to_vec()).map_err(|_| "a name is not text")?;
            let len = r.u32()? as usize;
            let mut e = Rd { b: r.take(len)?, p: 0 };
            match kind {
                1 => {
                    let (w, h) = (e.i32()?, e.i32()?);
                    if w <= 0 || h <= 0 || w > 8192 || h > 8192 { return Err(format!("picture {} has no size", name)); }
                    let raw = e.take((w * h * 4) as usize)?;
                    images.insert(name, Image { w, h, px: raw.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() });
                }
                2 => {
                    let (size, ascent, line, count) = (e.i32()?, e.i32()?, e.i32()?, e.u32()?);
                    let mut glyphs = HashMap::new();
                    for _ in 0..count {
                        let (code, advance, bx, by, w, h) = (e.u32()?, e.i32()?, e.i32()?, e.i32()?, e.i32()?, e.i32()?);
                        let a = e.take((w * h) as usize)?.to_vec();
                        glyphs.insert(code, Glyph { advance, bx, by, w, h, a });
                    }
                    fonts.insert(name, Font { size, ascent, line, glyphs });
                }
                _ => return Err(format!("entry {} is of an unknown kind", name)),
            }
        }
        Ok(Pack { images, fonts })
    }
    pub fn img(&self, name: &str) -> &Image { self.images.get(name).unwrap_or_else(|| panic!("no picture {}", name)) }
    pub fn font(&self, name: &str) -> &Font { self.fonts.get(name).unwrap_or_else(|| panic!("no font {}", name)) }
}

impl Font {
    /// Width of a text in pixels.
    pub fn width(&self, s: &str) -> i32 { (s.chars().map(|c| self.glyphs.get(&(c as u32)).map_or(0, |g| g.advance)).sum::<i32>() + 32) / 64 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x0: i32, pub y0: i32, pub x1: i32, pub y1: i32 }

#[derive(Clone, Copy, PartialEq)]
pub enum Align { Left, Centre, Right }

/// `serial` goes up each time the screen is repainted, so whoever shows it knows when to send the pixels again.
pub struct Canvas { pub w: i32, pub h: i32, pub px: Vec<u32>, pub clip: Rect, pub serial: u64 }

#[inline]
fn mul8(a: u32, b: u32) -> u32 { let t = a * b + 128; (t + (t >> 8)) >> 8 }
/// src over dst, both premultiplied.
#[inline]
fn over(s: u32, d: u32) -> u32 {
    let ia = 255 - (s >> 24);
    if ia == 0 { return s; }
    let rb = ((d & 0x00FF_00FF) * ia + 0x0080_0080) >> 8 & 0x00FF_00FF;
    let ag = ((d >> 8 & 0x00FF_00FF) * ia + 0x0080_0080) & 0xFF00_FF00;
    s.wrapping_add(rb | ag)
}
#[inline]
fn scale_px(s: u32, a: u32) -> u32 {
    if a >= 255 { return s; }
    let rb = ((s & 0x00FF_00FF) * a + 0x0080_0080) >> 8 & 0x00FF_00FF;
    let ag = ((s >> 8 & 0x00FF_00FF) * a + 0x0080_0080) & 0xFF00_FF00;
    rb | ag
}
#[inline]
fn add_px(s: u32, d: u32) -> u32 {
    let ch = |sh: u32| ((d >> sh & 255) + (s >> sh & 255)).min(255) << sh;
    ch(0) | ch(8) | ch(16) | (d & 0xFF00_0000).max(((d >> 24) + (s >> 24)).min(255) << 24)
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas { Canvas { w, h, px: vec![0xFF00_0000; (w * h) as usize], clip: Rect { x0: 0, y0: 0, x1: w, y1: h }, serial: 0 } }
    pub fn set_clip(&mut self, r: Option<Rect>) { self.clip = match r { Some(r) => Rect { x0: r.x0.max(0), y0: r.y0.max(0), x1: r.x1.min(self.w), y1: r.y1.min(self.h) }, None => Rect { x0: 0, y0: 0, x1: self.w, y1: self.h } }; }
    /// A full-screen picture, copied as it is.
    pub fn paste(&mut self, img: &Image) { if img.w == self.w && img.h == self.h { self.px.copy_from_slice(&img.px); } else { self.blit(img, 0, 0, 255); } }

    fn span(&self, x: i32, y: i32, w: i32, h: i32) -> Option<(i32, i32, i32, i32)> {
        let (x0, y0, x1, y1) = (x.max(self.clip.x0), y.max(self.clip.y0), (x + w).min(self.clip.x1), (y + h).min(self.clip.y1));
        if x0 >= x1 || y0 >= y1 { None } else { Some((x0, y0, x1, y1)) }
    }
    /// Draw a picture with its top left at (x, y). alpha 0..255.
    pub fn blit(&mut self, img: &Image, x: i32, y: i32, alpha: u32) {
        let Some((x0, y0, x1, y1)) = self.span(x, y, img.w, img.h) else { return };
        for yy in y0..y1 {
            let (so, d0) = (((yy - y) * img.w + (x0 - x)) as usize, (yy * self.w + x0) as usize);
            let n = (x1 - x0) as usize;
            let (src, dst) = (&img.px[so..so + n], &mut self.px[d0..d0 + n]);
            for i in 0..n { let s = scale_px(src[i], alpha); if s >> 24 != 0 { dst[i] = over(s, dst[i]); } }
        }
    }
    /// Add a picture's light to what is there: glows and sparks.
    pub fn blit_add(&mut self, img: &Image, x: i32, y: i32, alpha: u32) {
        let Some((x0, y0, x1, y1)) = self.span(x, y, img.w, img.h) else { return };
        for yy in y0..y1 {
            let (so, d0) = (((yy - y) * img.w + (x0 - x)) as usize, (yy * self.w + x0) as usize);
            for i in 0..(x1 - x0) as usize { let s = scale_px(img.px[so + i], alpha); if s & 0x00FF_FFFF != 0 { self.px[d0 + i] = add_px(s, self.px[d0 + i]); } }
        }
    }
    /// Draw a picture centred at (cx, cy) at a scale, smoothly. add = as light.
    pub fn blit_scaled(&mut self, img: &Image, cx: f32, cy: f32, scale: f32, alpha: u32, add: bool) {
        if scale <= 0.01 || alpha == 0 { return; }
        let (w, h) = (img.w as f32 * scale, img.h as f32 * scale);
        let (fx0, fy0) = (cx - w / 2.0, cy - h / 2.0);
        let Some((x0, y0, x1, y1)) = self.span(fx0.floor() as i32, fy0.floor() as i32, w.ceil() as i32 + 1, h.ceil() as i32 + 1) else { return };
        let inv = 1.0 / scale;
        for yy in y0..y1 {
            let sy = (yy as f32 + 0.5 - fy0) * inv - 0.5;
            if sy < -0.5 || sy > img.h as f32 - 0.5 { continue; }
            let (iy0, ty) = (sy.floor().max(0.0) as i32, ((sy - sy.floor()).clamp(0.0, 1.0) * 256.0) as u32);
            let iy1 = (iy0 + 1).min(img.h - 1);
            for xx in x0..x1 {
                let sx = (xx as f32 + 0.5 - fx0) * inv - 0.5;
                if sx < -0.5 || sx > img.w as f32 - 0.5 { continue; }
                let (ix0, tx) = (sx.floor().max(0.0) as i32, ((sx - sx.floor()).clamp(0.0, 1.0) * 256.0) as u32);
                let ix1 = (ix0 + 1).min(img.w - 1);
                let p = |ix: i32, iy: i32| img.px[(iy * img.w + ix) as usize];
                let lerp = |a: u32, b: u32, t: u32| {
                    let rb = (((a & 0x00FF_00FF) * (256 - t) + (b & 0x00FF_00FF) * t) >> 8) & 0x00FF_00FF;
                    let ag = (((a >> 8) & 0x00FF_00FF) * (256 - t) + ((b >> 8) & 0x00FF_00FF) * t) & 0xFF00_FF00;
                    rb | ag
                };
                let s = scale_px(lerp(lerp(p(ix0, iy0), p(ix1, iy0), tx), lerp(p(ix0, iy1), p(ix1, iy1), tx), ty), alpha);
                if s == 0 { continue; }
                let d = &mut self.px[(yy * self.w + xx) as usize];
                *d = if add { add_px(s, *d) } else { over(s, *d) };
            }
        }
    }
    /// A filled rectangle. argb is straight (not premultiplied) 0xAARRGGBB.
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, argb: u32) {
        let Some((x0, y0, x1, y1)) = self.span(x, y, w, h) else { return };
        let a = argb >> 24;
        let s = (a << 24) | (mul8(argb >> 16 & 255, a) << 16) | (mul8(argb >> 8 & 255, a) << 8) | mul8(argb & 255, a);
        for yy in y0..y1 { for d in &mut self.px[(yy * self.w + x0) as usize..(yy * self.w + x1) as usize] { *d = over(s, *d); } }
    }
    /// A rectangle's outline, `t` pixels thick.
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, argb: u32) {
        self.fill(x, y, w, t, argb); self.fill(x, y + h - t, w, t, argb); self.fill(x, y + t, t, h - 2 * t, argb); self.fill(x + w - t, y + t, t, h - 2 * t, argb);
    }
    /// Text with its baseline at y. rgb is the colour, alpha 0..255. Returns the width drawn.
    pub fn text(&mut self, font: &Font, s: &str, x: i32, y: i32, rgb: u32, alpha: u32, align: Align) -> i32 {
        let width = font.width(s);
        let mut pen = match align { Align::Left => x, Align::Centre => x - width / 2, Align::Right => x - width } * 64;
        let (r, g, b) = (rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255);
        for ch in s.chars() {
            let Some(gl) = font.glyphs.get(&(ch as u32)) else { continue };
            let (gx, gy) = ((pen + 32) / 64 + gl.bx, y + gl.by);
            if let Some((x0, y0, x1, y1)) = self.span(gx, gy, gl.w, gl.h) {
                for yy in y0..y1 {
                    let (so, d0) = (((yy - gy) * gl.w + (x0 - gx)) as usize, (yy * self.w + x0) as usize);
                    for i in 0..(x1 - x0) as usize {
                        let a = mul8(gl.a[so + i] as u32, alpha);
                        if a != 0 { let s = (a << 24) | (mul8(r, a) << 16) | (mul8(g, a) << 8) | mul8(b, a); self.px[d0 + i] = over(s, self.px[d0 + i]); }
                    }
                }
            }
            pen += gl.advance;
        }
        width
    }
    /// Text with a dark edge under it, for words that sit on pictures.
    pub fn text_edged(&mut self, font: &Font, s: &str, x: i32, y: i32, rgb: u32, alpha: u32, align: Align) -> i32 {
        for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, 1), (-1, 1), (1, -1)] { self.text(font, s, x + dx, y + dy, 0x0A0205, alpha * 3 / 4, align); }
        self.text(font, s, x, y, rgb, alpha, align)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drawing_blends_as_premultiplied_and_respects_the_clip() {
        let mut c = Canvas::new(8, 8);
        c.fill(0, 0, 8, 8, 0xFF00_00FF); // opaque blue
        c.fill(0, 0, 4, 8, 0x80FF_0000); // half red over the left
        let p = c.px[0];
        assert_eq!(p >> 24, 255);
        assert!((p >> 16 & 255) > 120 && (p >> 16 & 255) < 135 && (p & 255) > 120 && (p & 255) < 135, "{:08x}", p);
        assert_eq!(c.px[7], 0xFF00_00FF);
        let img = Image { w: 2, h: 2, px: vec![0xFFFF_FFFF; 4] };
        c.set_clip(Some(Rect { x0: 6, y0: 0, x1: 8, y1: 1 }));
        c.blit(&img, 5, 0, 255);
        assert_eq!(c.px[6], 0xFFFF_FFFF); // inside the clip
        assert_ne!(c.px[5], 0xFFFF_FFFF); // left of it
        assert_ne!(c.px[8 + 6], 0xFFFF_FFFF); // below it
        c.set_clip(None);
        c.blit(&img, -1, -1, 255); c.blit(&img, 7, 7, 255); c.blit_scaled(&img, 100.0, 100.0, 3.0, 255, false); // off the edges: no panic
        let before = c.px[20]; c.blit_add(&img, 4, 2, 0); assert_eq!(c.px[20], before);
    }
}
