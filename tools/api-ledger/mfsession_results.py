"""Topology, event and playback results from the recorded x86 MF session."""

from hashlib import sha256
import re


SOURCE = "2f4cd65144a7ab29c64bff794064db1462ea33af0f83358051eb7eba8cc628a3"
_C = "64324d7fd67d584db3bcec83ff1116cb8de60e3d5c437b75132fa50f414e8151"

# Site numbers refer to the calls, including getters whose output variables
# are used in a later printf. No node ID, window value or elapsed time.
_REPLIES = (
    (1, "MFStartup 0", 466),
    (2, "MFCreateTopology 0", 86),
    (10, "connect source-transform 0", 107),
    (11, "connect transform-tee 0", 108),
    (12, "connect tee:1-output 0", 109),
    (14, "connect transform-source 0", 111),
    (15, "tee outputs 2, output inputs 1", 113, 114),
    (17, "tee output 1: 0 is the output 1 at 0", 122),
    (18, "output's input: 0 is the tee 1 at 1", 126),
    (25, "nodes 4", 133),
    (27, "by id: 0 1", 140),
    (29, "source nodes 1", 147),
    (30, "output nodes 1, the output 1", 151, 153),
    (31, "clone 0: nodes 4, node by id new 1", 161, 163, 165),
    (32, "clone's transform output 0 type 3", 169, 171),
    (33, "clone's source stream id 7", 181),
    # Only the first call in each pair succeeds.
    (34, "disconnect 0 again 0xc00d36d5", 187),
    (35, "RemoveNode 0 again 0x80070057", 190),
    (36, "Clear 0", 193),
    (37, "nodes 0", 194),
    (38, "MFCreateCollection 0", 202),
    (40, "MFCreateMediaEvent 0", 217),
    (42, "MFCreateMediaSession 0", 327),
    (45, "Pause before a topology 0", 333),
    (47, "source 0", 314),
    (48, "stream 0: video 1 selected 1", 280, 284),
    (49, "SetTopology 0", 338),
    (54, "caps 0x73", 340),
    (55, "display control 0", 343),
    (56, "  window ours 1, native 0 64x48", 347, 349),
    (57, "  SetVideoPosition 0", 352),
    (60, "GetClock 0", 370),
    (61, "  presentation clock 1, state 0", 373, 375),
    (62, "Start 0", 381),
    (66, "  clock state 1", 385),
    (73, "Start at 500 ms 0", 399),
    (76, "Pause 0", 401),
    (80, "Pause again 0", 408),
    (82, "Stop 0", 410),
    (84, "  stopped at 0: 1", 414),
    (85, "Close 0", 417),
    (88, "Start after Close 0", 419),
    (90, "Shutdown 0", 421),
    (92, "released 0", 432),
    (93, "BeginGetEvent 0, again 0xd36d8", 440, 441),
    (95, "source 0", 314),
    (96, "stream 0: video 1 selected 1", 280, 284),
)

# show() reads the event's type and value. Nonzero status values distinguish
# GetStatus from the zero initializer. Event status is not the initiating
# method's HRESULT (e.g. Pause on line 333).
_EVENTS = (
    (41, "Started 0x80004005 vt 19", 40),
    (46, "Paused 0xc00d36b2 vt 0", 40),
    (50, "TopologySet 0 vt 13 topology 1", 53),
    (51, "112 0 vt 0"),
    (52, "CapabilitiesChanged 0 caps 0x73 delta 0x73 vt 0", 46, 47),
    (53, "TopologyStatus 0 status 100 vt 13 topology 1", 45, 53),
    (63, "TopologyStatus 0 status 200 vt 13 topology 1", 45, 53),
    (64, "CapabilitiesChanged 0 caps 0x77 delta 0x4 vt 0", 46, 47),
    (65, "Started 0 vt 0"),
    (67, "EndOfPresentation 0 vt 0"),
    (68, "TopologyStatus 0 status 400 vt 13 topology 1", 45, 53),
    (69, "CapabilitiesChanged 0 caps 0x73 delta 0x4 vt 0", 46, 47),
    (70, "Ended 0 vt 0"),
    (74, "CapabilitiesChanged 0 caps 0x77 delta 0x4 vt 0", 46, 47),
    (75, "Started 0 vt 0"),
    (77, "CapabilitiesChanged 0 caps 0x73 delta 0x4 vt 0", 46, 47),
    (78, "Paused 0 vt 0"),
    (81, "Paused 0xc00d36b2 vt 0", 40),
    (83, "Stopped 0 vt 0"),
    (86, "CapabilitiesChanged 0 caps 0x70 delta 0x3 vt 0", 46, 47),
    (87, "Closed 0 vt 0"),
    (89, "Started 0xc00d36b2 vt 0", 40),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mfsession source")
    if [ln for ln, _ in output] != list(range(1, 99)):
        raise ValueError("incomplete or reordered mfsession transcript")
    lines = source.splitlines()
    rows = []

    def reply(number, expected, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected mfsession reply at {ln}")
        for site in sites:
            if site == 202:
                if '"MFCreateCollection"' not in lines[199] or "create_collection(&col)" not in lines[201]:
                    raise ValueError("missing collection factory call")
                api = "MFCreateCollection"
            else:
                calls = re.findall(r"\b((?:I?MF|IUnknown_)\w+)\(", lines[site - 1])
                if len(calls) != 1:
                    raise ValueError(f"ambiguous mfsession call at {site}")
                api = calls[0]
            rows.append((api, site, ln, text))

    for k in range(4):
        reply(3 + k, f"node {k}: 0 type {k} inputs 0 outputs 0 id 1", 89, 91, 93, 94, 96)
        reply(20 + k, f"AddNode {k} 0", 130)
    for args in _REPLIES:
        reply(*args)
    for number, event, *sites in _EVENTS:
        reply(number, "  event " + event, 39, 50, *sites)
    return sorted(rows, key=lambda row: row[2])
