"""D3D11 bindings from completed prefixes of crash-tail Windows goldens.

Validate d3d11draw only before probe-topology-33 and d3d11res only before
x86-usageff-0; neither tail case is evidence.
"""

RULES = {
    "d3d11draw": [
        ("device11", "device11 failed", "D3D11CreateDevice"),
        ("device11", "rtv =", "D3D11CreateDevice"),
        ("buf", "buf hr", "ID3D11Device_CreateBuffer"),
        ("buf", "buf =", "ID3D11Device_CreateBuffer ID3D11Buffer_GetDesc"),
        ("srv", "srv hr", "ID3D11Device_CreateShaderResourceView"),
        ("srv", "srv =", "ID3D11Device_CreateShaderResourceView ID3D11ShaderResourceView_GetDesc"),
        ("rtv", "rtv hr", "ID3D11Device_CreateRenderTargetView"),
        ("rtv", "rtv =", "ID3D11Device_CreateRenderTargetView ID3D11RenderTargetView_GetDesc"),
        ("dsv", "dsv hr", "ID3D11Device_CreateDepthStencilView"),
        ("dsv", "dsv =", "ID3D11Device_CreateDepthStencilView ID3D11DepthStencilView_GetDesc"),
        ("uav", "uav hr", "ID3D11Device_CreateUnorderedAccessView"),
        ("uav", "uav =", "ID3D11Device_CreateUnorderedAccessView ID3D11UnorderedAccessView_GetDesc"),
        ("layout", "layout hr", "ID3D11Device_CreateInputLayout"),
        ("draw", "draw hr", "ID3D11Device_CreateBuffer"),
        (
            "read",
            "read",
            "ID3D11DeviceContext_CopySubresourceRegion ID3D11DeviceContext_Map ID3D11DeviceContext_Unmap",
        ),
    ],
    "d3d11res": [
        ("device11", "device11 failed", "D3D11CreateDevice"),
        (
            "device11",
            r"fmt \d+ [0-9a-fA-F]+ [0-9a-fA-F]+ [0-9a-fA-F]+ [0-9a-fA-F]+ ms",
            "D3D11CreateDevice",
        ),
        (
            "fmt",
            r"fmt \d+ [0-9a-fA-F]+ [0-9a-fA-F]+ [0-9a-fA-F]+ [0-9a-fA-F]+ ms",
            "ID3D11Device_CheckFormatSupport ID3D11Device_CheckFeatureSupport ID3D11Device_CheckMultisampleQualityLevels",
        ),
        ("buf", "buf hr", "ID3D11Device_CreateBuffer"),
        ("buf", "buf =", "ID3D11Device_CreateBuffer ID3D11Buffer_GetDesc"),
        ("srv", "srv hr", "ID3D11Device_CreateShaderResourceView"),
        ("srv", "srv =", "ID3D11Device_CreateShaderResourceView ID3D11ShaderResourceView_GetDesc"),
        ("rtv", "rtv hr", "ID3D11Device_CreateRenderTargetView"),
        ("rtv", "rtv =", "ID3D11Device_CreateRenderTargetView ID3D11RenderTargetView_GetDesc"),
        ("dsv", "dsv hr", "ID3D11Device_CreateDepthStencilView"),
        ("dsv", "dsv =", "ID3D11Device_CreateDepthStencilView ID3D11DepthStencilView_GetDesc"),
        ("uav", "uav hr", "ID3D11Device_CreateUnorderedAccessView"),
        ("uav", "uav =", "ID3D11Device_CreateUnorderedAccessView ID3D11UnorderedAccessView_GetDesc"),
        (
            "read",
            "read",
            "ID3D11DeviceContext_CopySubresourceRegion ID3D11DeviceContext_Map ID3D11DeviceContext_Unmap",
        ),
    ],
}
