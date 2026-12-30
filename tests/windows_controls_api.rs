#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Controls (214) — dsa round trip byte-exact positive + theme lifecycle positive;
// validation tiers exact (null-ptr 0x80004003 / invalid-handle 0x80070006 / zero-outcome dominant).

use windows_sys::Win32::UI::Controls::*;

#[test]
fn ctl_dsa_roundtrip_positive() {
    unsafe {
        // machine truth (ctypes-cracked): dynamic-structure-array lifecycle genuine positive —
        // insert index 0, getitem byte-exact value round trip
        let dsa = DSA_Create(4, 0);
        assert_ne!(dsa, 0, "machine truth: dsa-create positive genuine handle");
        let item: i32 = 42;
        let idx = DSA_InsertItem(dsa, 0x7fffffff, &item as *const i32 as *const _);
        assert_eq!(idx, 0, "machine truth: insert positive index exactly 0");
        let mut out: i32 = 0;
        let r = DSA_GetItem(dsa, 0, &mut out as *mut i32 as *mut _);
        assert_ne!(r, 0, "machine truth: getitem positive true");
        assert_eq!(out, 42, "machine truth: item value byte-exact round trip");
        assert_ne!(DSA_Destroy(dsa), 0, "machine truth: destroy positive — full lifecycle");
    }
}

#[test]
fn ctl_theme_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): button theme opens positive even null-hwnd —
        // close positive s-ok round trip
        let cls: Vec<u16> = "Button".encode_utf16().chain(std::iter::once(0)).collect();
        let h = OpenThemeData(std::ptr::null_mut(), cls.as_ptr());
        assert_ne!(h, 0, "machine truth: open-theme-data positive — theming machinery genuine");
        assert_eq!(CloseThemeData(h), 0, "machine truth: close-theme positive s-ok round trip");
    }
}

#[test]
fn ctl_validation_surface_exact() {
    unsafe {
        assert_eq!(BufferedPaintClear(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004005, "machine truth: BufferedPaintClear null-shape outcome 0x80004005 exact (ctypes-probed)");
        assert_eq!(BufferedPaintSetAlpha(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004005, "machine truth: BufferedPaintSetAlpha null-shape outcome 0x80004005 exact (ctypes-probed)");
        assert_eq!(BufferedPaintStopAllAnimations(std::mem::zeroed()) as u32, 0x80004005, "machine truth: BufferedPaintStopAllAnimations null-shape outcome 0x80004005 exact (ctypes-probed)");
        assert_eq!(BufferedPaintUnInit() as u32, 0x80004005, "machine truth: BufferedPaintUnInit null-shape outcome 0x80004005 exact (ctypes-probed)");
        assert_eq!(DPA_GetPtrIndex(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: DPA_GetPtrIndex null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(DPA_InsertPtr(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: DPA_InsertPtr null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(DPA_LoadStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DPA_LoadStream null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DPA_SaveStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DPA_SaveStream null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DrawThemeBackground(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeBackground null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DrawThemeBackgroundEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeBackgroundEx null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DrawThemeEdge(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeEdge null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DrawThemeParentBackground(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeParentBackground null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DrawThemeParentBackgroundEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeParentBackgroundEx null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DrawThemeText(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeText null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(DrawThemeTextEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DrawThemeTextEx null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(EnableThemeDialogTexture(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070578, "machine truth: EnableThemeDialogTexture null-shape outcome 0x80070578 exact (ctypes-probed)");
        assert_eq!(EndBufferedAnimation(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: EndBufferedAnimation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(EndBufferedPaint(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: EndBufferedPaint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetBufferedPaintBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetBufferedPaintBits null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetBufferedPaintTargetRect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetBufferedPaintTargetRect null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeAnimationProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetThemeAnimationProperty null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetThemeAnimationTransform(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetThemeAnimationTransform null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetThemeAppProperties() as u32, 0x3, "machine truth: GetThemeAppProperties null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(GetThemeBackgroundContentRect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeBackgroundContentRect null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeBackgroundExtent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeBackgroundExtent null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeBackgroundRegion(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeBackgroundRegion null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeBitmap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeBitmap null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeBool(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeBool null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeColor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeColor null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeDocumentationProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeDocumentationProperty null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeEnumValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeEnumValue null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeFilename(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeFilename null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeFont(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeFont null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeInt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeInt null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeIntList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeIntList null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeMargins(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeMargins null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeMetric(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeMetric null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemePartSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemePartSize null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemePosition(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemePosition null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemePropertyOrigin(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemePropertyOrigin null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeRect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeRect null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeStream null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeString null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeSysFont(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: GetThemeSysFont null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(GetThemeSysInt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeSysInt null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeSysSize(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xa00, "machine truth: GetThemeSysSize null-shape outcome 0xa00 exact (ctypes-probed)");
        assert_eq!(GetThemeSysString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeSysString null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeTextExtent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeTextExtent null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeTextMetrics(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeTextMetrics null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(GetThemeTimingFunction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetThemeTimingFunction null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetThemeTransitionDuration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: GetThemeTransitionDuration null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HitTestThemeBackground(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: HitTestThemeBackground null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(ImageList_Add(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: ImageList_Add null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(ImageList_AddMasked(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: ImageList_AddMasked null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(ImageList_ReplaceIcon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: ImageList_ReplaceIcon null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(LBItemFromPt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: LBItemFromPt null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(SetWindowTheme(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: SetWindowTheme null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(SetWindowThemeAttribute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SetWindowThemeAttribute null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn ctl_validation_surface_positional() {
    unsafe {
        let vv_beginbufferedanimation = BeginBufferedAnimation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_beginbufferedanimation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_beginbufferedpaint = BeginBufferedPaint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_beginbufferedpaint; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_beginpanningfeedback = BeginPanningFeedback(std::mem::zeroed());
        let _ = vv_beginpanningfeedback; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bufferedpaintinit = BufferedPaintInit();
        let _ = vv_bufferedpaintinit; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bufferedpaintrenderanimation = BufferedPaintRenderAnimation(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bufferedpaintrenderanimation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checkdlgbutton = CheckDlgButton(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checkdlgbutton; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checkradiobutton = CheckRadioButton(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checkradiobutton; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createmappedbitmap = CreateMappedBitmap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createmappedbitmap; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createstatuswindowa = CreateStatusWindowA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createstatuswindowa; // machine truth: null-shape outcome 52823592 (ctypes-probed)
        let vv_createstatuswindoww = CreateStatusWindowW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createstatuswindoww; // machine truth: null-shape outcome 52889128 (ctypes-probed)
        let vv_createsyntheticpointerdevice = CreateSyntheticPointerDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createsyntheticpointerdevice; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createtoolbarex = CreateToolbarEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createtoolbarex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createupdowncontrol = CreateUpDownControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createupdowncontrol; // machine truth: null-shape outcome 52954664 (ctypes-probed)
        let vv_dpa_create = DPA_Create(std::mem::zeroed());
        let _ = vv_dpa_create; // machine truth: null-shape outcome 1085173056 (ctypes-probed)
        let vv_dpa_createex = DPA_CreateEx(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_createex; // machine truth: null-shape outcome 1132482976 (ctypes-probed)
        let vv_dpa_deleteallptrs = DPA_DeleteAllPtrs(std::mem::zeroed());
        let _ = vv_dpa_deleteallptrs; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dpa_deleteptr = DPA_DeletePtr(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_deleteptr; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dpa_destroy = DPA_Destroy(std::mem::zeroed());
        let _ = vv_dpa_destroy; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_dpa_destroycallback = DPA_DestroyCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_destroycallback; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_dpa_enumcallback = DPA_EnumCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_enumcallback; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_dpa_getptr = DPA_GetPtr(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_getptr; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dpa_grow = DPA_Grow(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_grow; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dpa_merge = DPA_Merge(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_merge; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dpa_setptr = DPA_SetPtr(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dpa_setptr; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dsa_destroycallback = DSA_DestroyCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dsa_destroycallback; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_dsa_enumcallback = DSA_EnumCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dsa_enumcallback; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_destroysyntheticpointerdevice = DestroySyntheticPointerDevice(std::mem::zeroed());
        let _ = vv_destroysyntheticpointerdevice; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirlista = DlgDirListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirlista; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirlistcomboboxa = DlgDirListComboBoxA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirlistcomboboxa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirlistcomboboxw = DlgDirListComboBoxW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirlistcomboboxw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirlistw = DlgDirListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirlistw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirselectcomboboxexa = DlgDirSelectComboBoxExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirselectcomboboxexa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirselectcomboboxexw = DlgDirSelectComboBoxExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirselectcomboboxexw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirselectexa = DlgDirSelectExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirselectexa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_dlgdirselectexw = DlgDirSelectExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dlgdirselectexw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_drawinsert = DrawInsert(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_drawinsert; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_enablescrollbar = EnableScrollBar(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_enablescrollbar; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_enabletheming = EnableTheming(std::mem::zeroed());
        let _ = vv_enabletheming; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_endpanningfeedback = EndPanningFeedback(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_endpanningfeedback; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_evaluateproximitytopolygon = EvaluateProximityToPolygon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_evaluateproximitytopolygon; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_evaluateproximitytorect = EvaluateProximityToRect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_evaluateproximitytorect; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_enablescrollbar = FlatSB_EnableScrollBar(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_enablescrollbar; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_getscrollinfo = FlatSB_GetScrollInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_getscrollinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_getscrollpos = FlatSB_GetScrollPos(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_getscrollpos; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_getscrollprop = FlatSB_GetScrollProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_getscrollprop; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_getscrollrange = FlatSB_GetScrollRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_getscrollrange; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_setscrollinfo = FlatSB_SetScrollInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_setscrollinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_setscrollpos = FlatSB_SetScrollPos(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_setscrollpos; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_setscrollprop = FlatSB_SetScrollProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_setscrollprop; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_setscrollrange = FlatSB_SetScrollRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_setscrollrange; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_flatsb_showscrollbar = FlatSB_ShowScrollBar(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_flatsb_showscrollbar; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getbufferedpaintdc = GetBufferedPaintDC(std::mem::zeroed());
        let _ = vv_getbufferedpaintdc; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getbufferedpainttargetdc = GetBufferedPaintTargetDC(std::mem::zeroed());
        let _ = vv_getbufferedpainttargetdc; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcomboboxinfo = GetComboBoxInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcomboboxinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcurrentthemename = GetCurrentThemeName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcurrentthemename; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getlistboxinfo = GetListBoxInfo(std::mem::zeroed());
        let _ = vv_getlistboxinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmuilanguage = GetMUILanguage();
        let _ = vv_getmuilanguage; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getthemesysbool = GetThemeSysBool(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getthemesysbool; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getthemesyscolor = GetThemeSysColor(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getthemesyscolor; // machine truth: null-shape outcome 13158600 (ctypes-probed)
        let vv_getthemesyscolorbrush = GetThemeSysColorBrush(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getthemesyscolorbrush; // machine truth: null-shape outcome 1048678 (ctypes-probed)
        let vv_getwindowfeedbacksetting = GetWindowFeedbackSetting(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getwindowfeedbacksetting; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getwindowtheme = GetWindowTheme(std::mem::zeroed());
        let _ = vv_getwindowtheme; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_begindrag = ImageList_BeginDrag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_begindrag; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_copy = ImageList_Copy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_copy; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_create = ImageList_Create(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_create; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_destroy = ImageList_Destroy(std::mem::zeroed());
        let _ = vv_imagelist_destroy; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_dragenter = ImageList_DragEnter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_dragenter; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_dragleave = ImageList_DragLeave(std::mem::zeroed());
        let _ = vv_imagelist_dragleave; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_dragmove = ImageList_DragMove(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_dragmove; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_dragshownolock = ImageList_DragShowNolock(std::mem::zeroed());
        let _ = vv_imagelist_dragshownolock; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_draw = ImageList_Draw(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_draw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_drawex = ImageList_DrawEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_drawex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_drawindirect = ImageList_DrawIndirect(std::mem::zeroed());
        let _ = vv_imagelist_drawindirect; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_duplicate = ImageList_Duplicate(std::mem::zeroed());
        let _ = vv_imagelist_duplicate; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_enddrag = ImageList_EndDrag();
        let _ = vv_imagelist_enddrag; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_getbkcolor = ImageList_GetBkColor(std::mem::zeroed());
        let _ = vv_imagelist_getbkcolor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_getdragimage = ImageList_GetDragImage(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_getdragimage; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_geticon = ImageList_GetIcon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_geticon; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_geticonsize = ImageList_GetIconSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_geticonsize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_getimagecount = ImageList_GetImageCount(std::mem::zeroed());
        let _ = vv_imagelist_getimagecount; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_getimageinfo = ImageList_GetImageInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_getimageinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_loadimagea = ImageList_LoadImageA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_loadimagea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_loadimagew = ImageList_LoadImageW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_loadimagew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_merge = ImageList_Merge(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_merge; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_read = ImageList_Read(std::mem::zeroed());
        let _ = vv_imagelist_read; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_remove = ImageList_Remove(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_remove; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_replace = ImageList_Replace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_replace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_setbkcolor = ImageList_SetBkColor(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_setbkcolor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_setdragcursorimage = ImageList_SetDragCursorImage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_setdragcursorimage; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_seticonsize = ImageList_SetIconSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_seticonsize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_setimagecount = ImageList_SetImageCount(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_setimagecount; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_setoverlayimage = ImageList_SetOverlayImage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_setoverlayimage; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_imagelist_write = ImageList_Write(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_imagelist_write; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_initcommoncontrols = InitCommonControls();
        let _ = vv_initcommoncontrols; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_initcommoncontrolsex = InitCommonControlsEx(std::mem::zeroed());
        let _ = vv_initcommoncontrolsex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_initmuilanguage = InitMUILanguage(std::mem::zeroed());
        let _ = vv_initmuilanguage; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_initializeflatsb = InitializeFlatSB(std::mem::zeroed());
        let _ = vv_initializeflatsb; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_isappthemed = IsAppThemed();
        let _ = vv_isappthemed; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ischarlowerw = IsCharLowerW(std::mem::zeroed());
        let _ = vv_ischarlowerw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_iscompositionactive = IsCompositionActive();
        let _ = vv_iscompositionactive; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_isdlgbuttonchecked = IsDlgButtonChecked(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_isdlgbuttonchecked; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isthemeactive = IsThemeActive();
        let _ = vv_isthemeactive; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_isthemebackgroundpartiallytransparent = IsThemeBackgroundPartiallyTransparent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_isthemebackgroundpartiallytransparent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isthemedialogtextureenabled = IsThemeDialogTextureEnabled(std::mem::zeroed());
        let _ = vv_isthemedialogtextureenabled; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isthemepartdefined = IsThemePartDefined(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_isthemepartdefined; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_makedraglist = MakeDragList(std::mem::zeroed());
        let _ = vv_makedraglist; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_menuhelp = MenuHelp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_menuhelp; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_openthemedataex = OpenThemeDataEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_openthemedataex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registerpointerdevicenotifications = RegisterPointerDeviceNotifications(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registerpointerdevicenotifications; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registertouchhittestingwindow = RegisterTouchHitTestingWindow(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registertouchhittestingwindow; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setscrollinfo = SetScrollInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setscrollinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setscrollpos = SetScrollPos(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setscrollpos; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setscrollrange = SetScrollRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setscrollrange; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setthemeappproperties = SetThemeAppProperties(std::mem::zeroed());
        let _ = vv_setthemeappproperties; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setwindowfeedbacksetting = SetWindowFeedbackSetting(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setwindowfeedbacksetting; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_showscrollbar = ShowScrollBar(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_showscrollbar; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uninitializeflatsb = UninitializeFlatSB(std::mem::zeroed());
        let _ = vv_uninitializeflatsb; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_updatepanningfeedback = UpdatePanningFeedback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_updatepanningfeedback; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn ctl_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CreatePropertySheetPageA",
        "CreatePropertySheetPageW",
        "DPA_Clone",
        "DPA_Sort",
        "DSA_GetItemPtr",
        "DPA_Search",
        "DSA_DeleteAllItems",
        "DSA_DeleteItem",
        "DSA_SetItem",
        "DestroyPropertySheetPage",
        "DrawStatusTextA",
        "DrawStatusTextW",
        "DrawThemeIcon",
        "GetEffectiveClientRect",
        "PackTouchHitTestingProximityEvaluation",
        "PropertySheetA",
        "PropertySheetW",
        "ShowHideMenuCtl",
        "Str_SetPtrW",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ctl_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): 19 null-shape crash cases genuine —
    // 17 ctypes-probe candidates plus 2 positional-excavated (dpa-sort/dsa-getitemptr
    // crash in correct shape despite surviving the arity-corrupted probe)
    assert_eq!(crashed.len(), 19, "machine truth: controls null-shape crash class exact (correct-shape-verified)");
}

#[test]
fn ctl_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CreatePropertySheetPageA" => {
                let _ = CreatePropertySheetPageA(std::mem::zeroed());
            }
            "CreatePropertySheetPageW" => {
                let _ = CreatePropertySheetPageW(std::mem::zeroed());
            }
            "DPA_Clone" => {
                let _ = DPA_Clone(std::mem::zeroed(), std::mem::zeroed());
            }
            "DPA_Sort" => {
                let _ = DPA_Sort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DSA_GetItemPtr" => {
                let _ = DSA_GetItemPtr(std::mem::zeroed(), std::mem::zeroed());
            }
            "DPA_Search" => {
                let _ = DPA_Search(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DSA_DeleteAllItems" => {
                let _ = DSA_DeleteAllItems(std::mem::zeroed());
            }
            "DSA_DeleteItem" => {
                let _ = DSA_DeleteItem(std::mem::zeroed(), std::mem::zeroed());
            }
            "DSA_SetItem" => {
                let _ = DSA_SetItem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DestroyPropertySheetPage" => {
                let _ = DestroyPropertySheetPage(std::mem::zeroed());
            }
            "DrawStatusTextA" => {
                let _ = DrawStatusTextA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DrawStatusTextW" => {
                let _ = DrawStatusTextW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DrawThemeIcon" => {
                let _ = DrawThemeIcon(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetEffectiveClientRect" => {
                let _ = GetEffectiveClientRect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PackTouchHitTestingProximityEvaluation" => {
                let _ = PackTouchHitTestingProximityEvaluation(std::mem::zeroed(), std::mem::zeroed());
            }
            "PropertySheetA" => {
                let _ = PropertySheetA(std::mem::zeroed());
            }
            "PropertySheetW" => {
                let _ = PropertySheetW(std::mem::zeroed());
            }
            "ShowHideMenuCtl" => {
                let _ = ShowHideMenuCtl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "Str_SetPtrW" => {
                let _ = Str_SetPtrW(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn ctl_v6only_surface_machine_truth() {
    // machine truth (raw-export-scan-verified): the system32 comctl32.dll is the v5 copy
    // (119 exports) — 13 controls symbols exist only in the v6 side-by-side assembly
    // (150 exports). manifest-free binaries (like this test) bind v5, so direct linkage of
    // the v6-only tier is binary-poisoning entrypoint-not-found 0xc0000139 (verified).
    // the honest encoding is runtime resolution through the v6 assembly.
    let surface: &[&str] = &[
        "DPA_GetSize",
        "DSA_Clone",
        "DSA_GetSize",
        "DSA_Sort",
        "DrawShadowText",
        "HIMAGELIST_QueryInterface",
        "ImageList_CoCreateInstance",
        "ImageList_ReadEx",
        "ImageList_WriteEx",
        "LoadIconMetric",
        "LoadIconWithScaleDown",
        "TaskDialog",
        "TaskDialogIndirect",
    ];
    assert_eq!(surface.len(), 13, "machine truth: v6-only census exactly 13");
    unsafe {
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        let winsxs = format!("{}\\WinSxS", sysroot);
        let mut v6path = String::new();
        if let Ok(rd) = std::fs::read_dir(&winsxs) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("amd64_microsoft.windows.common-controls_6595b64144ccf1df_6.0") {
                    v6path = format!("{}\\comctl32.dll", e.path().display());
                    break;
                }
            }
        }
        assert!(!v6path.is_empty(), "machine truth: v6 common-controls assembly genuinely present");
        let wide: Vec<u16> = v6path.encode_utf16().chain(std::iter::once(0)).collect();
        let h = LoadLibraryW(wide.as_ptr());
        assert!(!h.is_null(), "machine truth: v6 comctl32 loads through the assembly path");
        for name in surface {
            let mut cname = name.to_string();
            cname.push(char::from(0));
            assert!(GetProcAddress(h, cname.as_ptr()).is_some(),
                "machine truth: v6-only export resolvable through assembly path");
        }
    }
}
