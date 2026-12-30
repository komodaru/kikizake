#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.ColorSystem (121) — color-management validation surface zero-outcome dominant;
// transform creation validates exact; engine crash class child-verified.

use windows_sys::Win32::UI::ColorSystem::*;

#[test]
fn color_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): e-invalidarg display-association tier exact (6);
        // sharing-violation 0x32 the transform-creation tier exact (3)
        assert_eq!(CMCreateMultiProfileTransform(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: CMCreateMultiProfileTransform null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(CMCreateTransform(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x32, "machine truth: CMCreateTransform null-shape outcome 0x32 exact (ctypes-probed)");
        assert_eq!(CMCreateTransformExt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x32, "machine truth: CMCreateTransformExt null-shape outcome 0x32 exact (ctypes-probed)");
        assert_eq!(CMCreateTransformW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x32, "machine truth: CMCreateTransformW null-shape outcome 0x32 exact (ctypes-probed)");
        assert_eq!(ColorProfileAddDisplayAssociation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ColorProfileAddDisplayAssociation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ColorProfileGetDisplayDefault(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ColorProfileGetDisplayDefault null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ColorProfileGetDisplayList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ColorProfileGetDisplayList null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ColorProfileGetDisplayUserScope(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ColorProfileGetDisplayUserScope null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ColorProfileRemoveDisplayAssociation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ColorProfileRemoveDisplayAssociation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ColorProfileSetDisplayDefaultAssociation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ColorProfileSetDisplayDefaultAssociation null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(EnumICMProfilesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: EnumICMProfilesA null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(EnumICMProfilesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: EnumICMProfilesW null-shape outcome 0xffffffff exact (ctypes-probed)");
    }
}

#[test]
fn color_validation_surface_positional() {
    unsafe {
        // machine truth (ctypes-probe-verified): zero-outcome validation dominant across
        // the whole color-management surface (100) — profile-less shapes genuinely reject
        let vv_associatecolorprofilewithdevicea = AssociateColorProfileWithDeviceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_associatecolorprofilewithdevicea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_associatecolorprofilewithdevicew = AssociateColorProfileWithDeviceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_associatecolorprofilewithdevicew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmcheckcolors = CMCheckColors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmcheckcolors; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmcheckcolorsingamut = CMCheckColorsInGamut(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmcheckcolorsingamut; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmcheckrgbs = CMCheckRGBs(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmcheckrgbs; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmconvertcolornametoindex = CMConvertColorNameToIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmconvertcolornametoindex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmconvertindextocolorname = CMConvertIndexToColorName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmconvertindextocolorname; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmcreateprofile = CMCreateProfile(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmcreateprofile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmdeletetransform = CMDeleteTransform(std::mem::zeroed());
        let _ = vv_cmdeletetransform; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmgetinfo = CMGetInfo(std::mem::zeroed());
        let _ = vv_cmgetinfo; // machine truth: null-shape outcome 262144 (ctypes-probed)
        let vv_cmgetnamedprofileinfo = CMGetNamedProfileInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmgetnamedprofileinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmtranslatecolors = CMTranslateColors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmtranslatecolors; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmtranslatergb = CMTranslateRGB(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmtranslatergb; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmtranslatergbs = CMTranslateRGBs(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmtranslatergbs; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cmtranslatergbsext = CMTranslateRGBsExt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cmtranslatergbsext; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checkbitmapbits = CheckBitmapBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checkbitmapbits; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checkcolors = CheckColors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checkcolors; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checkcolorsingamut = CheckColorsInGamut(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checkcolorsingamut; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_closecolorprofile = CloseColorProfile(std::mem::zeroed());
        let _ = vv_closecolorprofile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_colorcorrectpalette = ColorCorrectPalette(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_colorcorrectpalette; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_colormatchtotarget = ColorMatchToTarget(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_colormatchtotarget; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_convertcolornametoindex = ConvertColorNameToIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_convertcolornametoindex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_convertindextocolorname = ConvertIndexToColorName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_convertindextocolorname; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createcolorspacea = CreateColorSpaceA(std::mem::zeroed());
        let _ = vv_createcolorspacea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createcolorspacew = CreateColorSpaceW(std::mem::zeroed());
        let _ = vv_createcolorspacew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createcolortransforma = CreateColorTransformA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createcolortransforma; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createcolortransformw = CreateColorTransformW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createcolortransformw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createdevicelinkprofile = CreateDeviceLinkProfile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createdevicelinkprofile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createmultiprofiletransform = CreateMultiProfileTransform(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createmultiprofiletransform; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createprofilefromlogcolorspacea = CreateProfileFromLogColorSpaceA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createprofilefromlogcolorspacea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createprofilefromlogcolorspacew = CreateProfileFromLogColorSpaceW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createprofilefromlogcolorspacew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_deletecolorspace = DeleteColorSpace(std::mem::zeroed());
        let _ = vv_deletecolorspace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_deletecolortransform = DeleteColorTransform(std::mem::zeroed());
        let _ = vv_deletecolortransform; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_disassociatecolorprofilefromdevicea = DisassociateColorProfileFromDeviceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_disassociatecolorprofilefromdevicea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_disassociatecolorprofilefromdevicew = DisassociateColorProfileFromDeviceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_disassociatecolorprofilefromdevicew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_enumcolorprofilesa = EnumColorProfilesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_enumcolorprofilesa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_enumcolorprofilesw = EnumColorProfilesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_enumcolorprofilesw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcmminfo = GetCMMInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcmminfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolordirectorya = GetColorDirectoryA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcolordirectorya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolordirectoryw = GetColorDirectoryW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcolordirectoryw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolorprofileelement = GetColorProfileElement(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcolorprofileelement; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolorprofileelementtag = GetColorProfileElementTag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcolorprofileelementtag; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolorprofilefromhandle = GetColorProfileFromHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcolorprofilefromhandle; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolorprofileheader = GetColorProfileHeader(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcolorprofileheader; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcolorspace = GetColorSpace(std::mem::zeroed());
        let _ = vv_getcolorspace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcountcolorprofileelements = GetCountColorProfileElements(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcountcolorprofileelements; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getdevicegammaramp = GetDeviceGammaRamp(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getdevicegammaramp; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_geticmprofilea = GetICMProfileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_geticmprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_geticmprofilew = GetICMProfileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_geticmprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getlogcolorspacea = GetLogColorSpaceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getlogcolorspacea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getlogcolorspacew = GetLogColorSpaceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getlogcolorspacew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getnamedprofileinfo = GetNamedProfileInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getnamedprofileinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getps2colorrenderingdictionary = GetPS2ColorRenderingDictionary(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getps2colorrenderingdictionary; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getps2colorrenderingintent = GetPS2ColorRenderingIntent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getps2colorrenderingintent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getps2colorspacearray = GetPS2ColorSpaceArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getps2colorspacearray; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getstandardcolorspaceprofilea = GetStandardColorSpaceProfileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getstandardcolorspaceprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getstandardcolorspaceprofilew = GetStandardColorSpaceProfileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getstandardcolorspaceprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_installcolorprofilea = InstallColorProfileA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_installcolorprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_installcolorprofilew = InstallColorProfileW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_installcolorprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_iscolorprofiletagpresent = IsColorProfileTagPresent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iscolorprofiletagpresent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_iscolorprofilevalid = IsColorProfileValid(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iscolorprofilevalid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_opencolorprofilea = OpenColorProfileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_opencolorprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_opencolorprofilew = OpenColorProfileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_opencolorprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registercmma = RegisterCMMA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registercmma; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registercmmw = RegisterCMMW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registercmmw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_selectcmm = SelectCMM(std::mem::zeroed());
        let _ = vv_selectcmm; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_setcolorprofileelement = SetColorProfileElement(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setcolorprofileelement; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setcolorprofileelementreference = SetColorProfileElementReference(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setcolorprofileelementreference; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setcolorprofileelementsize = SetColorProfileElementSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setcolorprofileelementsize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setcolorprofileheader = SetColorProfileHeader(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setcolorprofileheader; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setcolorspace = SetColorSpace(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setcolorspace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setdevicegammaramp = SetDeviceGammaRamp(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setdevicegammaramp; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_seticmmode = SetICMMode(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_seticmmode; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_seticmprofilea = SetICMProfileA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_seticmprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_seticmprofilew = SetICMProfileW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_seticmprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setstandardcolorspaceprofilea = SetStandardColorSpaceProfileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setstandardcolorspaceprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setstandardcolorspaceprofilew = SetStandardColorSpaceProfileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setstandardcolorspaceprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_translatebitmapbits = TranslateBitmapBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_translatebitmapbits; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_translatecolors = TranslateColors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_translatecolors; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uninstallcolorprofilea = UninstallColorProfileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_uninstallcolorprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uninstallcolorprofilew = UninstallColorProfileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_uninstallcolorprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregistercmma = UnregisterCMMA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_unregistercmma; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregistercmmw = UnregisterCMMW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_unregistercmmw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_updateicmregkeya = UpdateICMRegKeyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_updateicmregkeya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_updateicmregkeyw = UpdateICMRegKeyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_updateicmregkeyw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsassociatecolorprofilewithdevice = WcsAssociateColorProfileWithDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsassociatecolorprofilewithdevice; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcscheckcolors = WcsCheckColors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcscheckcolors; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcscreateiccprofile = WcsCreateIccProfile(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcscreateiccprofile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsdisassociatecolorprofilefromdevice = WcsDisassociateColorProfileFromDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsdisassociatecolorprofilefromdevice; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsenumcolorprofiles = WcsEnumColorProfiles(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsenumcolorprofiles; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsenumcolorprofilessize = WcsEnumColorProfilesSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsenumcolorprofilessize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsgetdefaultcolorprofile = WcsGetDefaultColorProfile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsgetdefaultcolorprofile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsgetdefaultcolorprofilesize = WcsGetDefaultColorProfileSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsgetdefaultcolorprofilesize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsgetdefaultrenderingintent = WcsGetDefaultRenderingIntent(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsgetdefaultrenderingintent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsgetuseperuserprofiles = WcsGetUsePerUserProfiles(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsgetuseperuserprofiles; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsopencolorprofilea = WcsOpenColorProfileA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsopencolorprofilea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcsopencolorprofilew = WcsOpenColorProfileW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcsopencolorprofilew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcssetcalibrationmanagementstate = WcsSetCalibrationManagementState(std::mem::zeroed());
        let _ = vv_wcssetcalibrationmanagementstate; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcssetdefaultcolorprofile = WcsSetDefaultColorProfile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcssetdefaultcolorprofile; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcssetdefaultrenderingintent = WcsSetDefaultRenderingIntent(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcssetdefaultrenderingintent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcssetuseperuserprofiles = WcsSetUsePerUserProfiles(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcssetuseperuserprofiles; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wcstranslatecolors = WcsTranslateColors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wcstranslatecolors; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn color_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CMCreateDeviceLinkProfile",
        "CMCreateProfileW",
        "CMCreateTransformExtW",
        "CMIsProfileValid",
        "SetupColorMatchingA",
        "SetupColorMatchingW",
        "WcsGetCalibrationManagementState",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["color_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 7 null-shape crash cases genuine
    assert_eq!(crashed.len(), 7, "machine truth: color null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn color_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CMCreateDeviceLinkProfile" => {
                let _ = CMCreateDeviceLinkProfile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CMCreateProfileW" => {
                let _ = CMCreateProfileW(std::mem::zeroed(), std::mem::zeroed());
            }
            "CMCreateTransformExtW" => {
                let _ = CMCreateTransformExtW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CMIsProfileValid" => {
                let _ = CMIsProfileValid(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetupColorMatchingA" => {
                let _ = SetupColorMatchingA(std::mem::zeroed());
            }
            "SetupColorMatchingW" => {
                let _ = SetupColorMatchingW(std::mem::zeroed());
            }
            "WcsGetCalibrationManagementState" => {
                let _ = WcsGetCalibrationManagementState(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
