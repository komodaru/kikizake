/* 測る書体の関数の宣言。 */
#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdi.h"
#include "kzfont.h"
typedef unsigned short U16;
IMPORT DWORD WINAPI GdipCreateFontFamilyFromName(const U16 *, GPOBJ, GPOBJ *);
IMPORT DWORD WINAPI GdipCloneFontFamily(GPOBJ, GPOBJ *);
IMPORT DWORD WINAPI GdipDeleteFontFamily(GPOBJ);
IMPORT DWORD WINAPI GdipGetFamilyName(GPOBJ, U16 *, DWORD);
IMPORT DWORD WINAPI GdipGetEmHeight(GPOBJ, int, U16 *);
IMPORT DWORD WINAPI GdipGetCellAscent(GPOBJ, int, U16 *);
IMPORT DWORD WINAPI GdipGetCellDescent(GPOBJ, int, U16 *);
IMPORT DWORD WINAPI GdipGetLineSpacing(GPOBJ, int, U16 *);
IMPORT DWORD WINAPI GdipIsStyleAvailable(GPOBJ, int, BOOL *);
IMPORT DWORD WINAPI GdipGetGenericFontFamilySansSerif(GPOBJ *);
IMPORT DWORD WINAPI GdipGetGenericFontFamilySerif(GPOBJ *);
IMPORT DWORD WINAPI GdipGetGenericFontFamilyMonospace(GPOBJ *);
IMPORT DWORD WINAPI GdipNewInstalledFontCollection(GPOBJ *);
IMPORT DWORD WINAPI GdipNewPrivateFontCollection(GPOBJ *);
IMPORT DWORD WINAPI GdipDeletePrivateFontCollection(GPOBJ *);
IMPORT DWORD WINAPI GdipPrivateAddMemoryFont(GPOBJ, const void *, int);
IMPORT DWORD WINAPI GdipPrivateAddFontFile(GPOBJ, const U16 *);
IMPORT DWORD WINAPI GdipGetFontCollectionFamilyCount(GPOBJ, int *);
IMPORT DWORD WINAPI GdipGetFontCollectionFamilyList(GPOBJ, int, GPOBJ *, int *);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ, REAL, int, int, GPOBJ *);
IMPORT DWORD WINAPI GdipCreateFontFromLogfontA(HDC, const void *, GPOBJ *);
IMPORT DWORD WINAPI GdipCreateFontFromLogfontW(HDC, const void *, GPOBJ *);
IMPORT DWORD WINAPI GdipCreateFontFromDC(HDC, GPOBJ *);
IMPORT DWORD WINAPI GdipCloneFont(GPOBJ, GPOBJ *);
IMPORT DWORD WINAPI GdipDeleteFont(GPOBJ);
IMPORT DWORD WINAPI GdipGetFamily(GPOBJ, GPOBJ *);
IMPORT DWORD WINAPI GdipGetFontStyle(GPOBJ, int *);
IMPORT DWORD WINAPI GdipGetFontSize(GPOBJ, REAL *);
IMPORT DWORD WINAPI GdipGetFontUnit(GPOBJ, int *);
IMPORT DWORD WINAPI GdipGetFontHeight(GPOBJ, GPOBJ, REAL *);
IMPORT DWORD WINAPI GdipGetFontHeightGivenDPI(GPOBJ, REAL, REAL *);
IMPORT DWORD WINAPI GdipGetLogFontA(GPOBJ, GPOBJ, void *);
IMPORT DWORD WINAPI GdipGetLogFontW(GPOBJ, GPOBJ, void *);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ, GPOBJ *);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ, int);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ, REAL);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ, REAL, REAL, int);
IMPORT DWORD WINAPI GdipRotateWorldTransform(GPOBJ, REAL, int);
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ, REAL, REAL);
