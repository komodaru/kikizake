"""Direct3D 9 state-setter evidence from the x86 set-each recording.

SetRenderState, SetTextureStageState and SetSamplerState print nothing when
they succeed, so a generic output rule can never bind them. The set-each
case first programs every settable state to a distinctive value (0x1000 and
up, far from any default) and then reads every one back. A getter answer
equal to the programmed value is direct evidence that the setter executed
and took effect; the pairing below is validated exhaustively before any
setter is attested.
"""

APIS = {
    "rs": "IDirect3DDevice9_SetRenderState",
    "tss": "IDirect3DDevice9_SetTextureStageState",
    "ss": "IDirect3DDevice9_SetSamplerState",
}


def setters(case, lines, output):
    if case != "set-each":
        return []
    if len(lines) != 1041 or len(output) != 521:
        return []
    if lines[0][1] != "device swvp" or output[0][1] != "device ok":
        return []
    sets = lines[1:521]
    gets = lines[521:]
    replies = output[1:]
    if any(v.split()[1] != "set" for _, v in sets) or any(v.split()[1] != "get" for _, v in gets):
        return []
    rows = {}
    for (setln, setcmd), (_, getcmd), (ln, reply) in zip(sets, gets, replies):
        st = setcmd.split()
        gt = getcmd.split()
        if st[0] != gt[0] or st[0] not in APIS:
            return []
        # rs set <state> <value> / tss|ss set <index> <type> <value>; the get
        # repeats every argument but the value.
        if st[2:-1] != gt[2:]:
            return []
        try:
            value = int(st[-1], 0) & 0xFFFFFFFF
        except ValueError:
            return []
        want = " ".join(gt[0:1] + gt[2:]) + f" = {value:08x}"
        if reply != want:
            return []
        if st[0] not in rows:
            rows[st[0]] = (APIS[st[0]], setln, ln, reply)
    if len(rows) != 3:
        return []
    return list(rows.values())
