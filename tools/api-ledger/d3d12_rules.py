"""Direct3D 12 bindings to distinctive results in the existing Windows goldens.

The generic ``device12 ok`` result is deliberately not bound: it is also emitted
when the runner reuses its cached device, so it does not prove per-case creation.
"""

_COPY = (
    "ID3D12Device_CreateCommittedResource ID3D12Device_CheckFeatureSupport "
    "ID3D12Device_GetCopyableFootprints ID3D12CommandAllocator_Reset "
    "ID3D12GraphicsCommandList_Reset ID3D12GraphicsCommandList_CopyTextureRegion "
    "ID3D12GraphicsCommandList_ResourceBarrier ID3D12GraphicsCommandList_Close "
    "ID3D12CommandQueue_ExecuteCommandLists ID3D12Resource_Map "
    "ID3D12Resource_Unmap ID3D12CommandQueue_Signal ID3D12Fence_GetCompletedValue"
)

_CLEAR_COMMON = (
    "ID3D12Device_CreateCommittedResource ID3D12Device_CheckFeatureSupport "
    "ID3D12Device_GetCopyableFootprints ID3D12Device_CreateDescriptorHeap "
    "ID3D12DescriptorHeap_GetCPUDescriptorHandleForHeapStart "
    "ID3D12CommandAllocator_Reset ID3D12GraphicsCommandList_Reset "
    "ID3D12GraphicsCommandList_ResourceBarrier "
    "ID3D12GraphicsCommandList_CopyTextureRegion ID3D12GraphicsCommandList_Close "
    "ID3D12CommandQueue_ExecuteCommandLists ID3D12Resource_Map "
    "ID3D12Resource_Unmap ID3D12CommandQueue_Signal ID3D12Fence_GetCompletedValue"
)

RULES = {
    "d3d12": [
        ("footprint12", "fp", "ID3D12Device_GetCopyableFootprints"),
        ("alloc12", "alloc", "ID3D12Device_GetResourceAllocationInfo"),
        ("create12", "create hr", "ID3D12Device_CreateCommittedResource"),
        ("feature12", "fsup", "ID3D12Device_CheckFeatureSupport"),
        ("msq12", "msq", "ID3D12Device_CheckFeatureSupport"),
        ("incr12", "incr", "ID3D12Device_GetDescriptorHandleIncrementSize"),
        ("copy12", "copy", _COPY),
        (
            "clear12",
            "clear12",
            _CLEAR_COMMON
            + " ID3D12Device_CreateRenderTargetView "
            "ID3D12GraphicsCommandList_ClearRenderTargetView",
        ),
        (
            "cleardsv12",
            "cleardsv12",
            _CLEAR_COMMON
            + " ID3D12Device_CreateDepthStencilView "
            "ID3D12GraphicsCommandList_ClearDepthStencilView",
        ),
        ("heap12", "heap12 hr", "ID3D12Device_CreateHeap"),
        ("dheap12", "dheap12 hr", "ID3D12Device_CreateDescriptorHeap"),
        ("queue12", "queue12 hr", "ID3D12Device_CreateCommandQueue"),
        (
            "cmdlist12",
            "cmdlist12 allocator hr",
            "ID3D12Device_CreateCommandAllocator",
        ),
        (
            "cmdlist12",
            "cmdlist12 hr",
            "ID3D12Device_CreateCommandAllocator ID3D12Device_CreateCommandList",
        ),
        ("qheap12", "qheap12 hr", "ID3D12Device_CreateQueryHeap"),
        ("fence12", "fence12 hr", "ID3D12Device_CreateFence"),
        (
            "placed12",
            "placed12 heap hr",
            "ID3D12Device_CreateHeap",
        ),
        (
            "placed12",
            "placed12 hr",
            "ID3D12Device_CreateHeap ID3D12Device_CreatePlacedResource",
        ),
        ("rootsig12", "rs hr", "D3D12SerializeVersionedRootSignature"),
        # Only the success line carries the blob size; failure lines end at the
        # hr. The serialized bytes printed after it are read through the pointer.
        (
            "rootsig12",
            r"rs hr 00000000 size [0-9a-f]+",
            "ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize",
            True,
        ),
        ("rootsig12", "rsmake hr", "ID3D12Device_CreateRootSignature"),
        ("featscan12", "feat size", "ID3D12Device_CheckFeatureSupport"),
        ("committed12", "committed12 hr", "ID3D12Device_CreateCommittedResource"),
        ("heapx12", "heapx12 hr", "ID3D12Device_CreateHeap"),
    ],
    "d3d12rm": [
        (
            "clear12",
            "clear12 hr",
            "ID3D12Device_CreateCommittedResource",
        ),
    ],
    # (whole lines: the runner's lines here do not end in a value)
    "d3d12root": [
        ("rootser12 old", "ser hr 00000000 blob made error (?:made|null|kept)", "D3D12SerializeRootSignature", True),
        ("rootser12 new", "ser hr 00000000 blob made error (?:made|null|kept)", "D3D12SerializeVersionedRootSignature", True),
        (
            "rootread12",
            "read old hr 00000000 made",
            "D3D12CreateRootSignatureDeserializer ID3D12RootSignatureDeserializer_GetRootSignatureDesc",
            True,
        ),
        (
            "rootread12",
            "own [123]",
            "D3D12CreateVersionedRootSignatureDeserializer "
            "ID3D12VersionedRootSignatureDeserializer_GetUnconvertedRootSignatureDesc",
            True,
        ),
        (
            "rootread12",
            "at [123] hr 00000000 (?:own|made)",
            "ID3D12VersionedRootSignatureDeserializer_GetRootSignatureDescAtVersion",
            True,
        ),
    ],
}
