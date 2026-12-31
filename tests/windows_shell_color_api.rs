#![cfg(all(windows, target_arch = "x86"))]

use windows_sys::Win32::UI::Shell::{ColorHLSToRGB, ColorRGBToHLS};

fn rgb_to_hls(r: i32, g: i32, b: i32) -> (i32, i32, i32) {
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let sum = hi + lo;
    let range = hi - lo;
    let light = (240 * sum + 255) / 510;
    if range == 0 {
        return (160, light, 0);
    }
    // The branch uses rounded lightness, including sum == 256 at lightness 120.
    let divisor = if light <= 120 { sum } else { 510 - sum };
    let saturation = (240 * range + divisor / 2) / divisor;
    let distance = |channel| (40 * (hi - channel) + range / 2) / range;
    let hue: i32 = if hi == r {
        distance(b) - distance(g)
    } else if hi == g {
        80 + distance(r) - distance(b)
    } else {
        160 + distance(g) - distance(r)
    };
    (hue.rem_euclid(240), light, saturation)
}

fn hls_to_rgb(hue: i32, light: i32, saturation: i32) -> u32 {
    if saturation == 0 {
        return if hue == 160 { (255 * light / 240) as u32 * 0x010101 } else { 0 };
    }
    let product = (light * saturation + 120) / 240;
    let amplitude = if light <= 120 { product } else { saturation - product };
    let channel = |angle: i32| {
        let t = angle.rem_euclid(240);
        let weight = t.min(160 - t).clamp(0, 40);
        let value = light - amplitude + (2 * amplitude * weight + 20) / 40;
        ((255 * value + 120) / 240) as u32
    };
    channel(hue + 80) | (channel(hue) << 8) | (channel(hue - 80) << 16)
}

#[test]
fn rgb_to_hls_for_every_colorref() {
    for rgb in 0..=0x00ff_ffffu32 {
        let [r, g, b, _] = rgb.to_le_bytes();
        let expected = rgb_to_hls(r.into(), g.into(), b.into());
        let (mut h, mut l, mut s) = (u16::MAX, u16::MAX, u16::MAX);
        unsafe { ColorRGBToHLS(rgb, &raw mut h, &raw mut l, &raw mut s) };
        assert_eq!((i32::from(h), i32::from(l), i32::from(s)), expected, "RGB {r} {g} {b}");
    }
}

#[test]
fn hls_to_rgb_for_every_component_in_range() {
    for h in 0..=240u16 {
        for l in 0..=240u16 {
            for s in 0..=240u16 {
                let expected = hls_to_rgb(h.into(), l.into(), s.into());
                assert_eq!(unsafe { ColorHLSToRGB(h, l, s) }, expected, "HLS {h} {l} {s}");
            }
        }
    }
}
