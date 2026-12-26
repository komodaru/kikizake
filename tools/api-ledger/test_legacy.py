"""Offline tests for the supplemental source parsers and declared cases."""

import unittest

import legacy
import legacy_observed


def decl(name, parent, methods):
    return f"DECLARE_INTERFACE_({name}, {parent}) {{\n" + "".join(
        f"STDMETHOD({n})(THIS) PURE;\n" for n in methods
    ) + "}\n"


class Legacy(unittest.TestCase):
    def test_complete_cases_and_extended_result_rules(self):
        text = "case first\ncall 1\nend\ncase cut\ncall 2\n"
        rules = [("call", "value", "A", True)]
        self.assertEqual(list(legacy.declarations(text, rules, {"call": {"B"}})),
                         [("A", "first", 2), ("B", "first", 2)])

    def test_invalid_case_is_excluded(self):
        result = legacy_observed.blocks("case one\nd3ddev ok\nbad line 4\ndone\n", inputs=False)
        self.assertEqual(result, {"one": []})

    def test_inherited_slots_keep_declaring_interface(self):
        text = decl("IDDraw", "IUnknown", (*legacy.BASE, "Blt"))
        text += decl("IDDraw2", "IDDraw", (*legacy.BASE, "Blt", "Lock"))
        text += decl("IDOther", "IUnknown", (*legacy.BASE, "Blt"))
        self.assertEqual(legacy.header_names(text), {("IDDraw", "Blt"), ("IDDraw2", "Lock"), ("IDOther", "Blt")})
        with self.assertRaisesRegex(ValueError, "ambiguous interface layout"):
            legacy.header_names(text.replace("STDMETHOD(Blt)", "STDMETHOD(Clear)", 1))

    def test_desktop_and_wgl_scope(self):
        registry = """<registry>
          <feature api="gl" number="1.0"><require><command name="glGetError"/></require></feature>
          <feature api="gl" number="2.0"><require><command name="glCreateShader"/></require></feature>
          <feature api="gles2" number="1.0"><require><command name="glEs"/></require></feature>
          <feature api="wgl" number="1.0"><require><command name="wglMakeCurrent"/>
            <command name="SwapBuffers"/><command name="wglUseFontBitmaps"/>
            <command name="wglUseFontBitmapsA"/></require></feature>
          <extensions><extension name="WGL_Sample"><require><command name="wglSample"/></require></extension></extensions>
        </registry>"""
        self.assertEqual(legacy.xml_names(registry, "gl", (1, 1)), {("", "glGetError")})
        self.assertEqual(legacy.xml_names(registry, "wgl", (1, 0)), {("", "wglMakeCurrent"), ("", "wglUseFontBitmapsA")})

    def test_native_binding_rejects_ambiguous_and_stale_records(self):
        source = b"case one\nd3d 7\nd3ddev rgb 32 20 20\nend\n"
        declarations = [("direct3d-1-7:IDirect3D7.CreateDevice", "one", 3)]
        path = "cases/d3d7.txt"
        sources = {"runner/d3d7.c": b"reviewed runner"}
        stamp = legacy_observed.source_digest(path, source, sources).encode()
        files = {
            "golden/d3d7-32/src": stamp,
            "golden/d3d7-32/exit": b"0",
            "golden/d3d7-32/stdout.txt": b"kikizake d3d7\ncase one\nd3ddev hr 80000000\ndone\n",
        }
        rows, status = legacy_observed.collect("d3d7", path, source, declarations, files.__getitem__, sources)
        self.assertEqual(list(rows), [("direct3d-1-7:IDirect3D7.CreateDevice", "32")])
        self.assertEqual([row[2] for row in status], ["same source"])
        files["golden/d3d7-32/stdout.txt"] = b"kikizake d3d7\ncase one\nd3ddev surface hr 80000000\ndone\n"
        self.assertFalse(legacy_observed.collect("d3d7", path, source, declarations, files.__getitem__, sources)[0])
        files["golden/d3d7-32/src"] = b"stale"
        rows, status = legacy_observed.collect("d3d7", path, source, declarations, files.__getitem__, sources)
        self.assertEqual(rows, {})
        self.assertEqual(status[0][2], "unverified")

    def test_directdraw_requires_exact_return_cardinality(self):
        calls = [(2, "ddblt 0 0"), (3, "ddfast 0 0")]
        results = [(5, "ret 88760000"), (6, "ret 00000000")]
        declared = [("directdraw:IDirectDrawSurface7.Blt", "one", 2)]
        self.assertEqual(list(legacy_observed.match("ddraw", calls, results, declared)), [
            ("directdraw:IDirectDrawSurface7.Blt", 5, "ret 88760000"),
        ])
        self.assertEqual(list(legacy_observed.match("ddraw", calls, results[:1], declared)), [])

    def test_bias_toward_explicit_version_and_complete_case(self):
        text = (
            "case one\nd3d 7\nd3ddev rgb 32 20 20\nd3d 2\nd3ddev rgb 32 20 20\nend\n"
            "case no-device-type\nd3ddev rgb 32 20 20\nend\n"
            "case legacy-type\nd3d 1\nd3ddev rgb 32 20 20\nend\n"
            "case incomplete\nd3d 7\nd3ddev rgb 32 20 20\n"
        )
        self.assertEqual(list(legacy.checked_declarations("d3d7", text, [])), [
            ("direct3d-1-7:IDirect3D7.CreateDevice", "one", 3),
            ("direct3d-1-7:IDirect3D2.CreateDevice", "one", 5),
        ])


if __name__ == "__main__":
    unittest.main()
