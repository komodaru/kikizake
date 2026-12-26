"""Bind successful, directly observed calls in the published x86 msgwait probe."""

from hashlib import sha256


SOURCE = "e778792997ce01fea5dfbb218dc3a55d1fb8d4cd21052df1c0947929026ba124"
# The probe stamp also covers build inputs. Pin the C text separately so a
# changed branch, assignment or printf argument invalidates the site map.
_C_SHA256 = "d7a9d7de1c83c707ae9db4cf706f440aca1a6eb8ed61dc35c3c5e4f2fd695d40"

# Check the whole transcript in order, including the uncredited controls.
# A window comparison alone can equate two NULLs. The dialog's explicit
# non-NULL check guards all the replies following it.
_TRANSCRIPT = (
    ("nothing queued: timeout",),
    ("posted, mask QS_TIMER: timeout",),
    ("posted, mask QS_KEY: timeout",),
    ("posted, mask QS_POSTMESSAGE: 1", "MsgWaitForMultipleObjects", 98),
    ("posted again, same mask: 1", "MsgWaitForMultipleObjects", 100),
    ("Ex MWMO_INPUTAVAILABLE: 1", "MsgWaitForMultipleObjectsEx", 101),
    ("GetQueueStatus post: 00080008", "GetQueueStatus", 102),
    ("drained, QS_ALLINPUT: timeout",),
    ("event set and posted: 1", "MsgWaitForMultipleObjects", 107),
    ("event set, zero handles: timeout",),
    ("wait all, one set: timeout",),
    # The first wait timed out. Only the second printf reports a signalled wait.
    ("wait all, both set: timeout auto-reset now 0", "WaitForSingleObject", 117),
    ("timer, mask QS_TIMER: 0", "MsgWaitForMultipleObjects", 120),
    ("bad handle: failed err 6",),
    ("QueueUserWorkItem: 1", "QueueUserWorkItem", 130),
    ("work item ran: 0 value 1", "WaitForSingleObject", 131),
    ("long work item ran: 0", "WaitForSingleObject", 135),
    ("DdeInitialize: 0 inst 1", "DdeInitializeA", 139),
    ("DdeQueryString: 10 Sake Topic", "DdeQueryStringA", 145),
    ("DdeQueryString length only: 10", "DdeQueryStringA", 147),
    ("DdeQueryString 5: 4 Sake", "DdeQueryStringA", 149),
    ("DdeQueryStringW: 9 Wide Name", "DdeQueryStringW", 152),
    ("DdeQueryStringA of a wide one: 9 Wide Name", "DdeQueryStringA", 154),
    # The ledger identifies sites by line. Multiple comparisons on one
    # source line share one row. The first expression on 157 compares c to a.
    ("DdeCmpStringHandles same text other case 0, other -1 1, null -1 0",
     "DdeCmpStringHandles", 156, 157),
    ("same handle for other case: 1",),
    ("DdeFreeStringHandle 1 1 1", "DdeFreeStringHandle", 159, 160, 161),
    ("DdeUninitialize 1", "DdeUninitialize", 163),
    ("FindWindow class 1 title 1 both 1 wrong title 1",),
    ("FindWindowEx first child of class 1 next 1 after last 1",),
    ("FindWindowEx by title 1 any 1 static 1",),
    ("FindWindowExW 1 top level 1",),
    ("FindWindowEx child of child 1",),
    ("dialog 1", "CreateDialogIndirectParamA", 187),
    ("default id 534b0001", "SendMessageA", 192),
    ("enter, escape in the edit: 1 2",),
    ("focus on cancel 1",),
    ("enter on cancel: 100 1",),
    ("default id after set 534b0002", "SendMessageA", 214),
    ("enter with cancel default: 100 2",),
    ("IsDialogMessage WM_CHAR: 1 commands 0", "IsDialogMessageA", 225),
    ('edit text "a"', "GetWindowTextA", 227),
)


def bind(source, output):
    text = source.replace("\r\n", "\n")
    if sha256(text.encode("utf-8")).hexdigest() != _C_SHA256:
        raise ValueError("unreviewed msgwait source")
    lines = text.splitlines()
    rows = []
    previous = 0
    for spec, (number, reply) in zip(_TRANSCRIPT, output, strict=True):
        if number <= previous or reply != spec[0]:
            raise ValueError(f"unexpected msgwait reply at output line {number}")
        previous = number
        if len(spec) > 1:
            _, name, *sites = spec
            for site in sites:
                if name + "(" not in lines[site - 1]:
                    raise ValueError(f"missing msgwait call at source line {site}")
                rows.append((name, site, number, reply))
    return rows
