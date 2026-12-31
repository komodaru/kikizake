//! The models: what Windows prints for a case file, in the executor's own output format. A case
//! the model cannot answer prints "unmodeled <why>" in place of its lines (and is then compared
//! with Windows only).

/// A model's command words as an enum (2026-11-21): `words! { pub(crate) enum DrawOp { Vtx =
/// "vtx", .. } }` gives `DrawOp::parse(word) -> Option<DrawOp>`. The router parses
/// the word once and hands the enum on, so the match that runs the command names every word (no
/// `_ => unreachable!()` after a string test; kikizake-lint wildcard-unreachable).
macro_rules! words {
    ($(#[$m:meta])* $vis:vis enum $name:ident { $($v:ident = $s:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        $vis enum $name {
            $($v),*
        }
        impl $name {
            $vis fn parse(word: &str) -> Option<$name> {
                match word {
                    $($s => Some($name::$v),)*
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use words;


pub mod d2d;
pub mod d2dmatrix;
pub mod d2dtess;
pub mod wide;
pub mod d2dbool;
pub mod d2dwiden;
pub mod d3d11;
pub mod objects;
pub mod d3d12;
pub mod rootcheck;
pub mod rootread;
pub mod rootsig;
pub mod d3d12_features;
pub mod d3d12root;
pub mod dxgi_format;
pub mod d3draster;
pub mod d3drules;
pub mod d3dres;
pub mod bptc;
pub mod d3dres_check;
pub mod d3dsync;
pub mod d3dchain;
pub mod d3dfmt_table;
pub mod dxgiconv;
pub mod dxgifmt;
pub mod ddraw;
pub mod dcomp;
pub mod dsound;
pub mod xaudio2;
pub mod d3d7;
pub mod d3dim;
pub mod warp;
pub mod ramp;
pub mod d3d9;
pub mod d3d9draw;
pub mod d3dx9;
pub mod dxtenc;
pub mod gdi;
pub mod warpline;
pub mod gdiplus;
pub mod gppath;
pub mod gpimage;
pub mod gplinear;
pub mod gpregion;
pub mod gpstretch;
pub mod gpwiden;
pub mod gdifont;
pub mod gdiline;
pub mod gdiwide;
pub mod gdipenxf;
pub mod gdiinside;
pub mod rgn;
pub mod gdirgn;
pub mod gdixform;
pub mod gdiarc;
pub mod gdiinvcmap;
pub mod gdipath;
pub mod bezier;
pub mod gditext;
pub mod gdiblend;
pub mod gdiddb;
pub mod ntstr;
pub mod ntcase;
pub mod ntcase_table;
pub mod opengl;
pub mod wic;
pub mod dwrite;
pub mod wicimage;
pub mod wicapi;
pub mod bc;
pub mod jpeg;
pub mod jxr;
pub mod icm;
pub mod cmyk;
pub mod gifread;

use crate::case::Case;

#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    /// a line the executor would print "bad line N" for (the generators never write one)
    Bad,
    /// an op on an empty slot (a bitmap that could not be selected): the executor prints
    /// "bad line N" and goes on to the next line
    Empty,
    /// the clause (spec/*.txt, status open) that does not settle what Windows does here
    Unmodeled(crate::spec::OpenId),
    /// the executor dies on this line (a crash inside Windows' code): the lines before it are
    /// the case's, and no later case runs
    Crash,
    /// the executor's current call stays in a loop and never reaches the next line
    Stalled,
    /// the recording compared with lacks an input the model depends on (an answer older than
    /// the case that records it): no clause is open, the answer is stale
    NoInput(Input),
}

/// an input of the model that comes from the recording, not the case
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// the executor's "cpu ..." line (x9cpu)
    Cpu,
}

impl std::fmt::Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Cpu => "cpu line",
        })
    }
}

/// how the executor leaves a case
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// it goes on to the next case
    Next,
    /// it died on the case's last printed line
    Crash,
    /// a call remains running and prevents any more output
    Stalled,
}

pub type Res<T> = Result<T, Fail>;

/// the value in slot `i` of a model's slots (bitmaps, resources, views, ...); an empty slot or
/// one past the end is `Fail::Empty`, the executor's answer to an op on an empty slot
pub fn filled<T>(slots: &[Option<T>], i: usize) -> Res<&T> {
    slots.get(i).and_then(Option::as_ref).ok_or(Fail::Empty)
}

/// [`filled`], to change
pub fn filled_mut<T>(slots: &mut [Option<T>], i: usize) -> Res<&mut T> {
    slots.get_mut(i).and_then(Option::as_mut).ok_or(Fail::Empty)
}

thread_local! {
    static ARCH: std::cell::Cell<u32> = const { std::cell::Cell::new(32) };
}

/// the executor the model answers for: 32 (x86) or 64 (x86-64); a few calls differ by it
/// (DirectDraw's system-memory pitches, Direct3D 7 only on x86). The default is 32.
pub fn set_arch(a: u32) {
    ARCH.with(|c| c.set(a));
}
pub fn arch() -> u32 {
    ARCH.with(|c| c.get())
}

/// what the model answers where only a fitted approximation of an open clause says what
/// Windows does
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fitted {
    /// unmodeled (Fail::Unmodeled of that clause): the default, so that every answer the model
    /// gives is one Windows gives
    Withheld,
    /// the approximation's answer, for fitting it against Windows' (KIKIZAKE_FITTED=1)
    Answered,
}

thread_local! {
    static FITTED: std::cell::Cell<Fitted> = const { std::cell::Cell::new(Fitted::Withheld) };
}

pub fn set_fitted(f: Fitted) {
    FITTED.with(|c| c.set(f));
}

/// an answer that comes from a fitted approximation of open clause `id`: Err(Unmodeled(id))
/// unless the approximations are Fitted::Answered
pub fn approx(id: crate::spec::OpenId) -> Res<()> {
    crate::spec::hit(id.into());
    match FITTED.with(|c| c.get()) {
        Fitted::Withheld => Err(Fail::Unmodeled(id)),
        Fitted::Answered => Ok(()),
    }
}

thread_local! {
    static CPU: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// the processor the executor ran on, as its "cpu ..." line says (x9cpu): an input to the model
/// like the executor's width, since D3DX picks its code by it; None where no answer says
pub fn set_cpu(line: Option<String>) {
    CPU.with(|c| *c.borrow_mut() = line);
}
pub fn cpu() -> Option<String> {
    CPU.with(|c| c.borrow().clone())
}

/// Conditions shared by every case in a particular reference recording.
pub struct ModelContext {
    pub arch: u32,
    pub cpu: Option<String>,
    pub fitted: Fitted,
}

impl ModelContext {
    pub fn recorded(arch: u32, stdout: &str) -> Self {
        Self { arch, cpu: stdout.lines().find(|l| l.starts_with("cpu ")).map(String::from), fitted: Fitted::Withheld }
    }

    pub fn evaluate<T>(&self, f: impl FnOnce() -> T) -> T {
        struct Restore(ModelContext);
        impl Drop for Restore {
            fn drop(&mut self) {
                set_arch(self.0.arch);
                set_cpu(self.0.cpu.take());
                set_fitted(self.0.fitted);
            }
        }
        let _restore = Restore(ModelContext { arch: arch(), cpu: cpu(), fitted: FITTED.with(|c| c.get()) });
        set_arch(self.arch);
        set_cpu(self.cpu.clone());
        set_fitted(self.fitted);
        f()
    }
}

/// one case's lines, or why the model has none
pub fn run_case(case: &Case) -> Res<Vec<String>> {
    run_case_ended(case).0
}

/// one case's lines, or why the model has none, and whether the executor lives on
pub fn run_case_ended(case: &Case) -> (Res<Vec<String>>, Ended) {
    run_case_with_gl(case, opengl::Gl::default())
}

fn run_case_with_gl(case: &Case, gl: opengl::Gl) -> (Res<Vec<String>>, Ended) {
    let (r, e) = run_ops(case, gl);
    if let Err(Fail::Unmodeled(id)) = &r {
        crate::spec::hit((*id).into());
    }
    (r, e)
}

/// a model of one API: Ok(true) when it ran the line, Ok(false) when the line is not its own
pub trait Api {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool>;
    /// the case's end (the executor's reset releasing what it made): Fail::Crash when that kills it
    fn end(&mut self) -> Res<()> {
        Ok(())
    }
}

impl Api for gdi::Gdi {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        gdi::Gdi::op(self, op, out)
    }
}
impl Api for d3d9::D3d9 {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        d3d9::D3d9::op(self, op, out)
    }
}
impl Api for d3d11::D3d11 {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        d3d11::D3d11::op(self, op, out)
    }
}
impl Api for d3dres::D3dres {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        d3dres::D3dres::op(self, op, out)
    }
}
struct Wic;
impl Api for Wic {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        wic::op(op, out)
    }
}
impl Api for d3d12::D3d12 {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        d3d12::D3d12::op(self, op, out)
    }
}
impl Api for wicimage::WicImage {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        wicimage::WicImage::op(self, op, out)
    }
}
impl Api for wicapi::WicApi {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        wicapi::WicApi::op(self, op, out)
    }
}
impl Api for opengl::Gl {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        opengl::Gl::op(self, op, out)
    }
    fn end(&mut self) -> Res<()> {
        self.release()
    }
}
impl Api for ddraw::Ddraw {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        ddraw::Ddraw::op(self, op, out)
    }
}

impl Api for d3d7::D3d7 {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        d3d7::D3d7::op(self, op, out)
    }
    fn end(&mut self) -> Res<()> {
        self.release()
    }
}

impl Api for gdiplus::Gdiplus {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        gdiplus::Gdiplus::op(self, op, out)
    }
}
impl Api for dwrite::Dwrite {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        dwrite::Dwrite::op(self, op, out)
    }
}

impl Api for d2d::D2d {
    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        d2d::D2d::op(self, op, out)
    }
}

// A deferred slot is used only for pure default constructors whose API
// uses the default no-op end(). Other models keep their eager lifecycle.
enum ApiSlot {
    Pending(fn() -> Box<dyn Api>),
    Ready(Box<dyn Api>),
}

impl ApiSlot {
    fn ready<T: Api + 'static>(api: T) -> Self {
        Self::Ready(Box::new(api))
    }

    fn pending<T: Api + Default + 'static>() -> Self {
        Self::Pending(|| Box::new(T::default()))
    }

    fn op(&mut self, op: &crate::case::Op, out: &mut Vec<String>) -> Res<bool> {
        match self {
            Self::Ready(api) => api.op(op, out),
            Self::Pending(make) => {
                let mut api = make();
                let result = api.op(op, out);
                *self = Self::Ready(api);
                result
            }
        }
    }

    fn end(&mut self) -> Res<()> {
        match self {
            Self::Ready(api) => api.end(),
            Self::Pending(_) => Ok(()),
        }
    }
}

/// every API's model, fresh for a case, in the order a line is offered to them (one line each)
fn apis(gl: opengl::Gl) -> [ApiSlot; 20] {
    [
        ApiSlot::ready(gdi::Gdi::new()),
        ApiSlot::pending::<d3d9::D3d9>(),
        ApiSlot::pending::<d3dres::D3dres>(),
        ApiSlot::ready(Wic),
        ApiSlot::pending::<ddraw::Ddraw>(),
        ApiSlot::ready(dcomp::Dcomp),
        ApiSlot::pending::<dsound::Dsound>(),
        // XAudio2 constructs a RandomState; preserve its initialization.
        ApiSlot::ready(xaudio2::Xaudio2::default()),
        // These models have their own end() and are always present.
        ApiSlot::ready(d3d7::D3d7::default()),
        ApiSlot::pending::<gdiplus::Gdiplus>(),
        ApiSlot::pending::<dwrite::Dwrite>(),
        ApiSlot::pending::<d3d12::D3d12>(),
        ApiSlot::ready(d3d12root::D3d12root),
        ApiSlot::pending::<d2d::D2d>(),
        ApiSlot::pending::<wicimage::WicImage>(),
        ApiSlot::ready(wicapi::WicApi),
        ApiSlot::ready(d3dx9::D3dx9),
        ApiSlot::ready(gl),
        ApiSlot::ready(ntstr::Ntstr),
        ApiSlot::ready(ntcase::Ntcase),
    ]
}

fn run_ops(case: &Case, gl: opengl::Gl) -> (Res<Vec<String>>, Ended) {
    run_ops_with(case, apis(gl))
}

fn run_ops_with(case: &Case, mut apis: [ApiSlot; 20]) -> (Res<Vec<String>>, Ended) {
    let mut out = Vec::new();
    // (the executor's output reaches the file at its flushes, so a crash loses what came after
    // the last: at a case's start, before each Direct3D 10/11 resource ("tex", runner/
    // d3dres.c op_tex))
    let mut flushed = 0;
    'line: for op in &case.ops {
        if op.tok.first().is_some_and(|t| t == "tex") {
            flushed = out.len();
        }
        // (and after each Direct3D 7 dump, runner/d3d7.c op_d3dlock)
        let dump = op.tok.first().is_some_and(|t| t == "d3ddump" || t == "d3dzdump");
        for a in apis.iter_mut() {
            match a.op(op, &mut out) {
                Ok(true) => {
                    if dump {
                        flushed = out.len();
                    }
                    continue 'line;
                }
                Ok(false) => {}
                Err(Fail::Empty) => {
                    out.push(format!("bad line {}", op.line));
                    continue 'line;
                }
                Err(stop @ (Fail::Crash | Fail::Stalled)) => {
                    out.truncate(flushed);
                    let ended = if stop == Fail::Crash { Ended::Crash } else { Ended::Stalled };
                    return (Ok(out), ended);
                }
                Err(e @ (Fail::Bad | Fail::Unmodeled(_) | Fail::NoInput(_))) => return (Err(e), Ended::Next),
            }
        }
        return (Err(Fail::Bad), Ended::Next);
    }
    for a in apis.iter_mut() {
        match a.end() {
            Ok(()) => {}
            Err(stop @ (Fail::Crash | Fail::Stalled)) => {
                out.truncate(flushed);
                let ended = if stop == Fail::Crash { Ended::Crash } else { Ended::Stalled };
                return (Ok(out), ended);
            }
            Err(e) => return (Err(e), Ended::Next),
        }
    }
    (Ok(out), Ended::Next)
}

#[cfg(test)]
#[test]
fn deferred_api_slots_keep_eager_dispatch_and_end_results() {
    let input = "case empty
end
case gdi
dib 0 2 1 8
poke 0 0 0 0a
dump 0
end
case mixed
dib 0 2 1 8
poke 0 0 0 0a
device8 swvp
d9target 2 2 21
d9clear 1 0xff800a00 0 0
d9rt
x9fvfsize 2
dump 0
end
case empty_slot
dump 1
dib 0 2 1 8
dump 0
end
case unknown
not_a_known_operation
end
case early_error
dib 0 2 1 8
x9fvfsize invalid
dump 0
end
case no_input
x9cpu
end
case early_bad_with_gl
glctx 32 choose 0x38 0 32 0 0 32 8
gl glNewList 0xffffffff 0x1300
gl glEndList
not_a_known_operation
end
case implicit_gl_end
glctx 32 choose 0x38 0 32 0 0 32 8
wglx fontbmp a 32 1 0xffffffff
glr glIsList b i 0xffffffff
end
case early_gl_release
glctx 32 choose 0x38 0 32 0 0 32 8
gl glNewList 0xffffffff 0x1300
gl glEndList
glctx 32 choose 0x38 0 32 0 0 32 8
end
";
    let cases = crate::case::checked_cases(input).unwrap();
    for arch in [32, 64] {
        ModelContext::recorded(arch, "").evaluate(|| {
            for case in &cases {
                crate::spec::take();
                let mut eager = apis(opengl::Gl::default());
                for slot in &mut eager {
                    if let ApiSlot::Pending(make) = slot {
                        *slot = ApiSlot::Ready(make());
                    }
                }
                let expected = run_ops_with(case, eager);
                let hits = crate::spec::take();
                match case.name.as_str() {
                    "unknown" | "early_error" | "early_bad_with_gl" => assert_eq!(expected.0, Err(Fail::Bad)),
                    "no_input" => assert_eq!(expected.0, Err(Fail::NoInput(Input::Cpu))),
                    "implicit_gl_end" | "early_gl_release" => assert_eq!(expected.1, Ended::Crash),
                    _ => assert_eq!(expected.1, Ended::Next),
                }
                let actual = run_ops(case, opengl::Gl::default());
                assert_eq!(actual, expected, "{} {arch}", case.name);
                assert_eq!(crate::spec::take(), hits, "{} {arch}", case.name);
            }
        });
    }
}

/// Evaluate in executor order, including the case that crashes or stalls.
pub fn evaluate_cases(cases: &[Case]) -> impl Iterator<Item = (&Case, Res<Vec<String>>, Ended)> {
    let output = std::rc::Rc::default();
    let mut stopped = false;
    cases.iter().map_while(move |case| {
        if stopped { return None; }
        let (result, ended) = run_case_with_gl(case, opengl::Gl { ctx: None, output: std::rc::Rc::clone(&output) });
        stopped = ended != Ended::Next;
        Some((case, result, ended))
    })
}

/// the whole output for a case file of `suite`
pub fn run(suite: &str, cases: &[Case]) -> String {
    run_report(suite, cases).0
}

/// Serialized output and the names of cases rejected as malformed.
pub fn run_report(suite: &str, cases: &[Case]) -> (String, Vec<String>) {
    let mut report = format!("kikizake {suite}\n");
    let invalid = report_into(cases, |part| report.push_str(part));
    (report, invalid)
}

/// Names of cases rejected as malformed by the same report evaluation, without
/// retaining the serialized output.
pub fn invalid_report_cases(cases: &[Case]) -> Vec<String> {
    report_into(cases, |_| {})
}

fn report_into(cases: &[Case], mut output: impl FnMut(&str)) -> Vec<String> {
    let mut invalid = Vec::new();
    for (c, r, ended) in evaluate_cases(cases) {
        output(&format!("case {}\n", c.name));
        match r {
            Ok(lines) => lines.iter().for_each(|l| {
                output(l);
                output("\n")
            }),
            Err(Fail::Bad | Fail::Empty) => {
                invalid.push(c.name.clone());
                output("invalid case\n");
            }
            Err(Fail::Unmodeled(why)) => output(&format!("unmodeled {why}\n")),
            Err(Fail::NoInput(what)) => output(&format!("unmodeled input {what}\n")),
            Err(Fail::Crash | Fail::Stalled) => unreachable!("run_ops answers an interrupted case as its printed lines"),
        }
        match ended {
            Ended::Next => {}
            // (the executor's output ends there, without "done")
            Ended::Crash | Ended::Stalled => return invalid,
        }
    }
    output("done\n");
    invalid
}
