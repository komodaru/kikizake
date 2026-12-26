"""x86 Media Engine answers, including calls through the probe's M macro."""

from hashlib import sha256


SOURCE = "44e3c1ddc6c7ab776278d71289ea1efe3c7a52df69a7d8ef98b6681c0bc5619e"
_C = "f7c989aeba264f506db0d665c235dd35e327f3897b0e11bbea9fc59e9a92b809"

# The empty-state time is the synthetic stream position, not a host clock.
# The shared state() helper prints the five getters on three source lines.
_STATE = ((169, "GetReadyState"), (169, "IsPaused"), (169, "IsEnded"),
          (170, "IsSeeking"), (168, "GetCurrentTime"))
_ENGINE = (
    (14, "empty: ready 0 paused 1 ended 0 seeking 0 time 0.0", *_STATE),
    (15, "empty: duration nan 1, network 0, autoplay 0, loop 0, volume 1.00, muted 0, rate 1.00, video 0, audio 0",
     (242, "GetDuration"), (244, "GetNetworkState"), (244, "GetAutoPlay"), (244, "GetLoop"),
     (244, "GetVolume"), (244, "GetMuted"), (245, "GetPlaybackRate"), (245, "HasVideo"), (245, "HasAudio")),
    (17, "empty: OnVideoStreamTick 00000001", (250, "OnVideoStreamTick")),
    (19, "SetSource missing 00000000", (257, "SetSource")),
    (21, "missing: GetError 00000000 code 4", (261, "GetError")),
    (22, "missing: ready 0 paused 1 ended 0 seeking 0 time 0.0", *_STATE),
    (23, "SetSource 00000000", (276, "SetSource")),
    (33, "loaded: ready 4 paused 1 ended 0 seeking 0 time 0.0", *_STATE),
    (34, "loaded: duration 2.00, size 00000000 64x48, video 1, audio 0, network 1",
     (287, "GetDuration"), (288, "GetNativeVideoSize"), (289, "HasVideo"), (289, "HasAudio"),
     (290, "GetNetworkState")),
    (36, "loaded: TransferVideoFrame 00000000 top frame 0 bottom frame -1", (148, "TransferVideoFrame")),
    (37, "SetCurrentTime 00000000", (297, "SetCurrentTime")),
    (40, "seeked: OnVideoStreamTick 00000000 pts within a frame 0", (300, "OnVideoStreamTick")),
    (42, "Play 00000000", (307, "Play")),
    (50, "Play again 00000000", (322, "Play")),
    (52, "Pause 00000000", (326, "Pause")),
    (55, "Pause again 00000000", (329, "Pause")),
    (56, "SetVolume 00000000", (330, "SetVolume")),
    (57, "volume 0.50", (331, "GetVolume")),
    (58, "SetLoop 00000000 loop 1", (333, "SetLoop"), (334, "GetLoop")),
    (59, "SetAutoPlay 00000000 autoplay 1", (335, "SetAutoPlay"), (336, "GetAutoPlay")),
    (60, "Shutdown 00000000", (338, "Shutdown")),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mfengine source")
    if [ln for ln, _ in output] != list(range(1, 67)):
        raise ValueError("incomplete or reordered mfengine transcript")
    lines = source.splitlines()
    rows = []

    def add(number, expected, site, name, call):
        ln, text = output[number - 1]
        if text != expected or call not in lines[site - 1]:
            raise ValueError(f"unexpected mfengine result for {name} at {ln}")
        rows.append((name, site, ln, text))

    add(7, "MFCreateAttributes 00000000", 211, "MFCreateAttributes", "MFCreateAttributes(&attr, 1)")
    add(8, "attributes 3, format 00000000 87", 217, "IMFAttributes_GetCount", "GetCount(attr, &n)")
    add(12, "CreateInstance 00000000", 233, "IMFMediaEngineClassFactory_CreateInstance",
        "M(factory, 3, Create)(factory, 0, attr, &e)")
    add(21, "missing: GetError 00000000 code 4", 265, "IMFMediaError_GetErrorCode", "M(err, 3, C)(err)")
    add(66, "MFShutdown 00000000", 349, "MFShutdown", "MFShutdown()")
    for number, text, *sites in _ENGINE:
        for site, method in sites:
            token = "GetCurrentTime_" if method == "GetCurrentTime" else method
            obj = "engine" if method == "TransferVideoFrame" else "e"
            add(number, text, site, "IMFMediaEngine_" + method, f"M({obj}, {token}, ")
    return sorted(rows, key=lambda row: row[2])
