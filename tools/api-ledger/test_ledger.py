import csv
import json
import tempfile
import unittest
from pathlib import Path

import build
import windows
from test_opengl_results import OpenGLCaseResults
from test_mfdxgi_results import MfdxgiResults
from test_mfengine_results import MfengineResults
from test_mfreader_results import MfreaderResults
from test_mfwmv_results import MfwmvResults
from test_security_results import SecurityResults
from test_d3d9sb_results import D3d9sbResults
from test_mfsession_results import MfsessionResults
from test_mfvideo_results import MfvideoResults
from test_user_results import UserResults
from test_versions_results import VersionsResults
from test_smallapis_results import SmallApisResults
from test_dinput_results import InputResults
from test_gdip_results import BitmapResults
from test_nls_results import NlsResults
from test_wicconv_results import WicConversionResults
from test_wicmeta_results import WicMetadataResults
from test_ini_results import IniResults
from test_reg_results import RegResults
from test_gdipbrush_images import GdipbrushImages
from test_gdipbrush_results import BrushResults
from test_dshow_results import DirectShowResults
from test_outptr_results import OutptrResults
from test_heap_results import HeapResults
from test_res_results import ResourceResults
from test_msgwait_results import MsgWaitResults
from test_sync_results import SyncResults
from test_gl_results import GlResults
from catalog import Catalog, tokens


# Rules for answers no recording holds (setters that print only their failures). A new rule binds.
UNBOUND = {
    ("d9fvf", r"fvf hr"),
    ("d9palette", r"palette hr"),
    ("d9scissor", r"scissor hr"),
    ("d9settex", r"settex hr"),
    ("d9target", r"target depth failed"),
    ("d9texfill", r"texfill hr"),
    ("d9viewport", r"viewport hr"),
    ("d9xform", r"xform hr"),
    ("device11b", r"device11b failed"),
    ("draw", r"draw hr"),
    ("open", r"open = (?:[0-9a-fA-F]+ ){5}"),
    ("open 2 0 kmt", r"open hr"),
    ("rs set", r"rs -?\d+ set hr"),
    ("ss set", r"ss -?\d+ -?\d+ set hr"),
    ("tss set", r"tss -?\d+ -?\d+ set hr"),
    ("x9load", r"load hr"),
    ("x9loadtex", r"load hr"),
}


class Rules(unittest.TestCase):
    def test_gdiplus_points_follow_positive_count(self):
        commands = [(1, "gppathinfo 0"), (2, "gppathinfo 0")]
        row = "pathpts 0 0 00 00000000 3f800000"
        replies = [(5, "pathinfo 0 0"), (6, "pathinfo 0 1"), (7, row)]
        self.assertEqual(list(windows.path_points(commands, replies)), [(2, 7, row)])
        for invalid in ("pathinfo 0 2", "pathinfo 0 4097", "pathinfo 2 1"):
            replies[1] = (6, invalid)
            self.assertEqual(list(windows.path_points(commands, replies)), [])

    def test_gdiplus_fill_and_hatch_order(self):
        cmds = [(1, "gpbrush 0 solid"), (2, "gpbrush 0 hatch")]
        rows = [(3, "brush 0"), (4, "brush 2")]
        self.assertEqual(list(windows.bound(cmds, rows, windows.RULES["gdipluspaint"])),
                         [("GdipCreateHatchBrush", 2, 4, "brush 2")])
        cmds = [(1, "gpfillpath 0"), (2, "gpfillpath 1"), (3, "gpfillpath 2")]
        rows = [(4, "gpfillpath nopath"), (5, "fillpath 0 2"), (6, "fillpath 0 0")]
        self.assertEqual(list(windows.bound(cmds, rows, windows.RULES["gdipluspath"])),
                         [("GdipFillPath", 3, 6, "fillpath 0 0")])

    def test_pen_options_keep_their_status_slots(self):
        def names(options, response):
            command = "gppen 0 0xffff0000 2 " + options
            return {api for api, *_ in windows.bound([(1, command)], [(2, response)], windows.RULES["gdiplusline"])}

        opts = "dasharray 2 1 2 arrowcap 1 4 3 1 0 join 2"
        create = {"GdipCreatePen1"}
        simple = create | {"GdipSetPenDashArray", "GdipSetPenLineJoin"}
        self.assertEqual(names(opts, "pen 0 2 3 0"), simple)
        self.assertEqual(names(opts, "pen 0 2 0 0"), simple | {
            "GdipCreateAdjustableArrowCap", "GdipSetAdjustableArrowCapMiddleInset", "GdipSetPenCustomEndCap",
        })
        self.assertEqual(names(opts, "pen 3"), create)
        self.assertEqual(names(opts, "pen 0 0 0"), create)
        self.assertEqual(names("compound 2 1", "pen 0 0"), create)
        self.assertEqual(names("customcap 0 1 0 0 1 0 0 0 2 0 0 1 1", "pen 0 0"), create | {
            "GdipCreateCustomLineCap", "GdipSetCustomLineCapWidthScale", "GdipSetCustomLineCapStrokeJoin",
            "GdipSetCustomLineCapStrokeCaps", "GdipSetPenCustomStartCap",
        })

    def test_pen_recorded_option_counts(self):
        root = Path(__file__).parents[2]
        inputs = windows.cases((root / "cases/gdiplusline.txt").read_text(encoding="utf8"))
        gold = windows.cases((root / "golden/gdiplusline-32/stdout.txt").read_text(encoding="utf8"))
        for case, (_, lines) in inputs.items():
            commands = [v.split() for _, v in lines if v.startswith("gppen ")]
            replies = [v.split() for _, v in gold[case][1] if v.startswith("pen ")]
            for cmd, result in zip(commands, replies, strict=True):
                opts = windows.pen_settings(cmd)
                self.assertIsNotNone(opts, case)
                self.assertEqual(len(result) - 2, len(opts) if result[1] == "0" else 0, case)

    def test_gdiplus_shape_selection(self):
        cmds = [(1, "gpshape 0 pen 0 - copy 0 0 0 ellipse 1 2 3 4"),
                (2, "gpshape 0 pen 0 0 copy 0 0 0 line 1 2 3 4"),
                (3, "gpshape 0 brush 0 0 copy 0 0 0 ellipse 1 2 3 4")]
        replies = [(4, "shape 0 0"), (5, "shape 0 2"), (6, "shape 0 0")]
        rules = windows.RULES["gdiplusline"]
        self.assertCountEqual(windows.bound(cmds, replies, rules), [
            ("GdipDrawEllipse", 1, 4, "shape 0 0"),
            ("GdipSetWorldTransform", 3, 6, "shape 0 0"),
            ("GdipFillEllipse", 3, 6, "shape 0 0"),
        ])
        self.assertEqual(list(windows.bound(cmds, replies[1:], rules)), [])

    def test_gdiplus_shape_coverage(self):
        root = Path(__file__).parents[2]
        data = windows.cases((root / "cases/gdiplusline.txt").read_text(encoding="utf8"))
        gold = windows.cases((root / "golden/gdiplusline-32/stdout.txt").read_text(encoding="utf8"))
        self.assertEqual(list(data), list(gold))
        for case, (_, lines) in data.items():
            output = gold[case][1]
            self.assertLessEqual(sum(s.startswith("gppen ") for _, s in lines), 1, case)
            cmds = [(i, s.split()[4]) for i, s in lines if s.startswith("gpshape ")]
            results = [(i, s) for i, s in output if s.startswith(("shape ", "gpshape "))]
            pairs = [(*cmd, ln) for cmd, (ln, s) in zip(cmds, results, strict=True) if s == "shape 0 0"]
            hits = list(windows.bound(lines, output, windows.RULES["gdiplusline"]))
            self.assertCountEqual([(i, j) for name, i, j, _ in hits if name.startswith(("GdipDraw", "GdipFill"))],
                                  [(i, j) for i, _, j in pairs], case)
            self.assertEqual([(i, j) for name, i, j, _ in hits if name == "GdipSetWorldTransform"],
                             [(i, j) for i, matrix, j in pairs if matrix != "-"], case)

    def test_gdiplus_path_status_order(self):
        rules = windows.RULES["gdipluspath"]
        commands = [(2, "gpadd 0 line 1 2 3 4"), (3, "gpadd 0 lines 0"), (4, "gpadd 0 close")]
        answers = [(7, "add 0"), (8, "add 2"), (9, "add 0")]
        self.assertCountEqual(windows.bound(commands, answers, rules), [
            ("GdipAddPathLine", 2, 7, "add 0"),
            ("GdipAddPathLine2", 3, 8, "add 2"),
            ("GdipClosePathFigure", 4, 9, "add 0"),
        ])
        self.assertEqual(list(windows.bound(commands, answers[1:], rules)), [])
        answers[1] = (8, "gpadd nopath")
        self.assertEqual({ln for _, _, ln, _ in windows.bound(commands, answers, rules)}, {7, 9})

    def test_gdiplus_path_recorded_commands(self):
        root = Path(__file__).parents[2]
        inputs = windows.cases((root / "cases/gdipluspath.txt").read_text(encoding="utf8"))
        replies = windows.cases((root / "golden/gdipluspath-32/stdout.txt").read_text(encoding="utf8"))
        self.assertEqual(list(inputs), list(replies))
        for case, (_, lines) in inputs.items():
            output = replies[case][1]
            cmds = [i for i, s in lines if s.startswith("gpadd ")]
            results = [i for i, s in output if s.startswith("add ")]
            actual = [(j, k) for _, j, k, s in windows.bound(lines, output, windows.RULES["gdipluspath"])
                      if s.startswith("add ")]
            self.assertEqual(sorted(actual), list(zip(cmds, results, strict=True)), case)

    def test_gdiplus_draw_chain(self):
        def names(command, reply):
            return {name for name, *_ in windows.bound([(1, command)], [(2, reply)], windows.RULES["gdiplusdraw"])}

        create = {"GdipCreateImageAttributes"}
        self.assertEqual(names("gpattr 0 none", "attr 0 0"), create)
        self.assertEqual(names("gpattr 0 matrix", "attr 3 0"), create)
        self.assertEqual(names("gpattr 0 matrix", "attr 0 2"), create | {"GdipSetImageAttributesColorMatrix"})
        for reply in ("draw noattr", "draw 0 2", "draw 1 0", "draw 0", "draw 0 0 0"):
            self.assertEqual(names("gpdraw", reply), set())
        self.assertEqual(names("gpdraw", "draw 0 0"), {
            "GdipGetImageGraphicsContext", "GdipSetCompositingQuality", "GdipSetInterpolationMode",
            "GdipSetPixelOffsetMode", "GdipDrawImageRectRectI",
        })

    def test_gdiplus_draw_unique_replies(self):
        root = Path(__file__).parents[2]
        inputs = windows.cases((root / "cases/gdiplusdraw.txt").read_text(encoding="utf8"))
        replies = windows.cases((root / "golden/gdiplusdraw-32/stdout.txt").read_text(encoding="utf8"))
        self.assertEqual(list(inputs), list(replies))
        for case, (_, lines) in inputs.items():
            for op in ("attr", "draw"):
                commands = [s for _, s in lines if s.startswith("gp" + op + " ")]
                answers = [s for _, s in replies[case][1] if s.startswith(op + " ")]
                self.assertLessEqual(len(commands), 1, case)
                self.assertEqual(len(commands), len(answers), case)

    def test_gdiplus_brush_command_order(self):
        # The recorder labels every brush creation "brush", independent of slot.
        # Require a one-to-one match before attributing the first reply to slot 0.
        root = Path(__file__).parents[2]
        inputs = windows.cases((root / "cases/gdiplusbrush.txt").read_text(encoding="utf8"))
        replies = windows.cases((root / "golden/gdiplusbrush-32/stdout.txt").read_text(encoding="utf8"))
        self.assertEqual(list(inputs), list(replies))
        for case, (_, lines) in inputs.items():
            commands = [(n, s) for n, s in lines if s.startswith("gpbrush ")]
            output = replies[case][1]
            answers = [(n, s) for n, s in output if s.startswith("brush ")]
            self.assertEqual(len(commands), len(answers), case)
            for symbol, cmd, result, _ in windows.bound(lines, output, windows.RULES["gdiplusbrush"]):
                if symbol in {"GdipCreateTexture", "GdipCreateLineBrushI"}:
                    self.assertEqual(cmd, commands[0][0], case)
                    self.assertEqual(result, answers[0][0], case)

    def test_gdiplus_brush_types_and_outputs(self):
        def names(command, reply):
            return {name for name, *_ in windows.bound([(1, command)], [(2, reply)], windows.RULES["gdiplusbrush"])}

        matrix = " 0" + " 00000000" * 6
        gradient = "brushinfo 0 4 0" + " 00000000" * 4 + matrix
        texture = "brushinfo 0 2" + matrix
        self.assertIn("GdipGetLineRect", names("gpbrushinfo 0", gradient))
        self.assertNotIn("GdipGetTextureTransform", names("gpbrushinfo 0", gradient))
        self.assertIn("GdipGetTextureTransform", names("gpbrushinfo 0", texture))
        self.assertEqual(names("gpbrushinfo 0", texture[:-9]), set())
        self.assertEqual(names("gpbrushinfo 1", texture), set())
        self.assertEqual(names("gpbrush 0 linear", "brush 3"), {"GdipCreateLineBrushI"})
        self.assertEqual(names("gppaint 0 0", "paint nobrush"), set())
        self.assertEqual(names("gppaint 0 0", "paint 0 2"), set())
        self.assertIn("GdipFillRectangle", names("gppaint 0 0", "paint 0 0"))


    def test_gdiplus_bitmap_short_circuits(self):
        def results(command, reply):
            return {name for name, *_ in windows.bound([(1, command)], [(2, reply)], windows.RULES["gdiplus"])}

        self.assertEqual(results("gpwrite 0", "write 0 locked 1 1"), set())
        self.assertEqual(results("gpwrite 0", "write 2"), set())
        self.assertIn("GdipBitmapUnlockBits", results("gpwrite 0", "write 0 2"))
        self.assertEqual(results("gpget 0", "get 0"), set())
        self.assertEqual(results("gpget 0", "get 2"), {"GdipBitmapGetPixel"})
        self.assertEqual(results("gpinfo 0", "info 0026200a 1 1 palette 0 size 0"), set())
        self.assertIn("GdipGetImagePalette", results("gpinfo 0", "info 00030101 5 3 palette 0 2 2"))
        self.assertEqual(results("gpclear 0", "clear 2"), set())
        self.assertEqual(results("gpfill 0", "fill 0 2"), set())
        self.assertIn("GdipFillRectangleI", results("gpfill 0", "fill 0 0"))


    def test_gdiplus_matrix_results(self):
        def bound(command, reply):
            return {name for name, *_ in windows.bound([(1, command)], [(2, reply)], windows.RULES["gdiplusmat"])}

        self.assertEqual(bound("gpmatinv 0", "matinv 0 0 2"), {"GdipIsMatrixInvertible", "GdipInvertMatrix"})
        self.assertEqual(bound("gpmatinv 0", "matinv 0 1"), set())
        self.assertEqual(bound("gpmatinv 0", "gpmatinv nomatrix"), set())
        self.assertEqual(bound("gpmatmul 0 1 0", "matinv 0 1 0"), set())
        self.assertEqual(bound("gpmatrix 0", "matrix 0"), {"GdipCreateMatrix2"})
        self.assertEqual(bound("gpmatrix 0", "elements 0" + " 00000000" * 5), set())
        self.assertEqual(bound("gpmatrix 0", "elements 0" + " 00000000" * 6), {"GdipGetMatrixElements"})
        self.assertEqual(bound("gpmatpts 0 0 0", "pts 0 3f800000"), set())
        self.assertEqual(bound("gpmatpts 0 0 0", "pts 0 3f800000 00000000"), {"GdipTransformMatrixPoints"})

    def test_every_rule_binds_a_recorded_answer(self):
        root = Path(__file__).parents[2]
        self.assertEqual({rule[:2] for rule in windows.unbound(root, windows.RULES)}, UNBOUND)
        # (a label that stops before the line's end is dead unless the rule asks for whole lines)
        part = ("rootread12", "read old hr 00000000", "D3D12CreateRootSignatureDeserializer")
        whole = ("rootread12", "read old hr 00000000 made", "D3D12CreateRootSignatureDeserializer", True)
        self.assertEqual(windows.unbound(root, {"d3d12root": [part, whole]}), {part})

    def test_ole_x86_expression_order(self):
        root = Path(__file__).parents[2]
        rows = windows.ole_results.hresults(windows.probe_text(root, "ole"), windows.probe_output(root, "ole", "32"))
        self.assertEqual(len(rows), 63)
        self.assertEqual(len({api for api, *_ in rows}), 30)
        self.assertIn("IStream_Read", {api for api, *_ in rows})
        self.assertEqual([(line, ln, text[-8:]) for api, line, ln, text in rows if api == "SafeArrayPutElement"],
                         [(145, 68, "00000000"), (147, 69, "8002000b"),
                          (149, 70, "00000000"), (151, 71, "8002000b")])

    def test_ole_printed_values_have_matching_sources(self):
        root = Path(__file__).parents[2]
        rows = windows.reviewed_x86(root, "ole")
        calls = windows.probe_calls(root, "ole")
        for api, source, _, _ in rows:
            self.assertIn(source, calls[api.removeprefix("IStream_")])
        self.assertEqual(len({api for api, *_ in rows}), 47)
        self.assertEqual([(line, ln) for api, line, ln, _ in rows if api == "CoTaskMemAlloc"], [(132, 59)])
        self.assertEqual(sum(api == "VarAdd" for api, *_ in rows), 8)
        self.assertNotIn("SysFreeString", {api for api, *_ in rows})
        output = windows.probe_output(root, "ole", "32")
        source = windows.probe_text(root, "ole")
        for invalid in (output + [output[90]], [(ln, v.replace("mul 3*5 ", "mul 3*8 ")) for ln, v in output]):
            with self.assertRaises(ValueError):
                windows.ole_results.bind(source, invalid)

    def test_ole_rejects_missing_swapped_and_malformed_results(self):
        root = Path(__file__).parents[2]
        source = windows.probe_text(root, "ole")
        output = windows.probe_output(root, "ole", "32")
        self.assertIn(" = ", output[0][1])
        for altered in (output[1:], output[1::-1] + output[2:], [(1, output[0][1][:-1])] + output[1:]):
            with self.assertRaises(ValueError):
                windows.ole_results.hresults(source, altered)
        with self.assertRaises(ValueError):
            windows.ole_results.hresults(source.replace("lpVtbl->Read(s,", "lpVtbl->Read(c,"), output)

    def test_every_probe_rule_binds_a_recorded_answer(self):
        root = Path(__file__).parents[2]
        self.assertEqual(windows.probe_unbound(root), set())
        self.assertEqual(windows.probe_arches(root, "ddraw"), ("32", "64"))
        self.assertEqual(windows.probe_arches(root, "ddmode"), ("32",))
        bound = windows.probe_bound(
            root,
            "dxgienum",
            windows.PROBE_RULES["dxgienum"][0],
            "64",
        )
        self.assertEqual(len(bound), 1)
        self.assertEqual(bound[0][0], "IDXGIFactory1_EnumAdapters")

    def test_marker_probe_output_is_bound(self):
        root = Path(__file__).parents[2]
        bound32 = windows.probe_marker_bound(root, "ddapisweep", "32")
        bound64 = windows.probe_marker_bound(root, "ddapisweep", "64")
        self.assertEqual(len(bound32), 310)
        self.assertEqual(len(bound64), 306)
        self.assertEqual(len({row[0] for row in bound32}), 310)
        self.assertIn("DirectDrawEnumerateA", {row[0] for row in bound32})
        self.assertIn("IDirectDrawSurface7_SetPriority", {row[0] for row in bound32})
        self.assertNotIn("IDirectDrawSurface7_SetPriority", {row[0] for row in bound64})

    def test_docs_alone_have_no_weight(self):
        self.assertEqual(build.state({"doc": "p", "proof": "q"}, []), 0)
        self.assertEqual(build.state({"call": "p"}, []), 2)
        self.assertEqual(build.state({"lookup": "p"}, []), 1)
        for mode in ["truncated", "differ", "repeated", "unknown"]:
            self.assertEqual(build.state({}, [mode]), 3)
        for mode in ["same", "golden"]:
            self.assertEqual(build.state({}, [mode]), 4)

    def test_floor_tracks_each_name_and_architecture(self):
        build.check_floor(["a 32", "b 64"], ["a 32"])
        with self.assertRaisesRegex(ValueError, "a 64"):
            build.check_floor(["a 32", "b 64"], ["a 32", "a 64"])

    def test_architectures(self):
        self.assertEqual(list(windows.architectures("# x86 only")), ["32"])
        self.assertEqual(list(windows.architectures("# x64 only")), ["64"])
        self.assertEqual(list(windows.architectures("case both")), ["32", "64"])

    def test_expected_crash_prefix_policy(self):
        suite, arch = "d3d10draw", "32"
        status, final_case, digest, unrun = windows.EXPECTED_CRASHES[suite, arch]
        inputs = windows.cases(
            "case prior\ncommand\n"
            f"case {final_case}\ncommand\n"
        )

        def validate(
            output_cases,
            exit_status=str(status),
            source_hash=digest,
            header=f"kikizake {suite}",
            done=False,
        ):
            text = header + "\n" + "".join(f"case {case}\nresult\n" for case in output_cases)
            if done:
                text += "done\n"
            return windows.validate_crash_prefix(suite, arch, exit_status, source_hash, digest, text.encode(), inputs)

        self.assertEqual(validate(["prior", final_case]), (final_case, unrun))
        with self.assertRaisesRegex(ValueError, "exit status"):
            validate(["prior", final_case], str(status + 1))
        with self.assertRaisesRegex(ValueError, "case order"):
            validate(["prior"])
        with self.assertRaisesRegex(ValueError, "case order"):
            validate([final_case, "prior"])
        with self.assertRaisesRegex(ValueError, "source"):
            validate(["prior", final_case], source_hash="stale")
        with self.assertRaisesRegex(ValueError, "header"):
            validate(["prior", final_case], header=f"kikizake {suite}-64")
        with self.assertRaisesRegex(ValueError, "completed"):
            validate(["prior", final_case], done=True)
        unrun_inputs = windows.cases(
            "case prior\ncommand\n"
            f"case {final_case}\ncommand\n"
            "case unexpected-unrun\ncommand\n"
        )
        with self.assertRaisesRegex(ValueError, "unrun case suffix"):
            windows.validate_crash_prefix(
                suite,
                arch,
                str(status),
                digest,
                digest,
                (f"kikizake {suite}\ncase prior\nresult\ncase {final_case}\nresult\n").encode(),
                unrun_inputs,
            )

    def test_case_quality(self):
        for value in ["out golden", "out same", "out unknown"]:
            with self.assertRaises(ValueError):
                windows.trace_rows([(1, value), (2, "Arc(1) = 1")])
        self.assertEqual(windows.trace_rows([(1, "bad 3"), (2, "Arc(1) = 0")]), [])
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = ?")]), [])
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = 0"), (2, "out truncated")])[0][-1], "truncated")
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = 0"), (2, "out differ")])[0][-1], "differ")
        self.assertEqual(windows.trace_rows([(1, "Arc(1) = 0")])[0][-1], "same")

    def test_stale_input_is_rejected(self):
        h = "kikizake calls gdi-32 cases 123 src abc shirusu 444 stdout same events 12 other 0"
        for wrong in ["123", "abc", "444", "same", "other 0", "gdi-32"]:
            with self.assertRaises(ValueError):
                windows.check_header(h.replace(wrong, "X"), "gdi-32", "abc", "123", "444")
        windows.check_header(h, "gdi-32", "abc", "123", "444")

    def test_binding_needs_command_and_result(self):
        for cmd, out, n in [
            ("d2rot 0 0 0", "rot none", 0),
            ("d2rot 0 0 0", "rot ffff 0", 1),
            ("d2skew 0", "rot ffff 0", 0),
            ("d2rot 0", "skew 0000", 0),
        ]:
            self.assertEqual(len(list(windows.bound([(2, cmd)], [(3, out)], windows.RULES["d2d"]))), n)

    def test_inheritance_and_duplicates(self):
        x = "a\tmethod\tG\tIBase\tDraw\t\t"
        c = Catalog([x, x, "a\tbase\tG\tIChild\tIBase\tG\t"])
        self.assertEqual(c.resolve("IChild_Draw"), {("G", "IBase", "Draw")})
        self.assertEqual(len(c.entries), 1)
        self.assertEqual(c.entries["G", "IBase", "Draw"][3], 2)
        c = Catalog([
            "a\tfunction\tN.One\tApis\tGetDeviceID\tone.dll\tGetDeviceID",
            "a\tfunction\tN.Two\tApis\tGetDeviceID\ttwo.dll\tGetDeviceID",
        ])
        self.assertEqual(len(c.resolve("GetDeviceID")), 2)
        self.assertEqual(c.resolve("N.One.GetDeviceID"), {("N.One", "Apis", "GetDeviceID")})

    def test_no_comments_or_message_text(self):
        self.assertEqual(
            list(tokens('/* Arc(x) */ // RoundRect()\n print("BitBlt()"); PatBlt(0);')),
            [("print", "call", 2), ("PatBlt", "call", 2)],
        )

    def test_offline_index(self):
        with tempfile.TemporaryDirectory() as directory:
            temporary = Path(directory)
            root = temporary / "snapshot"
            root.mkdir()
            sha = build.snapshot(build.ROOT, "HEAD", root)
            report = temporary / "report"
            build.generate(root, sha, build.ROOT / "target" / "win32.tsv", report)
            html = (report / "index.html").read_text(encoding="utf8")
            data = html.split('<script id="data" type="application/json">')[1].split("</script>")[0]
            payload = json.loads(data)
            self.assertEqual(len(payload["rows"]), build.PIN["names"])
            self.assertIn("Windows.Win32.Graphics.Gdi.BitBlt", payload["details"])
            self.assertEqual(payload["version"], build.VERSION)
            for row in payload["rows"]:
                self.assertEqual(len(row), 12)
                self.assertEqual(row[9], row[10] > 0)
                self.assertEqual(row[10], len(row[11]))
            dxc_create = next(
                row
                for row in payload["rows"]
                if row[0] == "Graphics.Direct3D.Dxc" and row[2] == "DxcCreateInstance"
            )
            self.assertTrue(dxc_create[9])
            self.assertGreater(dxc_create[10], 0)
            self.assertIn(
                "tests/windows_dxc_api.rs",
                {source["source"] for source in dxc_create[11]},
            )
            self.assertIn('id="tests"', html)
            self.assertIn('value="present"', html)
            self.assertIn('value="absent"', html)
            self.assertIn("テスト存在 / ソース数", html)
            self.assertIn('href="api-tests.csv"', html)
            self.assertNotIn("/*LEDGER*/", html)

    def test_report_keys_and_counts(self):
        out = build.REPORT
        g = json.loads((out / "summary.json").read_text(encoding="utf8"))["groups"]["all"]
        with (out / "windows-api.csv").open(encoding="utf-8-sig", newline="") as f:
            rows = {r["id"]: r for r in csv.DictReader(f)}
        self.assertEqual(len(rows), build.PIN["names"])
        self.assertEqual(
            g["total"], sum(g[k] for k in "windows call_only lookup_only partial_only no_hit".split())
        )
        self.assertEqual(g["windows"], sum(r["status"] == build.TAGS[4] for r in rows.values()))
        with (out / "windows-evidence.csv").open(encoding="utf-8-sig", newline="") as f:
            obs = {(r["id"], r["arch"]) for r in csv.DictReader(f) if r["mode"] in ("golden", "same")}
        with (out / "api-tests.csv").open(encoding="utf-8-sig", newline="") as f:
            registered = {r["id"] for r in csv.DictReader(f) if r["id"]}
        with (out / "unobserved-x86.csv").open(encoding="utf-8-sig", newline="") as f:
            gaps = list(csv.DictReader(f))
        expected = {k for k in rows if (k, "32") not in obs}
        self.assertEqual(len(gaps), len(expected))
        self.assertEqual({r["id"] for r in gaps}, expected)
        self.assertEqual({r["id"] for r in gaps if r["registered"] == "1"}, expected & registered)
        for k, v in rows.items():
            self.assertEqual(v["status"] == build.TAGS[4], any((k, a) in obs for a in ["32", "64"]))
        self.assertEqual(rows["Windows.Win32.Graphics.Gdi.BitBlt"]["status"], build.TAGS[4])
        self.assertIn("runner/wicimage.c", rows["Windows.Win32.System.Com.ISequentialStream.Read"]["runner"])

    def test_pdb_utils_v1_presence_tracks_legacy_interface_calls(self):
        with (build.ROOT / "target" / "win32.tsv").open(encoding="utf8") as f:
            cat = Catalog(f)
        rows = build.test_presence(cat)
        symbols = {
            row[1]
            for row in rows
            if row[2] == "native-integration" and row[3] == "tests/windows_dxc_pdb_api.rs"
        }
        self.assertTrue(
            {
                "IDxcPdbUtils2_Load",
                "IDxcPdbUtils2_IsFullPDB",
            }
            <= symbols
        )
        # v1 getters are present only because the native test now calls them
        # through the separately created IDxcPdbUtils pointer.
        self.assertEqual(
            {symbol for symbol in symbols if symbol.startswith("IDxcPdbUtils_")},
            {
                "IDxcPdbUtils_Load",
                "IDxcPdbUtils_GetSourceCount",
                "IDxcPdbUtils_GetSource",
                "IDxcPdbUtils_GetSourceName",
                "IDxcPdbUtils_GetFlagCount",
                "IDxcPdbUtils_GetFlag",
                "IDxcPdbUtils_GetArgCount",
                "IDxcPdbUtils_GetArg",
                "IDxcPdbUtils_GetArgPairCount",
                "IDxcPdbUtils_GetArgPair",
                "IDxcPdbUtils_GetDefineCount",
                "IDxcPdbUtils_GetDefine",
                "IDxcPdbUtils_GetTargetProfile",
                "IDxcPdbUtils_GetEntryPoint",
                "IDxcPdbUtils_GetMainFileName",
                "IDxcPdbUtils_GetHash",
                "IDxcPdbUtils_GetName",
                "IDxcPdbUtils_GetVersionInfo",
                "IDxcPdbUtils_SetCompiler",
                "IDxcPdbUtils_CompileForFullPDB",
                "IDxcPdbUtils_OverrideArgs",
                "IDxcPdbUtils_OverrideRootSignature",
                "IDxcPdbUtils_IsFullPDB",
                "IDxcPdbUtils_GetFullPDB",
            },
        )
        self.assertTrue(
            all(
                len(cat.resolve(build.NATIVE_API_ALIASES.get(symbol, symbol))) == 1
                for symbol in symbols
            ),
            "PDB v1/v2 declaring-interface symbols must each resolve uniquely",
        )

    def test_api_test_presence_integrity_and_counts(self):
        with (build.ROOT / "target" / "win32.tsv").open(encoding="utf8") as f:
            cat = Catalog(f)
        rows = build.test_presence(cat)
        self.assertTrue(rows)
        self.assertEqual(len({tuple(row) for row in rows}), len(rows))

        api_ids = {build.api_id(key) for key in cat.entries}
        for api_id, symbol, source_type, source, suite, test_name, selector, resolution in rows:
            self.assertTrue(symbol and source and test_name)
            self.assertIn(source_type, {"windows-case", "native-integration"})
            if resolution == "resolved":
                self.assertIn(api_id, api_ids)
            else:
                self.assertEqual(source_type, "windows-case")
                self.assertIn(resolution, {"unmapped", "ambiguous"})
            if source_type == "native-integration":
                self.assertTrue((build.ROOT / source).is_file(), source)

        native = [r for r in rows if r[2] == "native-integration"]
        self.assertTrue(native)
        api_test_sources = {
            path.relative_to(build.ROOT).as_posix()
            for path in (build.ROOT / "tests").glob("windows_*_api.rs")
        }
        self.assertLessEqual(api_test_sources, set(build.NATIVE_API_TESTS))
        self.assertEqual(
            {r[3] for r in native},
            set(build.NATIVE_API_TESTS),
        )
        self.assertTrue(all(r[7] == "resolved" and r[0] for r in native))
        for source_name, catalog_name in build.NATIVE_API_ALIASES.items():
            alias_rows = [r for r in native if r[1] == source_name]
            matches = cat.resolve(catalog_name)
            self.assertEqual(len(alias_rows), 1)
            self.assertEqual(len(matches), 1)
            self.assertEqual(alias_rows[0][0], build.api_id(next(iter(matches))))

        columns = (
            "id symbol source_type source suite test_name selector resolution"
        )
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            build.csv_file(out, "api-tests", columns, rows)
            with (out / "api-tests.csv").open(encoding="utf-8-sig", newline="") as f:
                saved = list(csv.reader(f))
            self.assertEqual(saved[0], columns.split())
            self.assertEqual(saved[1:], [[str(value) for value in row] for row in rows])

    def test_gl_image_and_transcript_links(self):
        with (build.REPORT / "windows-evidence.csv").open(encoding="utf-8-sig", newline="") as f:
            rows = {
                r["id"].split(".")[-1]: r for r in csv.DictReader(f)
                if r["arch"] == "32" and r["mode"] == "golden" and ".OpenGL." in r["id"]
            }
        # One sample per API may come from an earlier matrix query. Verify
        # every GL recording before checking which links survived selection.
        images = set()
        first = {}
        for api, site, ln, result in windows.reviewed_x86(build.ROOT, "gl"):
            record = f"golden/probes/gl-32/stdout.txt#L{ln}"
            golden = record
            if result.startswith("image "):
                label = result.split()[1]
                golden = windows.gl_results.image_path(build.ROOT, result)
                self.assertEqual(golden, f"golden/probes/gl-32/{label}.png")
                images.add(label)
            first.setdefault(api, (site, record, golden, result))
        self.assertEqual(images, set(windows.gl_results.SHOTS))
        for api, (site, record, golden, result) in first.items():
            row = rows[api]
            if row["sample_suite"] != "probe/gl":
                self.assertEqual(row["sample_suite"], "opengl")
                self.assertGreaterEqual(int(row["cases"]), 2)
                self.assertTrue(row["record"].startswith("golden/opengl-32/stdout.txt#L"))
                continue
            self.assertEqual(row["input"], f"probes/src/gl.c#L{site}")
            self.assertEqual(row["record"], record)
            self.assertEqual(row["golden"], golden)
            self.assertEqual(row["sample_result"], result[:180])

    def test_behavioral_depth_is_distinct_cases(self):
        out = build.REPORT
        with (out / "windows-evidence.csv").open(encoding="utf-8-sig", newline="") as f:
            evidence = list(csv.DictReader(f))
        # occurrences count observations, cases count the distinct cases behind them: a case
        # exercising a name many times is still one case of behavioral depth
        for r in evidence:
            self.assertLessEqual(int(r["cases"]), int(r["occurrences"]))
            self.assertGreaterEqual(int(r["cases"]), 1)
        with (out / "windows-api.csv").open(encoding="utf-8-sig", newline="") as f:
            rows = {r["id"]: r for r in csv.DictReader(f)}
        depth = json.loads((out / "summary.json").read_text(encoding="utf8"))["behavioral_depth"]
        observed = sum(1 for r in rows.values() if r["status"] == build.TAGS[4])
        self.assertEqual(sum(depth.values()), observed)
        # an unobserved name has no depth; BitBlt's golden binding runs over many blend cases
        self.assertGreaterEqual(int(rows["Windows.Win32.Graphics.Gdi.BitBlt"]["x86_cases"]), 100)
        zero = [r for r in rows.values() if r["status"] != build.TAGS[4]]
        self.assertTrue(all(r["x86_cases"] == "0" and r["x64_cases"] == "0" for r in zero))


if __name__ == "__main__":
    unittest.main()
