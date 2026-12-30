"""Direct3D 10 pipeline-state evidence from pinned x86 transcripts.

State creation, state setters, and draw calls print nothing on success in
runner/d3dres.c. The cases pinned here are reviewed recordings whose readback
pixels causally require every attested call: the shader commands create and
immediately bind the shader, the state commands create and immediately bind
the state object, and removing or skipping the attested call changes the
exact pixels that were read back. Each pin is the SHA-256 of the complete
ordered command/result transcript, so a regenerated case or golden cannot
silently change the meaning of the evidence; it fails loudly for review.

Ordinals are one-based positions in the case's command and output streams.
"""

from hashlib import sha256


def _digest(lines, output):
    text = "\n".join(c for _, c in lines) + "\0" + "\n".join(t for _, t in output)
    return sha256(text.encode()).hexdigest()


# (suite, case) -> (digest, commands, outputs, [(api, command ordinal, output ordinal)])
PINS = {
    # tri-0: one textured triangle. Its exact nonzero pixels need both shaders
    # (created and bound by the shader commands), the input layout feeding the
    # vertex buffer, the render-target binding receiving the pixels, the
    # vertex-buffer/topology bindings, and the Draw call itself.
    ("d3d10draw", "tri-0"): (
        "b6b736ecb2c14dc589d5ab0a1b9bbb8a8f55684102ee3015779b716e97ee0e2d",
        24,
        20,
        [
            ("ID3D10Device_CreateVertexShader", 6, 5),
            ("ID3D10Device_VSSetShader", 6, 5),
            ("ID3D10Device_CreatePixelShader", 7, 5),
            ("ID3D10Device_PSSetShader", 7, 5),
            ("ID3D10Device_CreateInputLayout", 8, 5),
            ("ID3D10Device_IASetInputLayout", 8, 5),
            ("ID3D10Device_OMSetRenderTargets", 5, 5),
            ("ID3D10Device_IASetVertexBuffers", 23, 5),
            ("ID3D10Device_IASetPrimitiveTopology", 23, 5),
            ("ID3D10Device_Draw", 23, 5),
        ],
    ),
    # ids-4-3-3: the vertex shader expands each triangle by SV_InstanceID; the
    # sparse nonzero floats in the first readback are the positions of three
    # instances, so they exist only because DrawInstanced launched them.
    ("d3d10draw", "ids-4-3-3"): (
        "03c382d10f60e3d8a423525c3e71b07d87968d27d2afbcb73e82a08fab814b91",
        22,
        7,
        [
            ("ID3D10Device_DrawInstanced", 14, 5),
        ],
    ),
    # scissor-0-1: the second rast command creates and binds the state whose
    # scissor enable is 1, and the scissor command sets the rectangle. The
    # readback rows are nonzero only inside that rectangle, which requires
    # both the enabled rasterizer state and the rectangle.
    ("d3d10draw", "scissor-0-1"): (
        "9fb1c66140c2c6346345c8f13f717353dca9fc8a7a7e131176b833d4bd5d2616",
        18,
        12,
        [
            ("ID3D10Device_CreateRasterizerState", 11, 8),
            ("ID3D10Device_RSSetState", 11, 8),
            ("ID3D10Device_RSSetScissorRects", 12, 8),
        ],
    ),
    # viewport-2: the second viewport command replaces the full-window
    # viewport with a negative-offset one. The shifted, clipped output rows
    # match exactly that replacement, so the setter ran and took effect.
    ("d3d10draw", "viewport-2"): (
        "a38bc7eff068f7668a861072fa602a24638d20df1935daaca60a67c827ad9653",
        16,
        12,
        [
            ("ID3D10Device_RSSetViewports", 11, 5),
        ],
    ),
    # blend-28-1: each clear establishes a known destination color and each
    # blend1 command creates and binds a different blend state before a draw.
    # The readback pixels are the blended combinations of source and
    # destination, not either operand alone: they require the clear, the
    # created blend state, and its binding.
    ("d3d10draw", "blend-28-1"): (
        "9c3c0f9016e46b18dd9ccf67adb3334185fb25439d502677ab9c60fcf225be2d",
        100,
        29,
        [
            ("ID3D10Device_ClearRenderTargetView", 10, 5),
            ("ID3D10Device_CreateBlendState", 11, 5),
            ("ID3D10Device_OMSetBlendState", 11, 5),
        ],
    ),
    # probe-depth-alone: the depth buffer is cleared to 1.0 and the depthst
    # command creates and binds a state with depth writes enabled. The
    # readback shows the triangle's 0.375 depth over the 1.0 background: the
    # background requires the clear, the written values require the created
    # depth state and its binding.
    ("d3d10draw", "probe-depth-alone"): (
        "714a7809b553f1924a2ad7f6d8e2a46a3a0bf96e5ca12a61776ac46a74a51de9",
        16,
        12,
        [
            ("ID3D10Device_ClearDepthStencilView", 4, 5),
            ("ID3D10Device_CreateDepthStencilState", 6, 5),
            ("ID3D10Device_OMSetDepthStencilState", 6, 5),
        ],
    ),
    # ld-2: the pixel shader loads texels from the initialized texture. The
    # readback rows reproduce that texture's exact input bytes, which reach
    # the shader only through the bound shader-resource view.
    ("d3d10draw", "ld-2"): (
        "799434484e41ceed55a486ef449730ac0ca8b80bd7354310f76bb63aad4ddc0d",
        17,
        10,
        [
            ("ID3D10Device_PSSetShaderResources", 7, 7),
        ],
    ),
    # sample-1-0: the pixel shader samples the initialized texture through
    # the sampler created and bound by the samp command. Without a bound
    # sampler the sample instruction returns zero (probe-sample-nosampler);
    # the nonzero filtered rows require both the creation and the binding.
    ("d3d10draw", "sample-1-0"): (
        "003eae0603a1d905df30cc615f29a41c69bd591f7dcd738ab1f3769e5e581eaa",
        19,
        22,
        [
            ("ID3D10Device_CreateSamplerState", 8, 7),
            ("ID3D10Device_PSSetSamplers", 8, 7),
        ],
    ),
    # resolve-28: a multisample texture is cleared to one color, resolved
    # into a non-multisample texture, and read back; then cleared to a
    # distinct second color and resolved again. Both readbacks show exactly
    # the clear color of their cycle, so each clear wrote the source and
    # each resolve carried it into the destination.
    ("d3d10res", "resolve-28"): (
        "8b0f0719479031622d7059c1d720b1c731e6ab4ba0a8d8a355b033ee00c921e1",
        10,
        10,
        [
            ("ID3D10Device_ClearRenderTargetView", 5, 6),
            ("ID3D10Device_ResolveSubresource", 6, 6),
            ("ID3D10Device_ClearRenderTargetView", 8, 9),
            ("ID3D10Device_ResolveSubresource", 9, 9),
        ],
    ),
    # seq-3: the first read of the 1D texture reproduces exactly the bytes
    # the texture was initialized with. runner/d3dres.c prints those rows
    # only while the staging copy is mapped, so the read evidences
    # ID3D10Texture1D::Map on the staging resource.
    ("d3d10res", "seq-3"): (
        "bde1c81f1835de13c035f80816ed2db0de1eecf5c3e2580c29a17e6362101658",
        17,
        33,
        [
            ("ID3D10Texture1D_Map", 6, 11),
        ],
    ),
    # view-b-bufex: dimension BUFFEREX exists only in D3D10.1, so op_view
    # takes the device10_1 path and echoes D3D10_SHADER_RESOURCE_VIEW_DESC1.
    # The first successful result echoes the exact format, dimension, offset,
    # width and flags of its command, proving both the 10.1 creation and the
    # GetDesc1 readback of the same values.
    ("d3d10res", "view-b-bufex"): (
        "fd9080fd1399cd928cbe6d851b370cbf3b8c06eef9480fe3bbc4160bda55b795",
        182,
        182,
        [
            ("ID3D10Device1_CreateShaderResourceView1", 3, 3),
            ("ID3D10ShaderResourceView1_GetDesc1", 3, 3),
        ],
    ),
}


def bind(suite, case, lines, output):
    key = (suite, case)
    if key not in PINS:
        return []
    digest, ncommands, noutputs, spec = PINS[key]
    if len(lines) != ncommands or len(output) != noutputs or _digest(lines, output) != digest:
        raise ValueError(f"unreviewed Direct3D 10 recording: {suite}/{case}")
    rows = []
    for api, command, reply in spec:
        rows.append((api, lines[command - 1][0], *output[reply - 1]))
    return rows
