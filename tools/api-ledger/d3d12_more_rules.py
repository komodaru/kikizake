"""Additional reviewed bindings for Direct3D 12 cases."""

RULES = {
    "d3d12rm": [
        # The distinctive result follows a successful ID3D12Device QueryInterface.
        # RemoveDevice itself is called through a raw vtable slot and has no
        # source-resolvable symbol in the runner.
        ("remove12", "remove12 ok", "ID3D12Device_QueryInterface", True),
    ],
}
