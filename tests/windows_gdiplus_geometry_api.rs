#![cfg(windows)]

mod native {
    pub mod gdiplus;
}

use std::ptr;

use native::gdiplus::{Matrix, POINTS_F, POINTS_I, Path, RECTS_F, RECTS_I, fixture, ok, wide};
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::GdiPlus as gp;

#[test]
fn gdiplus_matrix_surface_executes() {
    let f = fixture();
    unsafe {
        let mut clone = ptr::null_mut();
        ok(
            gp::GdipCloneMatrix(f.matrix.0, &mut clone),
            "GdipCloneMatrix",
        );
        let mut equal = 0;
        ok(
            gp::GdipIsMatrixEqual(f.matrix.0, clone, &mut equal),
            "GdipIsMatrixEqual",
        );
        assert_ne!(equal, 0);
        let mut identity = 0;
        ok(
            gp::GdipIsMatrixIdentity(f.matrix.0, &mut identity),
            "GdipIsMatrixIdentity",
        );
        assert_ne!(identity, 0);

        let mut constructed = ptr::null_mut();
        ok(
            gp::GdipCreateMatrix3(&RECTS_F[0], POINTS_F.as_ptr(), &mut constructed),
            "GdipCreateMatrix3",
        );
        let mut constructed_i = ptr::null_mut();
        ok(
            gp::GdipCreateMatrix3I(&RECTS_I[0], POINTS_I.as_ptr(), &mut constructed_i),
            "GdipCreateMatrix3I",
        );
        gp::GdipDeleteMatrix(constructed);
        gp::GdipDeleteMatrix(constructed_i);

        ok(
            gp::GdipSetMatrixElements(clone, 1.0, 0.25, 0.5, 1.0, 3.0, 4.0),
            "GdipSetMatrixElements",
        );
        ok(
            gp::GdipTranslateMatrix(clone, 2.0, 3.0, gp::MatrixOrderAppend),
            "GdipTranslateMatrix",
        );
        ok(
            gp::GdipScaleMatrix(clone, 1.5, 0.75, gp::MatrixOrderAppend),
            "GdipScaleMatrix",
        );
        ok(
            gp::GdipRotateMatrix(clone, 15.0, gp::MatrixOrderAppend),
            "GdipRotateMatrix",
        );
        ok(
            gp::GdipShearMatrix(clone, 0.2, 0.1, gp::MatrixOrderAppend),
            "GdipShearMatrix",
        );
        ok(
            gp::GdipMultiplyMatrix(clone, f.matrix.0, gp::MatrixOrderAppend),
            "GdipMultiplyMatrix",
        );

        let mut pf = POINTS_F;
        ok(
            gp::GdipTransformMatrixPoints(clone, pf.as_mut_ptr(), pf.len() as i32),
            "GdipTransformMatrixPoints",
        );
        let mut pi = POINTS_I;
        ok(
            gp::GdipTransformMatrixPointsI(clone, pi.as_mut_ptr(), pi.len() as i32),
            "GdipTransformMatrixPointsI",
        );
        let mut vf = POINTS_F;
        ok(
            gp::GdipVectorTransformMatrixPoints(clone, vf.as_mut_ptr(), vf.len() as i32),
            "GdipVectorTransformMatrixPoints",
        );
        let mut vi = POINTS_I;
        ok(
            gp::GdipVectorTransformMatrixPointsI(clone, vi.as_mut_ptr(), vi.len() as i32),
            "GdipVectorTransformMatrixPointsI",
        );
        gp::GdipDeleteMatrix(clone);

        let mut matrix2 = ptr::null_mut();
        ok(
            gp::GdipCreateMatrix2(1.0, 0.0, 0.0, 1.0, 3.0, 4.0, &mut matrix2),
            "GdipCreateMatrix2",
        );
        let mut elements = [0.0f32; 6];
        ok(
            gp::GdipGetMatrixElements(matrix2, elements.as_mut_ptr()),
            "GdipGetMatrixElements",
        );
        assert_eq!(elements, [1.0, 0.0, 0.0, 1.0, 3.0, 4.0]);
        let mut invertible = 0;
        ok(
            gp::GdipIsMatrixInvertible(matrix2, &mut invertible),
            "GdipIsMatrixInvertible",
        );
        assert_ne!(invertible, 0);
        ok(gp::GdipInvertMatrix(matrix2), "GdipInvertMatrix");
        gp::GdipDeleteMatrix(matrix2);
    }
}

#[test]
fn gdiplus_path_construction_and_measurement_surface_executes() {
    let f = fixture();
    unsafe {
        let path = f.path.0;
        ok(
            gp::GdipAddPathArcI(path, 1, 1, 20, 12, 10.0, 120.0),
            "GdipAddPathArcI",
        );
        ok(
            gp::GdipAddPathBezierI(path, 1, 1, 5, 8, 10, 2, 16, 9),
            "GdipAddPathBezierI",
        );
        ok(
            gp::GdipAddPathBeziersI(path, POINTS_I.as_ptr(), 4),
            "GdipAddPathBeziersI",
        );
        ok(
            gp::GdipAddPathClosedCurve(path, POINTS_F.as_ptr(), POINTS_F.len() as i32),
            "GdipAddPathClosedCurve",
        );
        ok(
            gp::GdipAddPathClosedCurve2I(path, POINTS_I.as_ptr(), POINTS_I.len() as i32, 0.4),
            "GdipAddPathClosedCurve2I",
        );
        ok(
            gp::GdipAddPathClosedCurveI(path, POINTS_I.as_ptr(), POINTS_I.len() as i32),
            "GdipAddPathClosedCurveI",
        );
        ok(
            gp::GdipAddPathCurve(path, POINTS_F.as_ptr(), POINTS_F.len() as i32),
            "GdipAddPathCurve",
        );
        ok(
            gp::GdipAddPathCurve2I(path, POINTS_I.as_ptr(), POINTS_I.len() as i32, 0.5),
            "GdipAddPathCurve2I",
        );
        ok(
            gp::GdipAddPathCurve3(path, POINTS_F.as_ptr(), POINTS_F.len() as i32, 0, 2, 0.5),
            "GdipAddPathCurve3",
        );
        ok(
            gp::GdipAddPathCurve3I(path, POINTS_I.as_ptr(), POINTS_I.len() as i32, 0, 2, 0.5),
            "GdipAddPathCurve3I",
        );
        ok(
            gp::GdipAddPathCurveI(path, POINTS_I.as_ptr(), POINTS_I.len() as i32),
            "GdipAddPathCurveI",
        );
        ok(
            gp::GdipAddPathEllipseI(path, 2, 3, 18, 9),
            "GdipAddPathEllipseI",
        );
        ok(
            gp::GdipAddPathLine2I(path, POINTS_I.as_ptr(), 3),
            "GdipAddPathLine2I",
        );
        ok(gp::GdipAddPathLineI(path, 1, 2, 20, 8), "GdipAddPathLineI");

        ok(
            gp::GdipAddPathArc(path, 1.0, 1.0, 12.0, 8.0, 0.0, 90.0),
            "GdipAddPathArc",
        );
        ok(
            gp::GdipAddPathBeziers(path, POINTS_F.as_ptr(), 4),
            "GdipAddPathBeziers",
        );
        ok(
            gp::GdipAddPathClosedCurve2(path, POINTS_F.as_ptr(), 3, 0.5),
            "GdipAddPathClosedCurve2",
        );
        ok(
            gp::GdipAddPathCurve2(path, POINTS_F.as_ptr(), 4, 0.5),
            "GdipAddPathCurve2",
        );
        ok(
            gp::GdipAddPathPie(path, 2.0, 2.0, 14.0, 10.0, 0.0, 45.0),
            "GdipAddPathPie",
        );

        let mut other = ptr::null_mut();
        ok(
            gp::GdipCreatePath(gp::FillModeWinding, &mut other),
            "GdipCreatePath",
        );
        ok(
            gp::GdipAddPathRectangle(other, 3.0, 4.0, 12.0, 8.0),
            "GdipAddPathRectangle",
        );
        ok(gp::GdipAddPathPath(path, other, 1), "GdipAddPathPath");
        gp::GdipDeletePath(other);

        ok(
            gp::GdipAddPathPieI(path, 5, 5, 20, 14, 0.0, 90.0),
            "GdipAddPathPieI",
        );
        ok(
            gp::GdipAddPathPolygonI(path, POINTS_I.as_ptr(), 3),
            "GdipAddPathPolygonI",
        );
        ok(
            gp::GdipAddPathRectangleI(path, 2, 2, 12, 8),
            "GdipAddPathRectangleI",
        );
        ok(
            gp::GdipAddPathRectangles(path, RECTS_F.as_ptr(), RECTS_F.len() as i32),
            "GdipAddPathRectangles",
        );
        ok(
            gp::GdipAddPathRectanglesI(path, RECTS_I.as_ptr(), RECTS_I.len() as i32),
            "GdipAddPathRectanglesI",
        );

        let text = wide("Gdi+");
        ok(
            gp::GdipAddPathString(
                path,
                text.as_ptr(),
                4,
                f.family.0,
                0,
                14.0,
                &RECTS_F[0],
                f.format.0,
            ),
            "GdipAddPathString",
        );
        ok(
            gp::GdipAddPathStringI(
                path,
                text.as_ptr(),
                4,
                f.family.0,
                0,
                14.0,
                &RECTS_I[0],
                f.format.0,
            ),
            "GdipAddPathStringI",
        );

        ok(
            gp::GdipSetPathFillMode(path, gp::FillModeWinding),
            "GdipSetPathFillMode",
        );
        let mut fill_mode = 0;
        ok(
            gp::GdipGetPathFillMode(path, &mut fill_mode),
            "GdipGetPathFillMode",
        );
        assert_eq!(fill_mode, gp::FillModeWinding);
        ok(gp::GdipClosePathFigures(path), "GdipClosePathFigures");
        ok(gp::GdipSetPathMarker(path), "GdipSetPathMarker");
        ok(gp::GdipReversePath(path), "GdipReversePath");

        let types = [gp::PathPointTypeStart as u8, 1, 1, 1, 1, 1];
        let mut path2 = ptr::null_mut();
        ok(
            gp::GdipCreatePath2(
                POINTS_F.as_ptr(),
                types.as_ptr(),
                types.len() as i32,
                gp::FillModeAlternate,
                &mut path2,
            ),
            "GdipCreatePath2",
        );
        let mut path2i = ptr::null_mut();
        ok(
            gp::GdipCreatePath2I(
                POINTS_I.as_ptr(),
                types.as_ptr(),
                types.len() as i32,
                gp::FillModeAlternate,
                &mut path2i,
            ),
            "GdipCreatePath2I",
        );
        gp::GdipDeletePath(path2i);

        let mut cloned = ptr::null_mut();
        ok(gp::GdipClonePath(path2, &mut cloned), "GdipClonePath");
        gp::GdipDeletePath(cloned);

        #[repr(C)]
        struct PathData {
            count: i32,
            points: *mut gp::PointF,
            types: *mut u8,
        }
        let mut count = 0;
        ok(
            gp::GdipGetPointCount(path2, &mut count),
            "GdipGetPointCount",
        );
        assert!(count > 0);
        let mut float_points = vec![gp::PointF::default(); count as usize];
        ok(
            gp::GdipGetPathPoints(path2, float_points.as_mut_ptr(), count),
            "GdipGetPathPoints",
        );
        let mut types_out = vec![0u8; count as usize];
        ok(
            gp::GdipGetPathTypes(path2, types_out.as_mut_ptr(), count),
            "GdipGetPathTypes",
        );
        let mut float_bounds = gp::RectF::default();
        ok(
            gp::GdipGetPathWorldBounds(path2, &mut float_bounds, f.matrix.0, f.pen.0),
            "GdipGetPathWorldBounds",
        );
        let mut points = vec![gp::PointF::default(); count as usize];
        let mut point_types = vec![0u8; count as usize];
        let mut data = PathData {
            count,
            points: points.as_mut_ptr(),
            types: point_types.as_mut_ptr(),
        };
        ok(
            gp::GdipGetPathData(path2, (&mut data as *mut PathData).cast()),
            "GdipGetPathData",
        );
        assert_eq!(data.count, count);
        let mut points_i = vec![gp::Point::default(); count as usize];
        ok(
            gp::GdipGetPathPointsI(path2, points_i.as_mut_ptr(), count),
            "GdipGetPathPointsI",
        );
        let mut last = gp::PointF::default();
        ok(
            gp::GdipGetPathLastPoint(path2, &mut last),
            "GdipGetPathLastPoint",
        );
        let mut bounds_i = gp::Rect::default();
        ok(
            gp::GdipGetPathWorldBoundsI(path2, &mut bounds_i, ptr::null(), ptr::null()),
            "GdipGetPathWorldBoundsI",
        );

        let mut visible = 0;
        ok(
            gp::GdipIsVisiblePathPoint(path2, 1.0, 1.0, f.graphics.0, &mut visible),
            "GdipIsVisiblePathPoint",
        );
        ok(
            gp::GdipIsVisiblePathPointI(path2, 1, 1, f.graphics.0, &mut visible),
            "GdipIsVisiblePathPointI",
        );
        ok(
            gp::GdipIsOutlineVisiblePathPoint(path2, 1.0, 1.0, f.pen.0, f.graphics.0, &mut visible),
            "GdipIsOutlineVisiblePathPoint",
        );
        ok(
            gp::GdipIsOutlineVisiblePathPointI(path2, 1, 1, f.pen.0, f.graphics.0, &mut visible),
            "GdipIsOutlineVisiblePathPointI",
        );

        ok(
            gp::GdipTransformPath(path2, f.matrix.0),
            "GdipTransformPath",
        );
        ok(
            gp::GdipWarpPath(
                path2,
                f.matrix.0,
                POINTS_F.as_ptr(),
                4,
                0.0,
                0.0,
                30.0,
                20.0,
                gp::WarpModePerspective,
                0.5,
            ),
            "GdipWarpPath",
        );
        ok(
            gp::GdipWindingModeOutline(path2, f.matrix.0, 0.25),
            "GdipWindingModeOutline",
        );
        ok(gp::GdipResetPath(path2), "GdipResetPath");
        gp::GdipSetPathMarker(path2);
        ok(gp::GdipClearPathMarkers(path2), "GdipClearPathMarkers");
        let flatten_path = native::gdiplus::path();
        gp::GdipAddPathCurve(flatten_path, POINTS_F.as_ptr(), 4);
        ok(
            gp::GdipFlattenPath(flatten_path, f.matrix.0, 0.5),
            "GdipFlattenPath",
        );
        gp::GdipDeletePath(flatten_path);
        let widen_path = native::gdiplus::path();
        gp::GdipAddPathRectangle(widen_path, 1.0, 1.0, 8.0, 5.0);
        ok(
            gp::GdipWidenPath(widen_path, f.pen.0, f.matrix.0, 0.5),
            "GdipWidenPath",
        );
        gp::GdipDeletePath(widen_path);
        gp::GdipDeletePath(path2);
    }
}

#[test]
fn gdiplus_path_iterator_and_region_surface_executes() {
    let f = fixture();
    unsafe {
        let path = new_path();
        gp::GdipAddPathLine(path, 0.0, 0.0, 20.0, 0.0);
        gp::GdipAddPathBezier(path, 20.0, 0.0, 24.0, 4.0, 28.0, 4.0, 32.0, 0.0);
        gp::GdipSetPathMarker(path);
        gp::GdipAddPathRectangle(path, 2.0, 2.0, 12.0, 8.0);
        gp::GdipClosePathFigure(path);
        gp::GdipStartPathFigure(path);
        gp::GdipAddPathPolygon(path, POINTS_F.as_ptr(), 3);

        let mut iter = ptr::null_mut();
        ok(
            gp::GdipCreatePathIter(&mut iter, path),
            "GdipCreatePathIter",
        );
        let mut count = 0;
        ok(
            gp::GdipPathIterGetCount(iter, &mut count),
            "GdipPathIterGetCount",
        );
        assert!(count > 0);
        let mut subpaths = 0;
        ok(
            gp::GdipPathIterGetSubpathCount(iter, &mut subpaths),
            "GdipPathIterGetSubpathCount",
        );
        assert!(subpaths > 0);
        let mut has_curve = 0;
        ok(
            gp::GdipPathIterHasCurve(iter, &mut has_curve),
            "GdipPathIterHasCurve",
        );
        assert_ne!(has_curve, 0);
        let mut valid = 0;
        ok(
            gp::GdipPathIterIsValid(iter, &mut valid),
            "GdipPathIterIsValid",
        );
        assert_ne!(valid, 0);

        let mut result = 0;
        let mut start = 0;
        let mut end = 0;
        let mut closed = 0;
        ok(
            gp::GdipPathIterNextSubpath(iter, &mut result, &mut start, &mut end, &mut closed),
            "GdipPathIterNextSubpath",
        );
        let mut marker_start = 0;
        let mut marker_end = 0;
        ok(
            gp::GdipPathIterNextMarker(iter, &mut result, &mut marker_start, &mut marker_end),
            "GdipPathIterNextMarker",
        );
        let mut path_type = 0u8;
        ok(
            gp::GdipPathIterNextPathType(iter, &mut result, &mut path_type, &mut start, &mut end),
            "GdipPathIterNextPathType",
        );
        ok(gp::GdipPathIterRewind(iter), "GdipPathIterRewind");

        let out_path = new_path();
        ok(
            gp::GdipPathIterNextSubpathPath(iter, &mut result, out_path, &mut closed),
            "GdipPathIterNextSubpathPath",
        );
        ok(gp::GdipPathIterRewind(iter), "GdipPathIterRewind");
        let marker_path = new_path();
        ok(
            gp::GdipPathIterNextMarkerPath(iter, &mut result, marker_path),
            "GdipPathIterNextMarkerPath",
        );
        gp::GdipDeletePath(marker_path);
        gp::GdipDeletePath(out_path);

        ok(gp::GdipPathIterRewind(iter), "GdipPathIterRewind");
        let mut ep = [gp::PointF::default(); 64];
        let mut et = [0u8; 64];
        ok(
            gp::GdipPathIterEnumerate(iter, &mut result, ep.as_mut_ptr(), et.as_mut_ptr(), 64),
            "GdipPathIterEnumerate",
        );
        assert!(result > 0);
        ok(
            gp::GdipPathIterCopyData(
                iter,
                &mut result,
                ep.as_mut_ptr(),
                et.as_mut_ptr(),
                0,
                result - 1,
            ),
            "GdipPathIterCopyData",
        );
        ok(gp::GdipDeletePathIter(iter), "GdipDeletePathIter");
        gp::GdipDeletePath(path);

        let rect = gp::RectF {
            X: 1.0,
            Y: 2.0,
            Width: 12.0,
            Height: 9.0,
        };
        let rect_i = gp::Rect {
            X: 1,
            Y: 2,
            Width: 12,
            Height: 9,
        };
        let mut region = ptr::null_mut();
        ok(
            gp::GdipCreateRegionRect(&rect, &mut region),
            "GdipCreateRegionRect",
        );
        let mut region_i = ptr::null_mut();
        ok(
            gp::GdipCreateRegionRectI(&rect_i, &mut region_i),
            "GdipCreateRegionRectI",
        );
        let mut infinite = ptr::null_mut();
        ok(gp::GdipCreateRegion(&mut infinite), "GdipCreateRegion");
        let path_region_source = new_path();
        gp::GdipAddPathEllipse(path_region_source, 0.0, 0.0, 20.0, 12.0);
        let mut path_region = ptr::null_mut();
        ok(
            gp::GdipCreateRegionPath(path_region_source, &mut path_region),
            "GdipCreateRegionPath",
        );
        gp::GdipDeletePath(path_region_source);

        let mut size = 0;
        ok(
            gp::GdipGetRegionDataSize(region, &mut size),
            "GdipGetRegionDataSize",
        );
        assert!(size > 0);
        let mut data = vec![0u8; size as usize];
        let mut filled = 0;
        ok(
            gp::GdipGetRegionData(region, data.as_mut_ptr(), size, &mut filled),
            "GdipGetRegionData",
        );
        let mut data_region = ptr::null_mut();
        ok(
            gp::GdipCreateRegionRgnData(data.as_ptr(), filled as i32, &mut data_region),
            "GdipCreateRegionRgnData",
        );

        ok(
            gp::GdipCombineRegionRect(region, &rect, gp::CombineModeUnion),
            "GdipCombineRegionRect",
        );
        ok(
            gp::GdipCombineRegionRectI(region, &rect_i, gp::CombineModeIntersect),
            "GdipCombineRegionRectI",
        );
        ok(
            gp::GdipCombineRegionRegion(region, region_i, gp::CombineModeUnion),
            "GdipCombineRegionRegion",
        );
        ok(
            gp::GdipCombineRegionPath(region, f.path.0, gp::CombineModeExclude),
            "GdipCombineRegionPath",
        );

        let mut clone = ptr::null_mut();
        ok(gp::GdipCloneRegion(region, &mut clone), "GdipCloneRegion");
        let mut equal = 0;
        ok(
            gp::GdipIsEqualRegion(region, clone, f.graphics.0, &mut equal),
            "GdipIsEqualRegion",
        );
        assert_ne!(equal, 0);
        let mut bounds = gp::RectF::default();
        ok(
            gp::GdipGetRegionBounds(region, f.graphics.0, &mut bounds),
            "GdipGetRegionBounds",
        );
        let mut bounds_i = gp::Rect::default();
        ok(
            gp::GdipGetRegionBoundsI(region, f.graphics.0, &mut bounds_i),
            "GdipGetRegionBoundsI",
        );

        let mut scan_count = 0u32;
        ok(
            gp::GdipGetRegionScansCount(region, &mut scan_count, f.matrix.0),
            "GdipGetRegionScansCount",
        );
        assert!(scan_count > 0);
        let mut scans = vec![gp::RectF::default(); scan_count as usize];
        let mut got = 0;
        ok(
            gp::GdipGetRegionScans(region, scans.as_mut_ptr(), &mut got, f.matrix.0),
            "GdipGetRegionScans",
        );
        let mut scans_i = vec![gp::Rect::default(); scan_count as usize];
        ok(
            gp::GdipGetRegionScansI(region, scans_i.as_mut_ptr(), &mut got, f.matrix.0),
            "GdipGetRegionScansI",
        );

        let mut result = 0;
        ok(
            gp::GdipIsEmptyRegion(region, f.graphics.0, &mut result),
            "GdipIsEmptyRegion",
        );
        ok(
            gp::GdipIsInfiniteRegion(infinite, f.graphics.0, &mut result),
            "GdipIsInfiniteRegion",
        );
        assert_ne!(result, 0);
        ok(
            gp::GdipIsVisibleRegionPoint(region, 2.0, 3.0, f.graphics.0, &mut result),
            "GdipIsVisibleRegionPoint",
        );
        ok(
            gp::GdipIsVisibleRegionPointI(region, 2, 3, f.graphics.0, &mut result),
            "GdipIsVisibleRegionPointI",
        );
        ok(
            gp::GdipIsVisibleRegionRect(region, 2.0, 3.0, 2.0, 2.0, f.graphics.0, &mut result),
            "GdipIsVisibleRegionRect",
        );
        ok(
            gp::GdipIsVisibleRegionRectI(region, 2, 3, 2, 2, f.graphics.0, &mut result),
            "GdipIsVisibleRegionRectI",
        );

        ok(
            gp::GdipTranslateRegion(region, 1.5, 2.5),
            "GdipTranslateRegion",
        );
        ok(
            gp::GdipTranslateRegionI(region, 1, 2),
            "GdipTranslateRegionI",
        );
        ok(
            gp::GdipTransformRegion(region, f.matrix.0),
            "GdipTransformRegion",
        );

        let hrgn = gdi::CreateRectRgn(0, 0, 10, 10);
        assert!(!hrgn.is_null());
        let mut hrgn_region = ptr::null_mut();
        ok(
            gp::GdipCreateRegionHrgn(hrgn, &mut hrgn_region),
            "GdipCreateRegionHrgn",
        );
        let mut out_hrgn = ptr::null_mut();
        ok(
            gp::GdipGetRegionHRgn(hrgn_region, f.graphics.0, &mut out_hrgn),
            "GdipGetRegionHRgn",
        );
        if !out_hrgn.is_null() {
            gdi::DeleteObject(out_hrgn.cast());
        }
        gdi::DeleteObject(hrgn.cast());
        gp::GdipDeleteRegion(hrgn_region);

        ok(gp::GdipSetEmpty(clone), "GdipSetEmpty");
        ok(
            gp::GdipIsEmptyRegion(clone, f.graphics.0, &mut result),
            "GdipIsEmptyRegion after SetEmpty",
        );
        assert_ne!(result, 0);
        ok(gp::GdipSetInfinite(clone), "GdipSetInfinite");
        ok(gp::GdipDeleteRegion(clone), "GdipDeleteRegion");
        gp::GdipDeleteRegion(data_region);
        gp::GdipDeleteRegion(path_region);
        gp::GdipDeleteRegion(infinite);
        gp::GdipDeleteRegion(region_i);
        gp::GdipDeleteRegion(region);
    }
}

fn new_path() -> *mut gp::GpPath {
    let mut path = ptr::null_mut();
    assert_eq!(
        unsafe { gp::GdipCreatePath(gp::FillModeAlternate, &mut path) },
        gp::Ok
    );
    assert!(!path.is_null());
    path
}
