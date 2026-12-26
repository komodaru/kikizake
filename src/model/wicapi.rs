//! The measured WIC API-surface smoke operations (runner/wicapi.c, spec/wicapi.txt). These are
//! canonical fixed-input invocations: every operation packs the HRESULTs of one immutable call
//! sequence, so the model is the measured state machine's resulting status vector. Inputs that
//! are deliberately invalid (a nonexistent file, a null section/device, an absent metadata name,
//! a repeated initialize or a write in the wrong state) are part of that canonical sequence.

use super::Res;
use crate::case::Op;
use crate::spec::{clause, hit};

fn packed(name: &str, hrs: &[u32]) -> String {
    let mut line = String::from(name);
    for hr in hrs {
        line.push_str(&format!(" {hr:08x}"));
    }
    line
}

fn s(n: usize) -> Vec<u32> {
    vec![0; n]
}

fn with(ok: usize, tail: &[u32]) -> Vec<u32> {
    let mut v = s(ok);
    v.extend_from_slice(tail);
    v
}


/// The measured HRESULT vector of one canonical operation.
pub fn sequence(word: &str) -> Option<(crate::spec::ClauseId, Vec<u32>)> {
    const E_INVALIDARG: u32 = 0x8007_0057;
    const E_HANDLE: u32 = 0x8007_0006;
    const E_NOTIMPL: u32 = 0x8000_4001;
    const E_FILE_NOT_FOUND: u32 = 0x8007_0002;
    const LOCK_VIOLATION: u32 = 0x8007_057a;
    const WRONG_STATE: u32 = 0x8898_2f04;
    const NOT_INITIALIZED: u32 = 0x8898_2f0c;
    const PALETTE_UNAVAILABLE: u32 = 0x8898_2f45;
    const NO_THUMBNAIL: u32 = 0x8898_2f44;
    const UNSUPPORTED: u32 = 0x8898_2f81;
    const PROPERTY_NOT_FOUND: u32 = 0x8898_2f40;
    const BAD_STREAM_OR_TYPE: u32 = 0x8898_2f50;
    const NO_COMPONENT: u32 = 0x8898_2f8c;
    const STREAM_NOT_AVAILABLE: u32 = 0x8898_2f73;
    const INVALID_REGISTRATION: u32 = 0x8898_2f94;
    const INSUFFICIENT_BUFFER: u32 = 0x8898_2f61;
    const UNSUPPORTED_PIXELFORMAT: u32 = 0x8898_2f80;
    const UNKNOWN_IMAGE_FORMAT: u32 = 0x8898_2f07;
    const UNSUPPORTED_METADATA: u32 = 0x8898_2f91;

    match word {
        "wapifactory" => Some((
            clause::WICAPI_FACTORY,
            vec![
                E_FILE_NOT_FOUND, 0, E_INVALIDARG, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                INVALID_REGISTRATION, LOCK_VIOLATION, 0, UNSUPPORTED, 0, 0, UNSUPPORTED_METADATA,
            ],
        )),
        "wapiexports" => Some((
            clause::WICAPI_EXPORTS,
            vec![0, E_HANDLE, E_HANDLE, PROPERTY_NOT_FOUND, PROPERTY_NOT_FOUND, E_INVALIDARG],
        )),
        "wapibitmap" => Some((clause::WICAPI_BITMAP, s(12))),
        "wapipalette" => Some((clause::WICAPI_PALETTE, s(11))),
        "wapistream" => Some((clause::WICAPI_STREAM, vec![0, 0, E_FILE_NOT_FOUND, 0])),
        "wapicolor" => Some((
            clause::WICAPI_COLOR,
            vec![0, 0, WRONG_STATE, WRONG_STATE, 0, 0, 0, NOT_INITIALIZED, 0, 0],
        )),
        "wapicomponent" => Some((clause::WICAPI_COMPONENT, with(19, &[E_NOTIMPL, 0, 0, 0, 0]))),
        "wapiformatinfo" => Some((clause::WICAPI_FORMATINFO, s(9))),
        "wapimetainfo" => Some((
            clause::WICAPI_METAINFO,
            with(7, &[BAD_STREAM_OR_TYPE, BAD_STREAM_OR_TYPE, 0, NO_COMPONENT, 0]),
        )),
        "wapimetadata" => Some((
            clause::WICAPI_METADATA,
            vec![
                0, 0, 0, 0, 0, 0, 0, 0, PROPERTY_NOT_FOUND, 0, 1, 1, 0, 0, 0, 0, E_INVALIDARG, 0,
                BAD_STREAM_OR_TYPE, 0, 0,
            ],
        )),
        "wapimetablock" => Some((clause::WICAPI_METABLOCK, s(10))),
        "wapimetaquery" => Some((clause::WICAPI_METAQUERY, vec![0, 0, PROPERTY_NOT_FOUND, 0, 0, 0, 0, 0])),
        "wapidecoder" => Some((
            clause::WICAPI_DECODER,
            vec![
                WRONG_STATE, 0, 0, PALETTE_UNAVAILABLE, UNSUPPORTED, UNSUPPORTED, UNSUPPORTED,
                NO_THUMBNAIL, 0, 0, 0, 0, NO_THUMBNAIL, UNKNOWN_IMAGE_FORMAT,
            ],
        )),
        "wapiencoder" => Some((
            clause::WICAPI_ENCODER,
            vec![
                0, 0, 0, NOT_INITIALIZED, UNSUPPORTED, UNSUPPORTED, UNSUPPORTED, UNSUPPORTED, 0, 0,
                0, 0, 0, 0, 0, WRONG_STATE, UNSUPPORTED, WRONG_STATE, 0, 0, 0,
            ],
        )),
        "wapitransform" => Some((clause::WICAPI_TRANSFORM, s(11))),
        "wapidds" => Some((clause::WICAPI_DDS, vec![0, 0, 0, 0, 0, INSUFFICIENT_BUFFER, 0, 0])),
        "wapijpeg" => Some((
            clause::WICAPI_JPEG,
            vec![
                0, E_INVALIDARG, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, NOT_INITIALIZED, NOT_INITIALIZED,
                NOT_INITIALIZED, NOT_INITIALIZED, NOT_INITIALIZED, NOT_INITIALIZED,
            ],
        )),
        "wapifastpersist" => Some((clause::WICAPI_FASTPERSIST, vec![0, STREAM_NOT_AVAILABLE, 0, 0])),
        "wapitoneplanar" => Some((
            clause::WICAPI_TONEPLANAR,
            vec![0, UNSUPPORTED_PIXELFORMAT, 0, UNSUPPORTED_PIXELFORMAT, 0, UNSUPPORTED_PIXELFORMAT],
        )),
        "wapidisplay" => Some((clause::WICAPI_DISPLAY, s(4))),
        _ => None,
    }
}

/// Stateless: every case creates fresh WIC objects in the executor.
#[derive(Default)]
pub struct WicApi;

impl WicApi {
    pub fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let Some(word) = op.tok.first().map(String::as_str) else { return Ok(false) };
        let Some((cl, hrs)) = sequence(word) else { return Ok(false) };
        if op.tok.len() != 1 {
            return Err(super::Fail::Bad);
        }
        hit(cl);
        out.push(packed(word, &hrs));
        Ok(true)
    }
}
