//! The model of runner/gdiddb.c's ops (spec/gdiddb.txt): device-dependent bitmaps
//! (CreateBitmap, CreateCompatibleBitmap), GetObject, GetBitmapBits, GetDeviceCaps of memory
//! DCs, GetObjectType.
//!
//! Sources (Microsoft Learn): "CreateBitmap", "CreateCompatibleBitmap", "CreateCompatibleDC",
//! "GetObject", "BITMAP", "DIBSECTION", "GetBitmapBits", "GetDeviceCaps", "GetObjectType".
//! Windows' runner has a 32 bpp display; what a memory DC reports of it is MEASURED.

use crate::spec::{clause, open};
use super::gdi::{Gdi, Slot, Surf};
use super::{Fail, Res};
use crate::case::{num, Op};
use crate::spec::hit;

/// a width and height; None (the call fails) for a negative one (MEASURED)
fn size(op: &Op, i: usize) -> Res<Option<(i64, i64)>> {
    let (w, h) = (n(op, i)?, n(op, i + 1)?);
    if w < 0 || h < 0 {
        hit(clause::GDI_DDB_NEGATIVE);
        return Ok(None);
    }
    Ok(Some((w, h)))
}
/// the executor's "ddb failed": the slot left empty
fn failed(g: &mut Gdi, k: i64, out: &mut Vec<String>) -> Res<bool> {
    out.push("ddb failed".into());
    g.slots[k as usize] = None;
    Ok(true)
}
fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}

/// the display's bits per pixel (Windows' runner: 32)
pub const SCREEN_BPP: u32 = 32;
/// the display of Windows' runner (windows-2025): 1024 x 768 at 96 dpi
pub const SCREEN: (i32, i32) = (1024, 768);

/// GetDeviceCaps of a memory DC, any bitmap selected: the display's (MEASURED, ddb caps-all,
/// every documented public index, both executors). The fixed values below are the same on a
/// Windows 11 machine with a hardware GPU measured locally; the ones marked as the runner's
/// display differ there (597 x 336 mm of 2560 x 1440 at 60 Hz, COLORMGMTCAPS 2), so they are
/// this environment's, not Windows' in general — the consistency inside one device is what
/// transfers: the desktop resolution the display's own, ASPECTXY the diagonal of ASPECTX/Y.
fn devcap(i: i64) -> Res<i64> {
    Ok(match i {
        0 => 0x4000,              // DRIVERVERSION
        2 => 1,                   // TECHNOLOGY: DT_RASDISPLAY
        4 => 271,                 // HORZSIZE mm (the runner's display)
        6 => 203,                 // VERTSIZE mm (the runner's)
        8 => i64::from(SCREEN.0),     // HORZRES
        10 => i64::from(SCREEN.1),    // VERTRES
        12 => i64::from(SCREEN_BPP),  // BITSPIXEL
        14 => 1,                  // PLANES
        16 | 18 | 24 => -1,       // NUMBRUSHES, NUMPENS, NUMCOLORS (more than 8 bpp)
        20 | 22 | 26 => 0,        // NUMMARKERS, NUMFONTS, PDEVICESIZE
        28 => 0x1ff,              // CURVECAPS: all
        30 => 0xfe,               // LINECAPS: all but LC_POLYLINE
        32 => 0xff,               // POLYGONALCAPS: all
        34 => 0x7807,             // TEXTCAPS
        36 => 1,                  // CLIPCAPS: CP_RECTANGLE
        40 | 42 => 36,            // ASPECTX, ASPECTY (the runner's display)
        44 => 51,                 // ASPECTXY: the diagonal of 36, 36
        88 | 90 => 96,            // LOGPIXELSX, LOGPIXELSY
        104 => 0,                 // SIZEPALETTE
        106 => 20,                // NUMRESERVED
        108 => 24,                // COLORRES
        110..=115 => 0,           // the physical dimensions, offsets and scaling of no printer
        116 => 64,                // VREFRESH (the runner's display)
        117 => i64::from(SCREEN.1),   // DESKTOPVERTRES: the display's own height
        118 => i64::from(SCREEN.0),   // DESKTOPHORZRES: its width
        119 => 1,                 // BLTALIGNMENT
        121 => 0,                 // COLORMGMTCAPS: none (the runner's display)
        122 => 0,                 // past the documented range
        // MEASURED (ddb golden, every case of both executors): RASTERCAPS RC_BITBLT | RC_BITMAP64 |
        // RC_GDI20_OUTPUT | RC_DI_BITMAP | RC_DIBTODEV | RC_BIGFONT | RC_OP_DX_OUTPUT |
        // RC_STRETCHBLT | RC_FLOODFILL | RC_STRETCHDIB (0x7e99), SHADEBLENDCAPS none
        38 => {
            hit(clause::GDI_DDB_CAPS_RASTER);
            0x7e99
        }
        120 => {
            hit(clause::GDI_DDB_CAPS_RASTER);
            0
        }
        _ => return Err(Fail::Unmodeled(open::GDI_DDB_CAPS_OTHER)),
    })
}


pub fn op(g: &mut Gdi, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t0 = op.tok[0].as_str();
    match t0 {
        "ddb" => {
            let k = n(op, 1)?;
            if !(0..8).contains(&k) {
                return Err(Fail::Bad);
            }
            let kind = op.tok.get(2).ok_or(Fail::Bad)?.clone();
            let s = match kind.as_str() {
                "mono" => {
                    let Some((w, h)) = size(op, 3)? else { return failed(g, k, out) };
                    hit(clause::GDI_DDB_MONO);
                    if w == 0 || h == 0 {
                        hit(clause::GDI_DDB_ZERO);
                        Surf::ddb(1, 1, 1)
                    } else {
                        Surf::ddb(w as i32, h as i32, 1)
                    }
                }
                "bitmap" => {
                    let (sz, p, b) = (size(op, 3)?, n(op, 5)?, n(op, 6)?);
                    let Some((w, h)) = sz else { return failed(g, k, out) };
                    let (p, b) = if p < 1 || b < 1 {
                        // MEASURED: 0 planes or 0 bits make a monochrome bitmap
                        hit(clause::GDI_DDB_NOBITS);
                        (1, 1)
                    } else {
                        (p, b)
                    };
                    if p != 1 {
                        // MEASURED: the planes' bits make one plane of planes * bits
                        hit(clause::GDI_DDB_PLANES);
                    }
                    let b = p * b;
                    if w == 0 || h == 0 {
                        hit(clause::GDI_DDB_ZERO);
                        g.slots[k as usize] = Some(Slot::new(Surf::ddb(1, 1, 1)));
                        return Ok(true);
                    }
                    hit(clause::GDI_DDB_SELECT);
                    if b != 1 && b != SCREEN_BPP as i64 {
                        // (a memory DC takes a monochrome bitmap or one of the display's format)
                        out.push("select failed".into());
                        g.slots[k as usize] = None;
                        return Ok(true);
                    }
                    Surf::ddb(w as i32, h as i32, b as u32)
                }
                "screen" | "compat" => {
                    let of = if kind == "compat" { Some(super::gdi::get(&g.slots, n(op, 3)?)?.s.clone()) } else { None };
                    let at = if kind == "compat" { 4 } else { 3 };
                    let Some((w, h)) = size(op, at)? else { return failed(g, k, out) };
                    if w == 0 || h == 0 {
                        // MEASURED: "a 1-by-1 pixel, monochrome bitmap", whatever it is compatible with
                        hit(clause::GDI_DDB_ZERO);
                        g.slots[k as usize] = Some(Slot::new(Surf::ddb(1, 1, 1)));
                        return Ok(true);
                    }
                    match of {
                        None => {
                            hit(clause::GDI_DDB_SCREEN);
                            Surf::ddb(w as i32, h as i32, SCREEN_BPP)
                        }
                        Some(o) if o.ddb => {
                            hit(clause::GDI_DDB_COMPAT);
                            Surf::ddb(w as i32, h as i32, o.bpp)
                        }
                        Some(o) => {
                            // MEASURED: a DIB section of the DC's bitmap's format (GetObject
                            // cannot tell its row order: memory taken as bottom-up, as the
                            // executor reads GetObject's positive height)
                            hit(clause::GDI_DDB_COMPATDIB);
                            Surf::new(w as i32, h as i32, o.bpp, o.f565, false, o.pal.clone())
                        }
                    }
                }
                _ => return Err(Fail::Bad),
            };
            g.slots[k as usize] = Some(Slot::new(s));
        }
        "bmobject" => {
            let s = &super::gdi::get(&g.slots, n(op, 1)?)?.s;
            if s.ddb {
                hit(clause::GDI_DDB_OBJECT);
                out.push(format!("bm bitmap {} {} {} 1 {} 0", s.w, s.h, s.stride, s.bpp));
                out.push("bmsize bitmap".into());
            } else {
                hit(clause::GDI_DDB_DIBOBJECT);
                out.push(format!("bm dibsection {} {} {} 1 {} 1", s.w, s.h, s.stride, s.bpp));
                let used = if s.bpp <= 8 { 1 << s.bpp } else { 0 };
                // MEASURED: the height positive whatever the row order, BI_BITFIELDS for every
                // 16 bpp section, and GetObject(h, 0, NULL) the size of a BITMAP
                out.push(format!("dib {} {} {} {used}", s.bpp, s.h, if s.bpp == 16 { 3 } else { 0 }));
                out.push("bmsize bitmap".into());
            }
        }
        "bmbits" => {
            let sl = super::gdi::get(&g.slots, n(op, 1)?)?;
            let s = &sl.s;
            // a DIB section: MEASURED: its rows top to bottom whatever its memory order, each cut
            // to a WORD aligned row
            let wb = if s.ddb { s.stride } else { hit(clause::GDI_DDB_DIBBITS); (s.w as usize * s.bpp as usize).div_ceil(16) * 2 };
            hit(clause::GDI_DDB_BITS);
            out.push(format!("bmbits {}", wb * s.h as usize));
            out.push(s.rows.iter().flat_map(|r| r[..wb].iter().map(|b| format!("{b:02x}"))).collect());
        }
        "devcaps" => {
            super::gdi::get(&g.slots, n(op, 1)?)?;
            hit(clause::GDI_DDB_CAPS);
            let mut l = String::from("caps");
            for i in 2..op.tok.len() {
                l += &format!(" {}", devcap(n(op, i)?)?);
            }
            out.push(l);
        }
        "objtype" => {
            super::gdi::get(&g.slots, n(op, 1)?)?;
            let t = match op.tok.get(2).map(String::as_str) {
                Some("pen") => 1,
                Some("brush") => 2,
                Some("font") => 6,
                Some("bitmap") => 7,
                _ => return Err(Fail::Bad),
            };
            hit(clause::GDI_DDB_OBJTYPE);
            out.push(format!("objtype {t}"));
        }
        _ => return Ok(false),
    }
    Ok(true)
}
