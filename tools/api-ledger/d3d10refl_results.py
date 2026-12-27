"""Direct answers from the x86 shader reflection probe, by stage and receiver."""

from hashlib import sha256


SOURCE = "cd065b6e19f60d4ab513d72127e25106b0f87239304c9eb614b89be51447aa02"
_C = "ff9bcdd4dfae4148ff72dec2285bab3f1ada94934a6ea287feeba23710f10cfc"
_OUTPUT = "f92c81f31e70ade1b982e0ed7ba7a68ba564da4bd750ea24e8b8e4dcb3b2a60c"


def bind(source, output):
    if sha256(source.encode()).hexdigest() != _C:
        raise ValueError("unreviewed shader reflection call sites")
    lines = [line for _, line in output]
    if ([n for n, _ in output] != list(range(1, 58))
            or sha256("\n".join(lines).encode()).hexdigest() != _OUTPUT):
        raise ValueError("unreviewed shader reflection answers")

    rows = []
    # Both stages have the same Scene layout. The pixel shader also binds
    # a sampler and a texture, shifting its input and output descriptions.
    for offset, resources, inputs, outputs in (
        (0, (20,), (21, 22, 23), (24, 25, 26)),
        (28, (20, 21, 22), (23, 24, 25), (26,)),
    ):
        def record(api, site, numbers):
            for n in numbers:
                rows.append((api, site, *output[offset + n - 1]))

        record("D3D10CompileShader", 56, (1,))
        record("D3D10ReflectShader", 63, (2,))
        record("ID3D10ShaderReflection_GetDesc", 67, (3,))
        record("ID3D10ShaderReflectionConstantBuffer_GetDesc", 74, (4,))
        record("ID3D10ShaderReflection_GetConstantBufferByName", 77, (5,))
        record("ID3D10ShaderReflectionVariable_GetDesc", 82, (6, 8, 16))
        record("ID3D10ShaderReflectionType_GetDesc", 44, (7, 9, 11, 13, 15, 17))
        record("ID3D10ShaderReflectionType_GetMemberTypeName", 49, (10, 12, 14))
        record("ID3D10ShaderReflection_GetResourceBindingDesc", 95, resources)
        record("ID3D10ShaderReflection_GetInputParameterDesc", 103, inputs)
        record("ID3D10ShaderReflection_GetOutputParameterDesc", 103, outputs)
    return sorted(rows, key=lambda row: row[2])
