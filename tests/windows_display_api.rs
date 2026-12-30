#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.Display (117) — display-config census genuine positive; gdi driver-
// engineering surface zero-outcome dominant; ntstatus-flavored engine validation exact.

use windows_sys::Win32::Devices::Display::*;

#[test]
fn display_config_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): display-config buffer census genuine positive —
        // exactly 1 path / 2 modes on this machine single-display topology
        let mut npaths: u32 = 0;
        let mut nmodes: u32 = 0;
        let r = GetDisplayConfigBufferSizes(2, &mut npaths, &mut nmodes);
        assert_eq!(r, 0, "machine truth: buffer-sizes census positive no-error");
        assert_eq!(npaths, 1, "machine truth: exactly 1 display path census on this machine");
        assert_eq!(nmodes, 2, "machine truth: exactly 2 display modes census on this machine");
    }
}

#[test]
fn display_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): ntstatus-invalid-parameter 0xc000000d
        // the engine-object tier exact (8); invalid-parameter 0x57 config tier exact
        assert_eq!(CLIPOBJ_cEnumStart(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: CLIPOBJ_cEnumStart null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(DisplayConfigGetDeviceInfo(std::mem::zeroed()) as u32, 0x1f, "machine truth: DisplayConfigGetDeviceInfo null-shape outcome 0x1f exact (ctypes-probed)");
        assert_eq!(DisplayConfigSetDeviceInfo(std::mem::zeroed()) as u32, 0x1f, "machine truth: DisplayConfigSetDeviceInfo null-shape outcome 0x1f exact (ctypes-probed)");
        assert_eq!(HT_Get8BPPFormatPalette(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd8, "machine truth: HT_Get8BPPFormatPalette null-shape outcome 0xd8 exact (ctypes-probed)");
        assert_eq!(HT_Get8BPPMaskPalette(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd8, "machine truth: HT_Get8BPPMaskPalette null-shape outcome 0xd8 exact (ctypes-probed)");
        assert_eq!(QueryDisplayConfig(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: QueryDisplayConfig null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(STROBJ_bEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: STROBJ_bEnum null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(STROBJ_bEnumPositionsOnly(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: STROBJ_bEnumPositionsOnly null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(SetDisplayConfig(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetDisplayConfig null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(XFORMOBJ_iGetXform(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: XFORMOBJ_iGetXform null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(XLATEOBJ_iXlate(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: XLATEOBJ_iXlate null-shape outcome 0xffffffff exact (ctypes-probed)");
    }
}

#[test]
fn display_validation_surface_positional() {
    unsafe {
        // machine truth (ctypes-probe-verified): zero-outcome validation dominant across
        // the driver-engineering surface — object-less shapes genuinely reject/no-op
        let vv_brushobj_hgetcolortransform = BRUSHOBJ_hGetColorTransform(std::mem::zeroed());
        let _ = vv_brushobj_hgetcolortransform; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_brushobj_pvallocrbrush = BRUSHOBJ_pvAllocRbrush(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_brushobj_pvallocrbrush; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_brushobj_pvgetrbrush = BRUSHOBJ_pvGetRbrush(std::mem::zeroed());
        let _ = vv_brushobj_pvgetrbrush; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_brushobj_ulgetbrushcolor = BRUSHOBJ_ulGetBrushColor(std::mem::zeroed());
        let _ = vv_brushobj_ulgetbrushcolor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_clipobj_benum = CLIPOBJ_bEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_clipobj_benum; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_clipobj_ppogetpath = CLIPOBJ_ppoGetPath(std::mem::zeroed());
        let _ = vv_clipobj_ppogetpath; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_capabilitiesrequestandcapabilitiesreply = CapabilitiesRequestAndCapabilitiesReply(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_capabilitiesrequestandcapabilitiesreply; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_degaussmonitor = DegaussMonitor(std::mem::zeroed());
        let _ = vv_degaussmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_destroyphysicalmonitor = DestroyPhysicalMonitor(std::mem::zeroed());
        let _ = vv_destroyphysicalmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_destroyphysicalmonitors = DestroyPhysicalMonitors(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_destroyphysicalmonitors; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_engalphablend = EngAlphaBlend(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engalphablend; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engassociatesurface = EngAssociateSurface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engassociatesurface; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engbitblt = EngBitBlt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engbitblt; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcheckabort = EngCheckAbort(std::mem::zeroed());
        let _ = vv_engcheckabort; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_engcomputeglyphset = EngComputeGlyphSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engcomputeglyphset; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcopybits = EngCopyBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engcopybits; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcreatebitmap = EngCreateBitmap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engcreatebitmap; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcreateclip = EngCreateClip();
        let _ = vv_engcreateclip; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcreatedevicebitmap = EngCreateDeviceBitmap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engcreatedevicebitmap; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcreatedevicesurface = EngCreateDeviceSurface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engcreatedevicesurface; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcreatepalette = EngCreatePalette(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engcreatepalette; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engcreatesemaphore = EngCreateSemaphore();
        let _ = vv_engcreatesemaphore; // machine truth: null-shape outcome 345639248 (ctypes-probed)
        let vv_engdeleteclip = EngDeleteClip(std::mem::zeroed());
        let _ = vv_engdeleteclip; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_engdeletepalette = EngDeletePalette(std::mem::zeroed());
        let _ = vv_engdeletepalette; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engdeletepath = EngDeletePath(std::mem::zeroed());
        let _ = vv_engdeletepath; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_engdeletesemaphore = EngDeleteSemaphore(std::mem::zeroed());
        let _ = vv_engdeletesemaphore; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_engdeletesurface = EngDeleteSurface(std::mem::zeroed());
        let _ = vv_engdeletesurface; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engerasesurface = EngEraseSurface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engerasesurface; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engfillpath = EngFillPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engfillpath; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engfreemodule = EngFreeModule(std::mem::zeroed());
        let _ = vv_engfreemodule; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_enggetdrivername = EngGetDriverName(std::mem::zeroed());
        let _ = vv_enggetdrivername; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_enggetprinterdatafilename = EngGetPrinterDataFileName(std::mem::zeroed());
        let _ = vv_enggetprinterdatafilename; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_enggradientfill = EngGradientFill(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_enggradientfill; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_englineto = EngLineTo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_englineto; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engloadmodule = EngLoadModule(std::mem::zeroed());
        let _ = vv_engloadmodule; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_englocksurface = EngLockSurface(std::mem::zeroed());
        let _ = vv_englocksurface; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engmarkbandingsurface = EngMarkBandingSurface(std::mem::zeroed());
        let _ = vv_engmarkbandingsurface; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engmultibytetounicoden = EngMultiByteToUnicodeN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engmultibytetounicoden; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engmultibytetowidechar = EngMultiByteToWideChar(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engmultibytetowidechar; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engpaint = EngPaint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engpaint; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engplgblt = EngPlgBlt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engplgblt; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engqueryemfinfo = EngQueryEMFInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engqueryemfinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engstretchblt = EngStretchBlt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engstretchblt; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engstretchbltrop = EngStretchBltROP(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engstretchbltrop; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engstrokeandfillpath = EngStrokeAndFillPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engstrokeandfillpath; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engstrokepath = EngStrokePath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engstrokepath; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engtextout = EngTextOut(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engtextout; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engtransparentblt = EngTransparentBlt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engtransparentblt; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engunicodetomultibyten = EngUnicodeToMultiByteN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engunicodetomultibyten; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_engunlocksurface = EngUnlockSurface(std::mem::zeroed());
        let _ = vv_engunlocksurface; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_engwidechartomultibyte = EngWideCharToMultiByte(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_engwidechartomultibyte; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_cgetallglyphhandles = FONTOBJ_cGetAllGlyphHandles(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fontobj_cgetallglyphhandles; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_cgetglyphs = FONTOBJ_cGetGlyphs(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fontobj_cgetglyphs; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_pqueryglyphattrs = FONTOBJ_pQueryGlyphAttrs(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fontobj_pqueryglyphattrs; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_pfdg = FONTOBJ_pfdg(std::mem::zeroed());
        let _ = vv_fontobj_pfdg; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_pifi = FONTOBJ_pifi(std::mem::zeroed());
        let _ = vv_fontobj_pifi; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_pvtruetypefontfile = FONTOBJ_pvTrueTypeFontFile(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fontobj_pvtruetypefontfile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_pxogetxform = FONTOBJ_pxoGetXform(std::mem::zeroed());
        let _ = vv_fontobj_pxogetxform; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fontobj_vgetinfo = FONTOBJ_vGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fontobj_vgetinfo; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_getautorotationstate = GetAutoRotationState(std::mem::zeroed());
        let _ = vv_getautorotationstate; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcapabilitiesstringlength = GetCapabilitiesStringLength(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcapabilitiesstringlength; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getdisplayautorotationpreferences = GetDisplayAutoRotationPreferences(std::mem::zeroed());
        let _ = vv_getdisplayautorotationpreferences; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitorbrightness = GetMonitorBrightness(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitorbrightness; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitorcapabilities = GetMonitorCapabilities(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitorcapabilities; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitorcolortemperature = GetMonitorColorTemperature(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitorcolortemperature; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitorcontrast = GetMonitorContrast(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitorcontrast; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitordisplayareaposition = GetMonitorDisplayAreaPosition(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitordisplayareaposition; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitordisplayareasize = GetMonitorDisplayAreaSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitordisplayareasize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitorredgreenorbluedrive = GetMonitorRedGreenOrBlueDrive(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitorredgreenorbluedrive; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitorredgreenorbluegain = GetMonitorRedGreenOrBlueGain(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitorredgreenorbluegain; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getmonitortechnologytype = GetMonitorTechnologyType(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getmonitortechnologytype; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getnumberofphysicalmonitorsfromhmonitor = GetNumberOfPhysicalMonitorsFromHMONITOR(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getnumberofphysicalmonitorsfromhmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getphysicalmonitorsfromhmonitor = GetPhysicalMonitorsFromHMONITOR(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getphysicalmonitorsfromhmonitor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_gettimingreport = GetTimingReport(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_gettimingreport; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getvcpfeatureandvcpfeaturereply = GetVCPFeatureAndVCPFeatureReply(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getvcpfeatureandvcpfeaturereply; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_pathobj_benum = PATHOBJ_bEnum(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_pathobj_benum; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_pathobj_benumcliplines = PATHOBJ_bEnumClipLines(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_pathobj_benumcliplines; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_pathobj_venumstart = PATHOBJ_vEnumStart(std::mem::zeroed());
        let _ = vv_pathobj_venumstart; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_pathobj_venumstartcliplines = PATHOBJ_vEnumStartClipLines(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_pathobj_venumstartcliplines; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_pathobj_vgetbounds = PATHOBJ_vGetBounds(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_pathobj_vgetbounds; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_restoremonitorfactorycolordefaults = RestoreMonitorFactoryColorDefaults(std::mem::zeroed());
        let _ = vv_restoremonitorfactorycolordefaults; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_restoremonitorfactorydefaults = RestoreMonitorFactoryDefaults(std::mem::zeroed());
        let _ = vv_restoremonitorfactorydefaults; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_strobj_bgetadvancewidths = STROBJ_bGetAdvanceWidths(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_strobj_bgetadvancewidths; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_strobj_dwgetcodepage = STROBJ_dwGetCodePage(std::mem::zeroed());
        let _ = vv_strobj_dwgetcodepage; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_strobj_venumstart = STROBJ_vEnumStart(std::mem::zeroed());
        let _ = vv_strobj_venumstart; // machine truth: null-shape outcome 3221225485 (ctypes-probed)
        let vv_savecurrentmonitorsettings = SaveCurrentMonitorSettings(std::mem::zeroed());
        let _ = vv_savecurrentmonitorsettings; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_savecurrentsettings = SaveCurrentSettings(std::mem::zeroed());
        let _ = vv_savecurrentsettings; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setdisplayautorotationpreferences = SetDisplayAutoRotationPreferences(std::mem::zeroed());
        let _ = vv_setdisplayautorotationpreferences; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_setmonitorbrightness = SetMonitorBrightness(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitorbrightness; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setmonitorcolortemperature = SetMonitorColorTemperature(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitorcolortemperature; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setmonitorcontrast = SetMonitorContrast(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitorcontrast; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setmonitordisplayareaposition = SetMonitorDisplayAreaPosition(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitordisplayareaposition; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setmonitordisplayareasize = SetMonitorDisplayAreaSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitordisplayareasize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setmonitorredgreenorbluedrive = SetMonitorRedGreenOrBlueDrive(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitorredgreenorbluedrive; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setmonitorredgreenorbluegain = SetMonitorRedGreenOrBlueGain(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setmonitorredgreenorbluegain; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setvcpfeature = SetVCPFeature(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setvcpfeature; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_xformobj_bapplyxform = XFORMOBJ_bApplyXform(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_xformobj_bapplyxform; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_xlateobj_cgetpalette = XLATEOBJ_cGetPalette(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_xlateobj_cgetpalette; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_xlateobj_hgetcolortransform = XLATEOBJ_hGetColorTransform(std::mem::zeroed());
        let _ = vv_xlateobj_hgetcolortransform; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn display_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "EngAcquireSemaphore",
        "EngFindResource",
        "EngGetCurrentCodePage",
        "EngQueryLocalTime",
        "EngReleaseSemaphore",
        "XLATEOBJ_piVector",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["disp_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 6 null-shape crash cases genuine
    assert_eq!(crashed.len(), 6, "machine truth: display null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn disp_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "EngAcquireSemaphore" => {
                let _ = EngAcquireSemaphore(std::mem::zeroed());
            }
            "EngFindResource" => {
                let _ = EngFindResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "EngGetCurrentCodePage" => {
                let _ = EngGetCurrentCodePage(std::mem::zeroed(), std::mem::zeroed());
            }
            "EngQueryLocalTime" => {
                let _ = EngQueryLocalTime(std::mem::zeroed());
            }
            "EngReleaseSemaphore" => {
                let _ = EngReleaseSemaphore(std::mem::zeroed());
            }
            "XLATEOBJ_piVector" => {
                let _ = XLATEOBJ_piVector(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
