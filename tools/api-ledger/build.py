"""Create the offline ledger from a pinned git tree. Python >=3.12, stdlib only."""

import argparse
import csv
import hashlib
import json
import subprocess
import tarfile
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import catalog
import windows

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
REPORT = ROOT / "target" / "api-ledger"
PIN = json.loads((HERE / "metadata.json").read_text(encoding="utf8"))
VERSION = PIN["version"]
BASE = "https://github.com/komodaru/kikizake/blob/"
TAGS = ["未着手候補", "動的参照候補", "呼び出し候補", "記録要確認", "実機結果あり"]
REVIEWED = {
    "gdiplus": "c2a0ab57fc81610fd2c37c242ec0c0b5871ac5526c931070408c10568940242b",
    "d2d": "ec51f18d1f2feabbc360b690c849191b8d467932092691e22a1d13aad1679f81",
    "d3d9": "499b43e2513278496aaf2835e19bb7fbea8cf7adb4cc4b69ff3fe2eddfb43b58",
    "d3d9draw": "af80dad94b0174e2da1f84433143184fbf55e6fd434ef39f49f74bf771053823",
    "d3d9video": "af80dad94b0174e2da1f84433143184fbf55e6fd434ef39f49f74bf771053823",
    "d3d11": "2c10383a4295f42054fc86571c875d4ee80c45ebed091f1692c1a197d1dbbccb",
    "d3d12": "11689ff20f777ee4c572cc8699c67b7be117de3a04f4626a02bca533a965aecb",
    "d3d12root": "d9d7697e96b4f8db831c63edf9789e5081eb301ccec3e598f7e3ec4c68784652",
    "d3dres": "6ac7d289cf336414b004ce6eb99d4352e9f137c1af485baf91299c1b5166f4ec",
    "d3d7": "76c73010a129ff38fb0f4ab396515530ec81c9316d38fa74fa3679f4803eea37",
    "d3dx9": "bdeb56a67ab15064ba815e46ceb45fca03877ab5f686b954ffce786e110f2f7d",
    "dcomp": "bc0efda1e28a630db369d3f9bec6152f1108889ab8659462bbefc19e9679a485",
    "dsound": "8ea745ac6cae50525bc8ed852e0c9805fcbba1598ae92705b26d70ae078a2bb8",
    "xaudio2": "991dd973c80f4c2aee93120ffc1fcfe5c4f1cc1f88518faed0433273622bb000",
    "d3dsync": "db51013d98a0587ff203b683de3c0eae995e8f7217ee595e28d5ea2fb2599e49",
    "ddraw": "bb99a6313e649acc0f52c705f2775e254e25a36da2cda83e04ce159ee157f50c",
    "dwrite": "da236504875dc8c8a25400e35e1281761b97452b1c7e93d4095e8e7b2647c01c",
    "dxgi": "4ae12c10f8fa9b2f73e3b8a173a967bce8438536938e4973c13b7c0c39e7d14a",
    "ntcase": "ad3a908853d6c5a73ce32382e1262c6891f41ca1fee626d522f93cd3f5452264",
    "ntstr": "d843ee13046be98bb40741edb47fbb360a0aad3051b117109400f0f3cde6988f",
    "opengl": "ea397c72a239dfc2f819a3996ecca6bbc249e45fd6f371d21450b38ea503544f",
    "wic": "9d147018fa59c10d22ba0b28150abb31f302f70eb64dc2663ffd2b87484aaf63",
    "wicimage": "6293c6b0d55126786928398657d390763253748dadc9582e7953fab1cb079a4c",
    "wicapi": "f05fda7927a9300ac7f001f1d444ba6aa5de9d2d321616007460244f60ef4366",
}

# Suites whose operations live in another module (the executor links every module).
RUNNER = {
    "gdiplusmat": "gdiplus",
    "gdiplusbrush": "gdiplus",
    "gdiplusdraw": "gdiplus",
    "gdipluspath": "gdiplus",
    "gdiplusline": "gdiplus",
    "gdipluspaint": "gdiplus",
    **{suite: "d2d" for suite in windows.D2D_SUITES},
    "d3d9video": "d3d9draw",
    "d3d7dev": "d3d7",
    "d3dx9load": "d3dx9",
    "d3d10draw": "d3dres",
    "d3d10res": "d3dres",
    "d3d11draw": ("d3dres", "d3d11"),
    "d3d11res": ("d3dres", "d3d11"),
    "d3d11dxgi": ("d3dsync", "d3d11", "d3dres"),
    "d3d12rm": "d3d12",
    **{suite: "ddraw" for suite in "ddclip ddpal dddc ddlock ddflip dd8".split()},
    **{suite: "wicimage" for suite in "wicpalette wicscale wictransform wiccolor wicdecode wicencode".split()},
}

# Explicit API calls made by the native integration tests. This is a source
# inventory, not execution evidence: optional DLLs and exports may be absent at
# runtime. Keep support APIs such as LoadLibrary/GetProcAddress out of scope.
NATIVE_API_TESTS = {
    "tests/windows_user32_mrm_api.rs": {
        "mrmsupport_absence_is_machine_truth": """
            MrmCreateConfig MrmCreateConfigInMemory MrmCreateResourceFile MrmCreateResourceFileInMemory
            MrmCreateResourceFileWithChecksum MrmCreateResourceIndexer MrmCreateResourceIndexerFromPreviousPriData
            MrmCreateResourceIndexerFromPreviousPriFile MrmCreateResourceIndexerFromPreviousSchemaData
            MrmCreateResourceIndexerFromPreviousSchemaFile MrmCreateResourceIndexerWithFlags
            MrmDestroyIndexerAndMessages MrmDumpPriDataInMemory MrmDumpPriFile MrmDumpPriFileInMemory
            MrmFreeMemory MrmGetPriFileContentChecksum MrmIndexEmbeddedData MrmIndexFile
            MrmIndexFileAutoQualifiers MrmIndexResourceContainerAutoQualifiers MrmIndexString
            MrmPeekResourceIndexerMessages CreateResourceIndexer DestroyResourceIndexer
            IndexFilePath DestroyIndexedResults
        """,
    },
    "tests/windows_user32_procs_api.rs": {
        "defwindowproc_and_callwindowproc_dispatch_execute": """
            DefWindowProcW DefWindowProcA CallWindowProcW CallWindowProcA
        """,
        "mdi_frame_and_child_execute": """
            CreateMDIWindowW CreateMDIWindowA DefMDIChildProcW DefMDIChildProcA DefFrameProcW DefFrameProcA
        """,
        "loadstring_and_hit_testing_execute": """
            LoadStringW LoadStringA RealChildWindowFromPoint WindowFromPhysicalPoint
            LogicalToPhysicalPoint PhysicalToLogicalPoint GetAltTabInfoW GetAltTabInfoA GetClassInfoExA
        """,
        "shell_hook_and_notifications_execute": """
            RegisterShellHookWindow DeregisterShellHookWindow RegisterCloakedNotification
            RegisterForTooltipDismissNotification CancelShutdown EnterMoveSizeLoop
        """,
        "class_longptr_and_layered_update_execute": """
            SetClassLongPtrW SetClassLongPtrA UpdateLayeredWindow UpdateLayeredWindowIndirect
        """,
        "sound_sentry_toggle_roundtrip_restores_state": """
            SoundSentry
        """,
    },
    "tests/windows_user32_internals_api.rs": {
        "intercept_and_monitor_internals_execute": """
            IsInterceptWindow GetCurrentMonitorTopologyId InheritWindowMonitor ReportWindowContentInertia
        """,
        "drag_and_action_internals_execute": """
            DragObject ApplyWindowAction ConvertToInterceptWindow ConvertPrimaryPointerToMouseDrag
        """,
        "touchpad_and_boost_internals_execute": """
            RegisterTouchpadCapableThread RegisterTouchpadCapableWindow SetMaxTouchpadSensitivity
            SetAdditionalForegroundBoostProcesses SetDebugErrorLevel
        """,
    },
    "tests/windows_user32_cursor_caret_api.rs": {
        "cursor_load_create_copy_and_info_execute": """
            LoadCursorW LoadCursorA LoadIconW LoadIconA CopyIcon CopyImage GetIconInfo GetIconInfoExW GetIconInfoExA
            CreateCursor DestroyCursor SetCursor GetCursor GetCursorInfo GetCursorPos GetPhysicalCursorPos
            GetClipCursor LoadImageW LoadImageA LoadCursorFromFileW LoadCursorFromFileA
            PrivateExtractIconsW PrivateExtractIconsA DestroyIcon
        """,
        "caret_lifecycle_inside_own_window_execute": """
            CreateCaret GetCaretBlinkTime SetCaretBlinkTime SetCaretPos GetCaretPos ShowCaret HideCaret DestroyCaret
        """,
        "icon_creation_variants_and_drawing_execute": """
            CreateIcon CreateIconIndirect CreateIconFromResource CreateIconFromResourceEx
            LookupIconIdFromDirectory LookupIconIdFromDirectoryEx DrawIcon DrawIconEx ShowCursor
            SetCursorPos SetPhysicalCursorPos SetSystemCursor ClipCursor
        """,
    },
    "tests/windows_user32_message_api.rs": {
        "post_peek_dispatch_roundtrip_execute": """
            PostMessageW PostMessageA GetQueueStatus GetInputState PeekMessageW PeekMessageA GetMessageTime
            GetMessagePos GetMessageExtraInfo SetMessageExtraInfo TranslateMessage DispatchMessageW DispatchMessageA
            GetMessageW GetMessageA WaitMessage PostQuitMessage PostThreadMessageW PostThreadMessageA
            RegisterWindowMessageW RegisterWindowMessageA
        """,
        "send_notify_timeout_and_callback_execute": """
            SendMessageW SendMessageA InSendMessage InSendMessageEx SendNotifyMessageW SendNotifyMessageA
            SendMessageTimeoutW SendMessageTimeoutA SendMessageCallbackW SendMessageCallbackA
            SendDlgItemMessageW SendDlgItemMessageA ReplyMessage MsgWaitForMultipleObjects MsgWaitForMultipleObjectsEx
            IsDialogMessageW IsDialogMessageA IsWow64Message TranslateAcceleratorW TranslateAcceleratorA
            TranslateMDISysAccel ChangeWindowMessageFilter ChangeWindowMessageFilterEx SetMessageQueue
        """,
        "messagebox_validation_failure_paths_execute": """
            MessageBoxA MessageBoxW MessageBoxExA MessageBoxExW MessageBoxIndirectW MessageBoxIndirectA
        """,
    },
    "tests/windows_user32_menu_api.rs": {
        "menu_creation_items_and_state_execute": """
            CreateMenu IsMenu AppendMenuW AppendMenuA GetMenuItemCount GetMenuItemID InsertMenuW InsertMenuA
            CheckMenuItem GetMenuState EnableMenuItem CheckMenuRadioItem SetMenuDefaultItem GetMenuDefaultItem
            GetMenuStringW GetMenuStringA GetMenuItemInfoW GetMenuItemInfoA SetMenuItemInfoW SetMenuItemInfoA
            InsertMenuItemW InsertMenuItemA ModifyMenuW ModifyMenuA ChangeMenuW ChangeMenuA SetMenuItemBitmaps
            GetMenuCheckMarkDimensions GetMenuInfo SetMenuInfo RemoveMenu DeleteMenu DestroyMenu
        """,
        "popup_submenu_and_window_attachment_execute": """
            CreatePopupMenu GetSubMenu SetMenu GetMenu DrawMenuBar HiliteMenuItem GetSystemMenu GetMenuBarInfo
            GetMenuItemRect MenuItemFromPoint TrackPopupMenu TrackPopupMenuEx EndMenu
            LoadMenuW LoadMenuA LoadMenuIndirectW LoadMenuIndirectA
        """,
    },
    "tests/windows_user32_char_api.rs": {
        "char_case_conversion_and_semantics_execute": """
            CharLowerA CharUpperA CharLowerW CharUpperW CharLowerBuffA CharUpperBuffA CharLowerBuffW CharUpperBuffW
            IsCharAlphaA IsCharAlphaW IsCharAlphaNumericA IsCharAlphaNumericW IsCharLowerA IsCharLowerW IsCharUpperA IsCharUpperW
        """,
        "char_pointer_walking_and_oem_conversion_execute": """
            CharNextA CharNextW CharPrevA CharPrevW CharNextExA CharPrevExA
            CharToOemA CharToOemW CharToOemBuffA CharToOemBuffW OemToCharA OemToCharW OemToCharBuffA OemToCharBuffW
        """,
    },
    "tests/windows_user32_window_api.rs": {
        "class_registration_and_creation_execute": """
            RegisterClassExW GetClassInfoExW GetClassInfoW RegisterClassExA UnregisterClassA RegisterClassA
            GetClassInfoA RegisterClassW UnregisterClassW CreateWindowExW CreateWindowExA IsWindow DestroyWindow
        """,
        "geometry_placement_and_rects_execute": """
            GetClientRect GetWindowRect AdjustWindowRect AdjustWindowRectEx MoveWindow SetWindowPos
            BeginDeferWindowPos DeferWindowPos EndDeferWindowPos GetWindowPlacement SetWindowPlacement
            BringWindowToTop CascadeWindows TileWindows ArrangeIconicWindows CloseWindow IsIconic OpenIcon
            IsZoomed ShowWindow IsWindowVisible ShowWindowAsync FlashWindow FlashWindowEx
        """,
        "hierarchy_enumeration_and_hit_testing_execute": """
            GetParent IsChild GetAncestor GetTopWindow GetWindow GetLastActivePopup AnyPopup SetParent
            EnumChildWindows EnumWindows FindWindowW FindWindowExW FindWindowExA FindWindowA WindowFromPoint
            ChildWindowFromPoint ChildWindowFromPointEx GetDlgCtrlID GetDlgItem GetDlgItemInt GetDlgItemTextW GetDlgItemTextA
        """,
        "properties_text_and_info_execute": """
            SetPropW GetPropW SetPropA GetPropA EnumPropsW EnumPropsExW EnumPropsExA EnumPropsA RemovePropW RemovePropA
            SetWindowTextW GetWindowTextLengthW GetWindowTextW SetWindowTextA GetWindowTextLengthA GetWindowTextA
            GetWindowModuleFileNameW GetWindowModuleFileNameA GetWindowThreadProcessId
        """,
        "class_window_longs_and_info_structs_execute": """
            GetClassLongW GetClassLongA GetClassLongPtrW GetClassLongPtrA GetClassWord GetClassNameW GetClassNameA
            GetWindowLongW GetWindowLongA SetWindowLongW SetWindowLongA SetWindowWord GetWindowWord
            GetWindowLongPtrW GetWindowLongPtrA SetWindowLongPtrW SetWindowLongPtrA
            GetWindowInfo GetTitleBarInfo GetGUIThreadInfo GetScrollBarInfo GetScrollInfo GetScrollPos GetScrollRange
            SetScrollPos SetScrollInfo IsWindowUnicode IsWindowArranged GetSystemMetrics
            GetWindowDisplayAffinity SetWindowDisplayAffinity CalculatePopupWindowPosition
        """,
        "thread_scoped_hooks_execute_and_unhook": """
            SetWindowsHookExW SetWindowsHookExA UnhookWindowsHookEx SetWindowsHookW SetWindowsHookA
            UnhookWindowsHook CallNextHookEx CallMsgFilterW CallMsgFilterA
        """,
    },
    "tests/windows_user32_interaction_api.rs": {
        "system_parameters_info_get_actions_execute": """
            SystemParametersInfoW SystemParametersInfoA
        """,
        "foreground_layered_and_scroll_execute": """
            SetForegroundWindow AllowSetForegroundWindow LockSetForegroundWindow SwitchToThisWindow
            GetLayeredWindowAttributes SetLayeredWindowAttributes ScrollDC ScrollWindow ScrollWindowEx
            AnimateWindow ShowOwnedPopups SetClassLongW SetClassLongA SetClassWord
        """,
        "device_notification_and_process_flags_execute": """
            RegisterDeviceNotificationW RegisterDeviceNotificationA UnregisterDeviceNotification
            DisableProcessWindowsGhosting SetProcessDPIAware GetProcessDefaultLayout SetProcessDefaultLayout
        """,
    },
    "tests/windows_user32_misc_api.rs": {
        "wsprintf_formatting_execute": """
            wsprintfA wsprintfW wvsprintfA wvsprintfW
        """,
        "timers_accelerators_and_thread_windows_execute": """
            SetTimer SetCoalescableTimer KillTimer CreateAcceleratorTableW CreateAcceleratorTableA
            CopyAcceleratorTableW CopyAcceleratorTableA DestroyAcceleratorTable LoadAcceleratorsW LoadAcceleratorsA
            EnumThreadWindows GetDesktopWindow GetShellWindow GetForegroundWindow
            RealGetWindowClassW RealGetWindowClassA InternalGetWindowText IsGUIThread IsHungAppWindow IsProcessDPIAware
        """,
    },
    "tests/windows_user32_dialog_api.rs": {
        "dialog_template_creation_and_items_execute": """
            CreateDialogIndirectParamW CreateDialogIndirectParamA CreateDialogParamW CreateDialogParamA
            GetDialogBaseUnits DefDlgProcW DefDlgProcA DialogBoxParamW DialogBoxParamA
            DialogBoxIndirectParamW DialogBoxIndirectParamA EndDialog
            SetDlgItemTextW SetDlgItemTextA SetDlgItemInt GetDlgItemTextW GetDlgItemTextA GetDlgItemInt
            GetDlgItem GetDlgCtrlID GetNextDlgGroupItem GetNextDlgTabItem MapDialogRect
            SendDlgItemMessageW SendDlgItemMessageA
        """,
    },
    "tests/windows_filesystem_api.rs": {
        "filesystem_core_io_create_read_write_lock_and_overlapped": """
            CompareFileTime CreateFileA CreateFileW FileTimeToLocalFileTime FlushFileBuffers
            GetFileInformationByHandle GetFileInformationByHandleEx GetFileSize GetFileSizeEx GetFileTime
            GetFileType GetFinalPathNameByHandleA GetFinalPathNameByHandleW LockFile LockFileEx
            OpenFile ReadFile SetEndOfFile SetFilePointer SetFilePointerEx
            SetFileTime SetFileValidData UnlockFile UnlockFileEx WriteFile
        """,
        "filesystem_find_enumeration_paths_and_dos_devices": """
            AreFileApisANSI AreShortNamesEnabled CheckNameLegalDOS8Dot3A CheckNameLegalDOS8Dot3W CreateDirectory2A
            CreateDirectory2W CreateFile3 CreateFileW DefineDosDeviceA DefineDosDeviceW
            DeleteFile2A DeleteFile2W FindClose FindCloseChangeNotification FindFirstChangeNotificationA
            FindFirstChangeNotificationW FindFirstFileA FindFirstFileExA FindFirstFileExFromAppW FindFirstFileExW
            FindFirstFileW FindNextChangeNotification FindNextFileW GetDriveTypeA GetDriveTypeW
            GetFileInformationByName GetFullPathNameA GetFullPathNameW GetLogicalDriveStringsA GetLogicalDriveStringsW
            GetLogicalDrives GetLongPathNameA GetLongPathNameW GetShortPathNameA GetShortPathNameW
            GetTempFileNameA GetTempFileNameW GetTempPath2A GetTempPath2W GetTempPathA
            GetTempPathW QueryDosDeviceA QueryDosDeviceW RemoveDirectory2A RemoveDirectory2W
            SearchPathA SearchPathW SetFileApisToANSI SetFileApisToOEM
        """,
        "filesystem_copy_move_delete_directories_and_links": """
            CopyFile2 CopyFileA CopyFileExA CopyFileExW CopyFileFromAppW
            CopyFileW CreateDirectory2A CreateDirectory2W CreateDirectoryA CreateDirectoryExA
            CreateDirectoryExW CreateDirectoryFromAppW CreateDirectoryW CreateFile3 CreateHardLinkA
            CreateHardLinkW CreateSymbolicLinkA CreateSymbolicLinkW DeleteFile2A DeleteFile2W
            DeleteFileA DeleteFileFromAppW DeleteFileW GetFileInformationByName MoveFileA
            MoveFileExA MoveFileExW MoveFileFromAppW MoveFileW MoveFileWithProgressA
            MoveFileWithProgressW RemoveDirectory2A RemoveDirectory2W RemoveDirectoryA RemoveDirectoryFromAppW
            RemoveDirectoryW ReplaceFileA ReplaceFileFromAppW ReplaceFileW
        """,
        "filesystem_lz_compression_surface": """
            CopyLZFile LZClose LZCopy LZDone LZInit
            LZOpenFileA LZOpenFileW LZRead LZSeek LZStart
        """,
        "filesystem_attributes_version_info_and_binary_types": """
            CreateFileW FileTimeToLocalFileTime GetBinaryTypeA GetBinaryTypeW GetCompressedFileSizeA
            GetCompressedFileSizeW GetExpandedNameA GetExpandedNameW GetFileAttributesA GetFileAttributesExA
            GetFileAttributesExFromAppW GetFileAttributesExW GetFileAttributesW GetFileVersionInfoA GetFileVersionInfoExW
            GetFileVersionInfoSizeA GetFileVersionInfoSizeExA GetFileVersionInfoSizeExW GetFileVersionInfoSizeW GetFileVersionInfoW
            LocalFileTimeToFileTime SetFileAttributesA SetFileAttributesFromAppW SetFileAttributesW SetFileInformationByHandle
            VerFindFileA VerFindFileW VerInstallFileA VerInstallFileW VerLanguageNameA
            VerLanguageNameW VerQueryValueA VerQueryValueW
        """,
        "filesystem_extended_io_scatter_gather_completion_and_ranges": """
            CreateFileW GetFileBandwidthReservation GetFileInformationByHandle GetFileSizeEx OpenFileById
            ReOpenFile ReadDirectoryChangesExW ReadDirectoryChangesW ReadFile ReadFileEx
            ReadFileScatter SetFileBandwidthReservation SetFileCompletionNotificationModes SetFileIoOverlappedRange SetFileShortNameA
            SetFileShortNameW Wow64DisableWow64FsRedirection Wow64EnableWow64FsRedirection Wow64RevertWow64FsRedirection WriteFileEx
            WriteFileGather
        """,
        "filesystem_backup_streams_and_efs_encryption": """
            AddUsersToEncryptedFile BackupRead BackupSeek BackupWrite CloseEncryptedFileRaw
            CreateFileW DecryptFileA DecryptFileW DuplicateEncryptionInfoFile EncryptFileA
            EncryptFileW EncryptionDisable FileEncryptionStatusA FileEncryptionStatusW FreeEncryptedFileMetadata
            FreeEncryptionCertificateHashList GetEncryptedFileMetadata OpenEncryptedFileRawA OpenEncryptedFileRawW QueryRecoveryAgentsOnEncryptedFile
            QueryUsersOnEncryptedFile ReadEncryptedFileRaw RemoveUsersFromEncryptedFile SetEncryptedFileMetadata SetUserFileEncryptionKey
            SetUserFileEncryptionKeyEx WriteEncryptedFileRaw
        """,
        "filesystem_volumes_mountpoints_and_disk_space": """
            CreateFileW DeleteVolumeMountPointA DeleteVolumeMountPointW FindFirstVolumeA FindFirstVolumeMountPointA
            FindFirstVolumeMountPointW FindFirstVolumeW FindNextVolumeA FindNextVolumeMountPointA FindNextVolumeMountPointW
            FindNextVolumeW FindVolumeClose FindVolumeMountPointClose GetDiskFreeSpaceA GetDiskFreeSpaceExA
            GetDiskFreeSpaceExW GetDiskFreeSpaceW GetDiskSpaceInformationA GetDiskSpaceInformationW GetVolumeInformationA
            GetVolumeInformationByHandleW GetVolumeInformationW GetVolumeNameForVolumeMountPointA GetVolumeNameForVolumeMountPointW GetVolumePathNameA
            GetVolumePathNameW GetVolumePathNamesForVolumeNameA GetVolumePathNamesForVolumeNameW SetVolumeLabelA SetVolumeLabelW
            SetVolumeMountPointA SetVolumeMountPointW
        """,
        "filesystem_streams_hardlink_names_and_transacted_io": """
            CommitTransaction CopyFileTransactedA CopyFileTransactedW CreateDirectoryTransactedA CreateDirectoryTransactedW
            CreateFileTransactedA CreateFileTransactedW CreateHardLinkTransactedA CreateHardLinkTransactedW CreateHardLinkW
            CreateSymbolicLinkTransactedA CreateSymbolicLinkTransactedW CreateTransaction DeleteFileTransactedA DeleteFileTransactedW
            FindClose FindFirstFileNameTransactedW FindFirstFileNameW FindFirstFileTransactedA FindFirstFileTransactedW
            FindFirstStreamTransactedW FindFirstStreamW FindNextFileNameW FindNextFileW FindNextStreamW
            GetCompressedFileSizeTransactedA GetCompressedFileSizeTransactedW GetFileAttributesTransactedA GetFileAttributesTransactedW GetFileVersionInfoExA
            GetFileVersionInfoExW GetFileVersionInfoSizeExA GetFileVersionInfoSizeExW GetFullPathNameTransactedA GetFullPathNameTransactedW
            GetLongPathNameTransactedA GetLongPathNameTransactedW MoveFileTransactedA MoveFileTransactedW SetFileAttributesTransactedA
            SetFileAttributesTransactedW SetSearchPathMode
        """,
        "filesystem_clfs_logging_round_trip": """
            AddLogContainer AdvanceLogBase AlignReservedLog AllocReservedLog CreateLogFile
            CreateLogMarshallingArea DeleteLogFile DeleteLogMarshallingArea FlushLogBuffers FlushLogToLsn
            FreeReservedLog GetLogContainerName GetLogFileInformation GetLogIoStatistics HandleLogFull
            LogTailAdvanceFailure LsnBlockOffset LsnContainer LsnCreate LsnEqual
            LsnGreater LsnIncrement LsnInvalid LsnLess LsnNull
            LsnRecordSequence ReadLogRecord ReadLogRestartArea ReadNextLogRecord ReadPreviousLogRestartArea
            ReserveAndAppendLog ReserveAndAppendLogAligned SetEndOfLog SetLogFileSizeWithPolicy TerminateReadLog
            TruncateLog ValidateLog WriteLogRestartArea
        """,
        "filesystem_ioring_registered_io_round_trip": """
            BuildIoRingCancelRequest BuildIoRingFlushFile BuildIoRingReadFile BuildIoRingRegisterBuffers BuildIoRingRegisterFileHandles
            BuildIoRingWriteFile CloseIoRing CreateFileW CreateIoRing GetIoRingInfo
            IsIoRingOpSupported PopIoRingCompletion QueryIoRingCapabilities SetIoRingCompletionEvent SubmitIoRing
        """,
        "filesystem_ktm_transaction_manager_and_enlistment_surface": """
            AddLogContainerSet CommitTransaction CommitTransactionAsync CreateEnlistment CreateFile2
            CreateFile2FromAppW CreateFileFromAppW CreateLogFile CreateResourceManager CreateTransaction
            CreateTransactionManager FindClose FindFirstFileA FindNextFileA GetCurrentClockTransactionManager
            GetEnlistmentId GetTransactionId GetTransactionInformation GetTransactionManagerId OpenEnlistment
            OpenResourceManager OpenTransaction OpenTransactionManager OpenTransactionManagerById RemoveDirectoryTransactedA
            RemoveDirectoryTransactedW RemoveLogContainer RemoveLogContainerSet RollbackTransaction RollbackTransactionAsync
            SetTransactionInformation
        """,
        "filesystem_txf_log_clfs_archive_and_enlistment_outcomes": """
            AddLogContainer BuildIoRingReadFileScatter BuildIoRingWriteFileGather CommitComplete CommitEnlistment
            CommitTransaction CreateEnlistment CreateFileTransactedW CreateFileW CreateLogContainerScanContext
            CreateLogFile CreateLogMarshallingArea CreateResourceManager CreateTransaction CreateTransactionManager
            DeleteLogByHandle DeleteLogMarshallingArea DeregisterManageableLogClient GetEnlistmentRecoveryInformation GetLogReservationInfo
            GetNextLogArchiveExtent GetNotificationResourceManager GetNotificationResourceManagerAsync InstallLogPolicy PrePrepareComplete
            PrePrepareEnlistment PrepareComplete PrepareEnlistment PrepareLogArchive QueryLogPolicy
            ReadLogArchiveMetadata ReadLogNotification ReadOnlyEnlistment RecoverEnlistment RecoverResourceManager
            RecoverTransactionManager RegisterForLogWriteNotification RegisterManageableLogClient RemoveLogPolicy RollbackComplete
            RollbackEnlistment RollforwardTransactionManager ScanLogContainers SetEnlistmentRecoveryInformation SetLogArchiveMode
            SetLogArchiveTail SetResourceManagerCompletionPort SinglePhaseReject TerminateLogArchive TxfGetThreadMiniVersionForCreate
            TxfLogCreateFileReadContext TxfLogCreateRangeReadContext TxfLogDestroyReadContext TxfLogReadRecords TxfLogRecordGetFileName
            TxfLogRecordGetGenericType TxfReadMetadataInfo TxfSetThreadMiniVersionForCreate
        """,
        "filesystem_net_tape_wof_and_misc_surface": """
            BuildIoRingReadFileScatter BuildIoRingWriteFileGather CloseAndResetLogFile CloseIoRing CreateBindLink
            CreateFileW CreateIoRing CreateLogFile CreateTapePartition EraseTape
            GetTapeParameters GetTapePosition GetTapeStatus NetConnectionEnum NetFileClose
            NetFileEnum NetFileGetInfo NetServerAliasAdd NetServerAliasDel NetServerAliasEnum
            NetSessionDel NetSessionEnum NetSessionGetInfo NetShareAdd NetShareCheck
            NetShareDel NetShareDelEx NetShareDelSticky NetShareEnum NetShareEnumSticky
            NetShareGetInfo NetShareSetInfo NetStatisticsGet PopIoRingCompletion PrepareTape
            RemoveBindLink RenameTransactionManager SetTapeParameters SetTapePosition SubmitIoRing
            WofEnumEntries WofFileEnumFiles WofGetDriverVersion WofIsExternalFile WofSetFileDataLocation
            WofShouldCompressBinaries WofWimAddEntry WofWimEnumFiles WofWimRemoveEntry WofWimSuspendEntry
            WofWimUpdateEntry WriteTapemark
        """,
    },
    "tests/windows_media_reference_clock_api.rs": {
        "reference_clock_time_and_advisories_execute": """
            IReferenceClock_GetTime IReferenceClock_AdviseTime IReferenceClock_AdvisePeriodic
            IReferenceClock_Unadvise IReferenceClockTimerControl_GetDefaultTimerResolution
            IReferenceClockTimerControl_SetDefaultTimerResolution
        """,
    },
    "tests/windows_crypto_sip_api.rs": {
        "sip_subject_guid_retrieval_and_load_execute": """
            CryptSIPRetrieveSubjectGuid CryptSIPRetrieveSubjectGuidForCatalogFile CryptSIPLoad
            CryptSIPGetSignedDataMsg CryptSIPGetCaps CryptSIPCreateIndirectData CryptSIPVerifyIndirectData
            CryptSIPGetSealedDigest CryptSIPRemoveSignedDataMsg CryptSIPPutSignedDataMsg
        """,
        "sip_provider_registration_failure_paths_execute": """
            CryptSIPAddProvider CryptSIPRemoveProvider
        """,
    },
    "tests/windows_webdav_api.rs": {
        "webdav_path_conversion_and_cache_execute": """
            DavGetHTTPFromUNCPath DavGetUNCFromHTTPPath DavInvalidateCache DavGetTheLockOwnerOfTheFile DavFlushFile
        """,
        "webdav_extended_error_and_connections_execute": """
            DavGetExtendedError DavDeleteConnection DavRegisterAuthCallback DavUnregisterAuthCallback
            DavCancelConnectionsToServer DavAddConnection
        """,
    },
    "tests/windows_shutdown_api.rs": {
        "shutdown_initiation_apis_fail_without_privilege_execute": """
            InitiateSystemShutdownW InitiateSystemShutdownA InitiateSystemShutdownExW InitiateSystemShutdownExA
            AbortSystemShutdownW AbortSystemShutdownA InitiateShutdownW InitiateShutdownA
            ExitWindowsEx CheckForHiberboot LockWorkStation
        """,
        "shutdown_block_reason_lifecycle_execute": """
            ShutdownBlockReasonCreate ShutdownBlockReasonQuery ShutdownBlockReasonDestroy
        """,
    },
    "tests/windows_jobobjects_api.rs": {
        "job_object_lifecycle_and_information_execute": """
            CreateJobObjectW OpenJobObjectW CreateJobObjectA OpenJobObjectA SetInformationJobObject
            QueryInformationJobObject AssignProcessToJobObject IsProcessInJob TerminateJobObject
        """,
        "job_io_rate_control_jobset_and_handle_access_execute": """
            SetIoRateControlInformationJobObject QueryIoRateControlInformationJobObject FreeMemoryJobObject
            CreateJobSet UserHandleGrantAccess
        """,
    },
    "tests/windows_numa_memory_api.rs": {
        "numa_memory_information_queries_execute": """
            GetNumaNodeMemoryClosestInitiatorNode GetNumaNodeMemoryReadBandwidth GetNumaNodeMemoryWriteBandwidth
            GetNumaNodeMemoryReadLatency GetNumaNodeMemoryWriteLatency
        """,
    },
    "tests/windows_recovery_api.rs": {
        "application_recovery_registration_lifecycle_execute": """
            RegisterApplicationRecoveryCallback GetApplicationRecoveryCallback UnregisterApplicationRecoveryCallback
        """,
        "application_restart_registration_and_settings_execute": """
            RegisterApplicationRestart GetApplicationRestartSettings UnregisterApplicationRestart
        """,
        "recovery_in_progress_and_finished_outside_callback_execute": """
            ApplicationRecoveryInProgress ApplicationRecoveryFinished
        """,
    },
    "tests/windows_multicast_api.rs": {
        "mcast_api_startup_enumeration_and_uid_execute": """
            McastApiStartup McastGenUID McastEnumerateScopes McastRequestAddress McastRenewAddress
            McastReleaseAddress McastApiCleanup
        """,
    },
    "tests/windows_threading_token_api.rs": {
        "current_token_helpers_return_pseudo_handles_execute": """
            GetCurrentProcessToken GetCurrentThreadToken GetCurrentThreadEffectiveToken
        """,
    },
    "tests/windows_services_api.rs": {
        "scm_enumeration_and_lock_status_execute": """
            OpenSCManagerW EnumServicesStatusW EnumServicesStatusExW EnumServicesStatusA EnumServicesStatusExA
            OpenSCManagerA LockServiceDatabase QueryServiceLockStatusW QueryServiceLockStatusA UnlockServiceDatabase
            CloseServiceHandle
        """,
        "service_query_and_display_name_execute": """
            OpenServiceW QueryServiceStatus QueryServiceStatusEx QueryServiceConfigW QueryServiceConfigA
            QueryServiceConfig2W QueryServiceConfig2A QueryServiceObjectSecurity GetServiceDisplayNameW
            GetServiceDisplayNameA GetServiceKeyNameW GetServiceKeyNameA OpenServiceA
        """,
        "own_service_lifecycle_and_notifications_execute": """
            CreateServiceW CreateServiceA DeleteService ChangeServiceConfigW ChangeServiceConfigA
            ChangeServiceConfig2W ChangeServiceConfig2A EnumDependentServicesW EnumDependentServicesA
            GetServiceDirectory GetServiceRegistryStateKey GetSharedServiceDirectory GetSharedServiceRegistryStateKey
            NotifyServiceStatusChangeW NotifyServiceStatusChangeA ControlService ControlServiceExW ControlServiceExA
            StartServiceW StartServiceA SetServiceBits WaitServiceState SubscribeServiceChangeNotifications
            UnsubscribeServiceChangeNotifications SetServiceObjectSecurity
        """,
        "service_process_apis_fail_outside_service_context_execute": """
            RegisterServiceCtrlHandlerW RegisterServiceCtrlHandlerA RegisterServiceCtrlHandlerExW
            RegisterServiceCtrlHandlerExA SetServiceStatus StartServiceCtrlDispatcherW StartServiceCtrlDispatcherA
            QueryServiceDynamicInformation NotifyBootConfigStatus
        """,
    },
    "tests/windows_eventlog_api.rs": {
        "legacy_event_log_reading_and_information_execute": """
            OpenEventLogW GetNumberOfEventLogRecords GetOldestEventLogRecord ReadEventLogW GetEventLogInformation
            NotifyChangeEventLog CloseEventLog OpenEventLogA ReadEventLogA OpenBackupEventLogW OpenBackupEventLogA
            ClearEventLogW ClearEventLogA BackupEventLogW BackupEventLogA
        """,
        "legacy_event_source_registration_and_reporting_execute": """
            RegisterEventSourceW ReportEventW DeregisterEventSource RegisterEventSourceA ReportEventA
        """,
        "wevtapi_query_render_seek_and_bookmark_execute": """
            EvtOpenSession EvtQuery EvtNext EvtRender EvtGetEventInfo EvtCreateBookmark EvtUpdateBookmark
            EvtCreateRenderContext EvtSeek EvtGetQueryInfo EvtOpenLog EvtGetLogInfo EvtClose
        """,
        "wevtapi_export_subscribe_and_cancel_execute": """
            EvtExportLog EvtArchiveExportedLog EvtSubscribe EvtCancel EvtClearLog
        """,
        "wevtapi_channel_publisher_and_metadata_enumeration_execute": """
            EvtOpenChannelEnum EvtNextChannelPath EvtOpenChannelConfig EvtGetChannelConfigProperty
            EvtSetChannelConfigProperty EvtSaveChannelConfig EvtOpenPublisherEnum EvtNextPublisherId
            EvtOpenPublisherMetadata EvtGetPublisherMetadataProperty EvtFormatMessage
        """,
        "wevtapi_event_metadata_object_array_and_extended_status_execute": """
            EvtOpenEventMetadataEnum EvtNextEventMetadata EvtGetEventMetadataProperty
            EvtGetObjectArraySize EvtGetObjectArrayProperty EvtGetExtendedStatus
        """,
    },
    "tests/windows_variant_api.rs": {
        "variant_core_copy_change_compare_and_dates": """
            DosDateTimeToVariantTime SystemTimeToVariantTime VariantChangeType VariantChangeTypeEx VariantClear
            VariantCompare VariantCopy VariantCopyInd VariantInit VariantTimeToDosDateTime
            VariantTimeToSystemTime
        """,
        "variant_propsys_init_and_convert_roundtrips": """
            InitVariantFromBooleanArray InitVariantFromBuffer InitVariantFromDoubleArray
            InitVariantFromFileTime InitVariantFromGUIDAsString InitVariantFromInt16Array
            InitVariantFromInt32Array InitVariantFromInt64Array InitVariantFromStringArray
            InitVariantFromUInt16Array InitVariantFromUInt32Array InitVariantFromUInt64Array
            VariantGetBooleanElem VariantGetDoubleElem VariantGetElementCount VariantGetInt16Elem
            VariantGetInt32Elem VariantGetInt64Elem VariantGetStringElem VariantGetUInt16Elem
            VariantGetUInt32Elem VariantGetUInt64Elem VariantToBoolean VariantToBooleanWithDefault
            VariantToBuffer VariantToDouble VariantToDoubleWithDefault VariantToFileTime VariantToGUID
            VariantToInt16 VariantToInt16WithDefault VariantToInt32 VariantToInt32WithDefault VariantToInt64
            VariantToInt64WithDefault VariantToStringAlloc VariantToStringWithDefault VariantToUInt16
            VariantToUInt16WithDefault VariantToUInt32 VariantToUInt32WithDefault VariantToUInt64
            VariantToUInt64WithDefault
        """,
        "variant_array_conversions_and_rpc_marshalling": """
            ClearVariantArray InitVariantFromFileTimeArray InitVariantFromResource
            InitVariantFromVariantArrayElem VARIANT_UserFree VARIANT_UserFree64 VARIANT_UserMarshal
            VARIANT_UserMarshal64 VARIANT_UserSize VARIANT_UserSize64 VARIANT_UserUnmarshal
            VARIANT_UserUnmarshal64 VariantToBooleanArray VariantToBooleanArrayAlloc VariantToDosDateTime
            VariantToDoubleArray VariantToDoubleArrayAlloc VariantToInt16Array VariantToInt16ArrayAlloc
            VariantToInt32Array VariantToInt32ArrayAlloc VariantToInt64Array VariantToInt64ArrayAlloc
            VariantToString VariantToStringArray VariantToStringArrayAlloc VariantToUInt16Array
            VariantToUInt16ArrayAlloc VariantToUInt32Array VariantToUInt32ArrayAlloc VariantToUInt64Array
            VariantToUInt64ArrayAlloc
        """,
    },
    "tests/windows_power_api.rs": {
        "power_legacy_schemes_capabilities_and_policies": """
            CanUserWritePwrScheme DeletePwrScheme EnumPwrSchemes GetActivePwrScheme GetCurrentPowerPolicies
            GetPwrCapabilities GetPwrDiskSpindownRange GetSystemPowerStatus IsAdminOverrideActive
            IsPwrHibernateAllowed IsPwrShutdownAllowed IsPwrSuspendAllowed IsSystemResumeAutomatic
            ReadGlobalPwrPolicy ReadProcessorPwrScheme ReadPwrScheme SetActivePwrScheme ValidatePowerPolicies
            WriteGlobalPwrPolicy WriteProcessorPwrScheme WritePwrScheme
        """,
        "power_modern_settings_on_duplicated_scheme": """
            PowerCanRestoreIndividualDefaultPowerScheme PowerCreatePossibleSetting PowerCreateSetting
            PowerDeleteScheme PowerDeterminePlatformRole PowerDeterminePlatformRoleEx PowerDuplicateScheme
            PowerEnumerate PowerGetActiveScheme PowerGetUserConfiguredACPowerMode
            PowerGetUserConfiguredDCPowerMode PowerImportPowerScheme PowerIsSettingRangeDefined
            PowerOpenSystemPowerKey PowerOpenUserPowerKey PowerReadACDefaultIndex PowerReadACValue
            PowerReadACValueIndex PowerReadDCDefaultIndex PowerReadDCValue PowerReadDCValueIndex
            PowerReadDescription PowerReadFriendlyName PowerReadIconResourceSpecifier
            PowerReadPossibleDescription PowerReadPossibleFriendlyName PowerReadPossibleValue
            PowerReadSettingAttributes PowerReadValueIncrement PowerReadValueMax PowerReadValueMin
            PowerReadValueUnitsSpecifier PowerRemovePowerSetting PowerRestoreIndividualDefaultPowerScheme
            PowerSetActiveScheme PowerSetUserConfiguredACPowerMode PowerSetUserConfiguredDCPowerMode
            PowerSettingAccessCheck PowerSettingAccessCheckEx PowerWriteACDefaultIndex PowerWriteACValueIndex
            PowerWriteDCDefaultIndex PowerWriteDCValueIndex PowerWriteDescription PowerWriteFriendlyName
            PowerWriteIconResourceSpecifier PowerWritePossibleDescription PowerWritePossibleFriendlyName
            PowerWritePossibleValue PowerWriteSettingAttributes PowerWriteValueIncrement PowerWriteValueMax
            PowerWriteValueMin PowerWriteValueUnitsSpecifier
        """,
        "power_requests_execution_state_and_notifications": """
            CallNtPowerInformation DevicePowerClose DevicePowerEnumDevices DevicePowerOpen
            DevicePowerSetDeviceState GetDevicePowerState PowerClearRequest PowerCreateRequest
            PowerRegisterForEffectivePowerModeNotifications PowerRegisterSuspendResumeNotification
            PowerReportThermalEvent PowerSetRequest PowerSettingRegisterNotification
            PowerSettingUnregisterNotification PowerUnregisterFromEffectivePowerModeNotifications
            PowerUnregisterSuspendResumeNotification RegisterPowerSettingNotification
            RegisterSuspendResumeNotification RequestWakeupLatency SetThreadExecutionState
            UnregisterPowerSettingNotification UnregisterSuspendResumeNotification
        """,
        "power_suspend_surface_privilege_gated": """
            SetSuspendState SetSystemPowerState
        """,
    },
    "tests/windows_console_api.rs": {
        "console_alloc_attach_and_handle_fundamentals": """
            AllocConsole AttachConsole CloseConsoleHandle ConsoleControl ConsoleMenuControl
            DuplicateConsoleHandle GetConsoleInputExeNameA GetConsoleInputExeNameW GetConsoleInputWaitHandle
            GetConsoleKeyboardLayoutNameA GetConsoleKeyboardLayoutNameW GetConsoleMode GetConsoleProcessList
            GetConsoleWindow GetNumberOfConsoleMouseButtons GetStdHandle OpenConsoleW SetConsoleInputExeNameA
            SetConsoleInputExeNameW SetLastConsoleEventActive SetStdHandle SetStdHandleEx VerifyConsoleIoHandle
        """,
        "console_screen_buffer_write_read_and_attribute_roundtrips": """
            CreateConsoleScreenBuffer FillConsoleOutputAttribute FillConsoleOutputCharacterA
            FillConsoleOutputCharacterW FlushConsoleInputBuffer GetConsoleCursorInfo GetConsoleFontSize
            GetConsoleScreenBufferInfo GetConsoleScreenBufferInfoEx GetCurrentConsoleFont
            GetCurrentConsoleFontEx GetLargestConsoleWindowSize ReadConsoleA ReadConsoleOutputA
            ReadConsoleOutputAttribute ReadConsoleOutputCharacterA ReadConsoleOutputCharacterW
            ReadConsoleOutputW ReadConsoleW ScrollConsoleScreenBufferA ScrollConsoleScreenBufferW
            SetConsoleActiveScreenBuffer SetConsoleCursorInfo SetConsoleCursorPosition SetConsoleDisplayMode
            SetConsoleScreenBufferInfoEx SetConsoleScreenBufferSize SetConsoleTextAttribute
            SetConsoleWindowInfo SetCurrentConsoleFontEx WriteConsoleA WriteConsoleInputW WriteConsoleOutputA
            WriteConsoleOutputAttribute WriteConsoleOutputCharacterA WriteConsoleOutputCharacterW
            WriteConsoleOutputW WriteConsoleW
        """,
        "console_input_events_aliases_history_titles_and_modes": """
            AddConsoleAliasA AddConsoleAliasW ExpungeConsoleCommandHistoryA ExpungeConsoleCommandHistoryW
            GenerateConsoleCtrlEvent GetConsoleAliasA GetConsoleAliasExesA GetConsoleAliasExesLengthA
            GetConsoleAliasExesLengthW GetConsoleAliasExesW GetConsoleAliasW GetConsoleAliasesA
            GetConsoleAliasesLengthA GetConsoleAliasesLengthW GetConsoleAliasesW GetConsoleCP
            GetConsoleCommandHistoryA GetConsoleCommandHistoryLengthA GetConsoleCommandHistoryLengthW
            GetConsoleCommandHistoryW GetConsoleDisplayMode GetConsoleHistoryInfo GetConsoleOriginalTitleA
            GetConsoleOriginalTitleW GetConsoleOutputCP GetConsoleSelectionInfo GetConsoleTitleA
            GetConsoleTitleW GetNumberOfConsoleInputEvents PeekConsoleInputA PeekConsoleInputW
            ReadConsoleInputA ReadConsoleInputW SetConsoleCP SetConsoleCtrlHandler SetConsoleHistoryInfo
            SetConsoleMode SetConsoleNumberOfCommandsA SetConsoleNumberOfCommandsW SetConsoleOutputCP
            SetConsoleTitleA SetConsoleTitleW WriteConsoleInputA
        """,
        "console_pseudoconsole_roundtrip_and_legacy_surface": """
            AllocConsoleWithOptions ClosePseudoConsole CreatePseudoConsole FreeConsole GetConsoleCharType
            GetConsoleCursorMode GetConsoleFontInfo GetConsoleHardwareState GetConsoleNlsMode
            GetNumberOfConsoleFonts InvalidateConsoleDIBits ReadConsoleInputExA ReadConsoleInputExW
            RegisterConsoleIME RegisterConsoleOS2 RegisterConsoleVDM ReleasePseudoConsole ResizePseudoConsole
            SetConsoleCursor SetConsoleCursorMode SetConsoleFont SetConsoleHardwareState SetConsoleIcon
            SetConsoleKeyShortcuts SetConsoleLocalEUDC SetConsoleMenuClose SetConsoleNlsMode
            SetConsoleOS2OemFormat SetConsolePalette ShowConsoleCursor UnregisterConsoleIME VDMConsoleOperation
            WriteConsoleInputVDMA WriteConsoleInputVDMW
        """,
    },
    "tests/windows_dns_api.rs": {
        "name_validation_comparison_and_write_question_execute": """
            DnsValidateName_A DnsValidateName_W DnsValidateName_UTF8 DnsNameCompare_A DnsNameCompare_W
            DnsWriteQuestionToBuffer_W DnsWriteQuestionToBuffer_UTF8
        """,
        "wire_message_extraction_and_record_set_operations_execute": """
            DnsExtractRecordsFromMessage_W DnsExtractRecordsFromMessage_UTF8 DnsFree DnsRecordCopyEx
            DnsRecordCompare DnsRecordSetCopyEx DnsRecordSetCompare DnsRecordSetDetach
        """,
        "live_queries_config_and_context_handles_execute": """
            DnsQuery_W DnsQuery_A DnsQuery_UTF8 DnsQueryEx DnsQueryRaw DnsQueryRawResultFree DnsCancelQuery DnsCancelQueryRaw
            DnsQueryConfig DnsAcquireContextHandle_W DnsAcquireContextHandle_A DnsReleaseContextHandle
            DnsModifyRecordsInSet_A DnsModifyRecordsInSet_W DnsModifyRecordsInSet_UTF8
            DnsReplaceRecordSetA DnsReplaceRecordSetW DnsReplaceRecordSetUTF8
        """,
        "service_instances_browse_resolve_and_multicast_execute": """
            DnsServiceConstructInstance DnsServiceCopyInstance DnsServiceFreeInstance DnsServiceBrowse
            DnsServiceBrowseCancel DnsServiceRegister DnsServiceDeRegister DnsServiceRegisterCancel
            DnsServiceResolve DnsServiceResolveCancel DnsStartMulticastQuery DnsStopMulticastQuery
            DnsIsFlatRecord
        """,
        "proxy_connection_and_application_settings_execute": """
            DnsGetProxyInformation DnsFreeProxyName DnsConnectionGetNameList DnsConnectionFreeNameList
            DnsConnectionGetProxyInfo DnsConnectionFreeProxyInfo DnsConnectionGetProxyInfoForHostUrl
            DnsConnectionGetProxyInfoForHostUrlEx DnsConnectionFreeProxyInfoEx DnsConnectionGetProxyList
            DnsConnectionFreeProxyList DnsConnectionSetProxyInfo DnsConnectionDeleteProxyInfo
            DnsConnectionSetPolicyEntries DnsConnectionDeletePolicyEntries DnsConnectionUpdateIfIndexTable
            DnsGetApplicationSettings DnsSetApplicationSettings DnsFreeCustomServers
        """,
    },
    "tests/windows_threading_api.rs": {
        "threading_ansi_and_ex_creation_variants_roundtrip": """
            CreateEventA CreateEventExA CreateEventExW CreateEventW CreateMutexA CreateMutexExA CreateMutexExW
            CreateSemaphoreA CreateSemaphoreExA CreateSemaphoreExW CreateTimerQueue CreateWaitableTimerA
            CreateWaitableTimerExA CreateWaitableTimerExW DeleteTimerQueue OpenEventA OpenWaitableTimerA
            PulseEvent ReleaseMutex SetEvent SetTimerQueueTimer Sleep WaitForSingleObject WinExec
        """,
        "threading_boundary_descriptors_and_private_namespaces_isolate_objects": """
            AddIntegrityLabelToBoundaryDescriptor AddSIDToBoundaryDescriptor ClosePrivateNamespace
            CreateBoundaryDescriptorA CreateBoundaryDescriptorW CreateEventW CreatePrivateNamespaceA
            CreatePrivateNamespaceW DeleteBoundaryDescriptor OpenPrivateNamespaceA OpenPrivateNamespaceW
        """,
        "threading_callback_return_tls2_and_policy_functions": """
            CloseThreadpoolWork CreateMutexW CreateSemaphoreW CreateThreadpoolWork DeleteCriticalSection
            EnterCriticalSection FlsAlloc FlsGetValue2 FlsSetValue FreeLibraryWhenCallbackReturns
            GetCurrentProcess InitializeCriticalSection LeaveCriticalSection
            LeaveCriticalSectionWhenCallbackReturns QueryProtectedPolicy ReleaseMutex
            ReleaseMutexWhenCallbackReturns ReleaseSemaphoreWhenCallbackReturns SetProcessDEPPolicy
            SetProcessDynamicEHContinuationTargets SetProcessDynamicEnforcedCetCompatibleRanges
            SetProtectedPolicy SubmitThreadpoolWork TlsAlloc TlsGetValue2 TlsSetValue TryEnterCriticalSection
            WaitForSingleObject WaitForThreadpoolWorkCallbacks
        """,
        "threading_create_join_describe_and_measure_threads": """
            CreateThread GetCurrentProcess GetCurrentProcessId GetCurrentThread GetCurrentThreadId
            GetExitCodeThread GetThreadDescription GetThreadId GetThreadPriority GetThreadPriorityBoost
            GetThreadTimes OpenThread ResumeThread SetThreadDescription SetThreadPriority SetThreadPriorityBoost
            Sleep SleepEx SuspendThread SwitchToThread WaitForSingleObject
        """,
        "threading_create_process_genuine_child_exit_codes": """
            CreateProcessA CreateProcessAsUserA CreateProcessAsUserW CreateProcessW CreateProcessWithLogonW
            CreateProcessWithTokenW CreateRemoteThread CreateRemoteThreadEx DeleteProcThreadAttributeList
            FlushProcessWriteBuffers GetCurrentProcess GetCurrentProcessId GetCurrentThread GetExitCodeProcess
            GetPriorityClass GetProcessAffinityMask GetProcessId GetProcessIdOfThread GetProcessPriorityBoost
            GetProcessShutdownParameters GetProcessTimes GetProcessVersion GetStartupInfoW
            InitializeProcThreadAttributeList OpenProcess SetPriorityClass SetProcessPriorityBoost
            SetProcessShutdownParameters TerminateProcess UpdateProcThreadAttribute WaitForSingleObject
        """,
        "threading_critical_sections_events_mutexes_and_semaphores_interlock": """
            CreateEventW CreateMutexW CreateSemaphoreW CreateThread DeleteCriticalSection EnterCriticalSection
            GetExitCodeThread InitializeCriticalSection InitializeCriticalSectionAndSpinCount
            InitializeCriticalSectionEx LeaveCriticalSection OpenEventW OpenMutexW OpenSemaphoreW ReleaseMutex
            ReleaseSemaphore ResetEvent SetCriticalSectionSpinCount SetEvent TryEnterCriticalSection
            WaitForMultipleObjects WaitForSingleObject
        """,
        "threading_exit_thread_inside_worker_and_exit_process_inside_child": """
            CreateProcessW CreateThread ExitProcess ExitThread GetExitCodeProcess GetExitCodeThread
            WaitForSingleObject
        """,
        "threading_init_once_executes_exactly_once_under_racing": """
            CreateThread InitOnceBeginInitialize InitOnceComplete InitOnceExecuteOnce InitOnceInitialize
            WaitForMultipleObjects
        """,
        "threading_legacy_execution_and_misc_genuine_outcomes": """
            AttachThreadInput CloseThreadpool CloseThreadpoolWork CreateThread CreateThreadpool
            CreateThreadpoolWork GetCurrentProcess GetCurrentThreadId GetExitCodeThread GetProcessAffinityMask
            GetProcessHandleFromHwnd GetProcessMitigationPolicy QueryProtectedPolicy
            QueryThreadpoolStackInformation QueueUserWorkItem ResumeThread SetProcessAffinityMask
            SetProcessMitigationPolicy SetProcessRestrictionExemption SetThreadStackGuarantee
            SetThreadpoolStackInformation Sleep SubmitThreadpoolWork TerminateThread WaitForSingleObject
            WaitForThreadpoolWorkCallbacks Wow64SetThreadDefaultGuestMachine Wow64SuspendThread
        """,
        "threading_mmcss_registration_and_thread_ordering_groups": """
            AvQuerySystemResponsiveness AvRevertMmThreadCharacteristics AvRtCreateThreadOrderingGroup
            AvRtCreateThreadOrderingGroupExA AvRtCreateThreadOrderingGroupExW AvRtDeleteThreadOrderingGroup
            AvRtJoinThreadOrderingGroup AvRtLeaveThreadOrderingGroup AvRtWaitOnThreadOrderingGroup
            AvSetMmMaxThreadCharacteristicsA AvSetMmMaxThreadCharacteristicsW AvSetMmThreadCharacteristicsA
            AvSetMmThreadCharacteristicsW AvSetMmThreadPriority
        """,
        "threading_processor_topology_numa_and_machine_facts": """
            GetActiveProcessorCount GetActiveProcessorGroupCount GetCurrentProcess GetCurrentProcessorNumber
            GetCurrentProcessorNumberEx GetCurrentThread GetCurrentThreadStackLimits GetGuiResources
            GetMachineTypeAttributes GetMaximumProcessorCount GetMaximumProcessorGroupCount
            GetNumaAvailableMemoryNode GetNumaAvailableMemoryNodeEx GetNumaHighestNodeNumber
            GetNumaNodeNumberFromHandle GetNumaNodeProcessorMask GetNumaNodeProcessorMask2
            GetNumaNodeProcessorMaskEx GetNumaProcessorNode GetNumaProcessorNodeEx GetNumaProximityNode
            GetNumaProximityNodeEx GetProcessGroupAffinity GetProcessHandleCount GetProcessIoCounters
            GetStartupInfoA GetSystemTimes GetThreadGroupAffinity GetThreadIOPendingFlag
            GetThreadIdealProcessorEx IsImmersiveProcess IsProcessCritical IsProcessorFeaturePresent
            IsThreadAFiber IsWow64Process IsWow64Process2 QueryFullProcessImageNameA QueryFullProcessImageNameW
            SetThreadAffinityMask SetThreadGroupAffinity SetThreadIdealProcessor SetThreadIdealProcessorEx
        """,
        "threading_rtwq_work_queues_execute_genuine_callbacks": """
            CreateEventW RtwqAddPeriodicCallback RtwqAllocateSerialWorkQueue RtwqAllocateWorkQueue
            RtwqBeginRegisterWorkQueueWithMMCSS RtwqBeginUnregisterWorkQueueWithMMCSS RtwqCancelDeadline
            RtwqCancelWorkItem RtwqCreateAsyncResult RtwqEndRegisterWorkQueueWithMMCSS
            RtwqGetWorkQueueMMCSSClass RtwqGetWorkQueueMMCSSPriority RtwqGetWorkQueueMMCSSTaskId
            RtwqInvokeCallback RtwqJoinWorkQueue RtwqLockPlatform RtwqLockSharedWorkQueue RtwqLockWorkQueue
            RtwqPutWaitingWorkItem RtwqPutWorkItem RtwqRegisterPlatformEvents RtwqRegisterPlatformWithMMCSS
            RtwqRemovePeriodicCallback RtwqScheduleWorkItem RtwqSetDeadline RtwqSetDeadline2 RtwqSetLongRunning
            RtwqShutdown RtwqStartup RtwqUnjoinWorkQueue RtwqUnlockPlatform RtwqUnlockWorkQueue
            RtwqUnregisterPlatformEvents RtwqUnregisterPlatformFromMMCSS SetEvent Sleep
        """,
        "threading_srw_condition_variables_address_waits_and_barriers": """
            AcquireSRWLockExclusive AcquireSRWLockShared CreateEventW CreateThread DeleteCriticalSection
            DeleteSynchronizationBarrier EnterCriticalSection EnterSynchronizationBarrier GetExitCodeThread
            InitializeConditionVariable InitializeCriticalSection InitializeSRWLock
            InitializeSynchronizationBarrier LeaveCriticalSection ReleaseSRWLockExclusive ReleaseSRWLockShared
            SignalObjectAndWait Sleep SleepConditionVariableCS SleepConditionVariableSRW
            TryAcquireSRWLockExclusive TryAcquireSRWLockShared WaitForSingleObject WaitOnAddress
            WakeAllConditionVariable WakeByAddressAll WakeByAddressSingle WakeConditionVariable
        """,
        "threading_thread_pool_work_timer_wait_and_io_execute_callbacks": """
            CallbackMayRunLong CancelThreadpoolIo CloseThreadpool CloseThreadpoolCleanupGroup
            CloseThreadpoolCleanupGroupMembers CloseThreadpoolIo CloseThreadpoolTimer CloseThreadpoolWait
            CloseThreadpoolWork CreateEventW CreateThreadpool CreateThreadpoolCleanupGroup CreateThreadpoolIo
            CreateThreadpoolTimer CreateThreadpoolWait CreateThreadpoolWork
            DisassociateCurrentThreadFromCallback IsThreadpoolTimerSet SetEvent SetEventWhenCallbackReturns
            SetThreadpoolThreadMaximum SetThreadpoolThreadMinimum SetThreadpoolTimer SetThreadpoolTimerEx
            SetThreadpoolWait SetThreadpoolWaitEx Sleep StartThreadpoolIo SubmitThreadpoolWork
            TrySubmitThreadpoolCallback WaitForSingleObject WaitForThreadpoolIoCallbacks
            WaitForThreadpoolTimerCallbacks WaitForThreadpoolWaitCallbacks
        """,
        "threading_tls_fls_fibers_and_apc_roundtrips": """
            ConvertFiberToThread ConvertThreadToFiber ConvertThreadToFiberEx CreateFiber CreateFiberEx
            DeleteFiber FlsAlloc FlsFree FlsGetValue FlsSetValue GetCurrentThreadId InitializeSListHead
            InterlockedFlushSList InterlockedPopEntrySList InterlockedPushEntrySList InterlockedPushListSListEx
            OpenThread QueryDepthSList QueueUserAPC QueueUserAPC2 SleepEx SwitchToFiber TlsAlloc TlsFree
            TlsGetValue TlsSetValue
        """,
        "threading_tokens_process_information_and_cpu_sets": """
            GetCurrentProcess GetCurrentThread GetProcessDEPPolicy GetProcessDefaultCpuSetMasks
            GetProcessDefaultCpuSets GetProcessInformation GetProcessMitigationPolicy GetProcessWorkingSetSize
            GetThreadInformation GetThreadSelectedCpuSetMasks GetThreadSelectedCpuSets OpenProcessToken
            OpenThreadToken QueryProcessAffinityUpdateMode SetProcessAffinityUpdateMode
            SetProcessDefaultCpuSetMasks SetProcessDefaultCpuSets SetProcessInformation SetProcessWorkingSetSize
            SetThreadInformation SetThreadSelectedCpuSetMasks SetThreadSelectedCpuSets SetThreadToken
        """,
        "threading_ums_lifecycle_and_genuine_scheduling_roundtrip": """
            CreateRemoteThreadEx CreateThread CreateUmsCompletionList CreateUmsThreadContext
            DeleteUmsCompletionList DeleteUmsThreadContext DequeueUmsCompletionListItems EnterUmsSchedulingMode
            ExecuteUmsThread GetCurrentProcess GetCurrentThread GetCurrentUmsThread GetNextUmsListItem
            GetUmsCompletionListEvent GetUmsSystemThreadInformation InitializeProcThreadAttributeList
            QueryUmsThreadInformation SetUmsThreadInformation Sleep UmsThreadYield UpdateProcThreadAttribute
        """,
        "threading_wait_variants_and_delayed_execution": """
            CreateEventW GetCurrentProcess RegisterWaitForSingleObject ResetEvent SetEvent Sleep UnregisterWait
            UnregisterWaitEx WaitForInputIdle WaitForMultipleObjects WaitForMultipleObjectsEx
            WaitForSingleObjectEx
        """,
        "threading_waitable_timers_and_timer_queues_fire_genuinely": """
            CancelTimerQueueTimer CancelWaitableTimer ChangeTimerQueueTimer CreateTimerQueue
            CreateTimerQueueTimer CreateWaitableTimerW DeleteTimerQueue DeleteTimerQueueEx DeleteTimerQueueTimer
            OpenWaitableTimerW SetWaitableTimer SetWaitableTimerEx Sleep WaitForSingleObject
        """,
    },
    "tests/windows_system_information_api.rs": {
        "system_info_version_time_and_memory_queries_execute": """
            GetSystemInfo GetNativeSystemInfo GetSystemTime GetLocalTime GetSystemTimeAsFileTime
            GetSystemTimePreciseAsFileTime GetTickCount GetTickCount64 GetVersion GetVersionExA GetVersionExW
            GlobalMemoryStatus GlobalMemoryStatusEx GetProductInfo RtlGetProductInfo GetFirmwareType
            GetPhysicallyInstalledSystemMemory GetSystemDEPPolicy GetSystemTimeAdjustment
            GetSystemTimeAdjustmentPrecise IsUserCetAvailableInEnvironment IsWow64GuestMachineSupported
            RtlOsDeploymentState RtlGetDeviceFamilyInfoEnum RtlConvertDeviceFamilyInfoToString
        """,
        "version_condition_masks_and_dynamic_ntdll_queries_execute": """
            VerSetConditionMask VerifyVersionInfoA VerifyVersionInfoW RtlSwitchedVVI
            RtlGetSystemGlobalData GetRuntimeAttestationReport GetSystemLeapSecondInformation
        """,
        "directories_computer_names_firmware_and_processor_topology_execute": """
            GetSystemDirectoryA GetSystemDirectoryW GetWindowsDirectoryA GetWindowsDirectoryW
            GetSystemWindowsDirectoryA GetSystemWindowsDirectoryW GetSystemWow64DirectoryA GetSystemWow64DirectoryW
            GetSystemWow64Directory2A GetSystemWow64Directory2W GetComputerNameExA GetComputerNameExW
            DnsHostnameToComputerNameExW EnumSystemFirmwareTables GetSystemFirmwareTable
            GetLogicalProcessorInformation GetLogicalProcessorInformationEx GetProcessorSystemCycleTime
            GetSystemCpuSetInformation GetOsManufacturingMode GetOsSafeBootMode GetDeveloperDriveEnablementState
            GetIntegratedDisplaySize
        """,
        "machine_and_time_setters_fail_closed_or_restore_noop_values_execute": """
            SetSystemTime SetLocalTime SetSystemTimeAdjustment SetSystemTimeAdjustmentPrecise
            SetComputerNameA SetComputerNameW SetComputerNameExA SetComputerNameExW SetComputerNameEx2W
        """,
    },
    "tests/windows_memory_api.rs": {
        "memory_file_mapping_view_flush_and_reopen_roundtrip": """
            CreateFileMapping2 CreateFileMappingA CreateFileMappingFromApp CreateFileMappingNumaA
            CreateFileMappingNumaW CreateFileMappingW FlushViewOfFile MapViewOfFile MapViewOfFile3
            MapViewOfFile3FromApp MapViewOfFileEx MapViewOfFileExNuma MapViewOfFileFromApp
            MapViewOfFileNuma2 OpenFileMappingA OpenFileMappingFromApp OpenFileMappingW
            UnmapViewOfFile UnmapViewOfFile2 UnmapViewOfFileEx
        """,
        "memory_global_local_legacy_alloc_lock_roundtrip": """
            AllocateUserPhysicalPages AllocateUserPhysicalPages2 AllocateUserPhysicalPagesNuma
            FreeUserPhysicalPages GlobalAlloc GlobalFlags GlobalHandle GlobalLock GlobalReAlloc
            GlobalSize GlobalUnlock IsBadCodePtr IsBadReadPtr IsBadStringPtrA IsBadStringPtrW
            IsBadWritePtr LocalAlloc LocalFlags LocalHandle LocalLock LocalReAlloc LocalSize
            LocalUnlock MapUserPhysicalPages MapUserPhysicalPagesScatter
        """,
        "memory_heap_create_alloc_walk_and_destroy_roundtrip": """
            GetProcessHeap GetProcessHeaps HeapAlloc HeapCompact HeapCreate HeapDestroy HeapFree
            HeapLock HeapQueryInformation HeapReAlloc HeapSetInformation HeapSize HeapSummary
            HeapUnlock HeapValidate HeapWalk
        """,
        "memory_rtl_helpers_and_virtual_memory_advice_execute": """
            AddSecureMemoryCacheCallback CreateMemoryResourceNotification DiscardVirtualMemory
            GetLargePageMinimum GetMemoryErrorHandlingCapabilities GetProcessWorkingSetSizeEx
            GetSystemFileCacheSize OfferVirtualMemory OpenDedicatedMemoryPartition
            PrefetchVirtualMemory QueryMemoryResourceNotification QueryPartitionInformation
            QueryVirtualMemoryInformation ReclaimVirtualMemory RegisterBadMemoryNotification
            RemoveSecureMemoryCacheCallback RtlCompareMemory RtlCrc32 RtlCrc64 RtlIsZeroMemory
            SetProcessValidCallTargets SetProcessValidCallTargetsForMappedView
            SetProcessWorkingSetSizeEx SetSystemFileCacheSize UnregisterBadMemoryNotification
            VirtualAlloc2 VirtualAlloc2FromApp VirtualAllocFromApp VirtualProtectFromApp
        """,
        "memory_virtual_alloc_protect_query_write_watch_roundtrip": """
            GetWriteWatch ResetWriteWatch VirtualAlloc VirtualAllocEx VirtualAllocExNuma
            VirtualFree VirtualFreeEx VirtualLock VirtualProtect VirtualProtectEx VirtualQuery
            VirtualQueryEx VirtualUnlock VirtualUnlockEx
        """,
    },
    "tests/windows_opc_com_contracts_api.rs": {
        "opc_com_contract_vtables_dispatch_all_methods": """
            IOpcCertificateEnumerator_MoveNext IOpcCertificateEnumerator_MovePrevious IOpcCertificateEnumerator_GetCurrent IOpcCertificateEnumerator_Clone
            IOpcCertificateSet_Add IOpcCertificateSet_Remove IOpcCertificateSet_GetEnumerator IOpcDigitalSignature_GetNamespaces
            IOpcDigitalSignature_GetSignatureId IOpcDigitalSignature_GetSignaturePartName IOpcDigitalSignature_GetSignatureMethod IOpcDigitalSignature_GetCanonicalizationMethod
            IOpcDigitalSignature_GetSignatureValue IOpcDigitalSignature_GetSignaturePartReferenceEnumerator IOpcDigitalSignature_GetSignatureRelationshipReferenceEnumerator IOpcDigitalSignature_GetSigningTime
            IOpcDigitalSignature_GetTimeFormat IOpcDigitalSignature_GetPackageObjectReference IOpcDigitalSignature_GetCertificateEnumerator IOpcDigitalSignature_GetCustomReferenceEnumerator
            IOpcDigitalSignature_GetCustomObjectEnumerator IOpcDigitalSignature_GetSignatureXml IOpcDigitalSignatureEnumerator_MoveNext IOpcDigitalSignatureEnumerator_MovePrevious
            IOpcDigitalSignatureEnumerator_GetCurrent IOpcDigitalSignatureEnumerator_Clone IOpcDigitalSignatureManager_GetSignatureOriginPartName IOpcDigitalSignatureManager_SetSignatureOriginPartName
            IOpcDigitalSignatureManager_GetSignatureEnumerator IOpcDigitalSignatureManager_RemoveSignature IOpcDigitalSignatureManager_CreateSigningOptions IOpcDigitalSignatureManager_Validate
            IOpcDigitalSignatureManager_Sign IOpcDigitalSignatureManager_ReplaceSignatureXml IOpcFactory_CreatePackageRootUri IOpcFactory_CreatePartUri
            IOpcFactory_CreateStreamOnFile IOpcFactory_CreatePackage IOpcFactory_ReadPackageFromStream IOpcFactory_WritePackageToStream
            IOpcFactory_CreateDigitalSignatureManager IOpcPackage_GetPartSet IOpcPackage_GetRelationshipSet IOpcPart_GetRelationshipSet
            IOpcPart_GetContentStream IOpcPart_GetName IOpcPart_GetContentType IOpcPart_GetCompressionOptions
            IOpcPartEnumerator_MoveNext IOpcPartEnumerator_MovePrevious IOpcPartEnumerator_GetCurrent IOpcPartEnumerator_Clone
            IOpcPartSet_GetPart IOpcPartSet_CreatePart IOpcPartSet_DeletePart IOpcPartSet_PartExists
            IOpcPartSet_GetEnumerator IOpcPartUri_ComparePartUri IOpcPartUri_GetSourceUri IOpcPartUri_IsRelationshipsPartUri
            IOpcRelationship_GetId IOpcRelationship_GetRelationshipType IOpcRelationship_GetSourceUri IOpcRelationship_GetTargetUri
            IOpcRelationship_GetTargetMode IOpcRelationshipEnumerator_MoveNext IOpcRelationshipEnumerator_MovePrevious IOpcRelationshipEnumerator_GetCurrent
            IOpcRelationshipEnumerator_Clone IOpcRelationshipSelector_GetSelectorType IOpcRelationshipSelector_GetSelectionCriterion IOpcRelationshipSelectorEnumerator_MoveNext
            IOpcRelationshipSelectorEnumerator_MovePrevious IOpcRelationshipSelectorEnumerator_GetCurrent IOpcRelationshipSelectorEnumerator_Clone IOpcRelationshipSelectorSet_Create
            IOpcRelationshipSelectorSet_Delete IOpcRelationshipSelectorSet_GetEnumerator IOpcRelationshipSet_GetRelationship IOpcRelationshipSet_CreateRelationship
            IOpcRelationshipSet_DeleteRelationship IOpcRelationshipSet_RelationshipExists IOpcRelationshipSet_GetEnumerator IOpcRelationshipSet_GetEnumeratorForType
            IOpcRelationshipSet_GetRelationshipsContentStream IOpcSignatureCustomObject_GetXml IOpcSignatureCustomObjectEnumerator_MoveNext IOpcSignatureCustomObjectEnumerator_MovePrevious
            IOpcSignatureCustomObjectEnumerator_GetCurrent IOpcSignatureCustomObjectEnumerator_Clone IOpcSignatureCustomObjectSet_Create IOpcSignatureCustomObjectSet_Delete
            IOpcSignatureCustomObjectSet_GetEnumerator IOpcSignaturePartReference_GetPartName IOpcSignaturePartReference_GetContentType IOpcSignaturePartReference_GetDigestMethod
            IOpcSignaturePartReference_GetDigestValue IOpcSignaturePartReference_GetTransformMethod IOpcSignaturePartReferenceEnumerator_MoveNext IOpcSignaturePartReferenceEnumerator_MovePrevious
            IOpcSignaturePartReferenceEnumerator_GetCurrent IOpcSignaturePartReferenceEnumerator_Clone IOpcSignaturePartReferenceSet_Create IOpcSignaturePartReferenceSet_Delete
            IOpcSignaturePartReferenceSet_GetEnumerator IOpcSignatureReference_GetId IOpcSignatureReference_GetUri IOpcSignatureReference_GetType
            IOpcSignatureReference_GetTransformMethod IOpcSignatureReference_GetDigestMethod IOpcSignatureReference_GetDigestValue IOpcSignatureReferenceEnumerator_MoveNext
            IOpcSignatureReferenceEnumerator_MovePrevious IOpcSignatureReferenceEnumerator_GetCurrent IOpcSignatureReferenceEnumerator_Clone IOpcSignatureReferenceSet_Create
            IOpcSignatureReferenceSet_Delete IOpcSignatureReferenceSet_GetEnumerator IOpcSignatureRelationshipReference_GetSourceUri IOpcSignatureRelationshipReference_GetDigestMethod
            IOpcSignatureRelationshipReference_GetDigestValue IOpcSignatureRelationshipReference_GetTransformMethod IOpcSignatureRelationshipReference_GetRelationshipSigningOption IOpcSignatureRelationshipReference_GetRelationshipSelectorEnumerator
            IOpcSignatureRelationshipReferenceEnumerator_MoveNext IOpcSignatureRelationshipReferenceEnumerator_MovePrevious IOpcSignatureRelationshipReferenceEnumerator_GetCurrent IOpcSignatureRelationshipReferenceEnumerator_Clone
            IOpcSignatureRelationshipReferenceSet_Create IOpcSignatureRelationshipReferenceSet_CreateRelationshipSelectorSet IOpcSignatureRelationshipReferenceSet_Delete IOpcSignatureRelationshipReferenceSet_GetEnumerator
            IOpcSigningOptions_GetSignatureId IOpcSigningOptions_SetSignatureId IOpcSigningOptions_GetSignatureMethod IOpcSigningOptions_SetSignatureMethod
            IOpcSigningOptions_GetDefaultDigestMethod IOpcSigningOptions_SetDefaultDigestMethod IOpcSigningOptions_GetCertificateEmbeddingOption IOpcSigningOptions_SetCertificateEmbeddingOption
            IOpcSigningOptions_GetTimeFormat IOpcSigningOptions_SetTimeFormat IOpcSigningOptions_GetSignaturePartReferenceSet IOpcSigningOptions_GetSignatureRelationshipReferenceSet
            IOpcSigningOptions_GetCustomObjectSet IOpcSigningOptions_GetCustomReferenceSet IOpcSigningOptions_GetCertificateSet IOpcSigningOptions_GetSignaturePartName
            IOpcSigningOptions_SetSignaturePartName IOpcUri_GetRelationshipsPartUri IOpcUri_GetRelativeUri IOpcUri_CombinePartUri
            IUri_GetPropertyBSTR IUri_GetPropertyLength IUri_GetPropertyDWORD IUri_HasProperty
            IUri_GetAbsoluteUri IUri_GetAuthority IUri_GetDisplayUri IUri_GetDomain
            IUri_GetExtension IUri_GetFragment IUri_GetHost IUri_GetPassword
            IUri_GetPath IUri_GetPathAndQuery IUri_GetQuery IUri_GetRawUri
            IUri_GetSchemeName IUri_GetUserInfo IUri_GetUserName IUri_GetHostType
            IUri_GetPort IUri_GetScheme IUri_GetZone IUri_GetProperties
            IUri_IsEqual
        """,
    },

    "tests/windows_cabinets_api.rs": {
        "fci_fdi_create_copy_and_truncate_roundtrip": """
            FCIAddFile FCICreate FCIDestroy FCIFlushCabinet FCIFlushFolder
            FDICopy FDICreate FDIDestroy FDIIsCabinet FDITruncateCabinet
        """,
    },
    "tests/windows_registry_api.rs": {
        "registry_create_write_read_enumerate_roundtrip": """
            RegCreateKeyExW RegCreateKeyW RegCreateKeyA RegCreateKeyExA RegSetValueExW RegSetValueExA
            RegSetValueW RegSetValueA RegQueryValueExW RegQueryValueExA RegQueryValueW RegQueryValueA
            RegGetValueW RegGetValueA RegSetKeyValueW RegSetKeyValueA RegOpenKeyExW RegOpenKeyW RegOpenKeyExA
            RegOpenKeyA RegQueryInfoKeyW RegQueryInfoKeyA RegEnumKeyExW RegEnumKeyW RegEnumKeyA RegEnumKeyExA
            RegEnumValueW RegEnumValueA RegQueryMultipleValuesW RegQueryMultipleValuesA RegCloseKey
            RegDeleteValueW RegDeleteValueA RegDeleteKeyValueW RegDeleteKeyValueA RegDeleteKeyExW RegDeleteKeyW RegDeleteKeyA
            RegDeleteKeyExA RegDeleteTreeW
        """,
        "registry_tree_copy_rename_connect_and_misc": """
            RegFlushKey RegCopyTreeW RegCopyTreeA RegRenameKey RegOpenCurrentUser RegOpenUserClassesRoot
            RegConnectRegistryW RegConnectRegistryA RegConnectRegistryExW RegConnectRegistryExA
            RegDisablePredefinedCache RegDisablePredefinedCacheEx RegDeleteTreeA
        """,
        "registry_security_save_load_and_notify": """
            RegGetKeySecurity RegSetKeySecurity RegNotifyChangeKeyValue RegSaveKeyExW RegSaveKeyW RegSaveKeyA
            RegSaveKeyExA RegLoadMUIStringW RegLoadMUIStringA GetRegistryValueWithFallbackW
        """,
        "registry_transacted_reflection_override_and_hives": """
            RegCreateKeyTransactedW RegCreateKeyTransactedA RegOpenKeyTransactedW RegOpenKeyTransactedA
            RegDeleteKeyTransactedW RegDeleteKeyTransactedA RegQueryReflectionKey RegDisableReflectionKey
            RegEnableReflectionKey RegOverridePredefKey RegLoadAppKeyW RegLoadAppKeyA RegLoadKeyW RegLoadKeyA
            RegRestoreKeyW RegRestoreKeyA RegReplaceKeyW RegReplaceKeyA RegUnLoadKeyW RegUnLoadKeyA
        """,
    },
    "tests/windows_nls_character_api.rs": {
        "ansi_predicates_follow_one_byte_in_the_active_code_page": """
            MultiByteToWideChar IsCharAlphaA IsCharAlphaNumericA IsCharLowerA IsCharUpperA
            IsCharAlphaW IsCharAlphaNumericW IsCharLowerW IsCharUpperW
        """,
        "character_predicates_follow_single_utf16_unit_types": """
            GetStringTypeW IsCharUpperW IsCharLowerW IsCharAlphaW IsCharAlphaNumericW
        """,
    },
    "tests/windows_tci_api.rs": {
        "signature_subsets_and_output_preservation": "TranslateCharsetInfo",
    },
    "tests/windows_bitmap_transfers.rs": {
        "indirect_bitmap_word_rows": "CreateBitmapIndirect GetBitmapBits SetBitmapBits DeleteObject",
        "dib_section_transfers_top_first_with_word_rows": """
            CreateCompatibleDC CreateDIBSection SelectObject GetCurrentObject
            GetBitmapBits SetBitmapBits GdiFlush DeleteObject DeleteDC
        """,
    },
    "tests/windows_ole_rounding.rs": {
        "integer_limits_and_nearest_even": """
            VarI1FromR4 VarUI1FromR4 VarI2FromR4 VarUI2FromR4
            VarI4FromR4 VarUI4FromR4 VarI8FromR4 VarUI8FromR4
            VarI1FromR8 VarUI1FromR8 VarI2FromR8 VarUI2FromR8
            VarI4FromR8 VarUI4FromR8 VarI8FromR8 VarUI8FromR8
        """,
        "decimal_scale_changes_i8_conversion": "VarI8FromDec VarR8FromDec VarI8FromR8",
        "i8_limits_depend_on_source_type": "VarI8FromUI8 VarI8FromDec",
        "signed_i8_binary_neighbors": "VarI8FromR4 VarI8FromR8",
    },
    "tests/windows_small_integer.rs": {
        "convert_all_i8_inputs": """
            VarUI1FromI1 VarI2FromI1 VarUI2FromI1 VarI4FromI1 VarUI4FromI1 VarI8FromI1 VarUI8FromI1
            VarBoolFromI1 VarR4FromI1 VarR8FromI1 VarCyFromI1 VarDecFromI1
        """,
        "convert_all_u8_inputs": """
            VarI1FromUI1 VarI2FromUI1 VarUI2FromUI1 VarI4FromUI1 VarUI4FromUI1 VarI8FromUI1 VarUI8FromUI1
            VarBoolFromUI1 VarR4FromUI1 VarR8FromUI1 VarCyFromUI1 VarDecFromUI1
        """,
        "convert_all_i16_inputs": """
            VarI1FromI2 VarUI1FromI2 VarUI2FromI2 VarI4FromI2 VarUI4FromI2 VarI8FromI2 VarUI8FromI2
            VarBoolFromI2 VarR4FromI2 VarR8FromI2 VarCyFromI2 VarDecFromI2
        """,
        "convert_all_u16_inputs": """
            VarI1FromUI2 VarUI1FromUI2 VarI2FromUI2 VarI4FromUI2 VarUI4FromUI2 VarI8FromUI2 VarUI8FromUI2
            VarBoolFromUI2 VarR4FromUI2 VarR8FromUI2 VarCyFromUI2 VarDecFromUI2
        """,
    },
    "tests/windows_prop_vectors.rs": {
        "integer_vector_type_and_capacity": """
            InitPropVariantFromInt16Vector PropVariantToInt16Vector PropVariantToInt16VectorAlloc PropVariantGetInt16Elem
            InitPropVariantFromUInt16Vector PropVariantToUInt16Vector PropVariantToUInt16VectorAlloc PropVariantGetUInt16Elem
            InitPropVariantFromInt32Vector PropVariantToInt32Vector PropVariantToInt32VectorAlloc PropVariantGetInt32Elem
            InitPropVariantFromUInt32Vector PropVariantToUInt32Vector PropVariantToUInt32VectorAlloc PropVariantGetUInt32Elem
            InitPropVariantFromInt64Vector PropVariantToInt64Vector PropVariantToInt64VectorAlloc PropVariantGetInt64Elem
            InitPropVariantFromUInt64Vector PropVariantToUInt64Vector PropVariantToUInt64VectorAlloc PropVariantGetUInt64Elem
        """,
    },
    "tests/windows_safearray.rs": {
        "dimensions_storage_and_locks": """
            SafeArrayCreate SafeArrayGetDim SafeArrayGetElemsize SafeArrayGetVartype
            SafeArrayGetLBound SafeArrayGetUBound SafeArrayPutElement SafeArrayGetElement
            SafeArrayAccessData SafeArrayUnaccessData SafeArrayRedim SafeArrayLock
            SafeArrayUnlock SafeArrayPtrOfIndex SafeArrayCopy SafeArrayDestroy
        """,
    },
    "tests/windows_currency.rs": {
        "currency_product_precision": "VarCyMul",
        "integer_multiplier_overflow": "VarCyMulI4 VarCyMulI8",
    },
    "tests/windows_props_numeric.rs": {
        "scalar_ranges_and_defaults": """
            VariantToInt16 VariantToInt16WithDefault
            VariantToUInt16 VariantToUInt16WithDefault
            VariantToInt32 VariantToInt32WithDefault
            VariantToUInt32 VariantToUInt32WithDefault
            VariantToInt64 VariantToInt64WithDefault
            VariantToUInt64 VariantToUInt64WithDefault
            PropVariantToInt16 PropVariantToInt16WithDefault
            PropVariantToUInt16 PropVariantToUInt16WithDefault
            PropVariantToInt32 PropVariantToInt32WithDefault
            PropVariantToUInt32 PropVariantToUInt32WithDefault
            PropVariantToInt64 PropVariantToInt64WithDefault
            PropVariantToUInt64 PropVariantToUInt64WithDefault
        """,
    },
    "tests/windows_system_subsystemforlinux_api.rs": {
        "wsl_nonexistent_distribution_error_paths_execute": """
            WslConfigureDistribution WslGetDistributionConfiguration WslIsDistributionRegistered
            WslLaunch WslLaunchInteractive WslRegisterDistribution WslUnregisterDistribution
        """,
    },
    "tests/windows_system_tpmbaseservices_api.rs": {
        "tpm_base_service_state_changing_bindings_are_available": """
            Tbsi_Create_Windows_Key Tbsi_Revoke_Attestation
        """,
        "tpm_base_service_queries_and_context_error_paths_execute": """
            Windows.Win32.System.TpmBaseServices.GetDeviceID GetDeviceIDString Tbsi_Context_Create Tbsi_GetDeviceInfo
            Tbsi_Get_OwnerAuth Tbsi_Get_TCG_Log Tbsi_Get_TCG_Log_Ex Tbsi_Is_Tpm_Present
            Tbsi_Physical_Presence_Command Tbsip_Cancel_Commands Tbsip_Context_Close
            Tbsip_Submit_Command
        """,
    },
    "tests/windows_security_directoryservices_api.rs": {
        "directory_services_security_object_and_page_error_paths_execute": """
            DSCreateISecurityInfoObject DSCreateISecurityInfoObjectEx DSCreateSecurityPage
            DSEditSecurity
        """,
    },
    "tests/windows_system_developerlicensing_api.rs": {
        "developer_license_state_changing_bindings_are_available": """
            AcquireDeveloperLicense RemoveDeveloperLicense
        """,
        "check_developer_license_executes": """
            CheckDeveloperLicense
        """,
    },
    "tests/windows_system_memory_nonvolatile_api.rs": {
        "nonvolatile_memory_token_and_flush_paths_execute": """
            RtlDrainNonVolatileFlush RtlFillNonVolatileMemory RtlFlushNonVolatileMemory
            RtlFlushNonVolatileMemoryRanges RtlFreeNonVolatileToken RtlGetNonVolatileToken
            RtlWriteNonVolatileMemory
        """,
    },
    "tests/windows_storage_filehistory_api.rs": {
        "file_history_pipe_open_close_and_invalid_handle_error_paths_execute": """
            FhServiceBlockBackup FhServiceClosePipe FhServiceOpenPipe FhServiceReloadConfiguration
            FhServiceStartBackup FhServiceStopBackup FhServiceUnblockBackup
        """,
    },
    "tests/windows_devices_devicequery_api.rs": {
        "device_query_objects_properties_and_query_lifetimes_execute": """
            DevCloseObjectQuery DevCreateObjectQuery DevCreateObjectQueryEx
            DevCreateObjectQueryFromId DevCreateObjectQueryFromIdEx
            DevCreateObjectQueryFromIds DevCreateObjectQueryFromIdsEx DevFindProperty
            DevFreeObjectProperties DevFreeObjects DevGetObjectProperties
            DevGetObjectPropertiesEx DevGetObjects DevGetObjectsEx
        """,
    },
    "tests/windows_devices_serialcommunication_api.rs": {
        "com_database_open_usage_and_invalid_handle_error_paths_execute": """
            ComDBClaimNextFreePort ComDBClaimPort ComDBClose ComDBGetCurrentPortUsage
            ComDBOpen ComDBReleasePort ComDBResizeDatabase
        """,
    },
    "tests/windows_media_directsound_api.rs": {
        "directsound_enumeration_creation_device_id_and_full_duplex_paths_execute": """
            DirectSoundCaptureCreate DirectSoundCaptureCreate8 DirectSoundCaptureEnumerateA
            DirectSoundCaptureEnumerateW DirectSoundCreate DirectSoundCreate8
            DirectSoundEnumerateA DirectSoundEnumerateW DirectSoundFullDuplexCreate
            Windows.Win32.Media.Audio.DirectSound.GetDeviceID
        """,
    },
    "tests/windows_media_xaudio2_api.rs": {
        "xaudio2_engine_effect_reverb_meter_and_hrtf_factories_execute": """
            CreateAudioReverb CreateAudioVolumeMeter CreateFX CreateHrtfApo
            XAudio2CreateWithVersionInfo
        """,
    },
    "tests/windows_data_xmllite_api.rs": {
        "xmllite_reader_writer_and_encoding_input_output_factories_round_trip": """
            CreateXmlReader CreateXmlReaderInputWithEncodingCodePage
            CreateXmlReaderInputWithEncodingName CreateXmlWriter
            CreateXmlWriterOutputWithEncodingCodePage CreateXmlWriterOutputWithEncodingName
        """,
    },
    "tests/windows_networkmanagement_windowsnetworkvirtualization_api.rs": {
        "wnv_open_and_invalid_notification_request_execute": """
            WnvOpen WnvRequestNotification
        """,
    },
    "tests/windows_security_licenseprotection_api.rs": {
        "license_protection_invalid_key_error_paths_execute": """
            RegisterLicenseKeyWithExpiration ValidateLicenseKeyProtection
        """,
    },
    "tests/windows_system_eventcollector_api.rs": {
        "event_collector_enumeration_and_invalid_handle_error_paths_execute": """
            EcClose EcDeleteSubscription EcEnumNextSubscription EcGetObjectArrayProperty
            EcGetObjectArraySize EcGetSubscriptionProperty EcGetSubscriptionRunTimeStatus
            EcInsertObjectArrayElement EcOpenSubscription EcOpenSubscriptionEnum
            EcRemoveObjectArrayElement EcRetrySubscription EcSaveSubscription
            EcSetObjectArrayProperty EcSetSubscriptionProperty
        """,
    },
    "tests/windows_system_passwordmanagement_api.rs": {
        "mschap_server_change_password_invalid_account_requests_execute": """
            MSChapSrvChangePassword MSChapSrvChangePassword2
        """,
    },
    "tests/windows_system_restore_api.rs": {
        "restore_point_invalid_requests_and_remove_error_paths_execute": """
            SRRemoveRestorePoint SRSetRestorePointA SRSetRestorePointW
        """,
    },
    "tests/windows_foundation_api.rs": {
        "handle_functions_duplicate_compare_and_control_inheritance": """
            CloseHandle CompareObjectHandles DuplicateHandle GetHandleInformation SetHandleInformation
        """,
        "library_load_count_can_be_released": "FreeLibrary",
        "global_and_local_allocated_memory_free_successfully": "GlobalFree LocalFree",
        "error_and_status_functions_round_trip_thread_error_state": """
            GetLastError RtlNtStatusToDosError SetLastError SetLastErrorEx
        """,
        "bstr_allocation_pinning_and_reallocation_use_exact_lengths": """
            SysAddRefString SysAllocString SysAllocStringByteLen SysAllocStringLen SysFreeString
            SysReAllocString SysReAllocStringLen SysReleaseString SysStringByteLen SysStringLen
        """,
    },
    "tests/windows_system_antimalware_api.rs": {
        "amsi_context_session_scans_notification_and_elam_error_path_execute": """
            AmsiCloseSession AmsiInitialize AmsiNotifyOperation AmsiOpenSession
            AmsiScanBuffer AmsiScanString AmsiUninitialize InstallELAMCertificateInfo
        """,
    },
    "tests/windows_system_correlation_api.rs": {
        "correlation_vectors_initialize_validate_increment_and_extend": """
            RtlExtendCorrelationVector RtlIncrementCorrelationVector RtlInitializeCorrelationVector
            RtlValidateCorrelationVector
        """,
    },
    "tests/windows_system_diagnostics_api.rs": {
        "ceip_opt_in_query_executes": "CeipIsOptedIn",
        "thread_profiling_enable_query_read_and_disable_round_trip": """
            DisableThreadProfiling EnableThreadProfiling QueryThreadProfiling ReadThreadProfilingData
        """,
    },
    "tests/windows_system_recovery_api.rs": {
        "application_restart_registration_round_trips_command_line_and_flags": """
            GetApplicationRestartSettings RegisterApplicationRestart UnregisterApplicationRestart
        """,
        "application_recovery_callback_registration_round_trips_and_progress_fails_outside_recovery": """
            ApplicationRecoveryInProgress GetApplicationRecoveryCallback
            RegisterApplicationRecoveryCallback UnregisterApplicationRecoveryCallback
        """,
        "application_recovery_finished_returns_outside_recovery": "ApplicationRecoveryFinished",
    },
    "tests/windows_system_restartmanager_api.rs": {
        "restart_manager_session_registers_queries_filters_and_ends": """
            RmAddFilter RmEndSession RmGetFilterList RmGetList RmJoinSession RmRegisterResources
            RmRemoveFilter RmStartSession
        """,
        "restart_manager_task_shutdown_and_restart_reject_invalid_sessions": """
            RmCancelCurrentTask RmRestart RmShutdown
        """,
    },
    "tests/windows_system_snapshot_api.rs": {
        "process_snapshots_query_duplicate_walk_and_free": """
            PssCaptureSnapshot PssDuplicateSnapshot PssFreeSnapshot PssQuerySnapshot
            PssWalkMarkerCreate PssWalkMarkerFree PssWalkMarkerGetPosition
            PssWalkMarkerSeekToBeginning PssWalkMarkerSetPosition PssWalkSnapshot
        """,
    },
    "tests/windows_system_oobe_api.rs": {
        "oobe_completion_query_and_wait_registration_execute": """
            OOBEComplete RegisterWaitUntilOOBECompleted UnregisterWaitUntilOOBECompleted
        """,
    },
    "tests/windows_storage_operation_api.rs": {
        "operation_recorder_start_and_discard_end_round_trip": "OperationEnd OperationStart",
    },
    "tests/windows_ui_xinput_api.rs": {
        "xinput_state_capabilities_and_vibration_report_connection_state": """
            XInputEnable XInputGetCapabilities XInputGetState XInputSetState
        """,
        "xinput_audio_battery_and_keystroke_queries_use_documented_error_paths": """
            XInputGetAudioDeviceIds XInputGetBatteryInformation XInputGetKeystroke
        """,
    },
    "tests/windows_toolhelp_api.rs": {
        "toolhelp_process_thread_and_module_snapshots_enumerate_current_process": """
            CreateToolhelp32Snapshot Process32First Process32Next Process32FirstW Process32NextW
            Thread32First Thread32Next Module32First Module32Next Module32FirstW Module32NextW
        """,
        "toolhelp_heap_snapshot_enumerates_heap_lists_and_entries": """
            Heap32ListFirst Heap32ListNext Heap32First Heap32Next
        """,
        "toolhelp_read_process_memory_reads_current_process_bytes": """
            Toolhelp32ReadProcessMemory
        """,
    },
    "tests/windows_system_jobobjects_api.rs": {
        "named_job_objects_open_and_form_a_job_set": """
            CreateJobObjectA CreateJobObjectW CreateJobSet OpenJobObjectA OpenJobObjectW
        """,
        "job_limits_ui_restrictions_and_user_handle_access_round_trip": """
            QueryInformationJobObject SetInformationJobObject UserHandleGrantAccess
        """,
        "job_assignment_query_and_termination_use_a_child_process": """
            AssignProcessToJobObject IsProcessInJob TerminateJobObject
        """,
        "legacy_io_rate_control_surfaces_execute_and_free_query_memory": """
            FreeMemoryJobObject QueryIoRateControlInformationJobObject SetIoRateControlInformationJobObject
        """,
    },
    "tests/windows_system_time_api.rs": {
        "filetime_systemtime_roundtrip_preserves_milliseconds": """
            SystemTimeToFileTime FileTimeToSystemTime
        """,
        "timezone_information_enumeration_effective_years_and_setters_execute": """
            GetTimeZoneInformation GetDynamicTimeZoneInformation SetTimeZoneInformation
            SetDynamicTimeZoneInformation EnumDynamicTimeZoneInformation
            GetDynamicTimeZoneInformationEffectiveYears GetTimeZoneInformationForYear
        """,
        "timezone_specific_and_local_time_conversions_roundtrip": """
            SystemTimeToTzSpecificLocalTime TzSpecificLocalTimeToSystemTime
            SystemTimeToTzSpecificLocalTimeEx TzSpecificLocalTimeToSystemTimeEx
            LocalSystemTimeToLocalFileTime LocalFileTimeToLocalSystemTime
        """,
    },
    "tests/windows_system_eventnotification_api.rs": {
        "sens_network_alive_and_destination_quality_queries_execute": """
            IsDestinationReachableA IsDestinationReachableW IsNetworkAlive
        """,
    },
    "tests/windows_system_io_api.rs": {
        "completion_port_posts_and_receives_single_and_multiple_packets": """
            CreateIoCompletionPort PostQueuedCompletionStatus GetQueuedCompletionStatus
            GetQueuedCompletionStatusEx
        """,
        "overlapped_file_completion_cancel_and_control_surfaces_execute": """
            DeviceIoControl BindIoCompletionCallback GetOverlappedResult GetOverlappedResultEx
            CancelIo CancelIoEx CancelSynchronousIo
        """,
    },
    "tests/windows_library_loader_api.rs": {
        "module_handles_filenames_proc_addresses_and_legacy_surfaces_execute": """
            DisableThreadLibraryCalls FreeLibraryAndExitThread GetModuleFileNameA GetModuleFileNameW
            GetModuleHandleA GetModuleHandleW GetModuleHandleExA GetModuleHandleExW GetProcAddress
            LoadLibraryA LoadLibraryW LoadLibraryExA LoadLibraryExW LoadPackagedLibrary
            QueryOptionalDelayLoadedAPI LoadModule
        """,
        "dll_directory_paths_can_be_set_added_and_removed": """
            AddDllDirectory RemoveDllDirectory SetDefaultDllDirectories
            GetDllDirectoryA GetDllDirectoryW SetDllDirectoryA SetDllDirectoryW
        """,
        "system_dll_resources_enumerate_find_load_and_lock": """
            EnumResourceLanguagesA EnumResourceLanguagesW EnumResourceNamesA EnumResourceNamesW
            EnumResourceTypesA EnumResourceTypesW EnumResourceLanguagesExA EnumResourceLanguagesExW
            EnumResourceNamesExA EnumResourceNamesExW EnumResourceTypesExA EnumResourceTypesExW
            FindResourceA FindResourceW FindResourceExA FindResourceExW
            LoadResource LockResource SizeofResource FreeResource
        """,
        "updating_resources_round_trips_custom_payloads": """
            BeginUpdateResourceA BeginUpdateResourceW UpdateResourceA UpdateResourceW
            EndUpdateResourceA EndUpdateResourceW
        """,
    },
    "tests/windows_stations_desktops_api.rs": {
        "window_stations_enumerate_open_query_and_reassign_execute": """
            CreateWindowStationA CreateWindowStationW OpenWindowStationA OpenWindowStationW
            EnumWindowStationsA EnumWindowStationsW CloseWindowStation SetProcessWindowStation
            GetProcessWindowStation GetUserObjectInformationA GetUserObjectInformationW
            SetUserObjectInformationA SetUserObjectInformationW
        """,
        "desktops_create_open_enumerate_and_thread_assignment_execute": """
            CreateDesktopA CreateDesktopW CreateDesktopExA CreateDesktopExW
            OpenDesktopA OpenDesktopW OpenInputDesktop EnumDesktopsA EnumDesktopsW
            EnumDesktopWindows SwitchDesktop SetThreadDesktop CloseDesktop GetThreadDesktop
        """,
        "broadcast_system_message_zero_recipient_surface_execute": """
            BroadcastSystemMessageA BroadcastSystemMessageW BroadcastSystemMessageExA BroadcastSystemMessageExW
        """,
    },
    "tests/windows_environment_api.rs": {
        "environment_variables_strings_and_blocks_roundtrip": """
            SetEnvironmentStringsW GetCommandLineA GetCommandLineW GetEnvironmentStrings
            GetEnvironmentStringsW FreeEnvironmentStringsA FreeEnvironmentStringsW
            GetEnvironmentVariableA GetEnvironmentVariableW SetEnvironmentVariableA SetEnvironmentVariableW
            ExpandEnvironmentStringsA ExpandEnvironmentStringsW CreateEnvironmentBlock
            DestroyEnvironmentBlock ExpandEnvironmentStringsForUserA ExpandEnvironmentStringsForUserW
        """,
        "current_directory_queries_and_noop_setters_execute": """
            SetCurrentDirectoryA SetCurrentDirectoryW GetCurrentDirectoryA GetCurrentDirectoryW
            NeedCurrentDirectoryForExePathA NeedCurrentDirectoryForExePathW
        """,
        "enclave_creation_surfaces_validate_invalid_handles": """
            IsEnclaveTypeSupported CreateEnclave LoadEnclaveData InitializeEnclave
            LoadEnclaveImageA LoadEnclaveImageW CallEnclave TerminateEnclave DeleteEnclave
        """,
        "enclave_data_and_attestation_surfaces_validate_invalid_inputs": """
            EnclaveGetAttestationReport EnclaveVerifyAttestationReport EnclaveSealData
            EnclaveUnsealData EnclaveEncryptDataForTrustlet EnclaveGetEnclaveInformation
            EnclaveUsesAttestedKeys EnclaveRestrictContainingProcessAccess
            EnclaveCopyIntoEnclave EnclaveCopyOutOfEnclave
        """,
    },
    "tests/windows_system_misc_api.rs": {
        "netbios_lana_enumeration_executes": """
            Netbios
        """,
        "application_verifier_heap_enumeration_visits_current_process": """
            VerifierEnumerateResource
        """,
        "mapi_free_buffer_accepts_null": """
            MAPIFreeBuffer
        """,
        "rtl_image_file_machines_identifies_the_current_executable": """
            RtlGetImageFileMachines
        """,
    },
    "tests/windows_process_status_api.rs": {
        "process_and_module_query_surfaces_execute": """
            EnumProcesses EnumProcessModules EnumProcessModulesEx
            GetModuleBaseNameA GetModuleBaseNameW GetModuleFileNameExA GetModuleFileNameExW
            GetModuleInformation GetMappedFileNameA GetMappedFileNameW
            GetProcessImageFileNameA GetProcessImageFileNameW
            K32EnumProcesses K32EnumProcessModules K32EnumProcessModulesEx
            K32GetModuleBaseNameA K32GetModuleBaseNameW K32GetModuleFileNameExA K32GetModuleFileNameExW
            K32GetModuleInformation K32GetMappedFileNameA K32GetMappedFileNameW
            K32GetProcessImageFileNameA K32GetProcessImageFileNameW
        """,
        "memory_system_status_and_driver_query_surfaces_execute": """
            EmptyWorkingSet InitializeProcessForWsWatch GetWsChanges GetWsChangesEx
            QueryWorkingSet QueryWorkingSetEx GetProcessMemoryInfo GetPerformanceInfo
            EnumPageFilesA EnumPageFilesW EnumDeviceDrivers
            GetDeviceDriverBaseNameA GetDeviceDriverBaseNameW GetDeviceDriverFileNameA GetDeviceDriverFileNameW
            K32EmptyWorkingSet K32InitializeProcessForWsWatch K32GetWsChanges K32GetWsChangesEx
            K32QueryWorkingSet K32QueryWorkingSetEx K32GetProcessMemoryInfo K32GetPerformanceInfo
            K32EnumPageFilesA K32EnumPageFilesW K32EnumDeviceDrivers
            K32GetDeviceDriverBaseNameA K32GetDeviceDriverBaseNameW K32GetDeviceDriverFileNameA K32GetDeviceDriverFileNameW
        """,
    },
    "tests/windows_mailslots_api.rs": {
        "mailslot_ansi_and_wide_servers_accept_info_changes_and_messages": """
            CreateMailslotA CreateMailslotW GetMailslotInfo SetMailslotInfo
        """,
    },
    "tests/windows_networkmanagement_multicast_api.rs": {
        "madcap_startup_scopes_uid_and_invalid_lease_requests_execute": """
            McastApiCleanup McastApiStartup McastEnumerateScopes McastGenUID
            McastReleaseAddress McastRenewAddress McastRequestAddress
        """,
    },
    "tests/windows_media_directshow_api.rs": {
        "directshow_error_text_queries_return_ansi_and_wide_messages": """
            AMGetErrorTextA AMGetErrorTextW
        """,
    },
    "tests/windows_media_timers_api.rs": {
        "multimedia_timer_caps_period_time_and_callbacks_execute": """
            timeBeginPeriod timeEndPeriod timeGetDevCaps timeGetSystemTime timeGetTime
            timeKillEvent timeSetEvent
        """,
    },
    "tests/windows_networking_websocket_api.rs": {
        "websocket_client_server_handshake_and_message_round_trip_in_memory": """
            WebSocketAbortHandle WebSocketBeginClientHandshake WebSocketBeginServerHandshake
            WebSocketCompleteAction WebSocketCreateClientHandle WebSocketCreateServerHandle
            WebSocketDeleteHandle WebSocketEndClientHandshake WebSocketEndServerHandshake
            WebSocketGetAction WebSocketGetGlobalProperty WebSocketReceive WebSocketSend
        """,
    },
    "tests/windows_ui_hidpi_api.rs": {
        "hi_dpi_process_thread_window_dialog_theme_and_monitor_queries_execute": """
            AdjustWindowRectExForDpi AreDpiAwarenessContextsEqual EnableNonClientDpiScaling
            GetAwarenessFromDpiAwarenessContext GetDialogControlDpiChangeBehavior
            GetDialogDpiChangeBehavior GetDpiAwarenessContextForProcess GetDpiForMonitor
            GetDpiForSystem GetDpiForWindow GetDpiFromDpiAwarenessContext GetProcessDpiAwareness
            GetSystemDpiForProcess GetSystemMetricsForDpi GetThreadDpiAwarenessContext
            GetThreadDpiHostingBehavior GetWindowDpiAwarenessContext GetWindowDpiHostingBehavior
            IsValidDpiAwarenessContext LogicalToPhysicalPointForPerMonitorDPI OpenThemeDataForDpi
            PhysicalToLogicalPointForPerMonitorDPI SetDialogControlDpiChangeBehavior
            SetDialogDpiChangeBehavior SetProcessDpiAwareness SetProcessDpiAwarenessContext
            SetThreadDpiAwarenessContext SetThreadDpiHostingBehavior SystemParametersInfoForDpi
        """,
    },
    "tests/windows_ui_input_api.rs": {
        "raw_input_registration_enumeration_info_and_error_paths_execute": """
            DefRawInputProc GetCIMSSM GetCurrentInputMessageSource GetRawInputBuffer
            GetRawInputData GetRawInputDeviceInfoA GetRawInputDeviceInfoW GetRawInputDeviceList
            GetRegisteredRawInputDevices RegisterRawInputDevices
        """,
    },
    "tests/windows_ui_input_touch_api.rs": {
        "touch_registration_gesture_configuration_and_invalid_input_handles_execute": """
            CloseGestureInfoHandle CloseTouchInputHandle GetGestureConfig GetGestureExtraArgs
            GetGestureInfo GetTouchInputInfo IsTouchWindow RegisterTouchWindow SetGestureConfig
            UnregisterTouchWindow
        """,
    },
    "tests/windows_ui_magnification_api.rs": {
        "magnification_control_fullscreen_input_filter_transform_and_callback_execute": """
            MagGetColorEffect MagGetFullscreenColorEffect MagGetFullscreenTransform
            MagGetImageScalingCallback MagGetInputTransform MagGetWindowFilterList
            MagGetWindowSource MagGetWindowTransform MagInitialize MagSetColorEffect
            MagSetFullscreenColorEffect MagSetFullscreenTransform MagSetImageScalingCallback
            MagSetInputTransform MagSetWindowFilterList MagSetWindowSource MagSetWindowTransform
            MagShowSystemCursor MagUninitialize
        """,
    },
    "tests/windows_pipes_api.rs": {
        "anonymous_pipe_peek_info_and_roundtrip_execute": """
            CreatePipe PeekNamedPipe GetNamedPipeInfo
        """,
        "named_pipe_transact_state_identity_and_impersonation_execute": """
            ConnectNamedPipe DisconnectNamedPipe SetNamedPipeHandleState TransactNamedPipe
            CreateNamedPipeW WaitNamedPipeW GetNamedPipeClientComputerNameA
            GetNamedPipeClientComputerNameW ImpersonateNamedPipeClient GetNamedPipeHandleStateA
            GetNamedPipeHandleStateW GetNamedPipeClientProcessId GetNamedPipeClientSessionId
            GetNamedPipeServerProcessId GetNamedPipeServerSessionId
        """,
        "named_pipe_call_and_wait_entry_points_roundtrip": """
            CreateNamedPipeA WaitNamedPipeA CallNamedPipeA CallNamedPipeW
        """,
    },
    "tests/windows_threading_sync_api.rs": {
        "critical_sections_srw_locks_condition_variables_init_once_and_slists_execute": """
            AcquireSRWLockExclusive AcquireSRWLockShared DeleteCriticalSection EnterCriticalSection
            InitOnceBeginInitialize InitOnceComplete InitOnceExecuteOnce InitOnceInitialize
            InitializeConditionVariable InitializeCriticalSection InitializeCriticalSectionAndSpinCount InitializeCriticalSectionEx
            InitializeSListHead InitializeSRWLock InterlockedFlushSList InterlockedPopEntrySList
            InterlockedPushEntrySList InterlockedPushListSListEx LeaveCriticalSection QueryDepthSList
            ReleaseSRWLockExclusive ReleaseSRWLockShared SetCriticalSectionSpinCount SleepConditionVariableCS
            SleepConditionVariableSRW TryAcquireSRWLockExclusive TryAcquireSRWLockShared TryEnterCriticalSection
            WakeAllConditionVariable WakeConditionVariable
        """,
        "events_mutexes_semaphores_and_wait_functions_execute": """
            CreateEventA CreateEventExA CreateEventExW CreateEventW
            CreateMutexA CreateMutexExA CreateMutexExW CreateMutexW
            CreateSemaphoreA CreateSemaphoreExA CreateSemaphoreExW CreateSemaphoreW
            OpenEventA OpenEventW OpenMutexW OpenSemaphoreW PulseEvent
            ReleaseMutex ReleaseSemaphore ResetEvent SetEvent SignalObjectAndWait
            WaitForMultipleObjects WaitForMultipleObjectsEx WaitForSingleObject WaitForSingleObjectEx
        """,
        "waitable_timers_execute": """
            CancelWaitableTimer CreateWaitableTimerA CreateWaitableTimerExA CreateWaitableTimerExW
            CreateWaitableTimerW OpenWaitableTimerA OpenWaitableTimerW SetWaitableTimer SetWaitableTimerEx
        """,
        "timer_queues_execute_and_clean_up_callbacks": """
            CancelTimerQueueTimer ChangeTimerQueueTimer CreateTimerQueue CreateTimerQueueTimer
            DeleteTimerQueue DeleteTimerQueueEx DeleteTimerQueueTimer SetTimerQueueTimer
        """,
        "address_waits_apcs_work_items_and_registered_waits_execute": """
            QueueUserAPC QueueUserAPC2 QueueUserWorkItem RegisterWaitForSingleObject
            UnregisterWait UnregisterWaitEx WaitOnAddress WakeByAddressAll WakeByAddressSingle
            Sleep SleepEx SwitchToThread
        """,
    },
    "tests/windows_threading_process_api.rs": {
        "current_process_thread_identity_priority_and_query_surfaces_execute": """
            FlushProcessWriteBuffers GetCurrentProcess GetCurrentProcessId GetCurrentProcessToken
            GetCurrentThread GetCurrentThreadEffectiveToken GetCurrentThreadId GetCurrentThreadToken
            GetExitCodeProcess GetExitCodeThread GetGuiResources GetMachineTypeAttributes
            GetPriorityClass GetProcessAffinityMask GetProcessDEPPolicy GetProcessDefaultCpuSets
            GetProcessGroupAffinity GetProcessHandleCount GetProcessId GetProcessIdOfThread
            GetProcessIoCounters GetProcessMitigationPolicy GetProcessPriorityBoost GetProcessShutdownParameters
            GetProcessTimes GetProcessVersion GetProcessWorkingSetSize GetStartupInfoA
            GetStartupInfoW GetSystemTimes GetThreadDescription GetThreadIOPendingFlag
            GetThreadId GetThreadIdealProcessorEx GetThreadInformation GetThreadPriority
            GetThreadPriorityBoost GetThreadSelectedCpuSets GetThreadTimes IsImmersiveProcess
            IsProcessCritical IsProcessorFeaturePresent IsThreadAFiber IsWow64Process
            OpenProcess OpenProcessToken OpenThread OpenThreadToken QueryFullProcessImageNameA
            QueryFullProcessImageNameW QueryProcessAffinityUpdateMode SetPriorityClass SetProcessPriorityBoost
            SetProcessShutdownParameters SetThreadDescription SetThreadPriority SetThreadPriorityBoost
        """,
        "processor_group_and_numa_query_surfaces_execute": """
            GetActiveProcessorCount GetActiveProcessorGroupCount GetCurrentProcessorNumber GetCurrentProcessorNumberEx
            GetMaximumProcessorCount GetMaximumProcessorGroupCount GetNumaAvailableMemoryNode GetNumaAvailableMemoryNodeEx
            GetNumaHighestNodeNumber GetNumaNodeNumberFromHandle GetNumaNodeProcessorMask GetNumaProcessorNode
            GetNumaProcessorNodeEx GetNumaProximityNode GetNumaProximityNodeEx
        """,
        "tls_and_fls_slots_roundtrip_values": """
            FlsAlloc FlsFree FlsGetValue FlsGetValue2 FlsSetValue
            TlsAlloc TlsFree TlsGetValue TlsGetValue2 TlsSetValue
        """,
    },
    "tests/windows_threading_misc_api.rs": {
        "synchronization_barrier_releases_one_of_two_waiting_threads": """
            InitializeSynchronizationBarrier EnterSynchronizationBarrier DeleteSynchronizationBarrier
        """,
        "thread_stack_limits_wow64_machine_and_stack_guarantee_are_reported": """
            GetCurrentThreadStackLimits IsWow64Process2 SetThreadStackGuarantee
        """,
        "process_and_thread_information_memory_priorities_round_trip": """
            GetProcessInformation SetProcessInformation GetThreadInformation SetThreadInformation
        """,
        "process_affinity_mask_and_auto_update_mode_are_set_to_their_current_values": """
            SetProcessAffinityMask QueryProcessAffinityUpdateMode SetProcessAffinityUpdateMode
        """,
    },
    "tests/windows_threading_affinity_api.rs": {
        "affinity_masks_groups_and_ideal_processors_round_trip": """
            GetProcessAffinityMask SetThreadAffinityMask SetThreadIdealProcessor GetThreadIdealProcessorEx
            SetThreadIdealProcessorEx GetThreadGroupAffinity SetThreadGroupAffinity GetProcessGroupAffinity
        """,
        "default_and_selected_cpu_sets_clear_and_query_empty_selections": """
            SetProcessDefaultCpuSets SetProcessDefaultCpuSetMasks SetThreadSelectedCpuSets
            SetThreadSelectedCpuSetMasks GetProcessDefaultCpuSets GetProcessDefaultCpuSetMasks
            GetThreadSelectedCpuSets GetThreadSelectedCpuSetMasks
        """,
        "thread_descriptions_round_trip_and_startup_info_is_populated": """
            SetThreadDescription GetThreadDescription GetStartupInfoW
        """,
    },
    "tests/windows_threading_lifetime_api.rs": {
        "fibers_round_trip_through_normal_and_extended_creation": """
            ConvertFiberToThread ConvertThreadToFiber ConvertThreadToFiberEx CreateFiber
            CreateFiberEx DeleteFiber SwitchToFiber
        """,
        "created_threads_suspend_resume_and_return_an_exit_code": """
            CreateThread ResumeThread SuspendThread
        """,
        "ansi_and_wide_process_creation_launch_input_idle_processes": """
            CreateProcessA CreateProcessW TerminateProcess WaitForInputIdle
        """,
    },
    "tests/windows_threading_pool_api.rs": {
        "threadpool_work_and_simple_callbacks_execute": """
            CallbackMayRunLong CloseThreadpoolWork CreateThreadpoolWork DisassociateCurrentThreadFromCallback
            SubmitThreadpoolWork TrySubmitThreadpoolCallback WaitForThreadpoolWorkCallbacks
        """,
        "threadpool_timer_and_wait_objects_execute": """
            CloseThreadpoolTimer CloseThreadpoolWait CreateThreadpoolTimer CreateThreadpoolWait
            IsThreadpoolTimerSet SetThreadpoolTimer SetThreadpoolTimerEx SetThreadpoolWait
            SetThreadpoolWaitEx WaitForThreadpoolTimerCallbacks WaitForThreadpoolWaitCallbacks
        """,
        "threadpool_completion_io_reads_a_file_and_cancels_a_pending_start": """
            CancelThreadpoolIo CloseThreadpoolIo CreateThreadpoolIo StartThreadpoolIo WaitForThreadpoolIoCallbacks
        """,
        "callback_return_cleanup_actions_release_their_objects": """
            FreeLibraryWhenCallbackReturns LeaveCriticalSectionWhenCallbackReturns ReleaseMutexWhenCallbackReturns
            ReleaseSemaphoreWhenCallbackReturns SetEventWhenCallbackReturns
        """,
        "custom_pool_limits_stack_settings_and_cleanup_groups_execute": """
            CloseThreadpool CloseThreadpoolCleanupGroup CloseThreadpoolCleanupGroupMembers CreateThreadpool
            CreateThreadpoolCleanupGroup QueryThreadpoolStackInformation SetThreadpoolStackInformation
            SetThreadpoolThreadMaximum SetThreadpoolThreadMinimum
        """,
    },
    "tests/windows_system_kernel_api.rs": {
        "rtl_slist_operations_preserve_lifo_order_and_depth": """
            RtlInitializeSListHead RtlQueryDepthSList RtlFirstEntrySList
            RtlInterlockedPushEntrySList RtlInterlockedPopEntrySList
            RtlInterlockedFlushSList RtlInterlockedPushListSListEx
        """,
    },
    "tests/windows_compression_api.rs": {
        "compression_buffer_round_trips_all_algorithms": """
            CreateCompressor CreateDecompressor Compress ResetCompressor ResetDecompressor
            Decompress CloseDecompressor CloseCompressor
        """,
        "compression_information_classes_follow_algorithm_and_mode": """
            CreateCompressor QueryCompressorInformation SetCompressorInformation CloseCompressor
            CreateDecompressor QueryDecompressorInformation SetDecompressorInformation CloseDecompressor
        """,
    },
    "tests/windows_ddraw_core_api.rs": {
        "ddraw_exports_enumerate_and_create": """
            DirectDrawCreate DirectDrawCreateClipper DirectDrawCreateEx DirectDrawEnumerateA
            DirectDrawEnumerateExA DirectDrawEnumerateExW DirectDrawEnumerateW
        """,
        "ddraw_object_interfaces_accept_versioned_calls": """
            IDirectDraw_Compact IDirectDraw_CreateClipper IDirectDraw_CreatePalette IDirectDraw_CreateSurface
            IDirectDraw_DuplicateSurface IDirectDraw_EnumDisplayModes IDirectDraw_EnumSurfaces IDirectDraw_FlipToGDISurface
            IDirectDraw_GetCaps IDirectDraw_GetDisplayMode IDirectDraw_GetFourCCCodes IDirectDraw_GetGDISurface
            IDirectDraw_GetMonitorFrequency IDirectDraw_GetScanLine IDirectDraw_GetVerticalBlankStatus IDirectDraw_Initialize
            IDirectDraw_RestoreDisplayMode IDirectDraw_SetCooperativeLevel IDirectDraw_SetDisplayMode IDirectDraw_WaitForVerticalBlank
            IDirectDraw2_Compact IDirectDraw2_CreateClipper IDirectDraw2_CreatePalette IDirectDraw2_CreateSurface
            IDirectDraw2_DuplicateSurface IDirectDraw2_EnumDisplayModes IDirectDraw2_EnumSurfaces IDirectDraw2_FlipToGDISurface
            IDirectDraw2_GetAvailableVidMem IDirectDraw2_GetCaps IDirectDraw2_GetDisplayMode IDirectDraw2_GetFourCCCodes
            IDirectDraw2_GetGDISurface IDirectDraw2_GetMonitorFrequency IDirectDraw2_GetScanLine IDirectDraw2_GetVerticalBlankStatus
            IDirectDraw2_Initialize IDirectDraw2_RestoreDisplayMode IDirectDraw2_SetCooperativeLevel IDirectDraw2_SetDisplayMode
            IDirectDraw2_WaitForVerticalBlank IDirectDraw4_Compact IDirectDraw4_CreateClipper IDirectDraw4_CreatePalette
            IDirectDraw4_CreateSurface IDirectDraw4_DuplicateSurface IDirectDraw4_EnumDisplayModes IDirectDraw4_EnumSurfaces
            IDirectDraw4_FlipToGDISurface IDirectDraw4_GetAvailableVidMem IDirectDraw4_GetCaps IDirectDraw4_GetDeviceIdentifier
            IDirectDraw4_GetDisplayMode IDirectDraw4_GetFourCCCodes IDirectDraw4_GetGDISurface IDirectDraw4_GetMonitorFrequency
            IDirectDraw4_GetScanLine IDirectDraw4_GetSurfaceFromDC IDirectDraw4_GetVerticalBlankStatus IDirectDraw4_Initialize
            IDirectDraw4_RestoreAllSurfaces IDirectDraw4_RestoreDisplayMode IDirectDraw4_SetCooperativeLevel IDirectDraw4_SetDisplayMode
            IDirectDraw4_TestCooperativeLevel IDirectDraw4_WaitForVerticalBlank IDirectDraw7_Compact IDirectDraw7_CreateClipper
            IDirectDraw7_CreatePalette IDirectDraw7_CreateSurface IDirectDraw7_DuplicateSurface IDirectDraw7_EnumDisplayModes
            IDirectDraw7_EnumSurfaces IDirectDraw7_EvaluateMode IDirectDraw7_FlipToGDISurface IDirectDraw7_GetAvailableVidMem
            IDirectDraw7_GetCaps IDirectDraw7_GetDeviceIdentifier IDirectDraw7_GetDisplayMode IDirectDraw7_GetFourCCCodes
            IDirectDraw7_GetGDISurface IDirectDraw7_GetMonitorFrequency IDirectDraw7_GetScanLine IDirectDraw7_GetSurfaceFromDC
            IDirectDraw7_GetVerticalBlankStatus IDirectDraw7_Initialize IDirectDraw7_RestoreAllSurfaces IDirectDraw7_RestoreDisplayMode
            IDirectDraw7_SetCooperativeLevel IDirectDraw7_SetDisplayMode IDirectDraw7_StartModeTest IDirectDraw7_TestCooperativeLevel
            IDirectDraw7_WaitForVerticalBlank
        """,
        "ddraw_palette_clipper_gamma_and_color_control_smoke": """
            IDirectDrawPalette_GetCaps IDirectDrawPalette_GetEntries IDirectDrawPalette_Initialize IDirectDrawPalette_SetEntries
            IDirectDrawClipper_GetClipList IDirectDrawClipper_GetHWnd IDirectDrawClipper_Initialize IDirectDrawClipper_IsClipListChanged
            IDirectDrawClipper_SetClipList IDirectDrawClipper_SetHWnd IDirectDrawGammaControl_GetGammaRamp IDirectDrawGammaControl_SetGammaRamp
            IDirectDrawColorControl_GetColorControls IDirectDrawColorControl_SetColorControls
        """,
    },
    "tests/windows_ddraw_surface_api.rs": {
        "ddraw_surface_interfaces_accept_versioned_calls": """
            IDirectDrawSurface_AddAttachedSurface IDirectDrawSurface_AddOverlayDirtyRect IDirectDrawSurface_Blt IDirectDrawSurface_BltBatch
            IDirectDrawSurface_BltFast IDirectDrawSurface_DeleteAttachedSurface IDirectDrawSurface_EnumAttachedSurfaces IDirectDrawSurface_EnumOverlayZOrders
            IDirectDrawSurface_Flip IDirectDrawSurface_GetAttachedSurface IDirectDrawSurface_GetBltStatus IDirectDrawSurface_GetCaps
            IDirectDrawSurface_GetClipper IDirectDrawSurface_GetColorKey IDirectDrawSurface_GetDC IDirectDrawSurface_GetFlipStatus
            IDirectDrawSurface_GetOverlayPosition IDirectDrawSurface_GetPalette IDirectDrawSurface_GetPixelFormat IDirectDrawSurface_GetSurfaceDesc
            IDirectDrawSurface_Initialize IDirectDrawSurface_IsLost IDirectDrawSurface_Lock IDirectDrawSurface_ReleaseDC
            IDirectDrawSurface_Restore IDirectDrawSurface_SetClipper IDirectDrawSurface_SetColorKey IDirectDrawSurface_SetOverlayPosition
            IDirectDrawSurface_SetPalette IDirectDrawSurface_Unlock IDirectDrawSurface_UpdateOverlay IDirectDrawSurface_UpdateOverlayDisplay
            IDirectDrawSurface_UpdateOverlayZOrder IDirectDrawSurface2_AddAttachedSurface IDirectDrawSurface2_AddOverlayDirtyRect IDirectDrawSurface2_Blt
            IDirectDrawSurface2_BltBatch IDirectDrawSurface2_BltFast IDirectDrawSurface2_DeleteAttachedSurface IDirectDrawSurface2_EnumAttachedSurfaces
            IDirectDrawSurface2_EnumOverlayZOrders IDirectDrawSurface2_Flip IDirectDrawSurface2_GetAttachedSurface IDirectDrawSurface2_GetBltStatus
            IDirectDrawSurface2_GetCaps IDirectDrawSurface2_GetClipper IDirectDrawSurface2_GetColorKey IDirectDrawSurface2_GetDC
            IDirectDrawSurface2_GetDDInterface IDirectDrawSurface2_GetFlipStatus IDirectDrawSurface2_GetOverlayPosition IDirectDrawSurface2_GetPalette
            IDirectDrawSurface2_GetPixelFormat IDirectDrawSurface2_GetSurfaceDesc IDirectDrawSurface2_Initialize IDirectDrawSurface2_IsLost
            IDirectDrawSurface2_Lock IDirectDrawSurface2_PageLock IDirectDrawSurface2_PageUnlock IDirectDrawSurface2_ReleaseDC
            IDirectDrawSurface2_Restore IDirectDrawSurface2_SetClipper IDirectDrawSurface2_SetColorKey IDirectDrawSurface2_SetOverlayPosition
            IDirectDrawSurface2_SetPalette IDirectDrawSurface2_Unlock IDirectDrawSurface2_UpdateOverlay IDirectDrawSurface2_UpdateOverlayDisplay
            IDirectDrawSurface2_UpdateOverlayZOrder IDirectDrawSurface3_AddAttachedSurface IDirectDrawSurface3_AddOverlayDirtyRect IDirectDrawSurface3_Blt
            IDirectDrawSurface3_BltBatch IDirectDrawSurface3_BltFast IDirectDrawSurface3_DeleteAttachedSurface IDirectDrawSurface3_EnumAttachedSurfaces
            IDirectDrawSurface3_EnumOverlayZOrders IDirectDrawSurface3_Flip IDirectDrawSurface3_GetAttachedSurface IDirectDrawSurface3_GetBltStatus
            IDirectDrawSurface3_GetCaps IDirectDrawSurface3_GetClipper IDirectDrawSurface3_GetColorKey IDirectDrawSurface3_GetDC
            IDirectDrawSurface3_GetDDInterface IDirectDrawSurface3_GetFlipStatus IDirectDrawSurface3_GetOverlayPosition IDirectDrawSurface3_GetPalette
            IDirectDrawSurface3_GetPixelFormat IDirectDrawSurface3_GetSurfaceDesc IDirectDrawSurface3_Initialize IDirectDrawSurface3_IsLost
            IDirectDrawSurface3_Lock IDirectDrawSurface3_PageLock IDirectDrawSurface3_PageUnlock IDirectDrawSurface3_ReleaseDC
            IDirectDrawSurface3_Restore IDirectDrawSurface3_SetClipper IDirectDrawSurface3_SetColorKey IDirectDrawSurface3_SetOverlayPosition
            IDirectDrawSurface3_SetPalette IDirectDrawSurface3_SetSurfaceDesc IDirectDrawSurface3_Unlock IDirectDrawSurface3_UpdateOverlay
            IDirectDrawSurface3_UpdateOverlayDisplay IDirectDrawSurface3_UpdateOverlayZOrder IDirectDrawSurface4_AddAttachedSurface IDirectDrawSurface4_AddOverlayDirtyRect
            IDirectDrawSurface4_Blt IDirectDrawSurface4_BltBatch IDirectDrawSurface4_BltFast IDirectDrawSurface4_ChangeUniquenessValue
            IDirectDrawSurface4_DeleteAttachedSurface IDirectDrawSurface4_EnumAttachedSurfaces IDirectDrawSurface4_EnumOverlayZOrders IDirectDrawSurface4_Flip
            IDirectDrawSurface4_FreePrivateData IDirectDrawSurface4_GetAttachedSurface IDirectDrawSurface4_GetBltStatus IDirectDrawSurface4_GetCaps
            IDirectDrawSurface4_GetClipper IDirectDrawSurface4_GetColorKey IDirectDrawSurface4_GetDC IDirectDrawSurface4_GetDDInterface
            IDirectDrawSurface4_GetFlipStatus IDirectDrawSurface4_GetOverlayPosition IDirectDrawSurface4_GetPalette IDirectDrawSurface4_GetPixelFormat
            IDirectDrawSurface4_GetPrivateData IDirectDrawSurface4_GetSurfaceDesc IDirectDrawSurface4_GetUniquenessValue IDirectDrawSurface4_Initialize
            IDirectDrawSurface4_IsLost IDirectDrawSurface4_Lock IDirectDrawSurface4_PageLock IDirectDrawSurface4_PageUnlock
            IDirectDrawSurface4_ReleaseDC IDirectDrawSurface4_Restore IDirectDrawSurface4_SetClipper IDirectDrawSurface4_SetColorKey
            IDirectDrawSurface4_SetOverlayPosition IDirectDrawSurface4_SetPalette IDirectDrawSurface4_SetPrivateData IDirectDrawSurface4_SetSurfaceDesc
            IDirectDrawSurface4_Unlock IDirectDrawSurface4_UpdateOverlay IDirectDrawSurface4_UpdateOverlayDisplay IDirectDrawSurface4_UpdateOverlayZOrder
            IDirectDrawSurface7_AddAttachedSurface IDirectDrawSurface7_AddOverlayDirtyRect IDirectDrawSurface7_Blt IDirectDrawSurface7_BltBatch
            IDirectDrawSurface7_BltFast IDirectDrawSurface7_ChangeUniquenessValue IDirectDrawSurface7_DeleteAttachedSurface IDirectDrawSurface7_EnumAttachedSurfaces
            IDirectDrawSurface7_EnumOverlayZOrders IDirectDrawSurface7_Flip IDirectDrawSurface7_FreePrivateData IDirectDrawSurface7_GetAttachedSurface
            IDirectDrawSurface7_GetBltStatus IDirectDrawSurface7_GetCaps IDirectDrawSurface7_GetClipper IDirectDrawSurface7_GetColorKey
            IDirectDrawSurface7_GetDC IDirectDrawSurface7_GetDDInterface IDirectDrawSurface7_GetFlipStatus IDirectDrawSurface7_GetLOD
            IDirectDrawSurface7_GetOverlayPosition IDirectDrawSurface7_GetPalette IDirectDrawSurface7_GetPixelFormat IDirectDrawSurface7_GetPriority
            IDirectDrawSurface7_GetPrivateData IDirectDrawSurface7_GetSurfaceDesc IDirectDrawSurface7_GetUniquenessValue IDirectDrawSurface7_Initialize
            IDirectDrawSurface7_IsLost IDirectDrawSurface7_Lock IDirectDrawSurface7_PageLock IDirectDrawSurface7_PageUnlock
            IDirectDrawSurface7_ReleaseDC IDirectDrawSurface7_Restore IDirectDrawSurface7_SetClipper IDirectDrawSurface7_SetColorKey
            IDirectDrawSurface7_SetLOD IDirectDrawSurface7_SetOverlayPosition IDirectDrawSurface7_SetPalette IDirectDrawSurface7_SetPriority
            IDirectDrawSurface7_SetPrivateData IDirectDrawSurface7_SetSurfaceDesc IDirectDrawSurface7_Unlock IDirectDrawSurface7_UpdateOverlay
            IDirectDrawSurface7_UpdateOverlayDisplay IDirectDrawSurface7_UpdateOverlayZOrder
        """,
    },
    "tests/windows_ddraw_video_api.rs": {
        "ddraw_video_port_and_kernel_interfaces_smoke": """
            IDDVideoPortContainer_CreateVideoPort IDDVideoPortContainer_EnumVideoPorts IDDVideoPortContainer_GetVideoPortConnectInfo IDDVideoPortContainer_QueryVideoPortStatus
            IDirectDrawVideoPort_Flip IDirectDrawVideoPort_GetBandwidthInfo IDirectDrawVideoPort_GetColorControls IDirectDrawVideoPort_GetFieldPolarity
            IDirectDrawVideoPort_GetInputFormats IDirectDrawVideoPort_GetOutputFormats IDirectDrawVideoPort_GetVideoLine IDirectDrawVideoPort_GetVideoSignalStatus
            IDirectDrawVideoPort_SetColorControls IDirectDrawVideoPort_SetTargetSurface IDirectDrawVideoPort_StartVideo IDirectDrawVideoPort_StopVideo
            IDirectDrawVideoPort_UpdateVideo IDirectDrawVideoPort_WaitForSync IDirectDrawVideoPortNotify_AcquireNotification IDirectDrawVideoPortNotify_ReleaseNotification
            IDirectDrawKernel_GetCaps IDirectDrawKernel_GetKernelHandle IDirectDrawKernel_ReleaseKernelHandle IDirectDrawSurfaceKernel_GetKernelHandle
            IDirectDrawSurfaceKernel_ReleaseKernelHandle
        """,
    },
    "tests/windows_d2d_core_api.rs": {
        "d2d_factory_geometry_group_transformed_and_path_methods": """
            ID2D1Factory1_CreateEllipseGeometry ID2D1Factory1_CreateGeometryGroup
            ID2D1Factory1_CreatePathGeometry ID2D1Factory1_CreateRectangleGeometry
            ID2D1Factory1_CreateRoundedRectangleGeometry ID2D1Factory1_CreateTransformedGeometry
            ID2D1Factory1_GetDesktopDpi ID2D1Factory1_ReloadSystemMetrics ID2D1EllipseGeometry_GetEllipse
            ID2D1RectangleGeometry_GetRect ID2D1RoundedRectangleGeometry_GetRoundedRect
            ID2D1TransformedGeometry_GetSourceGeometry ID2D1TransformedGeometry_GetTransform
            ID2D1GeometryGroup_GetFillMode ID2D1GeometryGroup_GetSourceGeometries
            ID2D1GeometryGroup_GetSourceGeometryCount ID2D1Geometry_GetWidenedBounds
            ID2D1Geometry_StrokeContainsPoint ID2D1Geometry_GetFactory ID2D1Geometry_ComputePointAtLength
            ID2D1PathGeometry_Stream ID2D1PathGeometry_GetFigureCount ID2D1PathGeometry_Open
            ID2D1GeometrySink_AddArc ID2D1GeometrySink_AddBeziers ID2D1GeometrySink_AddLines
            ID2D1GeometrySink_AddQuadraticBezier ID2D1GeometrySink_AddQuadraticBeziers
            ID2D1GeometrySink_BeginFigure ID2D1GeometrySink_Close ID2D1GeometrySink_EndFigure
            ID2D1GeometrySink_SetFillMode ID2D1GeometrySink_SetSegmentFlags
        """,
        "d2d_factory_creates_hwnd_dxgi_and_dc_targets": """
            ID2D1Factory_CreateHwndRenderTarget ID2D1Factory_CreateDxgiSurfaceRenderTarget
            ID2D1Factory_CreateDCRenderTarget ID2D1HwndRenderTarget_CheckWindowState
            ID2D1HwndRenderTarget_GetHwnd ID2D1HwndRenderTarget_Resize ID2D1DCRenderTarget_BindDC
            ID2D1GdiInteropRenderTarget_GetDC ID2D1GdiInteropRenderTarget_ReleaseDC
        """,
        "d2d_render_target_text_brushes_state_and_shared_bitmaps": """
            ID2D1RenderTarget_BeginDraw ID2D1RenderTarget_EndDraw ID2D1RenderTarget_CreateBitmap
            ID2D1RenderTarget_CreateBitmapBrush ID2D1RenderTarget_CreateGradientStopCollection
            ID2D1RenderTarget_CreateLayer ID2D1RenderTarget_CreateLinearGradientBrush
            ID2D1RenderTarget_CreateRadialGradientBrush ID2D1RenderTarget_CreateSharedBitmap
            ID2D1RenderTarget_CreateSolidColorBrush ID2D1RenderTarget_DrawGlyphRun ID2D1RenderTarget_DrawText
            ID2D1RenderTarget_DrawTextLayout ID2D1RenderTarget_GetTextAntialiasMode
            ID2D1RenderTarget_GetTextRenderingParams ID2D1RenderTarget_GetTransform
            ID2D1RenderTarget_IsSupported ID2D1RenderTarget_SetTextAntialiasMode
            ID2D1RenderTarget_SetTextRenderingParams ID2D1RenderTarget_SetTransform
            ID2D1Factory1_CreateDrawingStateBlock ID2D1BitmapBrush_GetBitmap ID2D1BitmapBrush_GetExtendModeX
            ID2D1BitmapBrush_GetExtendModeY ID2D1BitmapBrush_GetInterpolationMode ID2D1BitmapBrush_SetBitmap
            ID2D1BitmapBrush_SetExtendModeX ID2D1BitmapBrush_SetExtendModeY
            ID2D1BitmapBrush_SetInterpolationMode ID2D1Brush_GetOpacity ID2D1Brush_GetTransform
            ID2D1Brush_SetOpacity ID2D1Brush_SetTransform ID2D1SolidColorBrush_GetColor
            ID2D1SolidColorBrush_SetColor ID2D1LinearGradientBrush_GetEndPoint
            ID2D1LinearGradientBrush_GetGradientStopCollection ID2D1LinearGradientBrush_GetStartPoint
            ID2D1LinearGradientBrush_SetEndPoint ID2D1LinearGradientBrush_SetStartPoint
            ID2D1RadialGradientBrush_GetCenter ID2D1RadialGradientBrush_GetGradientOriginOffset
            ID2D1RadialGradientBrush_GetGradientStopCollection ID2D1RadialGradientBrush_GetRadiusX
            ID2D1RadialGradientBrush_GetRadiusY ID2D1RadialGradientBrush_SetCenter
            ID2D1RadialGradientBrush_SetGradientOriginOffset ID2D1RadialGradientBrush_SetRadiusX
            ID2D1RadialGradientBrush_SetRadiusY ID2D1GradientStopCollection_GetColorInterpolationGamma
            ID2D1GradientStopCollection_GetGradientStopCount ID2D1GradientStopCollection_GetGradientStops
            ID2D1Layer_GetSize ID2D1DrawingStateBlock_GetDescription
            ID2D1DrawingStateBlock_GetTextRenderingParams ID2D1DrawingStateBlock_SetDescription
            ID2D1DrawingStateBlock_SetTextRenderingParams
            ID2D1GradientStopCollection_GetExtendMode
        """,
    },
    "tests/windows_d2d_misc_api.rs": {
        "d2d_bitmap1_color_context_options_surface_and_mapping": """
            ID2D1DeviceContext_CreateBitmap ID2D1DeviceContext_CreateBitmapFromDxgiSurface
            ID2D1Bitmap1_GetColorContext ID2D1Bitmap1_GetOptions ID2D1Bitmap1_GetSurface ID2D1Bitmap1_Map
            ID2D1Bitmap1_Unmap
        """,
        "d2d_device_texture_memory_limits_and_clear_resources": """
            ID2D1Device_ClearResources ID2D1Device_GetMaximumTextureMemory ID2D1Device_SetMaximumTextureMemory
        """,
        "d2d_exported_functions_compute_scale_create_device_and_mesh_points": """
            D2D1ComputeMaximumScaleFactor D2D1GetGradientMeshInteriorPointsFromCoonsPatch D2D1CreateDevice
            D2D1CreateDeviceContext
        """,
        "d2d_factory_version_chain_creates_devices": """
            ID2D1Factory1_CreateDevice ID2D1Factory2_CreateDevice ID2D1Factory3_CreateDevice
            ID2D1Factory4_CreateDevice ID2D1Factory5_CreateDevice ID2D1Factory6_CreateDevice
            ID2D1Factory7_CreateDevice ID2D1Factory8_CreateDevice
            ID2D1DeviceContext7_GetPaintFeatureLevel
            ID2D1DeviceContext7_DrawPaintGlyphRun
            ID2D1DeviceContext7_DrawGlyphRunWithColorSupport
        """,
        "d2d_device_version_chain_creates_contexts": """
            ID2D1Device_CreateDeviceContext ID2D1Device1_CreateDeviceContext ID2D1Device2_CreateDeviceContext
            ID2D1Device3_CreateDeviceContext ID2D1Device4_CreateDeviceContext ID2D1Device5_CreateDeviceContext
            ID2D1Device6_CreateDeviceContext ID2D1Device7_CreateDeviceContext
        """,
        "d2d_gdi_metafile_bounds_stream_sink_and_dpi": """
            ID2D1GdiMetafile_GetBounds ID2D1GdiMetafile_Stream ID2D1GdiMetafileSink_ProcessRecord
            ID2D1DeviceContext_GetDpi
            ID2D1GdiMetafile1_GetDpi
            ID2D1GdiMetafile1_GetSourceBounds
            ID2D1GdiMetafileSink1_ProcessRecord
        """,
        "d2d_path_geometry1_compute_point_and_segment_at_length": """
            ID2D1Factory1_CreatePathGeometry ID2D1PathGeometry1_ComputePointAndSegmentAtLength
            ID2D1PathGeometry_Open ID2D1GeometrySink_AddLines ID2D1GeometrySink_BeginFigure
            ID2D1GeometrySink_Close ID2D1GeometrySink_EndFigure
        """,
        "d2d_print_control_adds_pages_and_closes": """
            ID2D1Device_CreatePrintControl ID2D1PrintControl_AddPage ID2D1PrintControl_Close
        """,
        "d2d_drawing_state_block_description_and_text_state": """
            ID2D1Factory1_CreateDrawingStateBlock ID2D1DrawingStateBlock_GetDescription
            ID2D1DrawingStateBlock_GetTextRenderingParams ID2D1DrawingStateBlock_SetDescription
            ID2D1DrawingStateBlock_SetTextRenderingParams
            ID2D1DrawingStateBlock1_GetDescription
            ID2D1DrawingStateBlock1_SetDescription
        """,
    },
    "tests/windows_d2d_device_api.rs": {
        "d2d_device_factory_version_chain_and_device_state": """
            ID2D1Device_ClearResources ID2D1Device_GetMaximumTextureMemory ID2D1Device_SetMaximumTextureMemory
            ID2D1Multithread_Enter ID2D1Multithread_Leave ID2D1Multithread_GetMultithreadProtected
            ID2D1Factory1_GetRegisteredEffects ID2D1Factory1_GetEffectProperties
            ID2D1Properties_GetPropertyCount ID2D1Factory1_CreateStrokeStyle
            ID2D1StrokeStyle1_GetStrokeTransformType ID2D1Factory2_CreateGdiMetafile
            ID2D1Device1_SetRenderingPriority ID2D1Device1_GetRenderingPriority ID2D1Device2_GetDxgiDevice
            ID2D1Device2_FlushDeviceContexts ID2D1DeviceContext2_CreateBitmap
            ID2D1Device4_SetMaximumColorGlyphCacheMemory ID2D1Device4_GetMaximumColorGlyphCacheMemory
            ID2D1Factory1_CreateDevice ID2D1Factory2_CreateDevice ID2D1Factory3_CreateDevice
            ID2D1Factory4_CreateDevice ID2D1Factory5_CreateDevice ID2D1Factory6_CreateDevice
            ID2D1Factory7_CreateDevice ID2D1Device_CreateDeviceContext ID2D1Device1_CreateDeviceContext
            ID2D1Device2_CreateDeviceContext ID2D1Device3_CreateDeviceContext ID2D1Device4_CreateDeviceContext
            ID2D1Device5_CreateDeviceContext ID2D1Device6_CreateDeviceContext
        """,
        "d2d_device_context_creation_state_and_drawing_methods": """
            ID2D1DeviceContext_BeginDraw ID2D1DeviceContext_EndDraw ID2D1DeviceContext_CreateBitmapBrush
            ID2D1DeviceContext_CreateBitmapFromDxgiSurface ID2D1DeviceContext_CreateBitmapFromWicBitmap
            ID2D1DeviceContext_CreateColorContext ID2D1DeviceContext_CreateColorContextFromFilename
            ID2D1DeviceContext_CreateColorContextFromWicColorContext ID2D1DeviceContext_CreateCommandList
            ID2D1DeviceContext_CreateEffect ID2D1DeviceContext_CreateGradientStopCollection
            ID2D1DeviceContext_CreateImageBrush ID2D1DeviceContext_CreateLayer
            ID2D1DeviceContext_CreateSolidColorBrush ID2D1DeviceContext_DrawBitmap
            ID2D1DeviceContext_DrawGdiMetafile ID2D1DeviceContext_DrawGlyphRun ID2D1DeviceContext_DrawImage
            ID2D1DeviceContext_FillOpacityMask ID2D1DeviceContext_GetGlyphRunWorldBounds
            ID2D1DeviceContext_GetImageLocalBounds ID2D1DeviceContext_GetImageWorldBounds
            ID2D1DeviceContext_GetPrimitiveBlend ID2D1DeviceContext_GetRenderingControls
            ID2D1DeviceContext_GetUnitMode ID2D1DeviceContext_IsBufferPrecisionSupported
            ID2D1DeviceContext_IsDxgiFormatSupported ID2D1DeviceContext_PopLayer ID2D1DeviceContext_PushLayer
            ID2D1DeviceContext_SetAntialiasMode ID2D1DeviceContext_SetPrimitiveBlend
            ID2D1DeviceContext_SetRenderingControls ID2D1DeviceContext_SetTarget ID2D1DeviceContext_SetUnitMode
            ID2D1DeviceContext_GetDevice ID2D1DeviceContext_GetTarget ID2D1Effect_GetInput ID2D1Effect_SetInput
            ID2D1Effect_GetInputCount ID2D1BitmapBrush1_GetInterpolationMode1
            ID2D1BitmapBrush1_SetInterpolationMode1 ID2D1DeviceContext1_GetEffectInvalidRectangleCount
            ID2D1DeviceContext1_GetEffectInvalidRectangles ID2D1DeviceContext1_GetEffectRequiredInputRectangles
            ID2D1DeviceContext1_InvalidateEffectInputRectangle ID2D1CommandList_Close
            ID2D1ImageBrush_GetExtendModeX ID2D1ImageBrush_GetExtendModeY ID2D1ImageBrush_GetImage
            ID2D1ImageBrush_GetInterpolationMode ID2D1ImageBrush_GetSourceRectangle
            ID2D1ImageBrush_SetExtendModeX ID2D1ImageBrush_SetExtendModeY ID2D1ImageBrush_SetImage
            ID2D1ImageBrush_SetInterpolationMode ID2D1ImageBrush_SetSourceRectangle
            ID2D1ColorContext_GetColorSpace ID2D1ColorContext_GetProfile ID2D1ColorContext_GetProfileSize
            IWICColorContext_InitializeFromExifColorSpace IWICImagingFactory_CreateColorContext
            ID2D1GradientStopCollection1_GetBufferPrecision
            ID2D1GradientStopCollection1_GetColorInterpolationMode
            ID2D1GradientStopCollection1_GetGradientStops1
            ID2D1GradientStopCollection1_GetPostInterpolationSpace
            ID2D1GradientStopCollection1_GetPreInterpolationSpace ID2D1Factory2_CreateGdiMetafile
        """,
        "d2d_device_context2_ink_mesh_image_sources_and_lookup_tables": """
            ID2D1DeviceContext2_BeginDraw ID2D1DeviceContext2_EndDraw ID2D1DeviceContext2_CreateGradientMesh
            ID2D1DeviceContext2_CreateImageSourceFromDxgi ID2D1DeviceContext2_CreateImageSourceFromWic
            ID2D1DeviceContext2_CreateInk ID2D1DeviceContext2_CreateInkStyle
            ID2D1DeviceContext2_CreateLookupTable3D ID2D1DeviceContext2_CreateTransformedImageSource
            ID2D1DeviceContext2_DrawGdiMetafile ID2D1DeviceContext2_DrawGradientMesh
            ID2D1DeviceContext2_DrawInk ID2D1DeviceContext2_CreateSolidColorBrush
            ID2D1Factory1_CreatePathGeometry ID2D1Ink_AddSegments ID2D1Ink_GetBounds ID2D1Ink_GetSegmentCount
            ID2D1Ink_GetSegments ID2D1Ink_RemoveSegmentsAtEnd ID2D1Ink_SetSegmentAtEnd ID2D1Ink_SetSegments
            ID2D1Ink_SetStartPoint ID2D1Ink_GetStartPoint ID2D1Ink_StreamAsGeometry ID2D1InkStyle_GetNibShape
            ID2D1InkStyle_GetNibTransform ID2D1InkStyle_SetNibShape ID2D1InkStyle_SetNibTransform
            ID2D1GradientMesh_GetPatchCount ID2D1GradientMesh_GetPatches ID2D1ImageSourceFromWic_EnsureCached
            ID2D1ImageSourceFromWic_TrimCache ID2D1ImageSource_OfferResources
            ID2D1ImageSource_TryReclaimResources ID2D1TransformedImageSource_GetProperties
            ID2D1DeviceContext2_GetGradientMeshWorldBounds ID2D1Factory2_CreateGdiMetafile
            ID2D1ImageSourceFromWic_GetSource
            ID2D1TransformedImageSource_GetSource
        """,
        "d2d_device_context1_geometry_realizations": """
            ID2D1DeviceContext1_BeginDraw ID2D1DeviceContext1_EndDraw
            ID2D1DeviceContext1_CreateFilledGeometryRealization
            ID2D1DeviceContext1_CreateStrokedGeometryRealization ID2D1DeviceContext1_DrawGeometryRealization
            ID2D1DeviceContext1_CreateSolidColorBrush ID2D1Factory1_CreateRectangleGeometry
        """,
        "d2d_device_context3_sprite_batches": """
            ID2D1DeviceContext3_BeginDraw ID2D1DeviceContext3_EndDraw ID2D1DeviceContext3_Clear
            ID2D1DeviceContext3_CreateBitmap ID2D1DeviceContext3_CreateSpriteBatch
            ID2D1DeviceContext3_DrawSpriteBatch ID2D1DeviceContext3_SetAntialiasMode
            ID2D1SpriteBatch_AddSprites ID2D1SpriteBatch_GetSpriteCount ID2D1SpriteBatch_GetSprites
            ID2D1SpriteBatch_Clear
            ID2D1SpriteBatch_SetSprites
        """,
        "d2d_device_context4_svg_glyph_styles_and_color_glyphs": """
            ID2D1DeviceContext4_BeginDraw ID2D1DeviceContext4_EndDraw ID2D1DeviceContext4_CreateSvgGlyphStyle
            ID2D1DeviceContext4_CreateSolidColorBrush ID2D1DeviceContext4_DrawColorBitmapGlyphRun
            ID2D1DeviceContext4_DrawSvgGlyphRun ID2D1DeviceContext4_DrawText ID2D1DeviceContext4_DrawTextLayout
            ID2D1DeviceContext4_GetColorBitmapGlyphImage ID2D1DeviceContext4_GetSvgGlyphImage
            ID2D1SvgGlyphStyle_GetFill ID2D1SvgGlyphStyle_GetStroke ID2D1SvgGlyphStyle_GetStrokeDashesCount
            ID2D1SvgGlyphStyle_SetFill ID2D1SvgGlyphStyle_SetStroke
        """,
        "d2d_device_context5_color_contexts_and_context6_blend_image": """
            ID2D1DeviceContext5_BeginDraw ID2D1DeviceContext5_EndDraw
            ID2D1DeviceContext5_CreateColorContextFromDxgiColorSpace
            ID2D1DeviceContext5_CreateColorContextFromSimpleColorProfile ID2D1ColorContext1_GetColorContextType
            ID2D1ColorContext1_GetDXGIColorSpace ID2D1ColorContext1_GetSimpleColorProfile
            ID2D1DeviceContext6_BlendImage
        """,
    },
    "tests/windows_d2d_svg_api.rs": {
        "d2d_svg_document_factory_and_attribute_objects": """
            ID2D1DeviceContext5_CreateSvgDocument ID2D1SvgDocument_CreatePaint ID2D1SvgDocument_CreatePathData
            ID2D1SvgDocument_CreatePointCollection ID2D1SvgDocument_CreateStrokeDashArray
            ID2D1SvgDocument_Deserialize ID2D1SvgDocument_FindElementById ID2D1SvgDocument_GetRoot
            ID2D1SvgDocument_SetRoot ID2D1SvgDocument_SetViewportSize ID2D1SvgDocument_GetViewportSize
            ID2D1SvgPaint_GetColor ID2D1SvgPaint_GetId ID2D1SvgPaint_GetIdLength ID2D1SvgPaint_GetPaintType
            ID2D1SvgPaint_SetColor ID2D1SvgPaint_SetId ID2D1SvgPaint_SetPaintType
            ID2D1SvgStrokeDashArray_GetDashes ID2D1SvgStrokeDashArray_GetDashesCount
            ID2D1SvgStrokeDashArray_RemoveDashesAtEnd ID2D1SvgStrokeDashArray_UpdateDashes
            ID2D1SvgPointCollection_GetPoints ID2D1SvgPointCollection_GetPointsCount
            ID2D1SvgPointCollection_RemovePointsAtEnd ID2D1SvgPointCollection_UpdatePoints
            ID2D1SvgPathData_CreatePathGeometry ID2D1SvgPathData_GetCommands ID2D1SvgPathData_GetCommandsCount
            ID2D1SvgPathData_GetSegmentData ID2D1SvgPathData_GetSegmentDataCount
            ID2D1SvgPathData_RemoveCommandsAtEnd ID2D1SvgPathData_RemoveSegmentDataAtEnd
            ID2D1SvgPathData_UpdateCommands ID2D1SvgPathData_UpdateSegmentData ID2D1SvgAttribute_Clone
            ID2D1SvgAttribute_GetElement ID2D1SvgElement_GetTagName ID2D1SvgElement_GetTagNameLength
            ID2D1SvgDocument_Serialize
        """,
        "d2d_svg_element_tree_navigation_and_mutation": """
            ID2D1SvgDocument_Deserialize ID2D1SvgDocument_GetRoot ID2D1SvgElement_AppendChild
            ID2D1SvgElement_CreateChild ID2D1SvgElement_GetDocument ID2D1SvgElement_GetFirstChild
            ID2D1SvgElement_GetLastChild ID2D1SvgElement_GetNextChild ID2D1SvgElement_GetParent
            ID2D1SvgElement_GetPreviousChild ID2D1SvgElement_GetTagName ID2D1SvgElement_GetTagNameLength
            ID2D1SvgElement_HasChildren ID2D1SvgElement_InsertChildBefore ID2D1SvgElement_IsTextContent
            ID2D1SvgElement_RemoveChild ID2D1SvgElement_ReplaceChild
        """,
        "d2d_svg_element_attributes_pod_string_and_object": """
            ID2D1SvgDocument_CreatePaint ID2D1SvgDocument_Deserialize ID2D1SvgDocument_FindElementById
            ID2D1SvgElement_GetSpecifiedAttributeCount ID2D1SvgElement_IsAttributeSpecified
            ID2D1SvgElement_RemoveAttribute ID2D1SvgElement_SetAttributeValue ID2D1SvgElement_GetAttributeValue
            ID2D1SvgElement_GetAttributeValueLength ID2D1SvgElement_SetTextValue ID2D1SvgElement_GetTextValue
            ID2D1SvgElement_GetTextValueLength
            ID2D1SvgElement_GetSpecifiedAttributeName
            ID2D1SvgElement_GetSpecifiedAttributeNameLength
        """,
        "d2d_svg_draw_document_and_path_geometry_sink": """
            ID2D1DeviceContext5_BeginDraw ID2D1DeviceContext5_EndDraw ID2D1DeviceContext5_CreateSvgDocument
            ID2D1DeviceContext5_DrawSvgDocument ID2D1SvgDocument_Deserialize
        """,
    },
    "tests/windows_d2d_commandsink_api.rs": {
        "d2d_command_list_streams_recorded_commands_into_sink": """
            ID2D1DeviceContext_CreateCommandList ID2D1DeviceContext_SetTarget ID2D1DeviceContext_BeginDraw
            ID2D1DeviceContext_EndDraw ID2D1DeviceContext_SetAntialiasMode
            ID2D1DeviceContext_SetTextAntialiasMode ID2D1DeviceContext_SetTags ID2D1DeviceContext_SetTransform
            ID2D1DeviceContext_SetPrimitiveBlend ID2D1DeviceContext_SetUnitMode
            ID2D1DeviceContext_SetTextRenderingParams ID2D1DeviceContext_Clear ID2D1DeviceContext_DrawLine
            ID2D1DeviceContext_DrawRectangle ID2D1DeviceContext_DrawGeometry ID2D1DeviceContext_FillRectangle
            ID2D1DeviceContext_FillGeometry ID2D1DeviceContext_FillMesh ID2D1DeviceContext_FillOpacityMask
            ID2D1DeviceContext_DrawBitmap ID2D1DeviceContext_DrawImage ID2D1DeviceContext_DrawGlyphRun
            ID2D1DeviceContext_PushAxisAlignedClip ID2D1DeviceContext_PopAxisAlignedClip
            ID2D1DeviceContext_PushLayer ID2D1DeviceContext_PopLayer ID2D1DeviceContext_CreateSolidColorBrush
            ID2D1DeviceContext_CreateLayer ID2D1DeviceContext_CreateBitmap ID2D1DeviceContext_CreateMesh
            ID2D1DeviceContext2_CreateGradientMesh ID2D1DeviceContext2_CreateInk ID2D1DeviceContext2_DrawInk
            ID2D1DeviceContext2_DrawGradientMesh ID2D1DeviceContext2_DrawGdiMetafile
            ID2D1DeviceContext3_CreateSpriteBatch ID2D1DeviceContext3_DrawSpriteBatch
            ID2D1DeviceContext6_BlendImage ID2D1CommandList_Stream ID2D1CommandList_Close
            ID2D1Factory1_CreateRectangleGeometry ID2D1Mesh_Open ID2D1TessellationSink_AddTriangles
            ID2D1TessellationSink_Close ID2D1Factory2_CreateGdiMetafile ID2D1CommandSink_BeginDraw
            ID2D1CommandSink_EndDraw ID2D1CommandSink_SetAntialiasMode ID2D1CommandSink_SetTags
            ID2D1CommandSink_SetTextAntialiasMode ID2D1CommandSink_SetTextRenderingParams
            ID2D1CommandSink_SetTransform ID2D1CommandSink_SetPrimitiveBlend ID2D1CommandSink_SetUnitMode
            ID2D1CommandSink_Clear ID2D1CommandSink_DrawGlyphRun ID2D1CommandSink_DrawLine
            ID2D1CommandSink_DrawGeometry ID2D1CommandSink_DrawRectangle ID2D1CommandSink_DrawBitmap
            ID2D1CommandSink_DrawImage ID2D1CommandSink_FillMesh ID2D1CommandSink_FillOpacityMask
            ID2D1CommandSink_FillGeometry ID2D1CommandSink_FillRectangle ID2D1CommandSink_PushAxisAlignedClip
            ID2D1CommandSink_PushLayer ID2D1CommandSink_PopAxisAlignedClip ID2D1CommandSink_PopLayer
            ID2D1CommandSink2_DrawInk ID2D1CommandSink2_DrawGradientMesh ID2D1CommandSink2_DrawGdiMetafile
            ID2D1CommandSink3_DrawSpriteBatch ID2D1CommandSink5_BlendImage
            ID2D1CommandSink_DrawGdiMetafile
        """,
        "d2d_command_sink_version_fallbacks_for_primitive_blend": """
            ID2D1DeviceContext_CreateCommandList ID2D1DeviceContext_SetTarget ID2D1DeviceContext_BeginDraw
            ID2D1DeviceContext_EndDraw ID2D1DeviceContext_SetPrimitiveBlend ID2D1CommandList_Stream
            ID2D1CommandList_Close ID2D1CommandSink_SetPrimitiveBlend ID2D1CommandSink1_SetPrimitiveBlend1
            ID2D1CommandSink4_SetPrimitiveBlend2
        """,
    },
    "tests/windows_d2d_effect_api.rs": {
        "d2d_factory_effect_registration_string_stream_enumeration_and_removal": """
            ID2D1Factory1_RegisterEffectFromStream ID2D1Factory1_RegisterEffectFromString
            ID2D1Factory1_UnregisterEffect ID2D1Factory1_GetRegisteredEffects ID2D1Factory1_GetEffectProperties
            ID2D1Properties_GetPropertyCount
        """,
        "d2d_effect_properties_inputs_and_output": """
            ID2D1DeviceContext_CreateEffect ID2D1DeviceContext_CreateBitmap
            ID2D1DeviceContext_CreateColorContext ID2D1Properties_GetPropertyCount
            ID2D1Properties_GetPropertyIndex ID2D1Properties_GetPropertyName
            ID2D1Properties_GetPropertyNameLength ID2D1Properties_GetSubProperties ID2D1Properties_GetType
            ID2D1Properties_GetValue ID2D1Properties_GetValueByName ID2D1Properties_GetValueSize
            ID2D1Properties_SetValue ID2D1Properties_SetValueByName ID2D1Effect_GetInput
            ID2D1Effect_GetInputCount ID2D1Effect_GetOutput ID2D1Effect_SetInput ID2D1Effect_SetInputCount
            ID2D1Bitmap1_Map ID2D1Bitmap1_Unmap ID2D1Transform_MapInputRectsToOutputRect
            ID2D1Transform_MapInvalidRect ID2D1Transform_MapOutputRectToInputRects
            ID2D1TransformNode_GetInputCount ID2D1RenderInfo_SetCached ID2D1RenderInfo_SetOutputBuffer
            ID2D1BlendTransform_GetDescription ID2D1BlendTransform_SetDescription
            ID2D1BorderTransform_GetExtendModeX ID2D1BorderTransform_GetExtendModeY
            ID2D1BorderTransform_SetExtendModeX ID2D1BorderTransform_SetExtendModeY
            ID2D1OffsetTransform_SetOffset ID2D1OffsetTransform_GetOffset
            ID2D1ConcreteTransform_SetOutputBuffer
            ID2D1ConcreteTransform_SetCached
            ID2D1BoundsAdjustmentTransform_SetOutputBounds
            ID2D1BoundsAdjustmentTransform_GetOutputBounds
        """,
        "d2d_effect_impl_rendering_drives_authoring_callbacks": """
            ID2D1Factory1_RegisterEffectFromString ID2D1Factory1_UnregisterEffect
            ID2D1DeviceContext_CreateEffect ID2D1DeviceContext_CreateBitmap ID2D1DeviceContext_DrawImage
            ID2D1DeviceContext_BeginDraw ID2D1DeviceContext_EndDraw ID2D1DeviceContext_SetTarget
            ID2D1Effect_SetInput ID2D1Effect_GetOutput ID2D1EffectImpl_Initialize
            ID2D1EffectImpl_PrepareForRender ID2D1EffectImpl_SetGraph ID2D1EffectContext_GetDpi
            ID2D1EffectContext_CreateEffect ID2D1EffectContext_GetMaximumSupportedFeatureLevel
            ID2D1EffectContext_CreateTransformNodeFromEffect ID2D1EffectContext_CreateBlendTransform
            ID2D1EffectContext_CreateBorderTransform ID2D1EffectContext_CreateOffsetTransform
            ID2D1EffectContext_CreateBoundsAdjustmentTransform ID2D1EffectContext_LoadPixelShader
            ID2D1EffectContext_LoadVertexShader ID2D1EffectContext_LoadComputeShader
            ID2D1EffectContext_IsShaderLoaded ID2D1EffectContext_CreateResourceTexture
            ID2D1EffectContext_FindResourceTexture ID2D1EffectContext_CreateVertexBuffer
            ID2D1EffectContext_FindVertexBuffer ID2D1EffectContext_CreateColorContext
            ID2D1EffectContext_CreateColorContextFromFilename
            ID2D1EffectContext_CreateColorContextFromWicColorContext ID2D1EffectContext_CheckFeatureSupport
            ID2D1EffectContext_IsBufferPrecisionSupported ID2D1EffectContext1_CreateLookupTable3D
            ID2D1EffectContext2_CreateColorContextFromDxgiColorSpace
            ID2D1EffectContext2_CreateColorContextFromSimpleColorProfile ID2D1ResourceTexture_Update
            ID2D1VertexBuffer_Map ID2D1VertexBuffer_Unmap ID2D1TransformGraph_GetInputCount
            ID2D1TransformGraph_SetSingleTransformNode ID2D1TransformGraph_AddNode
            ID2D1TransformGraph_RemoveNode ID2D1TransformGraph_SetOutputNode ID2D1TransformGraph_ConnectNode
            ID2D1TransformGraph_ConnectToEffectInput ID2D1TransformGraph_Clear
            ID2D1TransformGraph_SetPassthroughGraph ID2D1TransformNode_GetInputCount
            ID2D1Transform_MapOutputRectToInputRects ID2D1Transform_MapInputRectsToOutputRect
            ID2D1Transform_MapInvalidRect ID2D1RenderInfo_SetCached ID2D1RenderInfo_SetOutputBuffer
            ID2D1DrawInfo_SetPixelShaderConstantBuffer ID2D1DrawInfo_SetResourceTexture
            ID2D1DrawInfo_SetVertexProcessing ID2D1ComputeInfo_SetComputeShaderConstantBuffer
            ID2D1ComputeInfo_SetResourceTexture ID2D1DrawTransform_SetDrawInfo
            ID2D1ComputeTransform_SetComputeInfo ID2D1ComputeTransform_CalculateThreadgroups
            ID2D1BlendTransform_GetDescription ID2D1BlendTransform_SetDescription
            ID2D1BorderTransform_GetExtendModeX ID2D1BorderTransform_GetExtendModeY
            ID2D1BorderTransform_SetExtendModeX ID2D1BorderTransform_SetExtendModeY
            ID2D1OffsetTransform_SetOffset ID2D1OffsetTransform_GetOffset IWICImagingFactory_CreateColorContext
            ID2D1RenderInfo_SetInputDescription
            ID2D1RenderInfo_SetInstructionCountHint
            ID2D1DrawInfo_SetVertexShaderConstantBuffer
            ID2D1DrawInfo_SetPixelShader
            ID2D1ComputeInfo_SetComputeShader
            ID2D1SourceTransform_SetRenderInfo
            ID2D1SourceTransform_Draw
            ID2D1AnalysisTransform_ProcessAnalysisResults
        """,
    },
    "tests/windows_fxc_api.rs": {
        "fxc_compile_preprocess_and_blob_helpers": """
            D3DCompile D3DPreprocess D3DCompile2 D3DCompileFromFile
            D3DGetInputSignatureBlob D3DGetOutputSignatureBlob D3DGetBlobPart
            D3DStripShader D3DCreateBlob D3DDisassemble
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize ID3DBlob_Release
        """,
    },
    "tests/windows_fxc_file_api.rs": {
        "fxc_read_and_write_blob_file_helpers": """
            D3DCreateBlob D3DReadFileToBlob D3DWriteBlobToFile
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize ID3DBlob_Release
        """,
    },
    "tests/windows_fxc_container_api.rs": {
        "fxc_signature_blob_and_shader_compression_helpers_round_trip": """
            D3DCompile D3DGetInputAndOutputSignatureBlob D3DSetBlobPart
            D3DGetBlobPart D3DCompressShaders D3DDecompressShaders
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize ID3DBlob_Release
        """,
    },
    "tests/windows_dxc_api.rs": {
        "dxc_compiler3_compile_returns_a_successful_object_blob": """
            DxcCreateInstance IDxcCompiler3_Compile IDxcResult_GetStatus
            IDxcResult_HasOutput IDxcResult_GetNumOutputs
            IDxcResult_GetOutputByIndex IDxcResult_PrimaryOutput
            IDxcResult_GetOutput IDxcExtraOutputs_GetOutputCount
            IDxcExtraOutputs_GetOutput IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcBlob_Release
        """,
    },
    "tests/windows_dxc_args_api.rs": {
        "dxc_compiler_args_append_wide_utf8_and_define_arguments": """
            DxcCreateInstance IDxcCompilerArgs_AddArguments
            IDxcCompilerArgs_AddArgumentsUTF8 IDxcCompilerArgs_AddDefines
            IDxcCompilerArgs_GetArguments IDxcCompilerArgs_GetCount
            IDxcCompilerArgs_Release
        """,
    },
    "tests/windows_dxc_utils_api.rs": {
        "dxc_utils_create_and_convert_encoded_blobs": """
            DxcCreateInstance IDxcUtils_CreateBlob IDxcUtils_CreateBlobFromPinned
            IDxcBlobEncoding_GetEncoding IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcBlob_Release IDxcUtils_GetBlobAsUtf8
            IDxcUtils_GetBlobAsUtf16 IDxcBlobUtf8_GetStringPointer
            IDxcBlobUtf8_GetStringLength IDxcBlobUtf16_GetStringPointer
            IDxcBlobUtf16_GetStringLength
        """,
        "dxc_utils_create_read_only_stream_and_get_dxil_container_part": """
            DxcCreateInstance IDxcUtils_CreateBlob
            IDxcUtils_CreateReadOnlyStreamFromBlob ISequentialStream_Read
            IDxcCompiler3_Compile IDxcOperationResult_GetStatus
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
            IDxcUtils_GetDxilContainerPart IUnknown_Release
        """,
    },
    "tests/windows_dxc_utils_extended_api.rs": {
        "dxc_utils_create_blob_from_blob_and_load_file": """
            DxcCreateInstance IDxcUtils_CreateBlob IDxcUtils_CreateBlobFromBlob
            IDxcUtils_LoadFile IDxcUtils_MoveToBlob
            IDxcBlobEncoding_GetEncoding
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize IUnknown_Release
            IDxcUtils_BuildArguments IDxcCompilerArgs_GetArguments
            IDxcCompilerArgs_GetCount
        """,
    },
    "tests/windows_dxc_include_api.rs": {
        "dxc_default_include_handler_loads_absolute_utf8_file": """
            DxcCreateInstance IDxcUtils_CreateDefaultIncludeHandler
            IDxcIncludeHandler_LoadSource IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcBlob_Release
        """,
    },
    "tests/windows_dxc_legacy_api.rs": {
        "dxc_legacy_compiler_compile_preprocess_and_disassemble": """
            DxcCreateInstance IDxcCompiler_Compile IDxcCompiler_Preprocess
            IDxcCompiler_Disassemble IDxcOperationResult_GetStatus
            IDxcOperationResult_GetResult IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcBlob_Release
        """,
    },
    "tests/windows_dxc_linker_api.rs": {
        "dxc_linker_register_library_and_link": """
            DxcCreateInstance IDxcCompiler3_Compile
            IDxcOperationResult_GetStatus IDxcOperationResult_GetResult
            IDxcLinker_RegisterLibrary IDxcLinker_Link
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize IUnknown_Release
        """,
    },
    "tests/windows_dxc_library_api.rs": {
        "dxc_library_legacy_blob_include_and_stream_apis": """
            DxcCreateInstance IDxcLibrary_CreateBlobWithEncodingOnHeapCopy
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
            IDxcBlobEncoding_GetEncoding IDxcLibrary_CreateBlobFromBlob
            IDxcLibrary_GetBlobAsWide IDxcLibrary_CreateIncludeHandler
            IDxcLibrary_CreateStreamFromBlobReadOnly IStream_Read IUnknown_Release
        """,
    },
    "tests/windows_dxc_library_more_api.rs": {
        "dxc_library_file_pinned_and_utf8_blob_apis": """
            DxcCreateInstance IDxcLibrary_CreateBlobFromFile
            IDxcLibrary_CreateBlobWithEncodingFromPinned
            IDxcLibrary_SetMalloc IDxcLibrary_CreateBlobWithEncodingOnMalloc
            IDxcLibrary_GetBlobAsUtf8 IDxcBlobEncoding_GetEncoding
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize IUnknown_Release
        """,
    },
    # dxcapi.h and Win32Metadata declare IDxcPdbUtils2 : IUnknown, not
    # IDxcPdbUtils. Here, v1 symbols correspond only to calls through the
    # separate `legacy_pdb_utils` IDxcPdbUtils pointer.
    "tests/windows_dxc_pdb_api.rs": {
        "dxc_pdb_utils2_reads_compiler_metadata": """
            DxcCreateInstance IDxcCompiler3_Compile IDxcOperationResult_GetStatus
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
            IDxcPdbUtils2_Load IDxcPdbUtils_Load
            IDxcPdbUtils2_GetSourceCount IDxcPdbUtils2_GetSource
            IDxcPdbUtils2_GetFlagCount IDxcPdbUtils2_GetArgCount
            IDxcPdbUtils2_GetDefineCount IDxcPdbUtils2_GetArgPairCount
            IDxcPdbUtils2_GetFlag IDxcPdbUtils2_GetArg
            IDxcPdbUtils2_GetDefine IDxcPdbUtils2_GetArgPair
            IDxcPdbUtils2_GetTargetProfile IDxcPdbUtils2_GetEntryPoint
            IDxcPdbUtils2_GetName IDxcPdbUtils2_GetMainFileName
            IDxcPdbUtils2_IsFullPDB IDxcPdbUtils2_IsPDBRef
            IDxcPdbUtils2_GetLibraryPDBCount IDxcPdbUtils2_GetLibraryPDB
            IDxcPdbUtils2_GetSourceName IDxcPdbUtils2_GetHash
            IDxcPdbUtils2_GetVersionInfo
            IDxcPdbUtils2_GetCustomToolchainID
            IDxcPdbUtils2_GetCustomToolchainData
            IDxcPdbUtils2_GetWholeDxil
            IDxcPdbUtils_GetSourceCount IDxcPdbUtils_GetSource
            IDxcPdbUtils_GetSourceName IDxcPdbUtils_GetFlagCount
            IDxcPdbUtils_GetFlag IDxcPdbUtils_GetArgCount
            IDxcPdbUtils_GetArg IDxcPdbUtils_GetArgPairCount
            IDxcPdbUtils_GetArgPair IDxcPdbUtils_GetDefineCount
            IDxcPdbUtils_GetDefine IDxcPdbUtils_GetTargetProfile
            IDxcPdbUtils_GetEntryPoint IDxcPdbUtils_GetMainFileName
            IDxcPdbUtils_GetHash IDxcPdbUtils_GetName
            IDxcPdbUtils_GetVersionInfo
            IDxcPdbUtils_SetCompiler IDxcPdbUtils_CompileForFullPDB
            IDxcPdbUtils_OverrideArgs IDxcPdbUtils_OverrideRootSignature
            IDxcPdbUtils_GetFullPDB
            IDxcPdbUtils_IsFullPDB
            IDxcVersionInfo_GetVersion
            IDxcBlobWide_GetStringPointer IDxcBlobWide_GetStringLength
            IDxcUtils_GetPDBContents IUnknown_Release
        """,
    },
    "tests/windows_d3d11on12.rs": {
        "d3d11on12_create_wrap_acquire_unwrap_and_return_resources": """
            D3D11On12CreateDevice D3D12CreateDevice CreateDXGIFactory1
            IDXGIFactory4_EnumWarpAdapter ID3D12Device_CreateCommandQueue
            ID3D12Device_CreateCommittedResource ID3D12Device_CreateFence
            ID3D12CommandQueue_Signal IUnknown_QueryInterface IUnknown_Release
            ID3D11On12Device_CreateWrappedResource
            ID3D11On12Device_ReleaseWrappedResources
            ID3D11On12Device_AcquireWrappedResources
            ID3D11On12Device1_GetD3D12Device
            ID3D11On12Device2_UnwrapUnderlyingResource
            ID3D11On12Device2_ReturnUnderlyingResource
        """,
    },
    "tests/windows_d3d10_core_api.rs": {
        "d3d10_warp_dynamic_buffer_creation_child_and_map": """
            D3D10CreateDevice ID3D10Device_CreateBuffer
            ID3D10Buffer_GetDesc ID3D10DeviceChild_GetDevice
            ID3D10Device_GetDeviceRemovedReason ID3D10Resource_GetType
            ID3D10Resource_GetEvictionPriority
            ID3D10Resource_SetEvictionPriority
            ID3D10DeviceChild_GetPrivateData
            ID3D10DeviceChild_SetPrivateData
            ID3D10Device_SetExceptionMode ID3D10Device_GetExceptionMode
            ID3D10Device_ClearState
            ID3D10Device_Flush
            ID3D10Buffer_Map ID3D10Buffer_Unmap IUnknown_Release
        """,
    },
    "tests/windows_d3d10_texture1d_api.rs": {
        "d3d10_warp_texture1d_create_desc_device_and_resource_type": """
            D3D10CreateDevice ID3D10Device_CreateTexture1D
            ID3D10Texture1D_GetDesc ID3D10DeviceChild_GetDevice
            ID3D10Resource_GetType IUnknown_Release
        """,
    },
    "tests/windows_d3d10_texture2d_api.rs": {
        "d3d10_warp_texture2d_create_desc_device_and_resource_type": """
            D3D10CreateDevice ID3D10Device_CreateTexture2D
            ID3D10Device_CreateShaderResourceView ID3D10View_GetResource
            ID3D10Texture2D_GetDesc ID3D10DeviceChild_GetDevice
            ID3D10Resource_GetType IUnknown_Release
        """,
    },
    "tests/windows_d3d10_texture3d_api.rs": {
        "d3d10_warp_texture3d_create_desc_device_and_resource_type": """
            D3D10CreateDevice ID3D10Device_CreateTexture3D
            ID3D10Texture3D_GetDesc ID3D10DeviceChild_GetDevice
            ID3D10Resource_GetType IUnknown_Release
        """,
    },
    "tests/windows_d3d10_shader_api.rs": {
        "d3d10_flat_shader_compile_preprocess_signatures_debug_and_profiles": """
            D3D10CompileShader D3D10GetInputSignatureBlob D3D10GetOutputSignatureBlob
            D3D10GetInputAndOutputSignatureBlob D3D10GetShaderDebugInfo
            D3D10DisassembleShader D3D10PreprocessShader D3D10CreateBlob
            D3D10GetVertexShaderProfile D3D10GetGeometryShaderProfile
            D3D10GetPixelShaderProfile
        """,
        "d3d10_state_block_masks_and_object": """
            D3D10StateBlockMaskEnableAll D3D10StateBlockMaskDisableCapture
            D3D10StateBlockMaskEnableCapture D3D10StateBlockMaskGetSetting
            D3D10StateBlockMaskDisableAll D3D10StateBlockMaskUnion
            D3D10StateBlockMaskIntersect D3D10StateBlockMaskDifference
            D3D10CreateStateBlock ID3D10StateBlock_Capture ID3D10StateBlock_Apply
            ID3D10StateBlock_ReleaseAllDeviceObjects ID3D10StateBlock_GetDevice
        """,
    },
    "tests/windows_d3d10_reflection_api.rs": {
        "d3d10_shader_reflection_base_surface": """
            D3D10ReflectShader ID3D10ShaderReflection_GetDesc
            ID3D10ShaderReflection_GetConstantBufferByIndex
            ID3D10ShaderReflection_GetConstantBufferByName
            ID3D10ShaderReflection_GetResourceBindingDesc
            ID3D10ShaderReflection_GetInputParameterDesc
            ID3D10ShaderReflection_GetOutputParameterDesc
            ID3D10ShaderReflectionConstantBuffer_GetDesc
            ID3D10ShaderReflectionConstantBuffer_GetVariableByIndex
            ID3D10ShaderReflectionConstantBuffer_GetVariableByName
            ID3D10ShaderReflectionVariable_GetDesc ID3D10ShaderReflectionVariable_GetType
            ID3D10ShaderReflectionType_GetDesc
            ID3D10ShaderReflectionType_GetMemberTypeByIndex
            ID3D10ShaderReflectionType_GetMemberTypeByName
            ID3D10ShaderReflectionType_GetMemberTypeName
        """,
        "d3d10_shader_reflection1_extended_surface": """
            ID3D10ShaderReflection1_GetDesc
            ID3D10ShaderReflection1_GetConstantBufferByIndex
            ID3D10ShaderReflection1_GetConstantBufferByName
            ID3D10ShaderReflection1_GetResourceBindingDesc
            ID3D10ShaderReflection1_GetInputParameterDesc
            ID3D10ShaderReflection1_GetOutputParameterDesc
            ID3D10ShaderReflection1_GetVariableByName
            ID3D10ShaderReflection1_GetResourceBindingDescByName
            ID3D10ShaderReflection1_GetMovInstructionCount
            ID3D10ShaderReflection1_GetMovcInstructionCount
            ID3D10ShaderReflection1_GetConversionInstructionCount
            ID3D10ShaderReflection1_GetBitwiseInstructionCount
            ID3D10ShaderReflection1_GetGSInputPrimitive
            ID3D10ShaderReflection1_IsLevel9Shader
            ID3D10ShaderReflection1_IsSampleFrequencyShader
        """,
    },
    "tests/windows_d3d10_effect_api.rs": {
        "d3d10_effect_root_variable_type_technique_and_pass": """
            D3D10CompileEffectFromMemory D3D10CreateEffectFromMemory
            ID3D10Effect_IsValid ID3D10Effect_IsPool ID3D10Effect_GetDevice
            ID3D10Effect_GetDesc ID3D10Effect_GetConstantBufferByIndex
            ID3D10Effect_GetConstantBufferByName ID3D10Effect_GetVariableByIndex
            ID3D10Effect_GetVariableByName ID3D10Effect_GetVariableBySemantic
            ID3D10Effect_GetTechniqueByIndex ID3D10Effect_GetTechniqueByName
            ID3D10Effect_Optimize ID3D10Effect_IsOptimized
            ID3D10EffectVariable_IsValid ID3D10EffectVariable_GetType
            ID3D10EffectVariable_GetDesc ID3D10EffectVariable_GetAnnotationByIndex
            ID3D10EffectVariable_GetAnnotationByName ID3D10EffectVariable_GetMemberByIndex
            ID3D10EffectVariable_GetMemberByName ID3D10EffectVariable_GetMemberBySemantic
            ID3D10EffectVariable_GetElement ID3D10EffectVariable_GetParentConstantBuffer
            ID3D10EffectVariable_AsBlend ID3D10EffectVariable_AsConstantBuffer
            ID3D10EffectVariable_AsDepthStencil ID3D10EffectVariable_AsDepthStencilView
            ID3D10EffectVariable_AsMatrix ID3D10EffectVariable_AsRasterizer
            ID3D10EffectVariable_AsRenderTargetView ID3D10EffectVariable_AsSampler
            ID3D10EffectVariable_AsScalar ID3D10EffectVariable_AsShader
            ID3D10EffectVariable_AsShaderResource ID3D10EffectVariable_AsString
            ID3D10EffectVariable_AsVector ID3D10EffectVariable_SetRawValue
            ID3D10EffectVariable_GetRawValue
            ID3D10EffectType_IsValid ID3D10EffectType_GetDesc
            ID3D10EffectType_GetMemberTypeByIndex ID3D10EffectType_GetMemberTypeByName
            ID3D10EffectType_GetMemberTypeBySemantic ID3D10EffectType_GetMemberName
            ID3D10EffectType_GetMemberSemantic
            ID3D10EffectTechnique_IsValid ID3D10EffectTechnique_GetDesc
            ID3D10EffectTechnique_GetAnnotationByIndex
            ID3D10EffectTechnique_GetAnnotationByName
            ID3D10EffectTechnique_GetPassByIndex ID3D10EffectTechnique_GetPassByName
            ID3D10EffectTechnique_ComputeStateBlockMask
            ID3D10EffectPass_IsValid ID3D10EffectPass_GetDesc
            ID3D10EffectPass_GetVertexShaderDesc ID3D10EffectPass_GetGeometryShaderDesc
            ID3D10EffectPass_GetPixelShaderDesc ID3D10EffectPass_GetAnnotationByIndex
            ID3D10EffectPass_GetAnnotationByName ID3D10EffectPass_Apply
            ID3D10EffectPass_ComputeStateBlockMask
        """,
        "d3d10_effect_scalar_vector_matrix_and_string_variables": """
            ID3D10EffectScalarVariable_SetFloat ID3D10EffectScalarVariable_GetFloat
            ID3D10EffectScalarVariable_SetFloatArray ID3D10EffectScalarVariable_GetFloatArray
            ID3D10EffectScalarVariable_SetInt ID3D10EffectScalarVariable_GetInt
            ID3D10EffectScalarVariable_SetIntArray ID3D10EffectScalarVariable_GetIntArray
            ID3D10EffectScalarVariable_SetBool ID3D10EffectScalarVariable_GetBool
            ID3D10EffectScalarVariable_SetBoolArray ID3D10EffectScalarVariable_GetBoolArray
            ID3D10EffectVectorVariable_SetBoolVector ID3D10EffectVectorVariable_SetIntVector
            ID3D10EffectVectorVariable_SetFloatVector ID3D10EffectVectorVariable_GetBoolVector
            ID3D10EffectVectorVariable_GetIntVector ID3D10EffectVectorVariable_GetFloatVector
            ID3D10EffectVectorVariable_SetBoolVectorArray
            ID3D10EffectVectorVariable_SetIntVectorArray
            ID3D10EffectVectorVariable_SetFloatVectorArray
            ID3D10EffectVectorVariable_GetBoolVectorArray
            ID3D10EffectVectorVariable_GetIntVectorArray
            ID3D10EffectVectorVariable_GetFloatVectorArray
            ID3D10EffectMatrixVariable_SetMatrix ID3D10EffectMatrixVariable_GetMatrix
            ID3D10EffectMatrixVariable_SetMatrixArray ID3D10EffectMatrixVariable_GetMatrixArray
            ID3D10EffectMatrixVariable_SetMatrixTranspose
            ID3D10EffectMatrixVariable_GetMatrixTranspose
            ID3D10EffectMatrixVariable_SetMatrixTransposeArray
            ID3D10EffectMatrixVariable_GetMatrixTransposeArray
            ID3D10EffectStringVariable_GetString ID3D10EffectStringVariable_GetStringArray
        """,
        "d3d10_effect_object_variables_constant_buffer_pool_and_flat_calls": """
            D3D10CreateEffectPoolFromMemory D3D10DisassembleEffect ID3D10EffectPool_AsEffect
            ID3D10EffectConstantBuffer_SetConstantBuffer
            ID3D10EffectConstantBuffer_GetConstantBuffer
            ID3D10EffectConstantBuffer_SetTextureBuffer
            ID3D10EffectConstantBuffer_GetTextureBuffer
            ID3D10EffectShaderResourceVariable_SetResource
            ID3D10EffectShaderResourceVariable_GetResource
            ID3D10EffectShaderResourceVariable_SetResourceArray
            ID3D10EffectShaderResourceVariable_GetResourceArray
            ID3D10EffectRenderTargetViewVariable_SetRenderTarget
            ID3D10EffectRenderTargetViewVariable_GetRenderTarget
            ID3D10EffectRenderTargetViewVariable_SetRenderTargetArray
            ID3D10EffectRenderTargetViewVariable_GetRenderTargetArray
            ID3D10EffectDepthStencilViewVariable_SetDepthStencil
            ID3D10EffectDepthStencilViewVariable_GetDepthStencil
            ID3D10EffectDepthStencilViewVariable_SetDepthStencilArray
            ID3D10EffectDepthStencilViewVariable_GetDepthStencilArray
            ID3D10EffectShaderVariable_GetShaderDesc
            ID3D10EffectShaderVariable_GetVertexShader
            ID3D10EffectShaderVariable_GetGeometryShader
            ID3D10EffectShaderVariable_GetPixelShader
            ID3D10EffectShaderVariable_GetInputSignatureElementDesc
            ID3D10EffectShaderVariable_GetOutputSignatureElementDesc
            ID3D10EffectBlendVariable_GetBlendState ID3D10EffectBlendVariable_GetBackingStore
            ID3D10EffectDepthStencilVariable_GetDepthStencilState
            ID3D10EffectDepthStencilVariable_GetBackingStore
            ID3D10EffectRasterizerVariable_GetRasterizerState
            ID3D10EffectRasterizerVariable_GetBackingStore
            ID3D10EffectSamplerVariable_GetSampler ID3D10EffectSamplerVariable_GetBackingStore
        """,
    },
    "tests/windows_d3d10_device_objects_api.rs": {
        "d3d10_device_creates_shaders_input_layout_states_queries_and_checks_caps": """
            ID3D10Device_CreateVertexShader ID3D10Device_CreateGeometryShader
            ID3D10Device_CreateGeometryShaderWithStreamOutput ID3D10Device_CreatePixelShader
            ID3D10Device_CreateInputLayout ID3D10Device_CreateBlendState
            ID3D10Device_CreateDepthStencilState ID3D10Device_CreateRasterizerState
            ID3D10Device_CreateSamplerState ID3D10Device_CreateQuery
            ID3D10Device_CreatePredicate ID3D10Device_CreateCounter
            ID3D10Device_CheckFormatSupport ID3D10Device_CheckMultisampleQualityLevels
            ID3D10Device_CheckCounterInfo ID3D10Device_CheckCounter
            ID3D10Device_GetCreationFlags ID3D10Device_OpenSharedResource
            ID3D10Device_SetTextFilterSize ID3D10Device_GetTextFilterSize
            ID3D10BlendState_GetDesc ID3D10DepthStencilState_GetDesc
            ID3D10RasterizerState_GetDesc ID3D10SamplerState_GetDesc
            ID3D10Counter_GetDesc
        """,
        "d3d10_resources_views_device_child_private_data_and_asynchronous_methods": """
            ID3D10DeviceChild_GetDevice ID3D10DeviceChild_SetPrivateData
            ID3D10DeviceChild_GetPrivateData ID3D10DeviceChild_SetPrivateDataInterface
            ID3D10Device_GetPrivateData ID3D10Device_SetPrivateData
            ID3D10Device_SetPrivateDataInterface
            ID3D10Resource_GetType ID3D10Resource_SetEvictionPriority
            ID3D10Resource_GetEvictionPriority
            ID3D10Buffer_Map ID3D10Buffer_Unmap ID3D10Buffer_GetDesc
            ID3D10Texture1D_Map ID3D10Texture1D_Unmap ID3D10Texture1D_GetDesc
            ID3D10Texture2D_Map ID3D10Texture2D_Unmap ID3D10Texture2D_GetDesc
            ID3D10Texture3D_Map ID3D10Texture3D_Unmap ID3D10Texture3D_GetDesc
            ID3D10Device_CreateTexture1D ID3D10Device_CreateTexture2D
            ID3D10Device_CreateTexture3D ID3D10Device_CreateShaderResourceView
            ID3D10Device_CreateRenderTargetView ID3D10Device_CreateDepthStencilView
            ID3D10View_GetResource ID3D10ShaderResourceView_GetDesc
            ID3D10RenderTargetView_GetDesc ID3D10DepthStencilView_GetDesc
            ID3D10Asynchronous_Begin ID3D10Asynchronous_End
            ID3D10Asynchronous_GetData ID3D10Asynchronous_GetDataSize
            ID3D10Query_GetDesc
            ID3D10Device_ClearRenderTargetView ID3D10Device_ClearDepthStencilView
            ID3D10Device_GenerateMips ID3D10Device_UpdateSubresource
            ID3D10Device_CopyResource ID3D10Device_CopySubresourceRegion
            ID3D10Device_ResolveSubresource
        """,
    },
    "tests/windows_d3d10_pipeline_api.rs": {
        "d3d10_pipeline_setters_and_draw_entry_points": """
            ID3D10Device_VSSetConstantBuffers ID3D10Device_PSSetShaderResources
            ID3D10Device_PSSetShader ID3D10Device_PSSetSamplers ID3D10Device_VSSetShader
            ID3D10Device_DrawIndexed ID3D10Device_Draw ID3D10Device_PSSetConstantBuffers
            ID3D10Device_IASetInputLayout ID3D10Device_IASetVertexBuffers
            ID3D10Device_IASetIndexBuffer ID3D10Device_DrawIndexedInstanced
            ID3D10Device_DrawInstanced ID3D10Device_GSSetConstantBuffers
            ID3D10Device_GSSetShader ID3D10Device_IASetPrimitiveTopology
            ID3D10Device_VSSetShaderResources ID3D10Device_VSSetSamplers
            ID3D10Device_SetPredication ID3D10Device_GSSetShaderResources
            ID3D10Device_GSSetSamplers ID3D10Device_OMSetRenderTargets
            ID3D10Device_OMSetBlendState ID3D10Device_OMSetDepthStencilState
            ID3D10Device_SOSetTargets ID3D10Device_DrawAuto ID3D10Device_RSSetState
            ID3D10Device_RSSetViewports ID3D10Device_RSSetScissorRects
        """,
        "d3d10_pipeline_getters_and_device_control_methods": """
            ID3D10Device_VSGetConstantBuffers ID3D10Device_PSGetShaderResources
            ID3D10Device_PSGetShader ID3D10Device_PSGetSamplers ID3D10Device_VSGetShader
            ID3D10Device_PSGetConstantBuffers ID3D10Device_IAGetInputLayout
            ID3D10Device_IAGetVertexBuffers ID3D10Device_IAGetIndexBuffer
            ID3D10Device_GSGetConstantBuffers ID3D10Device_GSGetShader
            ID3D10Device_IAGetPrimitiveTopology ID3D10Device_VSGetShaderResources
            ID3D10Device_VSGetSamplers ID3D10Device_GetPredication
            ID3D10Device_GSGetShaderResources ID3D10Device_GSGetSamplers
            ID3D10Device_OMGetRenderTargets ID3D10Device_OMGetBlendState
            ID3D10Device_OMGetDepthStencilState ID3D10Device_SOGetTargets
            ID3D10Device_RSGetState ID3D10Device_RSGetViewports
            ID3D10Device_RSGetScissorRects ID3D10Device_GetDeviceRemovedReason
            ID3D10Device_SetExceptionMode ID3D10Device_GetExceptionMode
            ID3D10Device_ClearState ID3D10Device_Flush
        """,
    },
    "tests/windows_d3d10_factory_api.rs": {
        "d3d10_create_device_and_swapchain_flat_entry_points": """
            D3D10CreateDevice D3D10CreateDevice1
            D3D10CreateDeviceAndSwapChain D3D10CreateDeviceAndSwapChain1
        """,
        "d3d10_device1_feature_level_extended_views_blend_and_shared_resource": """
            ID3D10Device1_GetFeatureLevel ID3D10Device1_CreateShaderResourceView1
            ID3D10Device1_CreateBlendState1 ID3D10ShaderResourceView1_GetDesc1
            ID3D10BlendState1_GetDesc1 ID3D10Device_OpenSharedResource
        """,
        "d3d10_multithread_interface_roundtrip": """
            ID3D10Multithread_Enter ID3D10Multithread_Leave
            ID3D10Multithread_SetMultithreadProtected ID3D10Multithread_GetMultithreadProtected
        """,
    },
    "tests/windows_d3d10_debug_api.rs": {
        "d3d10_debug_interface_complete_surface": """
            ID3D10Debug_SetFeatureMask ID3D10Debug_GetFeatureMask
            ID3D10Debug_SetPresentPerRenderOpDelay ID3D10Debug_GetPresentPerRenderOpDelay
            ID3D10Debug_SetSwapChain ID3D10Debug_GetSwapChain ID3D10Debug_Validate
        """,
        "d3d10_switch_to_ref_interface_complete_surface": """
            ID3D10SwitchToRef_SetUseRef ID3D10SwitchToRef_GetUseRef
        """,
        "d3d10_info_queue_complete_surface": """
            ID3D10InfoQueue_SetMessageCountLimit ID3D10InfoQueue_ClearStoredMessages
            ID3D10InfoQueue_GetMessage
            ID3D10InfoQueue_GetNumMessagesAllowedByStorageFilter
            ID3D10InfoQueue_GetNumMessagesDeniedByStorageFilter
            ID3D10InfoQueue_GetNumStoredMessages
            ID3D10InfoQueue_GetNumStoredMessagesAllowedByRetrievalFilter
            ID3D10InfoQueue_GetNumMessagesDiscardedByMessageCountLimit
            ID3D10InfoQueue_GetMessageCountLimit
            ID3D10InfoQueue_AddStorageFilterEntries ID3D10InfoQueue_GetStorageFilter
            ID3D10InfoQueue_ClearStorageFilter ID3D10InfoQueue_PushEmptyStorageFilter
            ID3D10InfoQueue_PushCopyOfStorageFilter ID3D10InfoQueue_PushStorageFilter
            ID3D10InfoQueue_PopStorageFilter ID3D10InfoQueue_GetStorageFilterStackSize
            ID3D10InfoQueue_AddRetrievalFilterEntries ID3D10InfoQueue_GetRetrievalFilter
            ID3D10InfoQueue_ClearRetrievalFilter ID3D10InfoQueue_PushEmptyRetrievalFilter
            ID3D10InfoQueue_PushCopyOfRetrievalFilter ID3D10InfoQueue_PushRetrievalFilter
            ID3D10InfoQueue_PopRetrievalFilter ID3D10InfoQueue_GetRetrievalFilterStackSize
            ID3D10InfoQueue_AddMessage ID3D10InfoQueue_AddApplicationMessage
            ID3D10InfoQueue_SetBreakOnCategory ID3D10InfoQueue_SetBreakOnSeverity
            ID3D10InfoQueue_SetBreakOnID ID3D10InfoQueue_GetBreakOnCategory
            ID3D10InfoQueue_GetBreakOnSeverity ID3D10InfoQueue_GetBreakOnID
            ID3D10InfoQueue_SetMuteDebugOutput ID3D10InfoQueue_GetMuteDebugOutput
        """,
    },
    "tests/windows_d3d11_core_api.rs": {
        "d3d11_warp_device_context_and_dynamic_buffer_work": """
            D3D11CreateDevice ID3D11Device_GetFeatureLevel
            ID3D11DeviceChild_GetDevice ID3D11DeviceContext_GetType
            ID3D11Device_CreateBuffer ID3D11DeviceContext_Map
            ID3D11DeviceContext_GetContextFlags
            ID3D11DeviceContext_IASetInputLayout
            ID3D11DeviceContext_IAGetInputLayout
            ID3D11DeviceContext_IASetVertexBuffers
            ID3D11DeviceContext_IASetIndexBuffer
            ID3D11DeviceContext_IAGetIndexBuffer
            ID3D11DeviceContext_IASetPrimitiveTopology
            ID3D11DeviceContext_IAGetVertexBuffers
            ID3D11DeviceContext_IAGetPrimitiveTopology
            ID3D11DeviceContext_DrawIndexed ID3D11DeviceContext_Draw
            ID3D11DeviceContext_Unmap ID3D11DeviceContext_Flush
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_transfer_api.rs": {
        "d3d11_warp_buffer_transfer_update_copy_and_readback": """
            D3D11CreateDevice ID3D11Device_CreateBuffer
            ID3D11DeviceContext_UpdateSubresource
            ID3D11DeviceContext_CopyResource
            ID3D11DeviceContext_Map ID3D11DeviceContext_Unmap
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_texture1d_api.rs": {
        "d3d11_warp_texture1d_create_desc_device_and_resource_type": """
            D3D11CreateDevice ID3D11Device_CreateTexture1D
            ID3D11Texture1D_GetDesc ID3D11DeviceChild_GetDevice
            ID3D11Resource_GetType
            ID3D11DeviceContext_SetResourceMinLOD
            ID3D11DeviceContext_GetResourceMinLOD
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_texture3d_api.rs": {
        "d3d11_warp_texture3d_create_desc_device_and_resource_type": """
            D3D11CreateDevice ID3D11Device_CreateTexture3D
            ID3D11Texture3D_GetDesc ID3D11DeviceChild_GetDevice
            ID3D11Resource_GetType IUnknown_Release
        """,
    },
    "tests/windows_d3d11_views_api.rs": {
        "d3d11_warp_shader_resource_and_render_target_views_get_source_resource": """
            D3D11CreateDevice ID3D11Device_CreateTexture2D
            ID3D11Device_CreateShaderResourceView
            ID3D11Device_CreateRenderTargetView
            ID3D11DeviceContext_ClearRenderTargetView
            ID3D11DeviceContext_Flush
            ID3D11View_GetResource IUnknown_Release
        """,
    },
    "tests/windows_d3d11_resolve_api.rs": {
        "d3d11_warp_resolve_multisampled_texture": """
            D3D11CreateDevice ID3D11Device_CheckMultisampleQualityLevels
            ID3D11Device_CreateTexture2D
            ID3D11DeviceContext_ResolveSubresource
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_depth_stencil_api.rs": {
        "d3d11_warp_depth_stencil_view_creation_and_clear": """
            D3D11CreateDevice ID3D11Device_CreateTexture2D
            ID3D11Device_CreateDepthStencilView
            ID3D11DeviceContext_ClearDepthStencilView
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_mip_generation_api.rs": {
        "d3d11_warp_generate_mips_on_default_texture2d": """
            D3D11CreateDevice ID3D11Device_CreateTexture2D
            ID3D11Device_CreateShaderResourceView
            ID3D11DeviceContext_GenerateMips
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_uav_clear_api.rs": {
        "d3d11_warp_texture2d_uav_float_and_uint_clear": """
            D3D11CreateDevice ID3D11Device_CreateTexture2D
            ID3D11Device_CreateUnorderedAccessView
            ID3D11DeviceContext_ClearUnorderedAccessViewFloat
            ID3D11DeviceContext_ClearUnorderedAccessViewUint
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
        "d3d11_warp_copy_structure_count_from_append_uav": """
            D3D11CreateDevice ID3D11Device_CreateBuffer
            ID3D11Device_CreateUnorderedAccessView
            ID3D11DeviceContext_CSSetUnorderedAccessViews
            ID3D11DeviceContext_CopyStructureCount
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_query_api.rs": {
        "d3d11_warp_occlusion_query_begin_end_completes": """
            D3D11CreateDevice ID3D11Device_CreateQuery
            ID3D11DeviceContext_Begin ID3D11DeviceContext_End
            ID3D11DeviceContext_Flush
            ID3D11DeviceContext_GetData IUnknown_Release
        """,
    },
    "tests/windows_d3d11_uav_clear_api.rs": {
        "d3d11_warp_texture2d_uav_float_and_uint_clear": """
            D3D11CreateDevice ID3D11Device_CreateTexture2D
            ID3D11Device_CreateUnorderedAccessView
            ID3D11DeviceContext_ClearUnorderedAccessViewFloat
            ID3D11DeviceContext_ClearUnorderedAccessViewUint
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
        "d3d11_warp_copy_structure_count_from_append_uav": """
            D3D11CreateDevice ID3D11Device_CreateBuffer
            ID3D11Device_CreateUnorderedAccessView
            ID3D11DeviceContext_CSSetUnorderedAccessViews
            ID3D11DeviceContext_CopyStructureCount
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_query_api.rs": {
        "d3d11_warp_occlusion_query_begin_end_completes": """
            D3D11CreateDevice ID3D11Device_CreateQuery
            ID3D11DeviceContext_Begin ID3D11DeviceContext_End
            ID3D11DeviceContext_Flush
            ID3D11DeviceContext_GetData IUnknown_Release
        """,
    },
    "tests/windows_d3d11_command_list_api.rs": {
        "d3d11_warp_deferred_context_records_and_executes_command_list": """
            D3D11CreateDevice ID3D11Device_CreateDeferredContext
            ID3D11DeviceContext_ClearState
            ID3D11DeviceContext_FinishCommandList
            ID3D11DeviceContext_ExecuteCommandList
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_device_info_api.rs": {
        "d3d11_warp_device_info_apis_follow_d3d11_abi": """
            D3D11CreateDevice ID3D11Device_CheckFeatureSupport
            ID3D11Device_GetCreationFlags
            ID3D11Device_GetDeviceRemovedReason
            ID3D11Device_CheckFormatSupport
            ID3D11Device_CheckMultisampleQualityLevels
            ID3D11Device_CreateClassLinkage
            ID3D11Device_GetPrivateData ID3D11Device_SetPrivateData
            ID3D11Device_SetExceptionMode ID3D11Device_GetExceptionMode
            ID3D11Device_GetImmediateContext ID3D11DeviceContext_GetType
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_state_api.rs": {
        "d3d11_warp_immediate_context_null_state_set_get_apis": """
            D3D11CreateDevice ID3D11DeviceContext_OMSetBlendState
            ID3D11DeviceContext_OMGetBlendState
            ID3D11DeviceContext_OMSetDepthStencilState
            ID3D11DeviceContext_OMGetDepthStencilState
            ID3D11DeviceContext_OMSetRenderTargets
            ID3D11DeviceContext_OMGetRenderTargets
            ID3D11DeviceContext_OMSetRenderTargetsAndUnorderedAccessViews
            ID3D11DeviceContext_OMGetRenderTargetsAndUnorderedAccessViews
            ID3D11DeviceContext_RSSetState ID3D11DeviceContext_RSGetState
            ID3D11DeviceContext_RSSetViewports
            ID3D11DeviceContext_RSGetViewports
            ID3D11DeviceContext_RSSetScissorRects
            ID3D11DeviceContext_RSGetScissorRects
            ID3D11DeviceContext_SetPredication
            ID3D11DeviceContext_GetPredication
            ID3D11DeviceContext_CSSetUnorderedAccessViews
            ID3D11DeviceContext_CSGetUnorderedAccessViews
            ID3D11DeviceContext_SOSetTargets ID3D11DeviceContext_SOGetTargets
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_sampler_state_api.rs": {
        "d3d11_warp_sampler_state_create_get_desc": """
            D3D11CreateDevice ID3D11Device_CreateSamplerState
            ID3D11SamplerState_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_d3d11_shader_state_api.rs": {
        "d3d11_warp_vs_set_get_null_shader_and_class_instances": """
            D3D11CreateDevice ID3D11DeviceContext_VSSetShader
            ID3D11DeviceContext_VSGetShader
            ID3D11DeviceContext_PSSetShader
            ID3D11DeviceContext_PSGetShader
            ID3D11DeviceContext_VSSetConstantBuffers
            ID3D11DeviceContext_VSGetConstantBuffers
            ID3D11DeviceContext_PSSetConstantBuffers
            ID3D11DeviceContext_PSGetConstantBuffers
            ID3D11DeviceContext_VSSetShaderResources
            ID3D11DeviceContext_VSGetShaderResources
            ID3D11DeviceContext_PSSetShaderResources
            ID3D11DeviceContext_PSGetShaderResources
            ID3D11DeviceContext_VSSetSamplers
            ID3D11DeviceContext_VSGetSamplers
            ID3D11DeviceContext_PSSetSamplers
            ID3D11DeviceContext_PSGetSamplers
            ID3D11DeviceContext_GSSetShader ID3D11DeviceContext_GSGetShader
            ID3D11DeviceContext_HSSetShader ID3D11DeviceContext_HSGetShader
            ID3D11DeviceContext_DSSetShader ID3D11DeviceContext_DSGetShader
            ID3D11DeviceContext_CSSetShader ID3D11DeviceContext_CSGetShader
            ID3D11DeviceContext_GSSetConstantBuffers
            ID3D11DeviceContext_GSGetConstantBuffers
            ID3D11DeviceContext_GSSetShaderResources
            ID3D11DeviceContext_GSGetShaderResources
            ID3D11DeviceContext_GSSetSamplers ID3D11DeviceContext_GSGetSamplers
            ID3D11DeviceContext_HSSetConstantBuffers
            ID3D11DeviceContext_HSGetConstantBuffers
            ID3D11DeviceContext_HSSetShaderResources
            ID3D11DeviceContext_HSGetShaderResources
            ID3D11DeviceContext_HSSetSamplers ID3D11DeviceContext_HSGetSamplers
            ID3D11DeviceContext_DSSetConstantBuffers
            ID3D11DeviceContext_DSGetConstantBuffers
            ID3D11DeviceContext_DSSetShaderResources
            ID3D11DeviceContext_DSGetShaderResources
            ID3D11DeviceContext_DSSetSamplers ID3D11DeviceContext_DSGetSamplers
            ID3D11DeviceContext_CSSetConstantBuffers
            ID3D11DeviceContext_CSGetConstantBuffers
            ID3D11DeviceContext_CSSetShaderResources
            ID3D11DeviceContext_CSGetShaderResources
            ID3D11DeviceContext_CSSetSamplers ID3D11DeviceContext_CSGetSamplers
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_shader_create_api.rs": {
        "d3d11_device_creates_shaders_draws_and_uses_draw_auto_on_warp": """
            D3DCompile D3D11CreateDevice
            ID3D11Device_CreateBuffer ID3D11Device_CreateTexture2D
            ID3D11Device_CreateRenderTargetView
            ID3D11Device_CreateGeometryShaderWithStreamOutput
            ID3D11Device_CreateVertexShader ID3D11Device_CreatePixelShader
            ID3D11Device_CreateComputeShader
            ID3D11DeviceContext_CSSetShader
            ID3D11DeviceContext_DispatchIndirect ID3D11DeviceContext_Dispatch
            ID3D11DeviceContext_PSSetShader ID3D11DeviceContext_VSSetShader
            ID3D11DeviceContext_IASetPrimitiveTopology
            ID3D11DeviceContext_OMSetRenderTargets
            ID3D11DeviceContext_DrawInstanced ID3D11DeviceContext_Flush
            ID3D11DeviceContext_DrawInstancedIndirect
            ID3D11DeviceContext_IASetIndexBuffer
            ID3D11DeviceContext_DrawIndexedInstanced
            ID3D11DeviceContext_DrawIndexedInstancedIndirect
            ID3D11DeviceContext_GSSetShader
            ID3D11DeviceContext_SOSetTargets
            ID3D11DeviceContext_IASetVertexBuffers
            ID3D11DeviceContext_DrawAuto
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize
            ID3DBlob_Release IUnknown_Release
        """,
    },
    "tests/windows_d3d11_device_extended_api.rs": {
        "d3d11_device_counter_query_shader_and_private_data_surface": """
            D3DCompile D3D11CreateDevice ID3D11Device_CheckCounterInfo
            ID3D11Device_CheckCounter ID3D11Device_CreateCounter
            ID3D11Asynchronous_GetDataSize ID3D11Counter_GetDesc
            ID3D11Device_CreateQuery ID3D11Query_GetDesc ID3D11Device_CreatePredicate
            ID3D11Device_CreateGeometryShader ID3D11Device_CreateHullShader
            ID3D11Device_CreateDomainShader ID3D11Device_SetPrivateData
            ID3D11Device_GetPrivateData ID3D11Device_SetPrivateDataInterface
            ID3D11Device_CreateBuffer ID3D11DeviceChild_SetPrivateData
            ID3D11DeviceChild_GetPrivateData ID3D11DeviceChild_SetPrivateDataInterface
            ID3D11Resource_SetEvictionPriority ID3D11Resource_GetEvictionPriority
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize IUnknown_Release
        """,
        "d3d11_class_linkage_instances_and_command_list_metadata": """
            D3D11CreateDevice ID3D11Device_CreateClassLinkage
            ID3D11ClassLinkage_CreateClassInstance ID3D11ClassLinkage_GetClassInstance
            ID3D11ClassInstance_GetClassLinkage ID3D11ClassInstance_GetDesc
            ID3D11ClassInstance_GetInstanceName ID3D11ClassInstance_GetTypeName
            ID3D11Device_CreateDeferredContext ID3D11DeviceContext_ClearState
            ID3D11DeviceContext_FinishCommandList ID3D11DeviceContext_ExecuteCommandList
            ID3D11CommandList_GetContextFlags IUnknown_Release
        """,
        "d3d11_query1_and_resource_child_private_data": """
            D3D11CreateDevice ID3D11Device_CreateQuery ID3D11Query1_GetDesc1
            ID3D11Device_CreateTexture2D ID3D11DeviceChild_SetPrivateData
            ID3D11DeviceChild_GetPrivateData IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_d3d11_context1_api.rs": {
        "d3d11_device1_blend_state_context_state_and_annotation": """
            D3D11CreateDevice ID3D11Device1_GetImmediateContext1
            ID3D11Device1_CreateDeferredContext1 ID3D11Device1_CreateBlendState1
            ID3D11BlendState1_GetDesc1 ID3D11Device1_CreateDeviceContextState
            ID3D11DeviceContext1_SwapDeviceContextState
            ID3D11Device1_OpenSharedResourceByName ID3DUserDefinedAnnotation_GetStatus
            ID3DUserDefinedAnnotation_BeginEvent ID3DUserDefinedAnnotation_EndEvent
            ID3DUserDefinedAnnotation_SetMarker IUnknown_Release
        """,
        "d3d11_context1_copy_update_clear_discard_and_constant_buffers": """
            D3D11CreateDevice ID3D11Device1_GetImmediateContext1 ID3D11Device_CreateBuffer
            ID3D11DeviceContext1_VSSetConstantBuffers1 ID3D11DeviceContext1_VSGetConstantBuffers1
            ID3D11DeviceContext1_HSSetConstantBuffers1 ID3D11DeviceContext1_HSGetConstantBuffers1
            ID3D11DeviceContext1_DSSetConstantBuffers1 ID3D11DeviceContext1_DSGetConstantBuffers1
            ID3D11DeviceContext1_GSSetConstantBuffers1 ID3D11DeviceContext1_GSGetConstantBuffers1
            ID3D11DeviceContext1_PSSetConstantBuffers1 ID3D11DeviceContext1_PSGetConstantBuffers1
            ID3D11DeviceContext1_CSSetConstantBuffers1 ID3D11DeviceContext1_CSGetConstantBuffers1
            ID3D11Device_CreateTexture2D ID3D11DeviceContext1_UpdateSubresource1
            ID3D11DeviceContext1_CopySubresourceRegion1 ID3D11Device_CreateRenderTargetView
            ID3D11DeviceContext1_ClearView ID3D11DeviceContext1_DiscardView
            ID3D11DeviceContext1_DiscardView1 ID3D11DeviceContext1_DiscardResource
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_debug_api.rs": {
        "d3d11_info_queue_message_filter_and_break_surface": """
            D3D11CreateDevice ID3D11InfoQueue_SetMessageCountLimit
            ID3D11InfoQueue_GetMessageCountLimit ID3D11InfoQueue_AddApplicationMessage
            ID3D11InfoQueue_AddMessage ID3D11InfoQueue_GetNumStoredMessages
            ID3D11InfoQueue_GetNumMessagesAllowedByStorageFilter
            ID3D11InfoQueue_GetNumMessagesDeniedByStorageFilter
            ID3D11InfoQueue_GetNumStoredMessagesAllowedByRetrievalFilter
            ID3D11InfoQueue_GetNumMessagesDiscardedByMessageCountLimit
            ID3D11InfoQueue_GetMessage ID3D11InfoQueue_AddStorageFilterEntries
            ID3D11InfoQueue_GetStorageFilter ID3D11InfoQueue_PushEmptyStorageFilter
            ID3D11InfoQueue_PushCopyOfStorageFilter ID3D11InfoQueue_PushStorageFilter
            ID3D11InfoQueue_GetStorageFilterStackSize ID3D11InfoQueue_PopStorageFilter
            ID3D11InfoQueue_ClearStorageFilter ID3D11InfoQueue_AddRetrievalFilterEntries
            ID3D11InfoQueue_GetRetrievalFilter ID3D11InfoQueue_PushEmptyRetrievalFilter
            ID3D11InfoQueue_PushCopyOfRetrievalFilter ID3D11InfoQueue_PushRetrievalFilter
            ID3D11InfoQueue_GetRetrievalFilterStackSize ID3D11InfoQueue_PopRetrievalFilter
            ID3D11InfoQueue_ClearRetrievalFilter ID3D11InfoQueue_SetBreakOnCategory
            ID3D11InfoQueue_GetBreakOnCategory ID3D11InfoQueue_SetBreakOnSeverity
            ID3D11InfoQueue_GetBreakOnSeverity ID3D11InfoQueue_SetBreakOnID
            ID3D11InfoQueue_GetBreakOnID ID3D11InfoQueue_SetMuteDebugOutput
            ID3D11InfoQueue_GetMuteDebugOutput ID3D11InfoQueue_ClearStoredMessages
            IUnknown_Release
        """,
        "d3d11_debug_tracking_switch_and_multithread_interfaces": """
            D3DCompile D3D11CreateDevice ID3D11Debug_GetFeatureMask
            ID3D11Debug_SetFeatureMask ID3D11Debug_GetPresentPerRenderOpDelay
            ID3D11Debug_SetPresentPerRenderOpDelay ID3D11Debug_GetSwapChain
            ID3D11Debug_SetSwapChain ID3D11Debug_ValidateContext
            ID3D11Debug_ValidateContextForDispatch ID3D11Debug_ReportLiveDeviceObjects
            ID3D11SwitchToRef_GetUseRef ID3D11SwitchToRef_SetUseRef
            ID3D11RefTrackingOptions_SetTrackingOptions
            ID3D11RefDefaultTrackingOptions_SetTrackingOptions
            ID3D11TracingDevice_SetShaderTrackingOptionsByType
            ID3D11TracingDevice_SetShaderTrackingOptions
            ID3D11Multithread_Enter ID3D11Multithread_Leave
            ID3D11Multithread_SetMultithreadProtected ID3D11Multithread_GetMultithreadProtected
            ID3D11Device_CreatePixelShader IUnknown_Release
        """,
        "d3d11_multithread_interface_on_standard_device": """
            D3D11CreateDevice ID3D11Multithread_Enter ID3D11Multithread_Leave
            ID3D11Multithread_SetMultithreadProtected ID3D11Multithread_GetMultithreadProtected
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_shader_reflection_api.rs": {
        "d3d11_shader_reflection_variable_type_and_binding_surface": """
            D3DCompile ID3D11ShaderReflection_GetMovInstructionCount
            ID3D11ShaderReflection_GetMovcInstructionCount
            ID3D11ShaderReflection_GetConversionInstructionCount
            ID3D11ShaderReflection_GetBitwiseInstructionCount
            ID3D11ShaderReflection_GetGSInputPrimitive ID3D11ShaderReflection_IsSampleFrequencyShader
            ID3D11ShaderReflection_GetNumInterfaceSlots ID3D11ShaderReflection_GetMinFeatureLevel
            ID3D11ShaderReflection_GetThreadGroupSize ID3D11ShaderReflection_GetRequiresFlags
            ID3D11ShaderReflection_GetInputParameterDesc ID3D11ShaderReflection_GetOutputParameterDesc
            ID3D11ShaderReflection_GetPatchConstantParameterDesc
            ID3D11ShaderReflection_GetConstantBufferByName ID3D11ShaderReflection_GetVariableByName
            ID3D11ShaderReflection_GetResourceBindingDescByName
            ID3D11ShaderReflectionConstantBuffer_GetVariableByName
            ID3D11ShaderReflectionVariable_GetBuffer ID3D11ShaderReflectionVariable_GetInterfaceSlot
            ID3D11ShaderReflectionVariable_GetType ID3D11ShaderReflectionType_GetDesc
            ID3D11ShaderReflectionType_GetMemberTypeByIndex
            ID3D11ShaderReflectionType_GetMemberTypeByName ID3D11ShaderReflectionType_GetMemberTypeName
            ID3D11ShaderReflectionType_IsEqual ID3D11ShaderReflectionType_IsOfType
            ID3D11ShaderReflectionType_ImplementsInterface ID3D11ShaderReflectionType_GetBaseClass
            ID3D11ShaderReflectionType_GetNumInterfaces ID3D11ShaderReflectionType_GetInterfaceByIndex
            ID3D11ShaderReflectionType_GetSubType ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize
            IUnknown_Release
        """,
        "d3d11_library_function_and_parameter_reflection": """
            D3DCompile ID3D11LibraryReflection_GetDesc ID3D11LibraryReflection_GetFunctionByIndex
            ID3D11FunctionReflection_GetDesc ID3D11FunctionReflection_GetConstantBufferByIndex
            ID3D11FunctionReflection_GetConstantBufferByName
            ID3D11FunctionReflection_GetResourceBindingDesc
            ID3D11FunctionReflection_GetResourceBindingDescByName
            ID3D11FunctionReflection_GetVariableByName ID3D11FunctionReflection_GetFunctionParameter
            ID3D11FunctionParameterReflection_GetDesc ID3DBlob_GetBufferPointer
            ID3DBlob_GetBufferSize IUnknown_Release
        """,
        "d3d11_linker_module_instance_and_function_linking_graph": """
            D3DCompile D3DLoadModule D3DCreateLinker D3DCreateFunctionLinkingGraph
            ID3D11ModuleInstance_BindConstantBuffer ID3D11ModuleInstance_BindConstantBufferByName
            ID3D11ModuleInstance_BindResource ID3D11ModuleInstance_BindResourceByName
            ID3D11ModuleInstance_BindSampler ID3D11ModuleInstance_BindSamplerByName
            ID3D11ModuleInstance_BindUnorderedAccessView
            ID3D11ModuleInstance_BindUnorderedAccessViewByName
            ID3D11ModuleInstance_BindResourceAsUnorderedAccessView
            ID3D11ModuleInstance_BindResourceAsUnorderedAccessViewByName
            ID3D11Linker_AddClipPlaneFromCBuffer ID3D11Linker_Link
            ID3D11FunctionLinkingGraph_CallFunction ID3D11FunctionLinkingGraph_PassValueWithSwizzle
            ID3D11FunctionLinkingGraph_GetLastError ID3D11FunctionLinkingGraph_GenerateHlsl
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize IUnknown_Release
        """,
    },
    "tests/windows_d3d11_video_device_api.rs": {
        "d3d11_video_device_decoder_crypto_and_private_data_surface": """
            D3D11CreateDevice ID3D11VideoDevice_GetVideoDecoderProfileCount
            ID3D11VideoDevice_GetVideoDecoderProfile ID3D11VideoDevice_CheckVideoDecoderFormat
            ID3D11VideoDevice_GetVideoDecoderConfigCount ID3D11VideoDevice_GetVideoDecoderConfig
            ID3D11VideoDevice_CreateVideoDecoder ID3D11VideoDecoder_GetCreationParameters
            ID3D11VideoDecoder_GetDriverHandle ID3D11VideoDevice_CreateVideoDecoderOutputView
            ID3D11VideoDecoderOutputView_GetDesc ID3D11VideoDevice_GetContentProtectionCaps
            ID3D11VideoDevice_CheckCryptoKeyExchange ID3D11VideoDevice_CreateCryptoSession
            ID3D11CryptoSession_GetCryptoType ID3D11CryptoSession_GetDecoderProfile
            ID3D11CryptoSession_GetCertificateSize ID3D11CryptoSession_GetCertificate
            ID3D11CryptoSession_GetCryptoSessionHandle ID3D11VideoDevice_CreateAuthenticatedChannel
            ID3D11AuthenticatedChannel_GetCertificateSize ID3D11AuthenticatedChannel_GetCertificate
            ID3D11AuthenticatedChannel_GetChannelHandle ID3D11VideoDevice_SetPrivateData
            ID3D11VideoDevice_SetPrivateDataInterface IUnknown_Release
        """,
        "d3d11_video_processor_enumerator_processor_and_views": """
            D3D11CreateDevice ID3D11VideoDevice_CreateVideoProcessorEnumerator
            ID3D11VideoDevice_CreateVideoProcessor ID3D11VideoProcessorEnumerator_GetVideoProcessorContentDesc
            ID3D11VideoProcessorEnumerator_CheckVideoProcessorFormat
            ID3D11VideoProcessorEnumerator_GetVideoProcessorCaps
            ID3D11VideoProcessorEnumerator_GetVideoProcessorRateConversionCaps
            ID3D11VideoProcessorEnumerator_GetVideoProcessorCustomRate
            ID3D11VideoProcessorEnumerator_GetVideoProcessorFilterRange
            ID3D11VideoProcessor_GetContentDesc ID3D11VideoProcessor_GetRateConversionCaps
            ID3D11VideoDevice_CreateVideoProcessorInputView ID3D11VideoProcessorInputView_GetDesc
            ID3D11VideoDevice_CreateVideoProcessorOutputView ID3D11VideoProcessorOutputView_GetDesc
            ID3D11VideoProcessorEnumerator1_CheckVideoProcessorFormatConversion
            IUnknown_Release
        """,
        "d3d11_video_device1_capability_queries": """
            D3D11CreateDevice ID3D11VideoDevice1_GetCryptoSessionPrivateDataSize
            ID3D11VideoDevice1_GetVideoDecoderCaps ID3D11VideoDevice1_CheckVideoDecoderDownsampling
            ID3D11VideoDevice1_RecommendVideoDecoderDownsampleParameters
            ID3D11VideoDevice_GetVideoDecoderProfile IUnknown_Release
        """,
    },
    "tests/windows_d3d11_video_context_api.rs": {
        "d3d11_video_processor_output_stream_state_and_blt": """
            D3D11CreateDevice ID3D11VideoContext_VideoProcessorSetOutputTargetRect
            ID3D11VideoContext_VideoProcessorSetOutputBackgroundColor
            ID3D11VideoContext_VideoProcessorSetOutputColorSpace
            ID3D11VideoContext_VideoProcessorSetOutputAlphaFillMode
            ID3D11VideoContext_VideoProcessorSetOutputConstriction
            ID3D11VideoContext_VideoProcessorSetOutputStereoMode
            ID3D11VideoContext_VideoProcessorSetOutputExtension
            ID3D11VideoContext_VideoProcessorGetOutputTargetRect
            ID3D11VideoContext_VideoProcessorGetOutputBackgroundColor
            ID3D11VideoContext_VideoProcessorGetOutputColorSpace
            ID3D11VideoContext_VideoProcessorGetOutputAlphaFillMode
            ID3D11VideoContext_VideoProcessorGetOutputConstriction
            ID3D11VideoContext_VideoProcessorGetOutputStereoMode
            ID3D11VideoContext_VideoProcessorGetOutputExtension
            ID3D11VideoContext_VideoProcessorSetStreamFrameFormat
            ID3D11VideoContext_VideoProcessorSetStreamColorSpace
            ID3D11VideoContext_VideoProcessorSetStreamOutputRate
            ID3D11VideoContext_VideoProcessorSetStreamSourceRect
            ID3D11VideoContext_VideoProcessorSetStreamDestRect
            ID3D11VideoContext_VideoProcessorSetStreamAlpha
            ID3D11VideoContext_VideoProcessorSetStreamPalette
            ID3D11VideoContext_VideoProcessorSetStreamPixelAspectRatio
            ID3D11VideoContext_VideoProcessorSetStreamLumaKey
            ID3D11VideoContext_VideoProcessorSetStreamStereoFormat
            ID3D11VideoContext_VideoProcessorSetStreamAutoProcessingMode
            ID3D11VideoContext_VideoProcessorSetStreamFilter
            ID3D11VideoContext_VideoProcessorSetStreamExtension
            ID3D11VideoContext_VideoProcessorGetStreamFrameFormat
            ID3D11VideoContext_VideoProcessorGetStreamColorSpace
            ID3D11VideoContext_VideoProcessorGetStreamOutputRate
            ID3D11VideoContext_VideoProcessorGetStreamSourceRect
            ID3D11VideoContext_VideoProcessorGetStreamDestRect
            ID3D11VideoContext_VideoProcessorGetStreamAlpha
            ID3D11VideoContext_VideoProcessorGetStreamPalette
            ID3D11VideoContext_VideoProcessorGetStreamPixelAspectRatio
            ID3D11VideoContext_VideoProcessorGetStreamLumaKey
            ID3D11VideoContext_VideoProcessorGetStreamStereoFormat
            ID3D11VideoContext_VideoProcessorGetStreamAutoProcessingMode
            ID3D11VideoContext_VideoProcessorGetStreamFilter
            ID3D11VideoContext_VideoProcessorGetStreamExtension
            ID3D11VideoContext_VideoProcessorSetStreamRotation
            ID3D11VideoContext_VideoProcessorGetStreamRotation
            ID3D11VideoContext_VideoProcessorBlt IUnknown_Release
        """,
        "d3d11_video_decoder_crypto_and_authenticated_channel_context": """
            D3D11CreateDevice ID3D11VideoContext_GetDecoderBuffer
            ID3D11VideoContext_ReleaseDecoderBuffer ID3D11VideoContext_DecoderBeginFrame
            ID3D11VideoContext_SubmitDecoderBuffers ID3D11VideoContext_DecoderExtension
            ID3D11VideoContext_DecoderEndFrame ID3D11VideoDevice_CreateCryptoSession
            ID3D11VideoContext_NegotiateCryptoSessionKeyExchange
            ID3D11VideoContext_EncryptionBlt ID3D11VideoContext_DecryptionBlt
            ID3D11VideoContext_StartSessionKeyRefresh ID3D11VideoContext_FinishSessionKeyRefresh
            ID3D11VideoContext_GetEncryptionBltKey ID3D11VideoDevice_CreateAuthenticatedChannel
            ID3D11VideoContext_NegotiateAuthenticatedChannelKeyExchange
            ID3D11VideoContext_QueryAuthenticatedChannel
            ID3D11VideoContext_ConfigureAuthenticatedChannel IUnknown_Release
        """,
        "d3d11_video_context1_processor_decoder_and_crypto_extensions": """
            D3D11CreateDevice ID3D11VideoContext1_SubmitDecoderBuffers1
            ID3D11VideoContext1_DecoderEnableDownsampling ID3D11VideoContext1_DecoderUpdateDownsampling
            ID3D11VideoContext1_GetDataForNewHardwareKey ID3D11VideoContext1_CheckCryptoSessionStatus
            ID3D11VideoContext1_VideoProcessorSetOutputColorSpace1
            ID3D11VideoContext1_VideoProcessorSetOutputShaderUsage
            ID3D11VideoContext1_VideoProcessorGetOutputColorSpace1
            ID3D11VideoContext1_VideoProcessorGetOutputShaderUsage
            ID3D11VideoContext1_VideoProcessorSetStreamColorSpace1
            ID3D11VideoContext1_VideoProcessorSetStreamMirror
            ID3D11VideoContext1_VideoProcessorGetStreamColorSpace1
            ID3D11VideoContext1_VideoProcessorGetStreamMirror
            ID3D11VideoContext1_VideoProcessorGetBehaviorHints IUnknown_Release
        """,
        "d3d11_video_context2_context3_and_video_device2_extensions": """
            D3D11CreateDevice ID3D11VideoContext2_VideoProcessorSetOutputHDRMetaData
            ID3D11VideoContext2_VideoProcessorGetOutputHDRMetaData
            ID3D11VideoContext2_VideoProcessorSetStreamHDRMetaData
            ID3D11VideoContext2_VideoProcessorGetStreamHDRMetaData
            ID3D11VideoContext3_DecoderBeginFrame1 ID3D11VideoContext3_SubmitDecoderBuffers2
            ID3D11VideoDevice2_CheckFeatureSupport ID3D11VideoDevice2_NegotiateCryptoSessionKeyExchangeMT
            IUnknown_Release
        """,
    },
    "tests/windows_d3d11_modern_api.rs": {
        "d3d11_device2_tiled_resource_and_annotation_integer_surface": """
            D3D11CreateDevice ID3D11Device2_GetImmediateContext2 ID3D11Device2_CreateDeferredContext2
            ID3D11Device2_CheckMultisampleQualityLevels1 ID3D11DeviceContext2_IsAnnotationEnabled
            ID3D11DeviceContext2_SetMarkerInt ID3D11DeviceContext2_BeginEventInt
            ID3D11DeviceContext2_EndEvent ID3D11Device2_GetResourceTiling
            ID3D11DeviceContext2_UpdateTileMappings ID3D11DeviceContext2_CopyTileMappings
            ID3D11DeviceContext2_TiledResourceBarrier ID3D11DeviceContext2_UpdateTiles
            ID3D11DeviceContext2_CopyTiles ID3D11DeviceContext2_ResizeTilePool
            IUnknown_Release
        """,
        "d3d11_device3_objects_subresources_and_context3": """
            D3D11CreateDevice ID3D11Device3_CreateTexture2D1 ID3D11Texture2D1_GetDesc1
            ID3D11Device3_CreateShaderResourceView1 ID3D11ShaderResourceView1_GetDesc1
            ID3D11Device3_CreateUnorderedAccessView1 ID3D11UnorderedAccessView1_GetDesc1
            ID3D11Device3_CreateRenderTargetView1 ID3D11RenderTargetView1_GetDesc1
            ID3D11Device3_WriteToSubresource ID3D11Device3_ReadFromSubresource
            ID3D11Device3_CreateTexture3D1 ID3D11Texture3D1_GetDesc1
            ID3D11Device3_CreateRasterizerState2 ID3D11RasterizerState2_GetDesc2
            ID3D11Device3_CreateQuery1 ID3D11Device3_GetImmediateContext3
            ID3D11Device3_CreateDeferredContext3 ID3D11DeviceContext3_Flush1
            ID3D11DeviceContext3_SetHardwareProtectionState
            ID3D11DeviceContext3_GetHardwareProtectionState IUnknown_Release
        """,
        "d3d11_device4_device5_fence_and_context4": """
            D3D11CreateDevice ID3D11Device4_RegisterDeviceRemovedEvent
            ID3D11Device4_UnregisterDeviceRemoved ID3D11Device5_CreateFence
            ID3D11Device5_OpenSharedFence ID3D11Fence_CreateSharedHandle
            ID3D11Fence_GetCompletedValue ID3D11Fence_SetEventOnCompletion
            ID3D11DeviceContext4_Signal ID3D11DeviceContext4_Wait IUnknown_Release
        """,
    },
    "tests/windows_d3d11_gpgpu_api.rs": {
        "d3dx11_scan_and_segmented_scan_execute_on_warp": """
            D3D11CreateDevice D3DX11CreateScan ID3DX11Scan_SetScanDirection
            ID3DX11Scan_Scan ID3DX11Scan_Multiscan D3DX11CreateSegmentedScan
            ID3DX11SegmentedScan_SetScanDirection ID3DX11SegmentedScan_SegScan
            ID3D11Device_CreateBuffer ID3D11Device_CreateUnorderedAccessView
            ID3D11DeviceContext_Flush IUnknown_Release
        """,
        "d3dx11_fft_creation_variants_scales_attach_and_transforms": """
            D3D11CreateDevice D3DX11CreateFFT D3DX11CreateFFT1DReal
            D3DX11CreateFFT1DComplex D3DX11CreateFFT2DReal D3DX11CreateFFT2DComplex
            D3DX11CreateFFT3DReal D3DX11CreateFFT3DComplex ID3DX11FFT_SetForwardScale
            ID3DX11FFT_GetForwardScale ID3DX11FFT_SetInverseScale ID3DX11FFT_GetInverseScale
            ID3DX11FFT_AttachBuffersAndPrecompute ID3DX11FFT_ForwardTransform
            ID3DX11FFT_InverseTransform ID3D11Device_CreateBuffer
            ID3D11Device_CreateUnorderedAccessView ID3D11DeviceContext_Flush IUnknown_Release
        """,
    },
    "tests/windows_d3d11_trace_api.rs": {
        "d3d11_create_device_and_swapchain_creates_warp_objects": """
            D3D11CreateDeviceAndSwapChain IUnknown_Release
        """,
        "d3d11_disassemble11trace_rejects_null_inputs_without_crashing": """
            D3DDisassemble11Trace
        """,
        "d3d11_shader_trace_factory_trace_methods_and_disassembly_when_supported": """
            D3DCompile D3D11CreateDevice ID3D11ShaderTraceFactory_CreateShaderTrace
            ID3D11Device_CreateComputeShader ID3D11Device_CreateBuffer
            ID3D11Device_CreateUnorderedAccessView ID3D11DeviceContext_CSSetShader
            ID3D11DeviceContext_CSSetUnorderedAccessViews ID3D11DeviceContext_Dispatch
            ID3D11DeviceContext_Flush ID3D11ShaderTrace_TraceReady
            ID3D11ShaderTrace_ResetTrace ID3D11ShaderTrace_GetTraceStats
            ID3D11ShaderTrace_PSSelectStamp ID3D11ShaderTrace_GetInitialRegisterContents
            ID3D11ShaderTrace_GetStep ID3D11ShaderTrace_GetWrittenRegister
            ID3D11ShaderTrace_GetReadRegister D3DDisassemble11Trace
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize IUnknown_Release
        """,
    },
    "tests/windows_d3d12_resource_api.rs": {
        "d3d12_resource_description_map_device_heap_and_fence_value": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter
            D3D12CreateDevice ID3D12Device_GetNodeCount
            ID3D12Device_GetDeviceRemovedReason
            ID3D12Device_CheckFeatureSupport
            ID3D12Device_MakeResident
            ID3D12Device_Evict
            ID3D12Device_GetDescriptorHandleIncrementSize
            ID3D12Device_CreateCommittedResource
            ID3D12Device_CreateReservedResource
            ID3D12Device_GetResourceTiling
            ID3D12Device_CreateSharedHandle
            ID3D12Device_OpenSharedHandle
            ID3D12Device_OpenSharedHandleByName
            ID3D12Device_CreateFence ID3D12Resource_GetDesc
            ID3D12Device_GetAdapterLuid
            ID3D12Device_GetCustomHeapProperties
            ID3D12Device_CreateCommandSignature
            ID3D12Object_SetName ID3D12Object_GetPrivateData
            ID3D12Object_SetPrivateData
            ID3D12Resource_GetDevice ID3D12Resource_GetHeapProperties
            ID3D12Resource_GetGPUVirtualAddress ID3D12Resource_Map
            ID3D12Resource_Unmap ID3D12Fence_GetCompletedValue
            IUnknown_QueryInterface ID3DDestructionNotifier_RegisterDestructionCallback
            ID3DDestructionNotifier_UnregisterDestructionCallback
            IUnknown_Release
        """,
    },
    "tests/windows_d3d12_descriptor_api.rs": {
        "d3d12_descriptor_heap_creation_desc_handles_and_increment_size": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            ID3D12Device_CreateDescriptorHeap
            ID3D12Device_GetDescriptorHandleIncrementSize
            ID3D12Device_CreateConstantBufferView
            ID3D12Device_CreateShaderResourceView
            ID3D12Device_CopyDescriptors
            ID3D12Device_CopyDescriptorsSimple
            ID3D12DescriptorHeap_GetDesc
            ID3D12DescriptorHeap_GetCPUDescriptorHandleForHeapStart
            ID3D12DescriptorHeap_GetGPUDescriptorHandleForHeapStart
            ID3D12Resource_GetGPUVirtualAddress
            ID3D12Device_CreateCommandQueue ID3D12CommandQueue_GetDesc
            ID3D12Device_CreateSampler
            IUnknown_Release
        """,
    },
    "tests/windows_d3d12_command_list_api.rs": {
        "d3d12_warp_command_list_close_reset_and_topology": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            D3DCompile
            D3D12SerializeRootSignature ID3DBlob_GetBufferPointer
            ID3DBlob_GetBufferSize ID3DBlob_Release
            ID3D12Device_CreateComputePipelineState
            ID3D12Device_CreateGraphicsPipelineState
            ID3D12Device_CreateCommandAllocator ID3D12Device_CreateCommandList
            ID3D12Device4_CreateCommandList1
            ID3D12Device_CreateRootSignature ID3D12Device_CreateCommittedResource
            ID3D12Device_CreateDescriptorHeap ID3D12Device_CreateConstantBufferView
            ID3D12Device_CreateCommandSignature
            ID3D12Resource_GetGPUVirtualAddress
            ID3D12Resource_Map ID3D12Resource_Unmap
            ID3D12Device_CreateRenderTargetView
            ID3D12DescriptorHeap_GetCPUDescriptorHandleForHeapStart
            ID3D12DescriptorHeap_GetGPUDescriptorHandleForHeapStart
            ID3D12CommandList_GetType
            ID3D12GraphicsCommandList_IASetPrimitiveTopology
            ID3D12GraphicsCommandList_ClearState
            ID3D12GraphicsCommandList_SetDescriptorHeaps
            ID3D12GraphicsCommandList_RSSetViewports
            ID3D12GraphicsCommandList_RSSetScissorRects
            ID3D12GraphicsCommandList_OMSetStencilRef
            ID3D12GraphicsCommandList_OMSetBlendFactor
            ID3D12GraphicsCommandList_IASetVertexBuffers
            ID3D12GraphicsCommandList_IASetIndexBuffer
            ID3D12GraphicsCommandList_SetComputeRootSignature
            ID3D12GraphicsCommandList_SetPipelineState
            ID3D12GraphicsCommandList_DrawInstanced
            ID3D12GraphicsCommandList_DrawIndexedInstanced
            ID3D12GraphicsCommandList_SetComputeRoot32BitConstant
            ID3D12GraphicsCommandList_SetComputeRoot32BitConstants
            ID3D12GraphicsCommandList_SetComputeRootConstantBufferView
            ID3D12GraphicsCommandList_SetComputeRootDescriptorTable
            ID3D12GraphicsCommandList_SetComputeRootShaderResourceView
            ID3D12GraphicsCommandList_SetComputeRootUnorderedAccessView
            ID3D12GraphicsCommandList_Dispatch
            ID3D12GraphicsCommandList_SetGraphicsRoot32BitConstant
            ID3D12GraphicsCommandList_SetGraphicsRoot32BitConstants
            ID3D12GraphicsCommandList_SetGraphicsRootConstantBufferView
            ID3D12GraphicsCommandList_SetGraphicsRootShaderResourceView
            ID3D12GraphicsCommandList_SetGraphicsRootUnorderedAccessView
            ID3D12GraphicsCommandList_SetGraphicsRootDescriptorTable
            ID3D12GraphicsCommandList_ExecuteIndirect
            ID3D12GraphicsCommandList_SetGraphicsRootSignature
            ID3D12GraphicsCommandList_OMSetRenderTargets
            ID3D12GraphicsCommandList_SetPredication
            ID3D12GraphicsCommandList_ExecuteBundle
            ID3D12GraphicsCommandList_SOSetTargets
            ID3D12GraphicsCommandList_SetMarker
            ID3D12GraphicsCommandList_BeginEvent
            ID3D12GraphicsCommandList_EndEvent
            ID3D12GraphicsCommandList_Close ID3D12GraphicsCommandList_Reset
            IUnknown_Release
        """,
    },
    "tests/windows_d3d12_heap_api.rs": {
        "d3d12_default_heap_create_get_desc_and_get_device": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            ID3D12Device_CreateHeap ID3D12DeviceChild_GetDevice
            ID3D12Heap_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_d3d12_copy_api.rs": {
        "d3d12_warp_upload_to_readback_copy_preserves_exact_bytes": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            ID3D12Device_CreateCommittedResource
            ID3D12Device_CreateCommandAllocator ID3D12Device_CreateCommandList
            ID3D12GraphicsCommandList_CopyBufferRegion
            ID3D12GraphicsCommandList_CopyResource
            ID3D12GraphicsCommandList_Close
            ID3D12Device_CreateCommandQueue
            ID3D12CommandQueue_ExecuteCommandLists
            ID3D12Device_CreateFence ID3D12CommandQueue_Signal
            ID3D12Fence_SetEventOnCompletion
            ID3D12Resource_Map ID3D12Resource_Unmap IUnknown_Release
        """,
    },
    "tests/windows_d3d12_query_api.rs": {
        "d3d12_warp_occlusion_query_heap_discard_and_recording": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            ID3D12Device_CheckFeatureSupport
            ID3D12Device_CreateQueryHeap ID3D12Device_CreateFence
            ID3D12Device_CreateCommittedResource
            ID3D12Device_CreateCommandQueue ID3D12Device_CreateHeap
            ID3D12Device_CreateReservedResource
            ID3D12Device_CreateCommandAllocator ID3D12Device_CreateCommandList
            ID3D12CommandQueue_UpdateTileMappings
            ID3D12CommandQueue_CopyTileMappings
            ID3D12CommandQueue_GetTimestampFrequency
            ID3D12CommandQueue_GetClockCalibration
            ID3D12CommandQueue_Wait
            ID3D12CommandQueue_SetMarker
            ID3D12CommandQueue_BeginEvent ID3D12CommandQueue_EndEvent
            ID3D12GraphicsCommandList_BeginQuery
            ID3D12GraphicsCommandList_EndQuery
            ID3D12GraphicsCommandList_ResolveQueryData
            ID3D12GraphicsCommandList_ResolveSubresource
            ID3D12GraphicsCommandList_DiscardResource
            ID3D12GraphicsCommandList_CopyTiles
            ID3D12GraphicsCommandList_Close IUnknown_Release
        """,
    },
    "tests/windows_d3d12_advanced_objects_api.rs": {
        "d3d12_lifetime_tracker_and_meta_command_entrypoints": """
            ID3D12LifetimeOwner_LifetimeStateUpdated ID3D12LifetimeTracker_DestroyOwnedObject
            ID3D12MetaCommand_GetRequiredParameterResourceSize
        """,
        "d3d12_protected_sharing_manual_write_and_virtualization_entrypoints": """
            ID3D12ManualWriteTrackingResource_TrackWrite ID3D12ProtectedResourceSession1_GetDesc1
            ID3D12ProtectedResourceSession_GetDesc ID3D12ProtectedSession_GetSessionStatus
            ID3D12ProtectedSession_GetStatusFence ID3D12SharingContract_BeginCapturableWork
            ID3D12SharingContract_EndCapturableWork ID3D12SharingContract_Present
            ID3D12SharingContract_SharedFenceSignal ID3D12VirtualizationGuestDevice_CreateFenceFd
            ID3D12VirtualizationGuestDevice_ShareWithHost
        """,
        "d3d12_state_object_and_work_graph_properties_entrypoints": """
            ID3D12StateObjectProperties1_GetProgramIdentifier
            ID3D12StateObjectProperties2_GetGlobalRootSignatureForProgram
            ID3D12StateObjectProperties2_GetGlobalRootSignatureForShader
            ID3D12StateObjectProperties_GetPipelineStackSize ID3D12StateObjectProperties_GetShaderIdentifier
            ID3D12StateObjectProperties_GetShaderStackSize ID3D12StateObjectProperties_SetPipelineStackSize
            ID3D12WorkGraphProperties_GetEntrypointID ID3D12WorkGraphProperties_GetEntrypointIndex
            ID3D12WorkGraphProperties_GetEntrypointRecordAlignmentInBytes
            ID3D12WorkGraphProperties_GetEntrypointRecordSizeInBytes ID3D12WorkGraphProperties_GetNodeID
            ID3D12WorkGraphProperties_GetNodeIndex
            ID3D12WorkGraphProperties_GetNodeLocalRootArgumentsTableIndex
            ID3D12WorkGraphProperties_GetNumEntrypoints ID3D12WorkGraphProperties_GetNumNodes
            ID3D12WorkGraphProperties_GetNumWorkGraphs ID3D12WorkGraphProperties_GetProgramName
            ID3D12WorkGraphProperties_GetWorkGraphIndex
            ID3D12WorkGraphProperties_GetWorkGraphMemoryRequirements
        """,
        "d3d12_swap_chain_assistant_and_dsr_device_factory_entrypoints": """
            ID3D12DSRDeviceFactory_CreateDSRDevice ID3D12SwapChainAssistant_GetCurrentResourceAndCommandQueue
            ID3D12SwapChainAssistant_GetLUID ID3D12SwapChainAssistant_GetSwapChainObject
            ID3D12SwapChainAssistant_InsertImplicitSync
        """,
    },
    "tests/windows_d3d12_command_list_versions_api.rs": {
        "d3d12_graphics_command_list1_and_list2_entrypoints": """
            ID3D12GraphicsCommandList1_AtomicCopyBufferUINT ID3D12GraphicsCommandList1_AtomicCopyBufferUINT64
            ID3D12GraphicsCommandList1_OMSetDepthBounds ID3D12GraphicsCommandList1_ResolveSubresourceRegion
            ID3D12GraphicsCommandList1_SetSamplePositions ID3D12GraphicsCommandList1_SetViewInstanceMask
            ID3D12GraphicsCommandList2_WriteBufferImmediate
        """,
        "d3d12_graphics_command_list3_and_list4_entrypoints": """
            ID3D12GraphicsCommandList3_SetProtectedResourceSession ID3D12GraphicsCommandList4_BeginRenderPass
            ID3D12GraphicsCommandList4_BuildRaytracingAccelerationStructure
            ID3D12GraphicsCommandList4_CopyRaytracingAccelerationStructure
            ID3D12GraphicsCommandList4_DispatchRays
            ID3D12GraphicsCommandList4_EmitRaytracingAccelerationStructurePostbuildInfo
            ID3D12GraphicsCommandList4_EndRenderPass ID3D12GraphicsCommandList4_ExecuteMetaCommand
            ID3D12GraphicsCommandList4_InitializeMetaCommand ID3D12GraphicsCommandList4_SetPipelineState1
        """,
        "d3d12_graphics_command_list5_through_list10_entrypoints": """
            ID3D12GraphicsCommandList10_DispatchGraph ID3D12GraphicsCommandList10_SetProgram
            ID3D12GraphicsCommandList5_RSSetShadingRate ID3D12GraphicsCommandList5_RSSetShadingRateImage
            ID3D12GraphicsCommandList6_DispatchMesh ID3D12GraphicsCommandList7_Barrier
            ID3D12GraphicsCommandList8_OMSetFrontAndBackStencilRef
            ID3D12GraphicsCommandList9_IASetIndexBufferStripCutValue ID3D12GraphicsCommandList9_RSSetDepthBias
        """,
    },
    "tests/windows_d3d12_configuration_api.rs": {
        "d3d12_device_factory_and_device_configuration_entrypoints": """
            ID3D12DeviceConfiguration1_CreateVersionedRootSignatureDeserializerFromSubobjectInLibrary
            ID3D12DeviceConfiguration_CreateVersionedRootSignatureDeserializer
            ID3D12DeviceConfiguration_GetDesc ID3D12DeviceConfiguration_GetEnabledExperimentalFeatures
            ID3D12DeviceConfiguration_SerializeVersionedRootSignature ID3D12DeviceFactory_ApplyToGlobalState
            ID3D12DeviceFactory_CreateDevice ID3D12DeviceFactory_EnableExperimentalFeatures
            ID3D12DeviceFactory_GetConfigurationInterface ID3D12DeviceFactory_GetFlags
            ID3D12DeviceFactory_InitializeFromGlobalState ID3D12DeviceFactory_SetFlags
        """,
        "d3d12_device_tools_statistics_and_pageable_tools_entrypoints": """
            ID3D12DeviceStatistics_GetStateObjectStatistics
            ID3D12DeviceTools1_GetApplicationSpecificDriverBlobStatus
            ID3D12DeviceTools1_GetApplicationSpecificDriverState ID3D12DeviceTools_SetNextAllocationAddress
            ID3D12PageableTools_GetAllocation
        """,
        "d3d12_dred_settings_and_data_entrypoints": """
            ID3D12DeviceRemovedExtendedData1_GetAutoBreadcrumbsOutput1
            ID3D12DeviceRemovedExtendedData1_GetPageFaultAllocationOutput1
            ID3D12DeviceRemovedExtendedData2_GetDeviceState
            ID3D12DeviceRemovedExtendedData2_GetPageFaultAllocationOutput2
            ID3D12DeviceRemovedExtendedDataSettings1_SetBreadcrumbContextEnablement
            ID3D12DeviceRemovedExtendedDataSettings2_UseMarkersOnlyAutoBreadcrumbs
            ID3D12DeviceRemovedExtendedDataSettings_SetAutoBreadcrumbsEnablement
            ID3D12DeviceRemovedExtendedDataSettings_SetPageFaultEnablement
            ID3D12DeviceRemovedExtendedDataSettings_SetWatsonDumpEnablement
            ID3D12DeviceRemovedExtendedData_GetAutoBreadcrumbsOutput
            ID3D12DeviceRemovedExtendedData_GetPageFaultAllocationOutput
        """,
        "d3d12_tools_and_sdk_configuration_entrypoints": """
            ID3D12SDKConfiguration1_CreateDeviceFactory ID3D12SDKConfiguration1_FreeUnusedSDKs
            ID3D12SDKConfiguration_SetSDKVersion ID3D12Tools1_ClearReservedGPUVARangesList
            ID3D12Tools1_ReserveGPUVARangesAtCreate ID3D12Tools2_SetApplicationSpecificDriverState
            ID3D12Tools_EnableShaderInstrumentation ID3D12Tools_ShaderInstrumentationEnabled
        """,
    },
    "tests/windows_d3d12_debug_api.rs": {
        "d3d12_debug_device_queue_list_and_gbv_interfaces": """
            ID3D12DebugCommandList1_AssertResourceState ID3D12DebugCommandList1_GetDebugParameter
            ID3D12DebugCommandList1_SetDebugParameter ID3D12DebugCommandList2_GetDebugParameter
            ID3D12DebugCommandList2_SetDebugParameter ID3D12DebugCommandList3_AssertResourceAccess
            ID3D12DebugCommandList3_AssertTextureLayout ID3D12DebugCommandList_AssertResourceState
            ID3D12DebugCommandList_GetFeatureMask ID3D12DebugCommandList_SetFeatureMask
            ID3D12DebugCommandQueue1_AssertResourceAccess ID3D12DebugCommandQueue1_AssertTextureLayout
            ID3D12DebugCommandQueue_AssertResourceState ID3D12DebugDevice1_GetDebugParameter
            ID3D12DebugDevice1_ReportLiveDeviceObjects ID3D12DebugDevice1_SetDebugParameter
            ID3D12DebugDevice2_GetDebugParameter ID3D12DebugDevice2_SetDebugParameter
            ID3D12DebugDevice_GetFeatureMask ID3D12DebugDevice_ReportLiveDeviceObjects
            ID3D12DebugDevice_SetFeatureMask ID3D12GBVDiagnostics_GBVReserved0
            ID3D12GBVDiagnostics_GBVReserved1 ID3D12GBVDiagnostics_GetGBVEntireSubresourceStatesData
            ID3D12GBVDiagnostics_GetGBVResourceInfo ID3D12GBVDiagnostics_GetGBVResourceUniformState
            ID3D12GBVDiagnostics_GetGBVSubresourceState
        """,
        "d3d12_debug_layer_versioned_interfaces": """
            ID3D12Debug1_EnableDebugLayer ID3D12Debug1_SetEnableGPUBasedValidation
            ID3D12Debug1_SetEnableSynchronizedCommandQueueValidation ID3D12Debug2_SetGPUBasedValidationFlags
            ID3D12Debug3_SetEnableGPUBasedValidation ID3D12Debug3_SetEnableSynchronizedCommandQueueValidation
            ID3D12Debug3_SetGPUBasedValidationFlags ID3D12Debug4_DisableDebugLayer
            ID3D12Debug5_SetEnableAutoName ID3D12Debug6_SetForceLegacyBarrierValidation
        """,
        "d3d12_experimental_feature_and_global_interface_exports": """
            D3D12EnableExperimentalFeatures D3D12GetInterface
        """,
        "d3d12_info_queue_and_info_queue1_entrypoints": """
            ID3D12InfoQueue1_RegisterMessageCallback ID3D12InfoQueue1_UnregisterMessageCallback
            ID3D12InfoQueue_AddApplicationMessage ID3D12InfoQueue_AddMessage
            ID3D12InfoQueue_AddRetrievalFilterEntries ID3D12InfoQueue_AddStorageFilterEntries
            ID3D12InfoQueue_ClearRetrievalFilter ID3D12InfoQueue_ClearStorageFilter
            ID3D12InfoQueue_ClearStoredMessages ID3D12InfoQueue_GetBreakOnCategory ID3D12InfoQueue_GetBreakOnID
            ID3D12InfoQueue_GetBreakOnSeverity ID3D12InfoQueue_GetMessage ID3D12InfoQueue_GetMessageCountLimit
            ID3D12InfoQueue_GetMuteDebugOutput ID3D12InfoQueue_GetNumMessagesAllowedByStorageFilter
            ID3D12InfoQueue_GetNumMessagesDeniedByStorageFilter
            ID3D12InfoQueue_GetNumMessagesDiscardedByMessageCountLimit ID3D12InfoQueue_GetNumStoredMessages
            ID3D12InfoQueue_GetNumStoredMessagesAllowedByRetrievalFilter ID3D12InfoQueue_GetRetrievalFilter
            ID3D12InfoQueue_GetRetrievalFilterStackSize ID3D12InfoQueue_GetStorageFilter
            ID3D12InfoQueue_GetStorageFilterStackSize ID3D12InfoQueue_PopRetrievalFilter
            ID3D12InfoQueue_PopStorageFilter ID3D12InfoQueue_PushCopyOfRetrievalFilter
            ID3D12InfoQueue_PushCopyOfStorageFilter ID3D12InfoQueue_PushEmptyRetrievalFilter
            ID3D12InfoQueue_PushEmptyStorageFilter ID3D12InfoQueue_PushRetrievalFilter
            ID3D12InfoQueue_PushStorageFilter ID3D12InfoQueue_SetBreakOnCategory ID3D12InfoQueue_SetBreakOnID
            ID3D12InfoQueue_SetBreakOnSeverity ID3D12InfoQueue_SetMessageCountLimit
            ID3D12InfoQueue_SetMuteDebugOutput
        """,
    },
    "tests/windows_d3d12_device_versions_api.rs": {
        "d3d12_device5_remove_device_entrypoint_uses_a_disposable_device": """
            ID3D12Device5_RemoveDevice
        """,
        "d3d12_object_resource_heap_and_fence_extension_entrypoints": """
            ID3D12Fence1_GetCreationFlags ID3D12Fence_Signal ID3D12Heap1_GetProtectedResourceSession
            ID3D12Object_SetPrivateDataInterface ID3D12Resource1_GetProtectedResourceSession
            ID3D12Resource2_GetDesc1 ID3D12Resource_ReadFromSubresource ID3D12Resource_WriteToSubresource
        """,
        "d3d12_versioned_device_creation_residency_and_allocation_entrypoints": """
            ID3D12Device10_CreateCommittedResource3 ID3D12Device10_CreatePlacedResource2
            ID3D12Device10_CreateReservedResource2 ID3D12Device11_CreateSampler2
            ID3D12Device12_GetResourceAllocationInfo3 ID3D12Device13_OpenExistingHeapFromAddress1
            ID3D12Device14_CreateRootSignatureFromSubobjectInLibrary ID3D12Device1_CreatePipelineLibrary
            ID3D12Device1_SetEventOnMultipleFenceCompletion ID3D12Device1_SetResidencyPriority
            ID3D12Device2_CreatePipelineState ID3D12Device3_EnqueueMakeResident
            ID3D12Device3_OpenExistingHeapFromAddress ID3D12Device3_OpenExistingHeapFromFileMapping
            ID3D12Device4_CreateCommittedResource1 ID3D12Device4_CreateHeap1
            ID3D12Device4_CreateProtectedResourceSession ID3D12Device4_CreateReservedResource1
            ID3D12Device4_GetResourceAllocationInfo1 ID3D12Device5_CheckDriverMatchingIdentifier
            ID3D12Device5_CreateLifetimeTracker ID3D12Device5_CreateMetaCommand ID3D12Device5_CreateStateObject
            ID3D12Device5_EnumerateMetaCommandParameters ID3D12Device5_EnumerateMetaCommands
            ID3D12Device5_GetRaytracingAccelerationStructurePrebuildInfo
            ID3D12Device6_SetBackgroundProcessingMode ID3D12Device7_AddToStateObject
            ID3D12Device7_CreateProtectedResourceSession1 ID3D12Device8_CreateCommittedResource2
            ID3D12Device8_CreatePlacedResource1 ID3D12Device8_CreateSamplerFeedbackUnorderedAccessView
            ID3D12Device8_GetCopyableFootprints1 ID3D12Device8_GetResourceAllocationInfo2
            ID3D12Device9_CreateCommandQueue1 ID3D12Device9_CreateShaderCacheSession
            ID3D12Device9_ShaderCacheControl
        """,
    },
    "tests/windows_d3d12_pipeline_api.rs": {
        "d3d12_pipeline_library_entrypoints": """
            ID3D12PipelineLibrary1_LoadPipeline ID3D12PipelineLibrary_GetSerializedSize
            ID3D12PipelineLibrary_LoadComputePipeline ID3D12PipelineLibrary_LoadGraphicsPipeline
            ID3D12PipelineLibrary_Serialize ID3D12PipelineLibrary_StorePipeline
        """,
        "d3d12_pipeline_state_entrypoints": """
            ID3D12PipelineState1_GetRootSignature ID3D12PipelineState_GetCachedBlob
        """,
        "d3d12_shader_cache_session_entrypoints": """
            ID3D12ShaderCacheSession_FindValue ID3D12ShaderCacheSession_GetDesc
            ID3D12ShaderCacheSession_SetDeleteOnDestroy ID3D12ShaderCacheSession_StoreValue
        """,
    },
    "tests/windows_d3d12_reflection_api.rs": {
        "d3d12_library_function_and_parameter_reflection_entrypoints": """
            ID3D12FunctionParameterReflection_GetDesc ID3D12FunctionReflection_GetConstantBufferByIndex
            ID3D12FunctionReflection_GetConstantBufferByName ID3D12FunctionReflection_GetDesc
            ID3D12FunctionReflection_GetFunctionParameter ID3D12FunctionReflection_GetResourceBindingDesc
            ID3D12FunctionReflection_GetResourceBindingDescByName ID3D12FunctionReflection_GetVariableByName
            ID3D12LibraryReflection_GetFunctionByIndex
        """,
        "d3d12_shader_reflection_entrypoints": """
            ID3D12ShaderReflectionConstantBuffer_GetVariableByName ID3D12ShaderReflectionType_GetBaseClass
            ID3D12ShaderReflectionType_GetDesc ID3D12ShaderReflectionType_GetInterfaceByIndex
            ID3D12ShaderReflectionType_GetMemberTypeByIndex ID3D12ShaderReflectionType_GetMemberTypeByName
            ID3D12ShaderReflectionType_GetMemberTypeName ID3D12ShaderReflectionType_GetNumInterfaces
            ID3D12ShaderReflectionType_GetSubType ID3D12ShaderReflectionType_ImplementsInterface
            ID3D12ShaderReflectionType_IsEqual ID3D12ShaderReflectionType_IsOfType
            ID3D12ShaderReflectionVariable_GetBuffer ID3D12ShaderReflectionVariable_GetInterfaceSlot
            ID3D12ShaderReflectionVariable_GetType ID3D12ShaderReflection_GetBitwiseInstructionCount
            ID3D12ShaderReflection_GetConstantBufferByName ID3D12ShaderReflection_GetConversionInstructionCount
            ID3D12ShaderReflection_GetGSInputPrimitive ID3D12ShaderReflection_GetInputParameterDesc
            ID3D12ShaderReflection_GetMinFeatureLevel ID3D12ShaderReflection_GetMovInstructionCount
            ID3D12ShaderReflection_GetMovcInstructionCount ID3D12ShaderReflection_GetNumInterfaceSlots
            ID3D12ShaderReflection_GetOutputParameterDesc ID3D12ShaderReflection_GetPatchConstantParameterDesc
            ID3D12ShaderReflection_GetRequiresFlags ID3D12ShaderReflection_GetResourceBindingDesc
            ID3D12ShaderReflection_GetResourceBindingDescByName ID3D12ShaderReflection_GetThreadGroupSize
            ID3D12ShaderReflection_GetVariableByName ID3D12ShaderReflection_IsSampleFrequencyShader
        """,
    },
    "tests/windows_d3d12_stable_power_api.rs": {
        "d3d12_warp_debug_device_disables_stable_power_state": """
            D3D12GetDebugInterface ID3D12Debug_EnableDebugLayer
            D3D12CreateDevice CreateDXGIFactory1
            IDXGIFactory4_EnumWarpAdapter
            ID3D12Device_SetStablePowerState IUnknown_Release
        """,
    },
    "tests/windows_d3d12_uav_clear_api.rs": {
        "d3d12_warp_buffer_uav_uint_and_float_clear_recording": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            ID3D12Device_CheckFeatureSupport
            ID3D12Device_CreateCommandAllocator ID3D12Device_CreateCommandList
            ID3D12Device_CreateDescriptorHeap
            ID3D12Device_GetDescriptorHandleIncrementSize
            ID3D12Device_CreateUnorderedAccessView
            ID3D12Device_CreateCommittedResource
            ID3D12GraphicsCommandList_SetDescriptorHeaps
            ID3D12GraphicsCommandList_ClearUnorderedAccessViewUint
            ID3D12GraphicsCommandList_ClearUnorderedAccessViewFloat
            ID3D12GraphicsCommandList_Close IUnknown_Release
        """,
    },
    "tests/windows_d3d12_query_api.rs": {
        "d3d12_warp_occlusion_query_heap_discard_and_recording": """
            CreateDXGIFactory1 IDXGIFactory4_EnumWarpAdapter D3D12CreateDevice
            ID3D12Device_CheckFeatureSupport
            ID3D12Device_CreateQueryHeap ID3D12Device_CreateFence
            ID3D12Device_CreateCommittedResource
            ID3D12Device_CreateCommandQueue ID3D12Device_CreateHeap
            ID3D12Device_CreateReservedResource
            ID3D12Device_CreateCommandAllocator ID3D12Device_CreateCommandList
            ID3D12CommandQueue_UpdateTileMappings
            ID3D12CommandQueue_CopyTileMappings
            ID3D12CommandQueue_GetTimestampFrequency
            ID3D12CommandQueue_GetClockCalibration
            ID3D12CommandQueue_Wait
            ID3D12CommandQueue_SetMarker
            ID3D12CommandQueue_BeginEvent ID3D12CommandQueue_EndEvent
            ID3D12GraphicsCommandList_BeginQuery
            ID3D12GraphicsCommandList_EndQuery
            ID3D12GraphicsCommandList_ResolveQueryData
            ID3D12GraphicsCommandList_ResolveSubresource
            ID3D12GraphicsCommandList_DiscardResource
            ID3D12GraphicsCommandList_CopyTiles
            ID3D12GraphicsCommandList_Close IUnknown_Release
        """,
    },
    "tests/windows_winrt_d3d11_interop_api.rs": {
        "winrt_d3d11_interop_wraps_warp_device_and_dxgi_surface": """
            D3D11CreateDevice CreateDirect3D11DeviceFromDXGIDevice
            CreateDirect3D11SurfaceFromDXGISurface
            IDirect3DDxgiInterfaceAccess_GetInterface
            ID3D11Device_GetFeatureLevel ID3D11Device_CreateTexture2D
            ID3D11Texture2D_GetDesc IDXGIDeviceSubObject_GetDevice
            IDXGISurface_GetDesc IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_d3d9_adapter_api.rs": {
        "idirect3d9_adapter_display_modes_are_consistent": """
            Direct3DCreate9 IDirect3D9_GetAdapterCount
            IDirect3D9_GetAdapterIdentifier
            IDirect3D9_GetAdapterDisplayMode IDirect3D9_GetAdapterModeCount
            IDirect3D9_EnumAdapterModes IDirect3D9_GetAdapterMonitor
            IDirect3D9_CheckDeviceType
            IDirect3D9_CheckDeviceFormatConversion
            IDirect3D9_CheckDeviceMultiSampleType
            IDirect3D9_CheckDepthStencilMatch
            IUnknown_Release
        """,
    },
    "tests/windows_d3d9_device_api.rs": {
        "d3d9_hal_device_exposes_stable_device_apis": """
            Direct3DCreate9 IDirect3D9_CreateDevice
            IDirect3DDevice9_TestCooperativeLevel
            IDirect3DDevice9_GetNumberOfSwapChains
            IDirect3DDevice9_GetSwapChain
            IDirect3DSwapChain9_GetDevice
            IDirect3DSwapChain9_GetPresentParameters
            IDirect3DDevice9_GetAvailableTextureMem
            IDirect3DDevice9_GetDirect3D
            IDirect3DDevice9_GetCreationParameters
            IDirect3DDevice9_GetDisplayMode
            IDirect3DDevice9_GetDepthStencilSurface
            IDirect3DDevice9_GetBackBuffer IDirect3DSurface9_GetDesc
            IDirect3DDevice9_BeginScene IDirect3DDevice9_EndScene
            IDirect3DDevice9_GetRenderTarget
            IDirect3DDevice9_SetScissorRect IDirect3DDevice9_GetScissorRect
            IDirect3DDevice9_SetClipPlane IDirect3DDevice9_GetClipPlane
            IDirect3DDevice9_SetTexture IDirect3DDevice9_GetTexture
            IDirect3DDevice9_SetRenderState IDirect3DDevice9_GetRenderState
            IDirect3DDevice9_SetSamplerState IDirect3DDevice9_GetSamplerState
            IDirect3DDevice9_SetViewport IDirect3DDevice9_GetViewport
            IDirect3DDevice9_SetTransform IDirect3DDevice9_GetTransform
            IDirect3DDevice9_CreateVertexBuffer
            IDirect3DVertexBuffer9_Lock IDirect3DVertexBuffer9_Unlock
            IDirect3DVertexBuffer9_GetDesc
            IUnknown_Release
        """,
    },
    "tests/windows_d3d9_adapter_ex_api.rs": {
        "direct3d9_device_caps_and_failed_software_device_registration": """
            Direct3DCreate9 IDirect3D9_GetDeviceCaps IDirect3D9_RegisterSoftwareDevice
        """,
        "direct3d9ex_adapter_modes_luid_and_device_creation": """
            Direct3DCreate9Ex IDirect3D9Ex_GetAdapterModeCountEx
            IDirect3D9Ex_EnumAdapterModesEx IDirect3D9Ex_GetAdapterDisplayModeEx
            IDirect3D9Ex_CreateDeviceEx IDirect3D9Ex_GetAdapterLUID
        """,
    },
    "tests/windows_d3d9_perf_api.rs": {
        "d3d9_perf_events_and_status_exports_round_trip": """
            D3DPERF_BeginEvent D3DPERF_EndEvent D3DPERF_GetStatus
            D3DPERF_QueryRepeatFrame D3DPERF_SetMarker D3DPERF_SetOptions
            D3DPERF_SetRegion
        """,
    },
    "tests/windows_d3d9_resource_api.rs": {
        "d3d9_texture_resource_private_data_mipmaps_levels_and_dirty_rects": """
            IDirect3DDevice9_CreateTexture
            IDirect3DResource9_GetDevice IDirect3DResource9_SetPrivateData
            IDirect3DResource9_GetPrivateData IDirect3DResource9_FreePrivateData
            IDirect3DResource9_SetPriority IDirect3DResource9_GetPriority
            IDirect3DResource9_PreLoad IDirect3DResource9_GetType
            IDirect3DBaseTexture9_SetLOD IDirect3DBaseTexture9_GetLOD
            IDirect3DBaseTexture9_GetLevelCount IDirect3DBaseTexture9_SetAutoGenFilterType
            IDirect3DBaseTexture9_GetAutoGenFilterType IDirect3DBaseTexture9_GenerateMipSubLevels
            IDirect3DTexture9_GetLevelDesc IDirect3DTexture9_GetSurfaceLevel
            IDirect3DTexture9_LockRect IDirect3DTexture9_UnlockRect
            IDirect3DTexture9_AddDirtyRect IDirect3DSurface9_GetContainer
        """,
        "d3d9_cube_texture_faces_levels_locking_and_dirty_rects": """
            IDirect3DDevice9_CreateCubeTexture
            IDirect3DCubeTexture9_GetLevelDesc IDirect3DCubeTexture9_GetCubeMapSurface
            IDirect3DCubeTexture9_LockRect IDirect3DCubeTexture9_UnlockRect
            IDirect3DCubeTexture9_AddDirtyRect
        """,
        "d3d9_volume_texture_volumes_locking_containers_and_private_data": """
            IDirect3DDevice9_CreateVolumeTexture
            IDirect3DVolumeTexture9_GetLevelDesc IDirect3DVolumeTexture9_GetVolumeLevel
            IDirect3DVolumeTexture9_LockBox IDirect3DVolumeTexture9_UnlockBox
            IDirect3DVolumeTexture9_AddDirtyBox
            IDirect3DVolume9_GetDevice IDirect3DVolume9_SetPrivateData
            IDirect3DVolume9_GetPrivateData IDirect3DVolume9_FreePrivateData
            IDirect3DVolume9_GetContainer IDirect3DVolume9_GetDesc
            IDirect3DVolume9_LockBox IDirect3DVolume9_UnlockBox
        """,
        "d3d9_surface_dc_and_state_block_device_round_trip": """
            IDirect3DDevice9_CreateOffscreenPlainSurface
            IDirect3DSurface9_GetDC IDirect3DSurface9_ReleaseDC
            IDirect3DDevice9_CreateStateBlock IDirect3DStateBlock9_GetDevice
        """,
    },
    "tests/windows_d3d9_shader_query_api.rs": {
        "d3d9_vertex_shader_constants_and_function_round_trip": """
            IDirect3DDevice9_CreateVertexShader IDirect3DDevice9_SetVertexShader
            IDirect3DDevice9_GetVertexShader IDirect3DDevice9_SetVertexShaderConstantF
            IDirect3DDevice9_GetVertexShaderConstantF IDirect3DDevice9_SetVertexShaderConstantI
            IDirect3DDevice9_GetVertexShaderConstantI IDirect3DDevice9_SetVertexShaderConstantB
            IDirect3DDevice9_GetVertexShaderConstantB
            IDirect3DVertexShader9_GetDevice IDirect3DVertexShader9_GetFunction
        """,
        "d3d9_pixel_shader_constants_and_function_round_trip": """
            IDirect3DDevice9_CreatePixelShader IDirect3DDevice9_SetPixelShader
            IDirect3DDevice9_GetPixelShader IDirect3DDevice9_SetPixelShaderConstantF
            IDirect3DDevice9_GetPixelShaderConstantF IDirect3DDevice9_SetPixelShaderConstantI
            IDirect3DDevice9_GetPixelShaderConstantI IDirect3DDevice9_SetPixelShaderConstantB
            IDirect3DDevice9_GetPixelShaderConstantB
            IDirect3DPixelShader9_GetDevice IDirect3DPixelShader9_GetFunction
        """,
        "d3d9_event_query_lifecycle_completes": """
            IDirect3DDevice9_CreateQuery
            IDirect3DQuery9_GetDevice IDirect3DQuery9_GetType
            IDirect3DQuery9_GetDataSize IDirect3DQuery9_Issue IDirect3DQuery9_GetData
        """,
    },
    "tests/windows_d3d9_draw_api.rs": {
        "d3d9_index_buffer_stream_state_and_indexed_draws": """
            IDirect3DDevice9_CreateIndexBuffer
            IDirect3DIndexBuffer9_Lock IDirect3DIndexBuffer9_Unlock
            IDirect3DIndexBuffer9_GetDesc
            IDirect3DDevice9_SetStreamSource IDirect3DDevice9_GetStreamSource
            IDirect3DDevice9_SetStreamSourceFreq IDirect3DDevice9_GetStreamSourceFreq
            IDirect3DDevice9_SetIndices IDirect3DDevice9_GetIndices
            IDirect3DDevice9_DrawPrimitive IDirect3DDevice9_DrawIndexedPrimitive
            IDirect3DDevice9_DrawIndexedPrimitiveUP
        """,
        "d3d9_process_vertices_and_vertex_declaration_device": """
            IDirect3DDevice9_ProcessVertices IDirect3DDevice9_CreateVertexDeclaration
            IDirect3DVertexDeclaration9_GetDevice
        """,
        "d3d9_rect_tri_patch_entry_points_and_delete": """
            IDirect3DDevice9_DrawRectPatch IDirect3DDevice9_DrawTriPatch
            IDirect3DDevice9_DeletePatch
        """,
    },
    "tests/windows_d3d9_device_state_api.rs": {
        "d3d9_device_transform_material_light_clip_validate_and_processing_state": """
            IDirect3DDevice9_EvictManagedResources IDirect3DDevice9_MultiplyTransform
            IDirect3DDevice9_SetMaterial IDirect3DDevice9_GetMaterial
            IDirect3DDevice9_SetLight IDirect3DDevice9_GetLight
            IDirect3DDevice9_LightEnable IDirect3DDevice9_GetLightEnable
            IDirect3DDevice9_SetClipStatus IDirect3DDevice9_GetClipStatus
            IDirect3DDevice9_SetSoftwareVertexProcessing IDirect3DDevice9_GetSoftwareVertexProcessing
            IDirect3DDevice9_SetNPatchMode IDirect3DDevice9_GetNPatchMode
            IDirect3DDevice9_ValidateDevice
        """,
        "d3d9_device_palette_gamma_cursor_and_dialog_state": """
            IDirect3DDevice9_SetPaletteEntries IDirect3DDevice9_GetPaletteEntries
            IDirect3DDevice9_SetCurrentTexturePalette IDirect3DDevice9_GetCurrentTexturePalette
            IDirect3DDevice9_SetGammaRamp IDirect3DDevice9_GetGammaRamp
            IDirect3DDevice9_SetCursorProperties IDirect3DDevice9_SetCursorPosition
            IDirect3DDevice9_ShowCursor IDirect3DDevice9_SetDialogBoxMode
        """,
        "d3d9_device_and_swapchain_transfer_present_and_raster_methods": """
            IDirect3DDevice9_CreateAdditionalSwapChain
            IDirect3DSwapChain9_GetBackBuffer IDirect3DSwapChain9_GetRasterStatus
            IDirect3DSwapChain9_GetDisplayMode IDirect3DDevice9_GetRasterStatus
            IDirect3DDevice9_GetFrontBufferData IDirect3DSwapChain9_GetFrontBufferData
            IDirect3DDevice9_ColorFill IDirect3DDevice9_UpdateSurface
            IDirect3DDevice9_GetRenderTargetData IDirect3DDevice9_UpdateTexture
            IDirect3DDevice9_Present IDirect3DSwapChain9_Present
        """,
        "d3d9_device_reset_round_trip": """
            IDirect3DDevice9_Reset
        """,
    },
    "tests/windows_d3d9ex_api.rs": {
        "d3d9ex_device_priority_latency_residency_convolution_and_state": """
            IDirect3DDevice9Ex_SetConvolutionMonoKernel
            IDirect3DDevice9Ex_GetGPUThreadPriority IDirect3DDevice9Ex_SetGPUThreadPriority
            IDirect3DDevice9Ex_WaitForVBlank IDirect3DDevice9Ex_CheckResourceResidency
            IDirect3DDevice9Ex_SetMaximumFrameLatency IDirect3DDevice9Ex_GetMaximumFrameLatency
            IDirect3DDevice9Ex_CheckDeviceState
        """,
        "d3d9ex_compose_rects_entry_point_reports_driver_support": """
            IDirect3DDevice9Ex_ComposeRects
        """,
        "d3d9ex_extended_surface_creation_display_mode_and_reset": """
            IDirect3DDevice9Ex_CreateRenderTargetEx
            IDirect3DDevice9Ex_CreateOffscreenPlainSurfaceEx
            IDirect3DDevice9Ex_CreateDepthStencilSurfaceEx
            IDirect3DDevice9Ex_GetDisplayModeEx IDirect3DDevice9Ex_ResetEx
        """,
        "d3d9ex_present_ex_and_swapchain_statistics": """
            IDirect3DDevice9Ex_PresentEx
            IDirect3DSwapChain9Ex_GetLastPresentCount
            IDirect3DSwapChain9Ex_GetPresentStats IDirect3DSwapChain9Ex_GetDisplayModeEx
        """,
    },
    "tests/windows_dwrite_analyzer_api.rs": {
        "dwrite_font_fallback1_map_characters_genuine": """
            IDWriteFontFallback1_MapCharacters
        """,
        "dwrite_text_analyzer_glyph_shaping": """
            IDWriteTextAnalyzer_GetGlyphPlacements IDWriteTextAnalyzer_GetGlyphs
        """,
        "dwrite_text_analyzer_script_bidi_breakpoints_and_substitution": """
            IDWriteTextAnalysisSink_SetBidiLevel IDWriteTextAnalysisSink_SetLineBreakpoints
            IDWriteTextAnalysisSink_SetNumberSubstitution IDWriteTextAnalysisSink_SetScriptAnalysis
            IDWriteTextAnalysisSource_GetLocaleName IDWriteTextAnalysisSource_GetNumberSubstitution
            IDWriteTextAnalysisSource_GetParagraphReadingDirection
            IDWriteTextAnalysisSource_GetTextAtPosition IDWriteTextAnalysisSource_GetTextBeforePosition
            IDWriteTextAnalyzer_AnalyzeBidi IDWriteTextAnalyzer_AnalyzeLineBreakpoints
            IDWriteTextAnalyzer_AnalyzeNumberSubstitution IDWriteTextAnalyzer_AnalyzeScript
        """,
    
    },
    "tests/windows_dwrite_core_api.rs": {
        "dwrite_factory_creation_surface": """
            DWriteCreateFactory IDWriteFactory_CreateCustomFontCollection
            IDWriteFactory_CreateCustomFontFileReference IDWriteFactory_CreateCustomRenderingParams
            IDWriteFactory_CreateEllipsisTrimmingSign IDWriteFactory_CreateFontFace
            IDWriteFactory_CreateFontFileReference IDWriteFactory_CreateGdiCompatibleTextLayout
            IDWriteFactory_CreateGlyphRunAnalysis IDWriteFactory_CreateMonitorRenderingParams
            IDWriteFactory_CreateNumberSubstitution IDWriteFactory_CreateRenderingParams
            IDWriteFactory_CreateTextAnalyzer IDWriteFactory_CreateTextFormat
            IDWriteFactory_CreateTextLayout IDWriteFactory_CreateTypography IDWriteFactory_GetGdiInterop
            IDWriteFactory_GetSystemFontCollection IDWriteFactory_RegisterFontCollectionLoader
            IDWriteFactory_RegisterFontFileLoader IDWriteFactory_UnregisterFontCollectionLoader
            IDWriteFactory_UnregisterFontFileLoader IDWriteFontCollectionLoader_CreateEnumeratorFromKey
            IDWriteFontFileEnumerator_GetCurrentFontFile IDWriteFontFileEnumerator_MoveNext
            IDWriteFontFileLoader_CreateStreamFromKey IDWriteFontFileStream_GetFileSize
            IDWriteFontFileStream_GetLastWriteTime IDWriteFontFileStream_ReadFileFragment
            IDWriteFontFileStream_ReleaseFileFragment IDWriteFontFile_Analyze IDWriteFontFile_GetLoader
            IDWriteFontFile_GetReferenceKey IDWriteLocalFontFileLoader_GetFilePathFromKey
            IDWriteLocalFontFileLoader_GetFilePathLengthFromKey IDWriteLocalFontFileLoader_GetLastWriteTimeFromKey
        """,
        "dwrite_text_format_properties": """
            IDWriteTextFormat_GetFlowDirection IDWriteTextFormat_GetFontCollection
            IDWriteTextFormat_GetFontFamilyName IDWriteTextFormat_GetFontFamilyNameLength
            IDWriteTextFormat_GetFontSize IDWriteTextFormat_GetFontStretch IDWriteTextFormat_GetFontStyle
            IDWriteTextFormat_GetFontWeight IDWriteTextFormat_GetIncrementalTabStop
            IDWriteTextFormat_GetLineSpacing IDWriteTextFormat_GetLocaleName
            IDWriteTextFormat_GetLocaleNameLength IDWriteTextFormat_GetParagraphAlignment
            IDWriteTextFormat_GetReadingDirection IDWriteTextFormat_GetTextAlignment
            IDWriteTextFormat_GetTrimming IDWriteTextFormat_GetWordWrapping
            IDWriteTextFormat_SetFlowDirection IDWriteTextFormat_SetIncrementalTabStop
            IDWriteTextFormat_SetLineSpacing IDWriteTextFormat_SetParagraphAlignment
            IDWriteTextFormat_SetReadingDirection IDWriteTextFormat_SetTextAlignment
            IDWriteTextFormat_SetTrimming IDWriteTextFormat_SetWordWrapping
        """,
        "dwrite_text_layout_metrics_hit_testing_and_draw": """
            IDWriteInlineObject_Draw IDWriteInlineObject_GetBreakConditions IDWriteInlineObject_GetMetrics
            IDWriteInlineObject_GetOverhangMetrics IDWritePixelSnapping_GetCurrentTransform
            IDWritePixelSnapping_GetPixelsPerDip IDWritePixelSnapping_IsPixelSnappingDisabled
            IDWriteTextLayout_DetermineMinWidth IDWriteTextLayout_Draw IDWriteTextLayout_GetClusterMetrics
            IDWriteTextLayout_GetLineMetrics IDWriteTextLayout_GetMetrics
            IDWriteTextLayout_GetOverhangMetrics IDWriteTextLayout_HitTestPoint
            IDWriteTextLayout_HitTestTextPosition IDWriteTextLayout_HitTestTextRange
            IDWriteTextLayout_SetFontFamilyName IDWriteTextRenderer1_DrawGlyphRun
            IDWriteTextRenderer1_DrawInlineObject IDWriteTextRenderer1_DrawStrikethrough
            IDWriteTextRenderer1_DrawUnderline IDWriteTextRenderer_DrawGlyphRun
            IDWriteTextRenderer_DrawInlineObject IDWriteTextRenderer_DrawStrikethrough
            IDWriteTextRenderer_DrawUnderline IDWriteTextRenderer_GetCurrentTransform
            IDWriteTextRenderer_GetPixelsPerDip
        """,
        "dwrite_text_layout_surface": """
            IDWriteTextLayout_GetDrawingEffect IDWriteTextLayout_GetFontCollection
            IDWriteTextLayout_GetFontFamilyName IDWriteTextLayout_GetFontFamilyNameLength
            IDWriteTextLayout_GetFontSize IDWriteTextLayout_GetFontStretch IDWriteTextLayout_GetFontStyle
            IDWriteTextLayout_GetFontWeight IDWriteTextLayout_GetInlineObject
            IDWriteTextLayout_GetLocaleName IDWriteTextLayout_GetLocaleNameLength
            IDWriteTextLayout_GetMaxHeight IDWriteTextLayout_GetMaxWidth IDWriteTextLayout_GetStrikethrough
            IDWriteTextLayout_GetTypography IDWriteTextLayout_GetUnderline
            IDWriteTextLayout_SetDrawingEffect IDWriteTextLayout_SetFontCollection
            IDWriteTextLayout_SetFontSize IDWriteTextLayout_SetFontStretch IDWriteTextLayout_SetFontStyle
            IDWriteTextLayout_SetFontWeight IDWriteTextLayout_SetInlineObject
            IDWriteTextLayout_SetLocaleName IDWriteTextLayout_SetMaxHeight IDWriteTextLayout_SetMaxWidth
            IDWriteTextLayout_SetStrikethrough IDWriteTextLayout_SetTypography
            IDWriteTextLayout_SetUnderline
        """,
        "dwrite_typography_renderingparams_and_localized_strings": """
            IDWriteLocalizedStrings_FindLocaleName IDWriteLocalizedStrings_GetCount
            IDWriteLocalizedStrings_GetLocaleName IDWriteLocalizedStrings_GetLocaleNameLength
            IDWriteLocalizedStrings_GetString IDWriteLocalizedStrings_GetStringLength
            IDWriteRenderingParams_GetClearTypeLevel IDWriteRenderingParams_GetEnhancedContrast
            IDWriteRenderingParams_GetGamma IDWriteRenderingParams_GetPixelGeometry
            IDWriteRenderingParams_GetRenderingMode IDWriteTypography_AddFontFeature
            IDWriteTypography_GetFontFeature IDWriteTypography_GetFontFeatureCount
        """,
    
    },
    "tests/windows_dwrite_font_api.rs": {
        "dwrite_font_collection_family_and_font_surface": """
            IDWriteFontCollection_FindFamilyName IDWriteFontCollection_GetFontFamily
            IDWriteFontCollection_GetFontFamilyCount IDWriteFontCollection_GetFontFromFontFace
            IDWriteFontFamily_GetFamilyNames IDWriteFontFamily_GetFirstMatchingFont
            IDWriteFontFamily_GetMatchingFonts IDWriteFontList_GetFont IDWriteFontList_GetFontCollection
            IDWriteFontList_GetFontCount IDWriteFont_CreateFontFace IDWriteFont_GetFaceNames
            IDWriteFont_GetInformationalStrings IDWriteFont_GetMetrics IDWriteFont_GetSimulations
            IDWriteFont_GetStretch IDWriteFont_GetStyle IDWriteFont_GetWeight IDWriteFont_HasCharacter
            IDWriteFont_IsSymbolFont
        """,
        "dwrite_font_face_metrics_tables_and_outlines": """
            IDWriteFontFace_GetDesignGlyphMetrics IDWriteFontFace_GetFiles
            IDWriteFontFace_GetGdiCompatibleGlyphMetrics IDWriteFontFace_GetGdiCompatibleMetrics
            IDWriteFontFace_GetGlyphCount IDWriteFontFace_GetGlyphIndices IDWriteFontFace_GetGlyphRunOutline
            IDWriteFontFace_GetIndex IDWriteFontFace_GetMetrics IDWriteFontFace_GetRecommendedRenderingMode
            IDWriteFontFace_GetSimulations IDWriteFontFace_GetType IDWriteFontFace_IsSymbolFont
            IDWriteFontFace_ReleaseFontTable IDWriteFontFace_TryGetFontTable
        """,
        "dwrite_font_face_versioned_surfaces": """
            IDWriteFont1_GetMetrics IDWriteFont1_GetPanose IDWriteFont1_GetUnicodeRanges
            IDWriteFont1_IsMonospacedFont IDWriteFont2_IsColorFont IDWriteFont3_CreateFontFace
            IDWriteFont3_Equals IDWriteFont3_GetFontFaceReference IDWriteFont3_GetLocality
            IDWriteFont3_HasCharacter IDWriteFontFace1_GetCaretMetrics
            IDWriteFontFace1_GetDesignGlyphAdvances IDWriteFontFace1_GetGdiCompatibleGlyphAdvances
            IDWriteFontFace1_GetGdiCompatibleMetrics IDWriteFontFace1_GetKerningPairAdjustments
            IDWriteFontFace1_GetMetrics IDWriteFontFace1_GetRecommendedRenderingMode
            IDWriteFontFace1_GetUnicodeRanges IDWriteFontFace1_GetVerticalGlyphVariants
            IDWriteFontFace1_HasKerningPairs IDWriteFontFace1_HasVerticalGlyphVariants
            IDWriteFontFace1_IsMonospacedFont IDWriteFontFace2_GetRecommendedRenderingMode
            IDWriteFontFace2_IsColorFont IDWriteFontFace3_AreCharactersLocal IDWriteFontFace3_AreGlyphsLocal
            IDWriteFontFace3_GetColorPaletteCount IDWriteFontFace3_GetFaceNames
            IDWriteFontFace3_GetFamilyNames IDWriteFontFace3_GetFontFaceReference
            IDWriteFontFace3_GetInformationalStrings IDWriteFontFace3_GetPaletteEntries
            IDWriteFontFace3_GetPaletteEntryCount IDWriteFontFace3_GetPanose
            IDWriteFontFace3_GetRecommendedRenderingMode IDWriteFontFace3_GetStretch
            IDWriteFontFace3_GetStyle IDWriteFontFace3_GetWeight IDWriteFontFace3_HasCharacter
            IDWriteFontFace3_IsCharacterLocal IDWriteFontFace3_IsColorFont IDWriteFontFace3_IsGlyphLocal
            IDWriteFontFace5_Equals IDWriteFontFace5_GetFontAxisValueCount
            IDWriteFontFace5_GetFontAxisValues IDWriteFontFace5_GetFontResource
            IDWriteFontFace5_HasVariations IDWriteFontFaceReference_Equals
            IDWriteFontFaceReference_GetFileSize IDWriteFontFaceReference_GetFileTime
            IDWriteFontFaceReference_GetLocalFileSize IDWriteFontFaceReference_GetLocality
            IDWriteFontFamily1_GetFont IDWriteFontFamily1_GetFontLocality IDWriteFontList1_GetFont
            IDWriteFontList1_GetFontLocality IDWriteFontResource_HasVariations
        """,
        "dwrite_glyph_run_analysis_surface": """
            IDWriteGlyphRunAnalysis_CreateAlphaTexture IDWriteGlyphRunAnalysis_GetAlphaBlendParams
            IDWriteGlyphRunAnalysis_GetAlphaTextureBounds
        """,
    
    },
    "tests/windows_dwrite_modern_api.rs": {
        "dwrite_collection2_family2_builder2_surface": """
            IDWriteFontCollection2_GetFontFamily IDWriteFontCollection2_GetFontFamilyModel
            IDWriteFontCollection2_GetFontSet IDWriteFontCollection2_GetMatchingFonts
            IDWriteFontFamily2_GetFontSet IDWriteFontFamily2_GetMatchingFonts IDWriteFontList2_GetFontSet
            IDWriteFontSet3_GetFontSourceName IDWriteFontSet3_GetFontSourceNameLength
            IDWriteFontSet3_GetFontSourceType IDWriteFontSet4_ConvertWeightStretchStyleToFontAxisValues
            IDWriteFontSet4_GetMatchingFonts IDWriteFontSetBuilder2_AddFont
            IDWriteFontSetBuilder2_AddFontFile
        """,
        "dwrite_color_glyph_pipeline": """
            IDWriteColorGlyphRunEnumerator_GetCurrentRun IDWriteColorGlyphRunEnumerator_MoveNext
            IDWriteFontFace4_GetGlyphImageData IDWriteFontFace4_GetGlyphImageFormats
            IDWriteFontFace4_ReleaseGlyphImageData
        """,
        "dwrite_download_queue_and_remote_loader": """
            IDWriteAsyncResult_GetResult IDWriteAsyncResult_GetWaitHandle
            IDWriteFontDownloadListener_DownloadCompleted IDWriteFontDownloadQueue_AddListener
            IDWriteFontDownloadQueue_BeginDownload IDWriteFontDownloadQueue_CancelDownload
            IDWriteFontDownloadQueue_GetGenerationCount IDWriteFontDownloadQueue_IsEmpty
            IDWriteFontDownloadQueue_RemoveListener
            IDWriteRemoteFontFileLoader_CreateFontFileReferenceFromUrl
            IDWriteRemoteFontFileLoader_CreateRemoteStreamFromKey
            IDWriteRemoteFontFileLoader_GetLocalityFromKey IDWriteRemoteFontFileStream_BeginDownload
            IDWriteRemoteFontFileStream_GetFileFragmentLocality IDWriteRemoteFontFileStream_GetLocalFileSize
            IDWriteRemoteFontFileStream_GetLocality
        """,
        "dwrite_factory4_through_8_manual_dispatch": """
            IDWriteColorGlyphRunEnumerator1_GetCurrentRun IDWriteFactory3_GetFontDownloadQueue
            IDWriteFactory4_ComputeGlyphOrigins IDWriteFactory4_TranslateColorGlyphRun
            IDWriteFactory5_AnalyzeContainerType IDWriteFactory8_TranslateColorGlyphRun
        """,
        "dwrite_factory5_loaders_and_unpack": """
            IDWriteFactory5_CreateFontSetBuilder IDWriteFactory5_CreateHttpFontFileLoader
            IDWriteFactory5_CreateInMemoryFontFileLoader IDWriteFactory5_UnpackFontFile
            IDWriteFactory_RegisterFontFileLoader IDWriteFactory_UnregisterFontFileLoader
            IDWriteFontFileLoader_CreateStreamFromKey IDWriteFontFileStream_ReadFileFragment
            IDWriteFontFileStream_ReleaseFileFragment
            IDWriteInMemoryFontFileLoader_CreateInMemoryFontFileReference
            IDWriteInMemoryFontFileLoader_GetFileCount
        """,
        "dwrite_factory6_7_axis_surface": """
            IDWriteFactory6_CreateFontCollectionFromFontSet IDWriteFactory6_CreateFontFaceReference
            IDWriteFactory6_CreateFontResource IDWriteFactory6_CreateFontSetBuilder
            IDWriteFactory6_CreateTextFormat IDWriteFactory6_GetSystemFontCollection
            IDWriteFactory6_GetSystemFontSet IDWriteFactory7_GetSystemFontCollection
            IDWriteFactory7_GetSystemFontSet
        """,
        "dwrite_factory_version_chain_and_fontset": """
            IDWriteFactory1_CreateCustomRenderingParams IDWriteFactory1_GetEudcFontCollection
            IDWriteFactory2_CreateCustomRenderingParams IDWriteFactory2_CreateFontFallbackBuilder
            IDWriteFactory2_CreateGlyphRunAnalysis IDWriteFactory2_GetSystemFontFallback
            IDWriteFactory2_TranslateColorGlyphRun IDWriteFactory3_CreateCustomRenderingParams
            IDWriteFactory3_CreateFontCollectionFromFontSet IDWriteFactory3_CreateFontFaceReference
            IDWriteFactory3_CreateFontSetBuilder IDWriteFactory3_CreateGlyphRunAnalysis
            IDWriteFactory3_GetFontDownloadQueue IDWriteFactory3_GetSystemFontCollection
            IDWriteFactory3_GetSystemFontSet IDWriteFontSet_FindFontFaceReference
            IDWriteFontSet_GetFontCount IDWriteFontSet_GetFontFaceReference IDWriteFontSet_GetMatchingFonts
            IDWriteFontSet_GetPropertyOccurrenceCount IDWriteFontSet_GetPropertyValues
            IDWriteRenderingParams1_GetGrayscaleEnhancedContrast IDWriteRenderingParams2_GetGridFitMode
            IDWriteRenderingParams3_GetRenderingMode1 IDWriteStringList_GetCount
            IDWriteStringList_GetLocaleName IDWriteStringList_GetLocaleNameLength
            IDWriteStringList_GetString IDWriteStringList_GetStringLength
        """,
        "dwrite_font_fallback_builder_and_mapping": """
            IDWriteFontFallbackBuilder_AddMapping IDWriteFontFallbackBuilder_AddMappings
            IDWriteFontFallbackBuilder_CreateFontFallback IDWriteFontFallback_MapCharacters
        """,
        "dwrite_font_resource_and_versioned_collection": """
            IDWriteFontCollection1_GetFontFamily IDWriteFontCollection1_GetFontSet
            IDWriteFontFaceReference1_CreateFontFace IDWriteFontFaceReference1_GetFontAxisValueCount
            IDWriteFontFaceReference1_GetFontAxisValues IDWriteFontFamily1_GetFontFaceReference
            IDWriteFontFamily1_GetMatchingFonts IDWriteFontList1_GetFontFaceReference
            IDWriteFontResource_CreateFontFace IDWriteFontResource_CreateFontFaceReference
            IDWriteFontResource_GetAxisNames IDWriteFontResource_GetAxisValueNameCount
            IDWriteFontResource_GetAxisValueNames IDWriteFontResource_GetDefaultFontAxisValues
            IDWriteFontResource_GetFontAxisAttributes IDWriteFontResource_GetFontAxisCount
            IDWriteFontResource_GetFontAxisRanges IDWriteFontResource_GetFontFaceIndex
            IDWriteFontResource_GetFontFile IDWriteFontResource_HasVariations
        """,
        "dwrite_fontface6_7_and_paint_reader": """
            IDWriteFontFace6_GetFaceNames IDWriteFontFace6_GetFamilyNames IDWriteFontFace7_CreatePaintReader
            IDWriteFontFace7_GetPaintFeatureLevel IDWritePaintReader_GetGradientStopColors
            IDWritePaintReader_GetGradientStops IDWritePaintReader_MoveToFirstChild
            IDWritePaintReader_MoveToNextSibling IDWritePaintReader_MoveToParent
            IDWritePaintReader_SetColorPaletteIndex IDWritePaintReader_SetCurrentGlyph
            IDWritePaintReader_SetCustomColorPalette IDWritePaintReader_SetTextColor
        """,
        "dwrite_fontset1_collection2_manual_surface": """
            IDWriteFontSet1_CreateFontFace IDWriteFontSet1_CreateFontResource
            IDWriteFontSet1_GetFilteredFontIndices IDWriteFontSet1_GetFilteredFonts
            IDWriteFontSet1_GetFirstFontResources IDWriteFontSet1_GetFontAxisRanges
            IDWriteFontSet1_GetFontFaceReference IDWriteFontSet1_GetFontLocality
            IDWriteFontSet1_GetMatchingFonts
        """,
        "dwrite_fontset_builder_reference_and_resource": """
            IDWriteFontFaceReference_CreateFontFace IDWriteFontFaceReference_CreateFontFaceWithSimulations
            IDWriteFontFaceReference_GetFontFaceIndex IDWriteFontFaceReference_GetFontFile
            IDWriteFontFaceReference_GetLocality IDWriteFontFaceReference_GetSimulations
            IDWriteFontSetBuilder_AddFontFaceReference IDWriteFontSetBuilder_AddFontSet
            IDWriteFontSetBuilder_CreateFontSet
        """,
        "dwrite_residual_events_enqueue_and_fallback": """
            IDWriteFontCollection3_GetExpirationEvent
            IDWriteFontFaceReference_EnqueueCharacterDownloadRequest
            IDWriteFontFaceReference_EnqueueFileFragmentDownloadRequest
            IDWriteFontFaceReference_EnqueueFontDownloadRequest
            IDWriteFontFaceReference_EnqueueGlyphDownloadRequest IDWriteFontSet2_GetExpirationEvent
            IDWriteFontSet_FindFontFace
        """,
        "dwrite_textformat3_layout4_axis_surface": """
            IDWriteTextFormat3_GetAutomaticFontAxes IDWriteTextFormat3_GetFontAxisValueCount
            IDWriteTextFormat3_GetFontAxisValues IDWriteTextFormat3_SetAutomaticFontAxes
            IDWriteTextFormat3_SetFontAxisValues IDWriteTextLayout4_GetAutomaticFontAxes
            IDWriteTextLayout4_GetFontAxisValueCount IDWriteTextLayout4_GetFontAxisValues
            IDWriteTextLayout4_SetAutomaticFontAxes IDWriteTextLayout4_SetFontAxisValues
        """,
    
    },
    "tests/windows_dwritecore_render_api.rs": {
        "dwritecore_bitmap_render_target3_color_methods_execute": """
            IDWriteBitmapRenderTarget3_DrawGlyphRunWithColorSupport IDWriteBitmapRenderTarget3_DrawPaintGlyphRun
            IDWriteBitmapRenderTarget3_GetPaintFeatureLevel
        """,
    },
    "tests/windows_dwrite_render_api.rs": {
        "dwrite_bitmap_render_target_draws_real_ink": """
            IDWriteBitmapRenderTarget1_GetTextAntialiasMode IDWriteBitmapRenderTarget1_SetTextAntialiasMode
            IDWriteBitmapRenderTarget2_GetBitmapData IDWriteBitmapRenderTarget_DrawGlyphRun
            IDWriteBitmapRenderTarget_GetCurrentTransform IDWriteBitmapRenderTarget_GetMemoryDC
            IDWriteBitmapRenderTarget_GetPixelsPerDip IDWriteBitmapRenderTarget_GetSize
            IDWriteBitmapRenderTarget_Resize IDWriteBitmapRenderTarget_SetCurrentTransform
            IDWriteBitmapRenderTarget_SetPixelsPerDip IDWriteGdiInterop1_CreateFontFromLOGFONT
            IDWriteGdiInterop1_GetFontSignature IDWriteGdiInterop1_GetMatchingFontsByLOGFONT
            IDWriteGdiInterop_CreateBitmapRenderTarget
        """,
        "dwrite_gdi_interop_conversions": """
            IDWriteGdiInterop_ConvertFontFaceToLOGFONT IDWriteGdiInterop_ConvertFontToLOGFONT
            IDWriteGdiInterop_CreateFontFaceFromHdc IDWriteGdiInterop_CreateFontFromLOGFONT
        """,
    
    },
    "tests/windows_dwrite_versioned_api.rs": {
        "dwrite_text_analyzer_spacing_and_justification": """
            IDWriteTextAnalyzer1_ApplyCharacterSpacing IDWriteTextAnalyzer1_GetJustificationOpportunities
            IDWriteTextAnalyzer1_GetJustifiedGlyphs IDWriteTextAnalyzer1_JustifyGlyphAdvances
            IDWriteTextAnalyzer2_CheckTypographicFeature IDWriteTextAnalyzer2_GetGlyphOrientationTransform
            IDWriteTextAnalyzer2_GetTypographicFeatures
        """,
        "dwrite_text_analyzer_versioned_surfaces": """
            IDWriteTextAnalysisSink1_SetGlyphOrientation
            IDWriteTextAnalysisSource1_GetVerticalGlyphOrientation
            IDWriteTextAnalyzer1_AnalyzeVerticalGlyphOrientation IDWriteTextAnalyzer1_GetBaseline
            IDWriteTextAnalyzer1_GetGlyphOrientationTransform IDWriteTextAnalyzer1_GetScriptProperties
            IDWriteTextAnalyzer1_GetTextComplexity
        """,
        "dwrite_text_format_versioned_surfaces": """
            IDWriteTextFormat1_GetFontFallback IDWriteTextFormat1_GetLastLineWrapping
            IDWriteTextFormat1_GetOpticalAlignment IDWriteTextFormat1_GetVerticalGlyphOrientation
            IDWriteTextFormat1_SetFontFallback IDWriteTextFormat1_SetLastLineWrapping
            IDWriteTextFormat1_SetOpticalAlignment IDWriteTextFormat1_SetVerticalGlyphOrientation
            IDWriteTextFormat2_GetLineSpacing IDWriteTextFormat2_SetLineSpacing
        """,
        "dwrite_text_layout_versioned_surfaces": """
            IDWriteTextLayout1_GetCharacterSpacing IDWriteTextLayout1_GetPairKerning
            IDWriteTextLayout1_SetCharacterSpacing IDWriteTextLayout1_SetPairKerning
            IDWriteTextLayout2_GetFontFallback IDWriteTextLayout2_GetLastLineWrapping
            IDWriteTextLayout2_GetMetrics IDWriteTextLayout2_GetOpticalAlignment
            IDWriteTextLayout2_GetVerticalGlyphOrientation IDWriteTextLayout2_SetFontFallback
            IDWriteTextLayout2_SetLastLineWrapping IDWriteTextLayout2_SetOpticalAlignment
            IDWriteTextLayout2_SetVerticalGlyphOrientation IDWriteTextLayout3_GetLineMetrics
            IDWriteTextLayout3_GetLineSpacing IDWriteTextLayout3_InvalidateLayout
            IDWriteTextLayout3_SetLineSpacing
        """,
    
    },
    "tests/windows_dxgi_adapter_api.rs": {
        "dxgi_factory1_enumerates_adapters_with_valid_desc1": """
            CreateDXGIFactory1 IDXGIFactory_EnumAdapters
            IDXGIFactory_GetWindowAssociation
            IDXGIFactory1_EnumAdapters1
            IDXGIFactory1_IsCurrent IDXGIObject_GetParent
            IDXGIAdapter_GetDesc IDXGIAdapter_CheckInterfaceSupport
            IDXGIFactory2_IsWindowedStereoEnabled
            IDXGIAdapter1_GetDesc1 IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_dxgi_output_api.rs": {
        "dxgi_adapters_enumerate_outputs_and_query_supported_modes": """
            CreateDXGIFactory1 IDXGIFactory1_EnumAdapters1
            IDXGIAdapter_EnumOutputs IDXGIOutput_GetDesc
            IDXGIOutput_GetDisplayModeList
            IDXGIOutput_GetGammaControlCapabilities IUnknown_Release
        """,
    },
    "tests/windows_dxgi_device_api.rs": {
        "dxgi_device_get_adapter_and_gpu_thread_priority_round_trip": """
            D3D11CreateDevice IDXGIDevice_GetAdapter
            IDXGIDevice_SetGPUThreadPriority IDXGIDevice_GetGPUThreadPriority
            IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_dxgi_factory_api.rs": {
        "dxgi_exports_create_factories_and_declare_process_preferences": """
            CreateDXGIFactory CreateDXGIFactory1 CreateDXGIFactory2
            DXGIDeclareAdapterRemovalSupport DXGIDisableVBlankVirtualization
            IUnknown_Release
        """,
        "dxgi_factory_chain_exercises_creation_and_notification_entrypoints": """
            D3D11CreateDevice
            IDXGIFactory_EnumAdapters IDXGIFactory_MakeWindowAssociation
            IDXGIFactory_GetWindowAssociation IDXGIFactory_CreateSwapChain
            IDXGIFactory_CreateSoftwareAdapter
            IDXGIFactory1_EnumAdapters1 IDXGIFactory1_IsCurrent
            IDXGIFactory2_IsWindowedStereoEnabled IDXGIFactory2_CreateSwapChainForHwnd
            IDXGIFactory2_CreateSwapChainForCoreWindow IDXGIFactory2_GetSharedResourceAdapterLuid
            IDXGIFactory2_RegisterStereoStatusWindow IDXGIFactory2_RegisterStereoStatusEvent
            IDXGIFactory2_UnregisterStereoStatus IDXGIFactory2_RegisterOcclusionStatusWindow
            IDXGIFactory2_RegisterOcclusionStatusEvent IDXGIFactory2_UnregisterOcclusionStatus
            IDXGIFactory2_CreateSwapChainForComposition
            IDXGIFactory3_GetCreationFlags
            IDXGIFactory4_EnumAdapterByLuid IDXGIFactory4_EnumWarpAdapter
            IDXGIFactory5_CheckFeatureSupport IDXGIFactory6_EnumAdapterByGpuPreference
            IDXGIFactory7_RegisterAdaptersChangedEvent IDXGIFactory7_UnregisterAdaptersChangedEvent
            IDXGIFactory8_CreateSwapChainForHwnd1 IDXGIFactory8_CreateSwapChainForCoreWindow1
            IDXGIFactory8_CreateSwapChainForComposition1
            IDXGIAdapter_GetDesc IUnknown_QueryInterface IUnknown_Release
        """,
        "dxgi_factory_media_and_display_control_are_exercised_when_present": """
            D3D11CreateDevice IDXGIDisplayControl_IsStereoEnabled IDXGIDisplayControl_SetStereoEnabled
            IDXGIFactoryMedia_CreateSwapChainForCompositionSurfaceHandle
            IDXGIFactoryMedia_CreateDecodeSwapChainForCompositionSurfaceHandle
            IDXGIFactoryMedia2_CreateSwapChainForCompositionSurfaceHandle1
            IDXGIResource_GetSharedHandle IUnknown_QueryInterface IUnknown_Release
        """,
        "dxgi_adapter_chain_exercises_descriptions_memory_and_notifications": """
            IDXGIAdapter_EnumOutputs IDXGIAdapter_GetDesc IDXGIAdapter_CheckInterfaceSupport
            IDXGIAdapter2_GetDesc2
            IDXGIAdapter3_RegisterHardwareContentProtectionTeardownStatusEvent
            IDXGIAdapter3_UnregisterHardwareContentProtectionTeardownStatus
            IDXGIAdapter3_QueryVideoMemoryInfo IDXGIAdapter3_SetVideoMemoryReservation
            IDXGIAdapter3_RegisterVideoMemoryBudgetChangeNotificationEvent
            IDXGIAdapter3_UnregisterVideoMemoryBudgetChangeNotification
            IDXGIAdapter4_GetDesc3
            IDXGIAdapter5_GetDesc4 IDXGIAdapter5_GetSingleAdapterHybridMode
            IDXGIAdapter5_SetSingleAdapterHybridMode
            IDXGIFactory1_EnumAdapters1 IUnknown_QueryInterface IUnknown_Release
        """,
        "dxgi_debug_and_graphics_analysis_interfaces_are_exercised_when_present": """
            DXGIGetDebugInterface1 IDXGIDebug_ReportLiveObjects
            IDXGIDebug1_EnableLeakTrackingForThread IDXGIDebug1_DisableLeakTrackingForThread
            IDXGIDebug1_IsLeakTrackingEnabledForThread
            IDXGraphicsAnalysis_BeginCapture IDXGraphicsAnalysis_EndCapture
            IUnknown_Release
        """,
    },
    "tests/windows_dxgi_infoqueue_api.rs": {
        "dxgi_info_queue_complete_method_surface_round_trips": """
            DXGIGetDebugInterface1
            IDXGIInfoQueue_SetMessageCountLimit IDXGIInfoQueue_ClearStoredMessages
            IDXGIInfoQueue_GetMessage IDXGIInfoQueue_GetNumStoredMessagesAllowedByRetrievalFilters
            IDXGIInfoQueue_GetNumStoredMessages IDXGIInfoQueue_GetNumMessagesDiscardedByMessageCountLimit
            IDXGIInfoQueue_GetMessageCountLimit IDXGIInfoQueue_GetNumMessagesAllowedByStorageFilter
            IDXGIInfoQueue_GetNumMessagesDeniedByStorageFilter IDXGIInfoQueue_AddStorageFilterEntries
            IDXGIInfoQueue_GetStorageFilter IDXGIInfoQueue_ClearStorageFilter
            IDXGIInfoQueue_PushEmptyStorageFilter IDXGIInfoQueue_PushDenyAllStorageFilter
            IDXGIInfoQueue_PushCopyOfStorageFilter IDXGIInfoQueue_PushStorageFilter
            IDXGIInfoQueue_PopStorageFilter IDXGIInfoQueue_GetStorageFilterStackSize
            IDXGIInfoQueue_AddRetrievalFilterEntries IDXGIInfoQueue_GetRetrievalFilter
            IDXGIInfoQueue_ClearRetrievalFilter IDXGIInfoQueue_PushEmptyRetrievalFilter
            IDXGIInfoQueue_PushDenyAllRetrievalFilter IDXGIInfoQueue_PushCopyOfRetrievalFilter
            IDXGIInfoQueue_PushRetrievalFilter IDXGIInfoQueue_PopRetrievalFilter
            IDXGIInfoQueue_GetRetrievalFilterStackSize IDXGIInfoQueue_AddMessage
            IDXGIInfoQueue_AddApplicationMessage IDXGIInfoQueue_SetBreakOnCategory
            IDXGIInfoQueue_SetBreakOnSeverity IDXGIInfoQueue_SetBreakOnID
            IDXGIInfoQueue_GetBreakOnCategory IDXGIInfoQueue_GetBreakOnSeverity
            IDXGIInfoQueue_GetBreakOnID IDXGIInfoQueue_SetMuteDebugOutput
            IDXGIInfoQueue_GetMuteDebugOutput IUnknown_Release
        """,
    },
    "tests/windows_dxgi_device_object_api.rs": {
        "dxgi_object_private_data_and_parent_round_trip": """
            D3D11CreateDevice IDXGIObject_SetPrivateData IDXGIObject_SetPrivateDataInterface
            IDXGIObject_GetPrivateData IDXGIObject_GetParent
            IUnknown_QueryInterface IUnknown_Release
        """,
        "dxgi_device_chain_exercises_surfaces_residency_latency_offer_and_trim": """
            D3D11CreateDevice IDXGIDevice_CreateSurface IDXGIDevice_QueryResourceResidency
            IDXGIDevice1_SetMaximumFrameLatency IDXGIDevice1_GetMaximumFrameLatency
            IDXGIDevice2_OfferResources IDXGIDevice2_ReclaimResources IDXGIDevice2_EnqueueSetEvent
            IDXGIDevice3_Trim IDXGIDevice4_OfferResources1 IDXGIDevice4_ReclaimResources1
            IUnknown_QueryInterface IUnknown_Release
        """,
        "dxgi_resource_and_surface_interfaces_round_trip": """
            D3D11CreateDevice IDXGIDeviceSubObject_GetDevice
            IDXGIResource_GetSharedHandle IDXGIResource_GetUsage
            IDXGIResource_SetEvictionPriority IDXGIResource_GetEvictionPriority
            IDXGIResource1_CreateSubresourceSurface IDXGIResource1_CreateSharedHandle
            IDXGISurface_GetDesc IDXGISurface_Map IDXGISurface_Unmap
            IDXGISurface2_GetResource IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_dxgi_swapchain_api.rs": {
        "dxgi_hwnd_swapchain_complete_interface_chain_is_exercised": """
            D3D11CreateDevice IDXGIFactory2_CreateSwapChainForHwnd
            IDXGISwapChain_Present IDXGISwapChain_GetBuffer IDXGISwapChain_SetFullscreenState
            IDXGISwapChain_GetFullscreenState IDXGISwapChain_GetDesc IDXGISwapChain_ResizeBuffers
            IDXGISwapChain_ResizeTarget IDXGISwapChain_GetContainingOutput
            IDXGISwapChain_GetFrameStatistics IDXGISwapChain_GetLastPresentCount
            IDXGISwapChain1_GetDesc1 IDXGISwapChain1_GetFullscreenDesc IDXGISwapChain1_GetHwnd
            IDXGISwapChain1_GetCoreWindow IDXGISwapChain1_Present1
            IDXGISwapChain1_IsTemporaryMonoSupported IDXGISwapChain1_GetRestrictToOutput
            IDXGISwapChain1_SetBackgroundColor IDXGISwapChain1_GetBackgroundColor
            IDXGISwapChain1_SetRotation IDXGISwapChain1_GetRotation
            IDXGISwapChain2_SetSourceSize IDXGISwapChain2_GetSourceSize
            IDXGISwapChain2_SetMaximumFrameLatency IDXGISwapChain2_GetMaximumFrameLatency
            IDXGISwapChain2_GetFrameLatencyWaitableObject
            IDXGISwapChain2_SetMatrixTransform IDXGISwapChain2_GetMatrixTransform
            IDXGISwapChain3_GetCurrentBackBufferIndex IDXGISwapChain3_CheckColorSpaceSupport
            IDXGISwapChain3_SetColorSpace1 IDXGISwapChain3_ResizeBuffers1
            IDXGISwapChain4_SetHDRMetaData
            IDXGISwapChain5_GetDesc2 IDXGISwapChain5_GetColorSpace1 IDXGISwapChain5_ResizeBuffers2
            IUnknown_QueryInterface IUnknown_Release
        """,
        "dxgi_media_and_decode_swapchain_interfaces_are_exercised_when_created": """
            D3D11CreateDevice IDXGIFactoryMedia_CreateSwapChainForCompositionSurfaceHandle
            IDXGIFactoryMedia_CreateDecodeSwapChainForCompositionSurfaceHandle
            IDXGISwapChainMedia_GetFrameStatisticsMedia IDXGISwapChainMedia_SetPresentDuration
            IDXGISwapChainMedia_CheckPresentDurationSupport
            IDXGIDecodeSwapChain_PresentBuffer IDXGIDecodeSwapChain_SetSourceRect
            IDXGIDecodeSwapChain_SetTargetRect IDXGIDecodeSwapChain_SetDestSize
            IDXGIDecodeSwapChain_GetSourceRect IDXGIDecodeSwapChain_GetTargetRect
            IDXGIDecodeSwapChain_GetDestSize IDXGIDecodeSwapChain_SetColorSpace
            IDXGIDecodeSwapChain_GetColorSpace IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_dxgi_output_more_api.rs": {
        "dxgi_output_complete_interface_chain_is_exercised": """
            D3D11CreateDevice IDXGIOutput_GetDesc IDXGIOutput_GetDisplayModeList
            IDXGIOutput_FindClosestMatchingMode IDXGIOutput_WaitForVBlank
            IDXGIOutput_TakeOwnership IDXGIOutput_ReleaseOwnership
            IDXGIOutput_GetGammaControlCapabilities IDXGIOutput_SetGammaControl
            IDXGIOutput_GetGammaControl IDXGIOutput_SetDisplaySurface
            IDXGIOutput_GetDisplaySurfaceData IDXGIOutput_GetFrameStatistics
            IDXGIOutput1_GetDisplayModeList1 IDXGIOutput1_FindClosestMatchingMode1
            IDXGIOutput1_GetDisplaySurfaceData1 IDXGIOutput1_DuplicateOutput
            IDXGIOutput2_SupportsOverlays IDXGIOutput3_CheckOverlaySupport
            IDXGIOutput4_CheckOverlayColorSpaceSupport IDXGIOutput5_DuplicateOutput1
            IDXGIOutput6_GetDesc1 IDXGIOutput6_CheckHardwareCompositionSupport
            IDXGIOutputDuplication_GetDesc IDXGIOutputDuplication_AcquireNextFrame
            IDXGIOutputDuplication_GetFrameDirtyRects IDXGIOutputDuplication_GetFrameMoveRects
            IDXGIOutputDuplication_GetFramePointerShape IDXGIOutputDuplication_MapDesktopSurface
            IDXGIOutputDuplication_UnMapDesktopSurface IDXGIOutputDuplication_ReleaseFrame
            IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_wic_api.rs": {
        "wic_factory_creates_bitmap_palette_stream_and_frame": """
            IWICImagingFactory_CreateBitmap IWICImagingFactory_CreatePalette IWICBitmap_SetPalette IWICBitmap_SetResolution IWICBitmapSource_GetSize IWICBitmapSource_GetPixelFormat IWICBitmapSource_GetResolution IWICBitmapSource_CopyPalette IWICBitmapSource_CopyPixels IWICPalette_InitializePredefined IWICPalette_InitializeCustom IWICPalette_InitializeFromBitmap IWICPalette_InitializeFromPalette IWICPalette_GetType IWICPalette_GetColorCount IWICPalette_GetColors IWICPalette_IsBlackWhite IWICPalette_IsGrayscale IWICPalette_HasAlpha
        """,
        "wic_bitmap_lock_and_decoder_frame_queries": """
            IWICImagingFactory_CreateStream IWICImagingFactory_CreateDecoderFromStream IWICStream_InitializeFromMemory IWICBitmap_Lock IWICBitmapLock_GetSize IWICBitmapLock_GetStride IWICBitmapLock_GetDataPointer IWICBitmapLock_GetPixelFormat IWICBitmapDecoder_GetContainerFormat IWICBitmapDecoder_GetFrame IWICBitmapSource_GetSize
        """,
        "wic_factory_creation_methods": """
            IWICImagingFactory_CreateDecoderFromFilename IWICImagingFactory_CreateDecoderFromStream IWICImagingFactory_CreateDecoderFromFileHandle IWICImagingFactory_CreateComponentInfo IWICImagingFactory_CreateDecoder IWICImagingFactory_CreateEncoder IWICImagingFactory_CreatePalette IWICImagingFactory_CreateFormatConverter IWICImagingFactory_CreateBitmapScaler IWICImagingFactory_CreateBitmapClipper IWICImagingFactory_CreateBitmapFlipRotator IWICImagingFactory_CreateStream IWICImagingFactory_CreateColorContext IWICImagingFactory_CreateColorTransformer IWICImagingFactory_CreateBitmap IWICImagingFactory_CreateBitmapFromSource IWICImagingFactory_CreateBitmapFromSourceRect IWICImagingFactory_CreateBitmapFromMemory IWICImagingFactory_CreateBitmapFromHBITMAP IWICImagingFactory_CreateBitmapFromHICON IWICImagingFactory_CreateComponentEnumerator IWICImagingFactory_CreateFastMetadataEncoderFromDecoder IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode IWICImagingFactory_CreateQueryWriter IWICImagingFactory_CreateQueryWriterFromReader
        """,
        "wic_transform_color_stream_and_exported_functions": """
            IWICImagingFactory_CreatePalette IWICImagingFactory_CreateFormatConverter IWICImagingFactory_CreateBitmapScaler IWICImagingFactory_CreateBitmapClipper IWICImagingFactory_CreateBitmapFlipRotator IWICImagingFactory_CreateStream IWICImagingFactory_CreateColorContext IWICImagingFactory_CreateColorTransformer IWICFormatConverter_Initialize IWICFormatConverter_CanConvert IWICBitmapScaler_Initialize IWICBitmapClipper_Initialize IWICBitmapFlipRotator_Initialize IWICColorContext_InitializeFromFilename IWICColorContext_InitializeFromMemory IWICColorContext_InitializeFromExifColorSpace IWICColorContext_GetType IWICColorContext_GetProfileBytes IWICColorContext_GetExifColorSpace IWICColorTransform_Initialize IWICStream_InitializeFromIStream IWICStream_InitializeFromFilename IWICStream_InitializeFromMemory IWICStream_InitializeFromIStreamRegion WICConvertBitmapSource WICCreateBitmapFromSection WICCreateBitmapFromSectionEx WICMapGuidToShortName WICMapShortNameToGuid WICMapSchemaToName
        """,
    },
    "tests/windows_wic_component_api.rs": {
        "wic_component_info_queries_common_fields": """
            IWICComponentInfo_GetComponentType IWICComponentInfo_GetCLSID IWICComponentInfo_GetSigningStatus IWICComponentInfo_GetAuthor IWICComponentInfo_GetVendorGUID IWICComponentInfo_GetVersion IWICComponentInfo_GetSpecVersion IWICComponentInfo_GetFriendlyName
        """,
        "wic_codec_decoder_and_encoder_info_queries": """
            IWICBitmapCodecInfo_GetContainerFormat IWICBitmapCodecInfo_GetPixelFormats IWICBitmapCodecInfo_GetColorManagementVersion IWICBitmapCodecInfo_GetDeviceManufacturer IWICBitmapCodecInfo_GetDeviceModels IWICBitmapCodecInfo_GetMimeTypes IWICBitmapCodecInfo_GetFileExtensions IWICBitmapCodecInfo_DoesSupportAnimation IWICBitmapCodecInfo_DoesSupportChromakey IWICBitmapCodecInfo_DoesSupportLossless IWICBitmapCodecInfo_DoesSupportMultiframe IWICBitmapCodecInfo_MatchesMimeType IWICBitmapDecoderInfo_GetPatterns IWICBitmapDecoderInfo_MatchesPattern IWICBitmapDecoderInfo_CreateInstance IWICBitmapEncoderInfo_CreateInstance
        """,
        "wic_format_converter_and_pixel_format_info_queries": """
            IWICFormatConverterInfo_GetPixelFormats IWICFormatConverterInfo_CreateInstance IWICPixelFormatInfo_GetFormatGUID IWICPixelFormatInfo_GetColorContext IWICPixelFormatInfo_GetBitsPerPixel IWICPixelFormatInfo_GetChannelCount IWICPixelFormatInfo_GetChannelMask IWICPixelFormatInfo2_SupportsTransparency IWICPixelFormatInfo2_GetNumericRepresentation
        """,
        "wic_metadata_handler_reader_and_writer_info_queries": """
            IWICMetadataHandlerInfo_GetMetadataFormat IWICMetadataHandlerInfo_GetContainerFormats IWICMetadataHandlerInfo_GetDeviceManufacturer IWICMetadataHandlerInfo_GetDeviceModels IWICMetadataHandlerInfo_DoesRequireFullStream IWICMetadataHandlerInfo_DoesSupportPadding IWICMetadataHandlerInfo_DoesRequireFixedSize IWICMetadataReaderInfo_GetPatterns IWICMetadataReaderInfo_MatchesPattern IWICMetadataReaderInfo_CreateInstance IWICMetadataWriterInfo_GetHeader IWICMetadataWriterInfo_CreateInstance
        """,
    },
    "tests/windows_wic_metadata_api.rs": {
        "wic_metadata_reader_writer_and_enum_methods_execute": """
            IWICComponentFactory_CreateMetadataReader IWICComponentFactory_CreateMetadataWriter IWICComponentFactory_CreateMetadataWriterFromReader IWICMetadataReader_GetMetadataFormat IWICMetadataReader_GetMetadataHandlerInfo IWICMetadataReader_GetCount IWICMetadataReader_GetValueByIndex IWICMetadataReader_GetValue IWICMetadataReader_GetEnumerator IWICMetadataWriter_SetValue IWICMetadataWriter_SetValueByIndex IWICMetadataWriter_RemoveValue IWICMetadataWriter_RemoveValueByIndex IWICEnumMetadataItem_Next IWICEnumMetadataItem_Skip IWICEnumMetadataItem_Reset IWICEnumMetadataItem_Clone
        """,
        "wic_metadata_block_reader_writer_methods_execute": """
            IWICMetadataBlockReader_GetContainerFormat IWICMetadataBlockReader_GetCount IWICMetadataBlockReader_GetReaderByIndex IWICMetadataBlockReader_GetEnumerator IWICMetadataBlockWriter_InitializeFromBlockReader IWICMetadataBlockWriter_GetWriterByIndex IWICMetadataBlockWriter_AddWriter IWICMetadataBlockWriter_SetWriterByIndex IWICMetadataBlockWriter_RemoveWriterByIndex IWICComponentFactory_CreateMetadataWriter
        """,
        "wic_metadata_query_reader_writer_and_string_enum_methods_execute": """
            IWICMetadataQueryReader_GetContainerFormat IWICMetadataQueryReader_GetLocation IWICMetadataQueryReader_GetMetadataByName IWICMetadataQueryReader_GetEnumerator IWICMetadataQueryWriter_SetMetadataByName IWICMetadataQueryWriter_RemoveMetadataByName IWICComponentFactory_CreateQueryReaderFromBlockReader IWICComponentFactory_CreateQueryWriterFromBlockWriter
        """,
        "wic_component_factory_remaining_methods_and_metadata_exports_execute": """
            IWICComponentFactory_CreateMetadataReaderFromContainer IWICComponentFactory_CreateEncoderPropertyBag IWICComponentFactory_CreateMetadataWriter WICMatchMetadataContent WICSerializeMetadataContent WICGetMetadataContentSize
        """,
    },
    "tests/windows_wic_codec_api.rs": {
        "wic_decoder_complete_method_surface_executes": """
            IWICBitmapDecoder_QueryCapability IWICBitmapDecoder_Initialize IWICBitmapDecoder_GetContainerFormat IWICBitmapDecoder_GetDecoderInfo IWICBitmapDecoder_CopyPalette IWICBitmapDecoder_GetMetadataQueryReader IWICBitmapDecoder_GetPreview IWICBitmapDecoder_GetColorContexts IWICBitmapDecoder_GetThumbnail IWICBitmapDecoder_GetFrameCount IWICBitmapDecoder_GetFrame IWICBitmapFrameDecode_GetMetadataQueryReader IWICBitmapFrameDecode_GetColorContexts IWICBitmapFrameDecode_GetThumbnail
        """,
        "wic_encoder_complete_method_surface_executes": """
            IWICBitmapEncoder_Initialize IWICBitmapEncoder_GetContainerFormat IWICBitmapEncoder_GetEncoderInfo IWICBitmapEncoder_SetColorContexts IWICBitmapEncoder_SetPalette IWICBitmapEncoder_SetThumbnail IWICBitmapEncoder_SetPreview IWICBitmapEncoder_CreateNewFrame IWICBitmapEncoder_Commit IWICBitmapEncoder_GetMetadataQueryWriter IWICBitmapFrameEncode_Initialize IWICBitmapFrameEncode_SetSize IWICBitmapFrameEncode_SetResolution IWICBitmapFrameEncode_SetPixelFormat IWICBitmapFrameEncode_SetColorContexts IWICBitmapFrameEncode_SetPalette IWICBitmapFrameEncode_SetThumbnail IWICBitmapFrameEncode_WritePixels IWICBitmapFrameEncode_WriteSource IWICBitmapFrameEncode_Commit IWICBitmapFrameEncode_GetMetadataQueryWriter
        """,
    },
    "tests/windows_wic_specialized_api.rs": {
        "wic_source_transform_progressive_and_stream_provider_methods_execute": """
            IWICBitmapSourceTransform_CopyPixels IWICBitmapSourceTransform_GetClosestSize IWICBitmapSourceTransform_GetClosestPixelFormat IWICBitmapSourceTransform_DoesSupportTransform IWICProgressiveLevelControl_GetLevelCount IWICProgressiveLevelControl_GetCurrentLevel IWICProgressiveLevelControl_SetCurrentLevel IWICStreamProvider_GetStream IWICStreamProvider_GetPersistOptions IWICStreamProvider_GetPreferredVendorGUID IWICStreamProvider_RefreshStream
        """,
        "wic_dds_decoder_and_frame_methods_execute": """
            IWICDdsDecoder_GetParameters IWICDdsDecoder_GetFrame IWICDdsFrameDecode_GetSizeInBlocks IWICDdsFrameDecode_GetFormatInfo IWICDdsFrameDecode_CopyBlocks IWICDdsEncoder_SetParameters IWICDdsEncoder_GetParameters IWICDdsEncoder_CreateNewFrame
        """,
        "wic_jpeg_decode_encode_and_planar_frame_methods_execute": """
            IWICJpegFrameDecode_DoesSupportIndexing IWICJpegFrameDecode_SetIndexing IWICJpegFrameDecode_ClearIndexing IWICJpegFrameDecode_GetAcHuffmanTable IWICJpegFrameDecode_GetDcHuffmanTable IWICJpegFrameDecode_GetQuantizationTable IWICJpegFrameDecode_GetFrameHeader IWICJpegFrameDecode_GetScanHeader IWICJpegFrameDecode_CopyScan IWICJpegFrameDecode_CopyMinimalStream IWICPlanarBitmapSourceTransform_DoesSupportTransform IWICPlanarBitmapSourceTransform_CopyPixels IWICJpegFrameEncode_GetAcHuffmanTable IWICJpegFrameEncode_GetDcHuffmanTable IWICJpegFrameEncode_GetQuantizationTable IWICJpegFrameEncode_WriteScan IWICPlanarBitmapFrameEncode_WritePixels IWICPlanarBitmapFrameEncode_WriteSource
        """,
        "wic_fast_metadata_persist_stream_and_progress_methods_execute": """
            IWICFastMetadataEncoder_Commit IWICFastMetadataEncoder_GetMetadataQueryWriter IWICPersistStream_LoadEx IWICPersistStream_SaveEx
        """,
        "wic_heif_chain_display_d3d_and_source_transform2_methods_execute": """
            IWICBitmapSourceTransform2_GetColorContextsForPixelFormat IWICBitmapFrameChainReader_GetChainedFrameCount IWICBitmapFrameChainReader_GetChainedFrame IWICDisplayAdaptationControl_DoesSupportChangingMaxLuminance IWICDisplayAdaptationControl_SetDisplayMaxLuminance IWICDisplayAdaptationControl_GetDisplayMaxLuminance IWICDisplayAdaptationControl2_SetSdrWhiteLevel IWICDisplayAdaptationControl2_GetSdrWhiteLevel IWICDisplayAdaptationControl2_SetToneMappingMode IWICDisplayAdaptationControl2_GetToneMappingMode IWICDisplayAdaptationControl2_DoesSupportToneMappingMode IWICD3DTextureSource_GetTexture IWICD3DTextureSource_GetTransformedTexture IWICD3DTextureSource_DoesSupportD3DDeviceType IWICD3DTextureSource_GetD3DTextureOptions IWICBitmapFrameChainWriter_AppendFrameToChain IWICBitmapFrameChainWriter_DoesSupportChainType
        """,
        "wic_tone_mapper_and_planar_format_converter_methods_execute": """
            IWICImagingFactory3_CreateBitmapToneMapper IWICBitmapToneMapper_InitializeForHdrTarget IWICBitmapToneMapper_InitializeForSdrTarget IWICPlanarFormatConverter_Initialize IWICPlanarFormatConverter_CanConvert
        """,
    },

    "tests/windows_wic_raw_progress_api.rs": {
        "wic_progress_notification_bridge_executes_when_supported": """
            IWICBitmapCodecProgressNotification_RegisterProgressNotification IWICProgressCallback_Notify
        """,
        "wic_develop_raw_method_surface_executes_when_supported": """
            IWICDevelopRaw_QueryRawCapabilitiesInfo IWICDevelopRaw_LoadParameterSet IWICDevelopRaw_GetCurrentParameterSet IWICDevelopRaw_SetExposureCompensation IWICDevelopRaw_GetExposureCompensation IWICDevelopRaw_SetWhitePointRGB IWICDevelopRaw_GetWhitePointRGB IWICDevelopRaw_SetNamedWhitePoint IWICDevelopRaw_GetNamedWhitePoint IWICDevelopRaw_SetWhitePointKelvin IWICDevelopRaw_GetWhitePointKelvin IWICDevelopRaw_GetKelvinRangeInfo IWICDevelopRaw_SetContrast IWICDevelopRaw_GetContrast IWICDevelopRaw_SetGamma IWICDevelopRaw_GetGamma IWICDevelopRaw_SetSharpness IWICDevelopRaw_GetSharpness IWICDevelopRaw_SetSaturation IWICDevelopRaw_GetSaturation IWICDevelopRaw_SetTint IWICDevelopRaw_GetTint IWICDevelopRaw_SetNoiseReduction IWICDevelopRaw_GetNoiseReduction IWICDevelopRaw_SetDestinationColorContext IWICDevelopRaw_SetToneCurve IWICDevelopRaw_GetToneCurve IWICDevelopRaw_SetRotation IWICDevelopRaw_GetRotation IWICDevelopRaw_SetRenderMode IWICDevelopRaw_GetRenderMode IWICDevelopRaw_SetNotificationCallback IWICDevelopRawNotificationCallback_Notify
        """,
    },

    "tests/windows_wic_image_encoder_api.rs": {
        "wic_image_encoder_write_frame_encodes_d2d_bitmap_to_png": """
            IWICImagingFactory2_CreateImageEncoder IWICImageEncoder_WriteFrame
        """,
        "wic_image_encoder_frame_thumbnails_decode_and_container_thumbnail_is_explicit": """
            IWICImagingFactory2_CreateImageEncoder IWICImageEncoder_WriteFrame
            IWICImageEncoder_WriteFrameThumbnail IWICImageEncoder_WriteThumbnail
        """,
    },

    "tests/windows_gdi_core_api.rs": {
        "gdi_dc_state_objects_coordinates_and_transforms_execute": """
            CancelDC CombineTransform CreateBrushIndirect CreateCompatibleBitmap CreateCompatibleDC
            CreateHatchBrush CreatePen CreatePenIndirect CreateRectRgn CreateSolidBrush
            DPtoLP EnumObjects ExtCreatePen GdiFlush GdiGetBatchLimit
            GdiSetBatchLimit GetArcDirection GetAspectRatioFilterEx GetBkColor GetBkMode
            GetBoundsRect GetColorAdjustment GetCurrentObject GetCurrentPositionEx GetDC
            GetDCBrushColor GetDCEx GetDCOrgEx GetDCPenColor GetDeviceCaps
            GetGraphicsMode GetLayout GetMapMode GetMiterLimit GetNearestColor
            GetObjectA GetObjectType GetObjectW GetPixel GetPolyFillMode
            GetROP2 GetStockObject GetStretchBltMode GetTextAlign GetTextCharacterExtra
            GetTextColor GetViewportExtEx GetViewportOrgEx GetWindowDC GetWindowExtEx
            GetWindowOrgEx GetWorldTransform LPtoDP ModifyWorldTransform MoveToEx
            OffsetViewportOrgEx OffsetWindowOrgEx ReleaseDC RestoreDC SaveDC
            ScaleViewportExtEx ScaleWindowExtEx SelectObject SetArcDirection SetBkColor
            SetBkMode SetBoundsRect SetColorAdjustment SetDCBrushColor SetDCPenColor
            SetGraphicsMode SetLayout SetMapMode SetMapperFlags SetMiterLimit
            SetPixel SetPixelV SetPolyFillMode SetROP2 SetStretchBltMode
            SetTextAlign SetTextCharacterExtra SetTextColor SetTextJustification SetViewportExtEx
            SetViewportOrgEx SetWindowExtEx SetWindowOrgEx SetWorldTransform UnrealizeObject
            WindowFromDC
        """,
        "gdi_rectangles_regions_and_clipping_execute": """
            AbortPath BeginPath CombineRgn CopyRect CreateEllipticRgn
            CreateEllipticRgnIndirect CreatePolyPolygonRgn CreatePolygonRgn CreateRectRgn CreateRectRgnIndirect
            CreateRoundRectRgn CreateSolidBrush EndPath EqualRect EqualRgn
            ExcludeClipRect ExtCreateRegion ExtSelectClipRgn FillRect FillRgn
            FrameRect FrameRgn GetClipBox GetClipRgn GetMetaRgn
            GetRandomRgn GetRegionData GetRgnBox GetWindowRgn GetWindowRgnBox
            InflateRect IntersectClipRect IntersectRect InvertRect InvertRgn
            IsRectEmpty OffsetClipRgn OffsetRect OffsetRgn PaintRgn
            PtInRect PtInRegion PtVisible RectInRegion RectVisible
            Rectangle SelectClipPath SelectClipRgn SetMetaRgn SetRect
            SetRectEmpty SetRectRgn SetWindowRgn SubtractRect UnionRect
        """,
        "gdi_bitmaps_dibs_and_palettes_execute": """
            AnimatePalette CreateBitmap CreateBitmapIndirect CreateCompatibleBitmap CreateDIBPatternBrush
            CreateDIBPatternBrushPt CreateDIBSection CreateDIBitmap CreateDiscardableBitmap CreateHalftonePalette
            CreatePalette GetBitmapBits GetBitmapDimensionEx GetDC GetDIBColorTable
            GetDIBits GetNearestPaletteIndex GetPaletteEntries GetSystemPaletteEntries GetSystemPaletteUse
            RealizePalette ReleaseDC ResizePalette SelectObject SelectPalette
            SetBitmapBits SetBitmapDimensionEx SetDIBColorTable SetDIBits SetDIBitsToDevice
            SetPaletteEntries SetSystemPaletteUse StretchDIBits UpdateColors
        """,
    },
    "tests/windows_gdi_draw_api.rs": {
        "gdi_paths_lines_curves_and_filled_shapes_execute": """
            AbortPath AngleArc Arc ArcTo BeginPath
            Chord CloseFigure Ellipse EndPath FillPath
            FixBrushOrgEx FlattenPath GetBrushOrgEx GetPath LineDDA
            LineTo MoveToEx PathToRegion Pie PolyBezier
            PolyBezierTo PolyDraw PolyPolygon PolyPolyline Polygon
            Polyline PolylineTo Rectangle RoundRect SetBrushOrgEx
            StrokeAndFillPath StrokePath WidenPath
        """,
        "gdi_bit_block_transfers_gradients_and_special_drawing_execute": """
            AlphaBlend BitBlt CreateBitmap CreatePatternBrush CreateSolidBrush
            DrawEdge DrawEscape DrawFocusRect DrawFrameControl DrawStateA
            DrawStateW ExtFloodFill FloodFill GdiAlphaBlend GdiGradientFill
            GdiTransparentBlt GradientFill GrayStringA GrayStringW LoadBitmapA
            LoadBitmapW MaskBlt PaintDesktop PatBlt PlgBlt
            SetPixel SetPixelV StretchBlt TransparentBlt
        """,
        "gdi_display_window_coordinate_and_paint_management_execute": """
            BeginPaint ChangeDisplaySettingsA ChangeDisplaySettingsExA ChangeDisplaySettingsExW ChangeDisplaySettingsW
            ClientToScreen CreateDCA CreateDCW CreateICA CreateICW
            CreateRectRgn DeleteDC DrawAnimatedRects DrawCaption EndPaint
            EnumDisplayDevicesA EnumDisplayDevicesW EnumDisplayMonitors EnumDisplaySettingsA EnumDisplaySettingsExA
            EnumDisplaySettingsExW EnumDisplaySettingsW ExcludeUpdateRgn GetDC GetMonitorInfoA
            GetMonitorInfoW GetSysColor GetSysColorBrush GetUpdateRect GetUpdateRgn
            InvalidateRect InvalidateRgn LockWindowUpdate MapWindowPoints MonitorFromPoint
            MonitorFromRect MonitorFromWindow RedrawWindow ReleaseDC ResetDCA
            ResetDCW ScreenToClient SetSysColors UpdateWindow ValidateRect
            ValidateRgn wglSwapMultipleBuffers
        """,
    },
    "tests/windows_gdi_text_api.rs": {
        "gdi_font_creation_text_output_and_metrics_execute": """
            CreateFontA CreateFontIndirectA CreateFontIndirectExA CreateFontIndirectExW CreateFontIndirectW
            CreateFontW DeleteObject DrawTextA DrawTextExA DrawTextExW
            DrawTextW EnumFontFamiliesA EnumFontFamiliesExA EnumFontFamiliesExW EnumFontFamiliesW
            EnumFontsA EnumFontsW ExtTextOutA ExtTextOutW GetCharABCWidthsA
            GetCharABCWidthsFloatA GetCharABCWidthsFloatW GetCharABCWidthsI GetCharABCWidthsW GetCharWidth32A
            GetCharWidth32W GetCharWidthA GetCharWidthFloatA GetCharWidthFloatW GetCharWidthI
            GetCharWidthW GetCharacterPlacementA GetCharacterPlacementW GetFontData GetFontLanguageInfo
            GetFontUnicodeRanges GetGlyphIndicesA GetGlyphIndicesW GetGlyphOutlineA GetGlyphOutlineW
            GetKerningPairsA GetKerningPairsW GetOutlineTextMetricsA GetOutlineTextMetricsW GetRasterizerCaps
            GetStockObject GetTabbedTextExtentA GetTabbedTextExtentW GetTextExtentExPointA GetTextExtentExPointI
            GetTextExtentExPointW GetTextExtentPoint32A GetTextExtentPoint32W GetTextExtentPointA GetTextExtentPointI
            GetTextExtentPointW GetTextFaceA GetTextFaceW GetTextMetricsA GetTextMetricsW
            PolyTextOutA PolyTextOutW SelectObject TabbedTextOutA TabbedTextOutW
            TextOutA TextOutW
        """,
    },
    "tests/windows_gdi_metafile_api.rs": {
        "gdi_classic_metafiles_bits_copy_playback_and_enumeration_execute": """
            CopyMetaFileA CopyMetaFileW DeleteMetaFile EnumMetaFile GetMetaFileA
            GetMetaFileBitsEx GetMetaFileW PlayMetaFile SetMetaFileBitsEx CloseMetaFile
            CreateMetaFileA CreateMetaFileW PlayMetaFileRecord
        """,
        "gdi_enhanced_metafiles_records_conversion_and_enumeration_execute": """
            CopyEnhMetaFileA CopyEnhMetaFileW DeleteEnhMetaFile EnumEnhMetaFile GdiComment
            GetEnhMetaFileA GetEnhMetaFileBits GetEnhMetaFileDescriptionA GetEnhMetaFileDescriptionW GetEnhMetaFileHeader
            GetEnhMetaFilePaletteEntries GetEnhMetaFileW GetWinMetaFileBits PlayEnhMetaFile SetEnhMetaFileBits
            CloseEnhMetaFile CreateEnhMetaFileA CreateEnhMetaFileW PlayEnhMetaFileRecord
        """,
    },
    "tests/windows_gdi_font_embedding_api.rs": {
        "gdi_font_resources_memresources_and_scalable_resources_execute": """
            AddFontMemResourceEx AddFontResourceA AddFontResourceExA AddFontResourceExW AddFontResourceW
            CreateScalableFontResourceA CreateScalableFontResourceW RemoveFontMemResourceEx RemoveFontResourceA RemoveFontResourceExA
            RemoveFontResourceExW RemoveFontResourceW
        """,
        "gdi_font_embedding_validation_and_subset_packages_execute": """
            CreateFontPackage DeleteObject GetStockObject MergeFontPackage SelectObject
            TTCharToUnicode TTDeleteEmbeddedFont TTEmbedFont TTEmbedFontEx TTEmbedFontFromFileA
            TTEnableEmbeddingForFacename TTGetEmbeddedFontInfo TTGetEmbeddingType TTGetNewFontName TTIsEmbeddingEnabled
            TTIsEmbeddingEnabledForFacename TTLoadEmbeddedFont TTRunValidationTests TTRunValidationTestsEx
        """,
    },

    "tests/windows_gdiplus_brush_pen_api.rs": {
        "gdiplus_brush_surface_executes": """
            GdipCloneBrush GdipCreateHatchBrush GdipCreateImageAttributes GdipCreateLineBrush
            GdipCreateLineBrushFromRect GdipCreateLineBrushFromRectI GdipCreateLineBrushFromRectWithAngle
            GdipCreateLineBrushFromRectWithAngleI GdipCreateLineBrushI GdipCreateSolidFill GdipCreateTexture
            GdipCreateTexture2 GdipCreateTexture2I GdipCreateTextureIA GdipCreateTextureIAI GdipDeleteBrush
            GdipDisposeImage GdipDisposeImageAttributes GdipGetBrushType GdipGetHatchBackgroundColor
            GdipGetHatchForegroundColor GdipGetHatchStyle GdipGetLineBlend GdipGetLineBlendCount GdipGetLineColors
            GdipGetLineGammaCorrection GdipGetLinePresetBlend GdipGetLinePresetBlendCount GdipGetLineRect
            GdipGetLineRectI GdipGetLineTransform GdipGetLineWrapMode GdipGetSolidFillColor GdipGetTextureImage
            GdipGetTextureTransform GdipGetTextureWrapMode GdipMultiplyLineTransform GdipMultiplyTextureTransform
            GdipResetLineTransform GdipResetTextureTransform GdipRotateLineTransform GdipRotateTextureTransform
            GdipScaleLineTransform GdipScaleTextureTransform GdipSetLineBlend GdipSetLineColors
            GdipSetLineGammaCorrection GdipSetLineLinearBlend GdipSetLinePresetBlend GdipSetLineSigmaBlend
            GdipSetLineTransform GdipSetLineWrapMode GdipSetSolidFillColor GdipSetTextureTransform
            GdipSetTextureWrapMode GdipTranslateLineTransform GdipTranslateTextureTransform
        """,
        "gdiplus_path_gradient_surface_executes": """
            GdipAddPathRectangle GdipCreatePathGradient GdipCreatePathGradientFromPath GdipCreatePathGradientI
            GdipDeleteBrush GdipDeletePath GdipGetPathGradientBlend GdipGetPathGradientBlendCount
            GdipGetPathGradientCenterColor GdipGetPathGradientCenterPoint GdipGetPathGradientCenterPointI
            GdipGetPathGradientFocusScales GdipGetPathGradientGammaCorrection GdipGetPathGradientPath
            GdipGetPathGradientPointCount GdipGetPathGradientPresetBlend GdipGetPathGradientPresetBlendCount
            GdipGetPathGradientRect GdipGetPathGradientRectI GdipGetPathGradientSurroundColorCount
            GdipGetPathGradientSurroundColorsWithCount GdipGetPathGradientTransform GdipGetPathGradientWrapMode
            GdipMultiplyPathGradientTransform GdipResetPathGradientTransform GdipRotatePathGradientTransform
            GdipScalePathGradientTransform GdipSetPathGradientBlend GdipSetPathGradientCenterColor
            GdipSetPathGradientCenterPoint GdipSetPathGradientCenterPointI GdipSetPathGradientFocusScales
            GdipSetPathGradientGammaCorrection GdipSetPathGradientLinearBlend GdipSetPathGradientPath
            GdipSetPathGradientPresetBlend GdipSetPathGradientSigmaBlend GdipSetPathGradientSurroundColorsWithCount
            GdipSetPathGradientTransform GdipSetPathGradientWrapMode GdipTranslatePathGradientTransform
        """,
        "gdiplus_pen_and_custom_cap_surface_executes": """
            GdipAddPathLine2 GdipAddPathPolygon GdipCloneCustomLineCap GdipClonePen GdipCreateAdjustableArrowCap
            GdipCreateCustomLineCap GdipCreatePen2 GdipDeleteBrush GdipDeleteCustomLineCap GdipDeletePath
            GdipDeletePen GdipGetAdjustableArrowCapFillState GdipGetAdjustableArrowCapHeight
            GdipGetAdjustableArrowCapMiddleInset GdipGetAdjustableArrowCapWidth GdipGetCustomLineCapBaseCap
            GdipGetCustomLineCapBaseInset GdipGetCustomLineCapStrokeCaps GdipGetCustomLineCapStrokeJoin
            GdipGetCustomLineCapType GdipGetCustomLineCapWidthScale GdipGetPenBrushFill GdipGetPenColor
            GdipGetPenCompoundArray GdipGetPenCompoundCount GdipGetPenCustomEndCap GdipGetPenCustomStartCap
            GdipGetPenDashArray GdipGetPenDashCap197819 GdipGetPenDashCount GdipGetPenDashOffset GdipGetPenDashStyle
            GdipGetPenEndCap GdipGetPenFillType GdipGetPenLineJoin GdipGetPenMiterLimit GdipGetPenMode
            GdipGetPenStartCap GdipGetPenTransform GdipGetPenUnit GdipGetPenWidth GdipMultiplyPenTransform
            GdipResetPenTransform GdipRotatePenTransform GdipScalePenTransform GdipSetAdjustableArrowCapFillState
            GdipSetAdjustableArrowCapHeight GdipSetAdjustableArrowCapMiddleInset GdipSetAdjustableArrowCapWidth
            GdipSetCustomLineCapBaseCap GdipSetCustomLineCapBaseInset GdipSetCustomLineCapStrokeCaps
            GdipSetCustomLineCapStrokeJoin GdipSetCustomLineCapWidthScale GdipSetPenBrushFill GdipSetPenColor
            GdipSetPenCompoundArray GdipSetPenCustomEndCap GdipSetPenCustomStartCap GdipSetPenDashArray
            GdipSetPenDashCap197819 GdipSetPenDashOffset GdipSetPenDashStyle GdipSetPenEndCap GdipSetPenLineCap197819
            GdipSetPenLineJoin GdipSetPenMiterLimit GdipSetPenMode GdipSetPenStartCap GdipSetPenTransform
            GdipSetPenUnit GdipSetPenWidth GdipTranslatePenTransform
        """,
    },
    "tests/windows_gdiplus_geometry_api.rs": {
        "gdiplus_matrix_surface_executes": """
            GdipCloneMatrix GdipCreateMatrix GdipCreateMatrix2 GdipCreateMatrix3 GdipCreateMatrix3I GdipDeleteMatrix
            GdipGetMatrixElements GdipInvertMatrix GdipIsMatrixEqual GdipIsMatrixIdentity GdipIsMatrixInvertible
            GdipMultiplyMatrix GdipRotateMatrix GdipScaleMatrix GdipSetMatrixElements GdipShearMatrix
            GdipTransformMatrixPoints GdipTransformMatrixPointsI GdipTranslateMatrix GdipVectorTransformMatrixPoints
            GdipVectorTransformMatrixPointsI
        """,
        "gdiplus_path_construction_and_measurement_surface_executes": """
            GdipAddPathArc GdipAddPathArcI GdipAddPathBezierI GdipAddPathBeziers GdipAddPathBeziersI
            GdipAddPathClosedCurve GdipAddPathClosedCurve2 GdipAddPathClosedCurve2I GdipAddPathClosedCurveI
            GdipAddPathCurve GdipAddPathCurve2 GdipAddPathCurve2I GdipAddPathCurve3 GdipAddPathCurve3I
            GdipAddPathCurveI GdipAddPathEllipseI GdipAddPathLine2I GdipAddPathLineI GdipAddPathPath GdipAddPathPie
            GdipAddPathPieI GdipAddPathPolygonI GdipAddPathRectangle GdipAddPathRectangleI GdipAddPathRectangles
            GdipAddPathRectanglesI GdipAddPathString GdipAddPathStringI GdipClearPathMarkers GdipClonePath
            GdipClosePathFigures GdipCreatePath GdipCreatePath2 GdipCreatePath2I GdipDeletePath GdipFlattenPath
            GdipGetPathData GdipGetPathFillMode GdipGetPathLastPoint GdipGetPathPoints GdipGetPathPointsI
            GdipGetPathTypes GdipGetPathWorldBounds GdipGetPathWorldBoundsI GdipGetPointCount
            GdipIsOutlineVisiblePathPoint GdipIsOutlineVisiblePathPointI GdipIsVisiblePathPoint
            GdipIsVisiblePathPointI GdipResetPath GdipReversePath GdipSetPathFillMode GdipSetPathMarker
            GdipTransformPath GdipWarpPath GdipWidenPath GdipWindingModeOutline
        """,
        "gdiplus_path_iterator_and_region_surface_executes": """
            GdipAddPathBezier GdipAddPathEllipse GdipAddPathLine GdipAddPathPolygon GdipAddPathRectangle
            GdipCloneRegion GdipClosePathFigure GdipCombineRegionPath GdipCombineRegionRect GdipCombineRegionRectI
            GdipCombineRegionRegion GdipCreatePath GdipCreatePathIter GdipCreateRegion GdipCreateRegionHrgn
            GdipCreateRegionPath GdipCreateRegionRect GdipCreateRegionRectI GdipCreateRegionRgnData GdipDeletePath
            GdipDeletePathIter GdipDeleteRegion GdipGetRegionBounds GdipGetRegionBoundsI GdipGetRegionData
            GdipGetRegionDataSize GdipGetRegionHRgn GdipGetRegionScans GdipGetRegionScansCount GdipGetRegionScansI
            GdipIsEmptyRegion GdipIsEqualRegion GdipIsInfiniteRegion GdipIsVisibleRegionPoint
            GdipIsVisibleRegionPointI GdipIsVisibleRegionRect GdipIsVisibleRegionRectI GdipPathIterCopyData
            GdipPathIterEnumerate GdipPathIterGetCount GdipPathIterGetSubpathCount GdipPathIterHasCurve
            GdipPathIterIsValid GdipPathIterNextMarker GdipPathIterNextMarkerPath GdipPathIterNextPathType
            GdipPathIterNextSubpath GdipPathIterNextSubpathPath GdipPathIterRewind GdipSetEmpty GdipSetInfinite
            GdipSetPathMarker GdipStartPathFigure GdipTransformRegion GdipTranslateRegion GdipTranslateRegionI
        """,
    },
    "tests/windows_gdiplus_graphics_api.rs": {
        "gdiplus_graphics_creation_and_state_surface_executes": """
            GdipBeginContainer GdipBeginContainer2 GdipBeginContainerI GdipComment GdipCreateFromHDC
            GdipCreateFromHDC2 GdipCreateFromHWND GdipCreateFromHWNDICM GdipCreateHalftonePalette GdipCreatePen1
            GdipDeleteGraphics GdipEndContainer GdipFlush GdipGetCompositingMode GdipGetCompositingQuality GdipGetDC
            GdipGetDpiX GdipGetDpiY GdipGetImageGraphicsContext GdipGetInterpolationMode GdipGetNearestColor
            GdipGetPageScale GdipGetPageUnit GdipGetPixelOffsetMode GdipGetRenderingOrigin GdipGetSmoothingMode
            GdipGetTextContrast GdipGetTextRenderingHint GdipGetWorldTransform GdipMultiplyWorldTransform
            GdipReleaseDC GdipResetPageTransform GdipResetWorldTransform GdipRestoreGraphics GdipRotateWorldTransform
            GdipSaveGraphics GdipScaleWorldTransform GdipSetCompositingMode GdipSetCompositingQuality
            GdipSetInterpolationMode GdipSetPageScale GdipSetPageUnit GdipSetPixelOffsetMode GdipSetRenderingOrigin
            GdipSetSmoothingMode GdipSetTextContrast GdipSetTextRenderingHint GdipSetWorldTransform GdipTestControl
            GdipTranslateWorldTransform
        """,
        "gdiplus_clipping_surface_executes": """
            GdipAddPathRectangle GdipCreateRegion GdipCreateRegionRect GdipDeleteGraphics GdipDeleteRegion
            GdipDisposeImage GdipGetClip GdipGetClipBounds GdipGetClipBoundsI GdipGetVisibleClipBounds
            GdipGetVisibleClipBoundsI GdipIsClipEmpty GdipIsVisibleClipEmpty GdipIsVisiblePoint GdipIsVisiblePointI
            GdipIsVisibleRect GdipIsVisibleRectI GdipResetClip GdipSetClipGraphics GdipSetClipHrgn GdipSetClipPath
            GdipSetClipRect GdipSetClipRectI GdipSetClipRegion GdipTranslateClip GdipTranslateClipI
        """,
        "gdiplus_shape_and_image_drawing_surface_executes": """
            GdipAddPathEllipse GdipCreateEffect GdipCreateRegionRect GdipDeleteEffect GdipDeleteRegion GdipDrawArc
            GdipDrawArcI GdipDrawBezier GdipDrawBezierI GdipDrawBeziers GdipDrawBeziersI GdipDrawClosedCurve
            GdipDrawClosedCurve2 GdipDrawClosedCurve2I GdipDrawClosedCurveI GdipDrawCurve GdipDrawCurve2
            GdipDrawCurve2I GdipDrawCurve3 GdipDrawCurve3I GdipDrawCurveI GdipDrawDriverString GdipDrawEllipse
            GdipDrawEllipseI GdipDrawImage GdipDrawImageFX GdipDrawImageI GdipDrawImagePointRect
            GdipDrawImagePointRectI GdipDrawImagePoints GdipDrawImagePointsI GdipDrawImagePointsRect
            GdipDrawImagePointsRectI GdipDrawImageRect GdipDrawImageRectI GdipDrawImageRectRect
            GdipDrawImageRectRectI GdipDrawLine GdipDrawLineI GdipDrawLines GdipDrawLinesI GdipDrawPath GdipDrawPie
            GdipDrawPieI GdipDrawPolygon GdipDrawPolygonI GdipDrawRectangle GdipDrawRectangleI GdipDrawRectangles
            GdipDrawRectanglesI GdipDrawString GdipFillClosedCurve GdipFillClosedCurve2 GdipFillClosedCurve2I
            GdipFillClosedCurveI GdipFillEllipse GdipFillEllipseI GdipFillPath GdipFillPie GdipFillPieI
            GdipFillPolygon GdipFillPolygon2 GdipFillPolygon2I GdipFillPolygonI GdipFillRectangle GdipFillRectangleI
            GdipFillRectangles GdipFillRectanglesI GdipFillRegion GdipGraphicsClear
        """,
    },
    "tests/windows_gdiplus_image_api.rs": {
        "gdiplus_image_creation_query_and_property_surface_executes": """
            GdipBitmapGetPixel GdipBitmapLockBits GdipBitmapSetPixel GdipBitmapSetResolution GdipBitmapUnlockBits
            GdipCloneBitmapArea GdipCloneBitmapAreaI GdipCloneImage GdipCreateBitmapFromGraphics
            GdipFindFirstImageItem GdipFindNextImageItem GdipGetAllPropertyItems GdipGetImageBounds
            GdipGetImageDimension GdipGetImageFlags GdipGetImageHeight GdipGetImageHorizontalResolution
            GdipGetImageItemData GdipGetImagePixelFormat GdipGetImageRawFormat GdipGetImageThumbnail GdipGetImageType
            GdipGetImageVerticalResolution GdipGetImageWidth GdipGetPropertyCount GdipGetPropertyIdList
            GdipGetPropertyItem GdipGetPropertyItemSize GdipGetPropertySize GdipImageForceValidation
            GdipImageGetFrameCount GdipImageGetFrameDimensionsCount GdipImageGetFrameDimensionsList
            GdipImageRotateFlip GdipImageSelectActiveFrame GdipRemovePropertyItem GdipSetPropertyItem
        """,
        "gdiplus_bitmap_interop_palette_histogram_and_effect_surface_executes": """
            GdipBitmapApplyEffect GdipBitmapConvertFormat GdipBitmapCreateApplyEffect GdipBitmapGetHistogram
            GdipBitmapGetHistogramSize GdipCloneImage GdipCreateBitmapFromDirectDrawSurface
            GdipCreateBitmapFromGdiDib GdipCreateBitmapFromHBITMAP GdipCreateBitmapFromHICON
            GdipCreateBitmapFromResource GdipCreateBitmapFromScan0 GdipCreateCachedBitmap GdipCreateEffect
            GdipCreateHBITMAPFromBitmap GdipCreateHICONFromBitmap GdipDeleteCachedBitmap GdipDeleteEffect
            GdipDrawCachedBitmap GdipGetEffectParameterSize GdipGetEffectParameters GdipGetImagePalette
            GdipGetImagePaletteSize GdipInitializePalette GdipSetEffectParameters GdipSetImagePalette
        """,
        "gdiplus_image_attributes_surface_executes": """
            GdipCloneImageAttributes GdipCreateImageAttributes GdipDisposeImageAttributes
            GdipGetImageAttributesAdjustedPalette GdipResetImageAttributes GdipSetImageAttributesCachedBackground
            GdipSetImageAttributesColorKeys GdipSetImageAttributesColorMatrix GdipSetImageAttributesGamma
            GdipSetImageAttributesNoOp GdipSetImageAttributesOutputChannel
            GdipSetImageAttributesOutputChannelColorProfile GdipSetImageAttributesRemapTable
            GdipSetImageAttributesThreshold GdipSetImageAttributesToIdentity GdipSetImageAttributesWrapMode
        """,
        "gdiplus_image_file_stream_codec_and_abort_surface_executes": """
            GdipCreateBitmapFromFile GdipCreateBitmapFromFileICM GdipCreateBitmapFromStream
            GdipCreateBitmapFromStreamICM GdipCreateStreamOnFile GdipDrawImage GdipGetEncoderParameterList
            GdipGetEncoderParameterListSize GdipGetImageDecoders GdipGetImageDecodersSize GdipGetImageEncoders
            GdipGetImageEncodersSize GdipGraphicsSetAbort GdipImageForceValidation GdipImageSetAbort
            GdipLoadImageFromFile GdipLoadImageFromFileICM GdipLoadImageFromStream GdipLoadImageFromStreamICM
            GdipSaveAdd GdipSaveAddImage GdipSaveImageToFile GdipSaveImageToStream GdiplusAbort_Abort
        """,
        "gdiplus_coordinate_transform_surface_executes": """
            GdipTransformPoints GdipTransformPointsI
        """,
    },
    "tests/windows_gdiplus_metafile_api.rs": {
        "gdiplus_metafile_recording_surface_executes": """
            GdipCreateMetafileFromFile GdipCreateMetafileFromStream GdipDisposeImage
            GdipGetMetafileDownLevelRasterizationLimit GdipGetMetafileHeaderFromFile
            GdipGetMetafileHeaderFromMetafile GdipGetMetafileHeaderFromStream GdipRecordMetafile
            GdipRecordMetafileFileName GdipRecordMetafileFileNameI GdipRecordMetafileI GdipRecordMetafileStream
            GdipRecordMetafileStreamI GdipSetMetafileDownLevelRasterizationLimit
        """,
        "gdiplus_metafile_handles_conversion_and_wmf_surface_executes": """
            GdipConvertToEmfPlus GdipConvertToEmfPlusToFile GdipConvertToEmfPlusToStream GdipCreateMetafileFromEmf
            GdipCreateMetafileFromWmf GdipCreateMetafileFromWmfFile GdipDisposeImage GdipEmfToWmfBits
            GdipGetHemfFromMetafile GdipGetMetafileHeaderFromEmf GdipGetMetafileHeaderFromWmf GdipRecordMetafile
        """,
        "gdiplus_metafile_enumeration_surface_executes": """
            GdipDisposeImage GdipEnumerateMetafileDestPoint GdipEnumerateMetafileDestPointI
            GdipEnumerateMetafileDestPoints GdipEnumerateMetafileDestPointsI GdipEnumerateMetafileDestRect
            GdipEnumerateMetafileDestRectI GdipEnumerateMetafileSrcRectDestPoint
            GdipEnumerateMetafileSrcRectDestPointI GdipEnumerateMetafileSrcRectDestPoints
            GdipEnumerateMetafileSrcRectDestPointsI GdipEnumerateMetafileSrcRectDestRect
            GdipEnumerateMetafileSrcRectDestRectI GdipPlayMetafileRecord GdipRecordMetafile
        """,
    },
    "tests/windows_gdiplus_runtime_api.rs": {
        "gdiplus_runtime_memory_and_notification_surface_executes": """
            GdipAlloc GdipFree GdiplusNotificationHook GdiplusNotificationUnhook GdiplusShutdown GdiplusStartup
        """,
    },
    "tests/windows_gdiplus_stream_api.rs": {
        "gdiplus_custom_stream_and_image_bytes_contract_executes": """
            GdipCreateBitmapFromStream GdipDisposeImage GdipLoadImageFromStream IImageBytes_CountBytes
            IImageBytes_LockBytes IImageBytes_UnlockBytes
        """,
    },
    "tests/windows_gdiplus_text_api.rs": {
        "gdiplus_font_family_and_collection_surface_executes": """
            GdipCloneFont GdipCloneFontFamily GdipCreateFont GdipCreateFontFamilyFromName GdipCreateFontFromDC
            GdipCreateFontFromLogfontA GdipCreateFontFromLogfontW GdipCreateStringFormat GdipDeleteFont
            GdipDeleteFontFamily GdipDeletePrivateFontCollection GdipGetCellAscent GdipGetCellDescent GdipGetEmHeight
            GdipGetFamily GdipGetFamilyName GdipGetFontCollectionFamilyCount GdipGetFontCollectionFamilyList
            GdipGetFontHeight GdipGetFontHeightGivenDPI GdipGetFontSize GdipGetFontStyle GdipGetFontUnit
            GdipGetGenericFontFamilyMonospace GdipGetGenericFontFamilySansSerif GdipGetGenericFontFamilySerif
            GdipGetLineSpacing GdipGetLogFontA GdipGetLogFontW GdipIsStyleAvailable GdipNewInstalledFontCollection
            GdipNewPrivateFontCollection GdipPrivateAddFontFile GdipPrivateAddMemoryFont
        """,
        "gdiplus_string_format_and_measurement_surface_executes": """
            GdipCloneStringFormat GdipCreateRegion GdipDeleteRegion GdipDeleteStringFormat GdipGetStringFormatAlign
            GdipGetStringFormatDigitSubstitution GdipGetStringFormatFlags GdipGetStringFormatHotkeyPrefix
            GdipGetStringFormatLineAlign GdipGetStringFormatMeasurableCharacterRangeCount
            GdipGetStringFormatTabStopCount GdipGetStringFormatTabStops GdipGetStringFormatTrimming
            GdipMeasureCharacterRanges GdipMeasureDriverString GdipMeasureString GdipSetStringFormatAlign
            GdipSetStringFormatDigitSubstitution GdipSetStringFormatFlags GdipSetStringFormatHotkeyPrefix
            GdipSetStringFormatLineAlign GdipSetStringFormatMeasurableCharacterRanges GdipSetStringFormatTabStops
            GdipSetStringFormatTrimming GdipStringFormatGetGenericDefault GdipStringFormatGetGenericTypographic
        """,
    },
    "tests/windows_opengl_arrays_api.rs": {
        "opengl_client_arrays_interleaved_arrays_and_element_drawing_execute": """
            glArrayElement glColorPointer glDisableClientState glDrawArrays glDrawElements glEdgeFlagPointer
            glEnableClientState glFlush glGetPointerv glIndexPointer glInterleavedArrays glNormalPointer
            glTexCoordPointer glVertexPointer
        """,
    },

    "tests/windows_opengl_context_api.rs": {
        "opengl_pixel_formats_wgl_contexts_layers_and_font_display_lists_execute": """
            ChoosePixelFormat DescribePixelFormat GetEnhMetaFilePixelFormat GetPixelFormat SetPixelFormat
            SwapBuffers wglCopyContext wglCreateContext wglCreateLayerContext wglDeleteContext
            wglDescribeLayerPlane wglGetCurrentContext wglGetCurrentDC wglGetLayerPaletteEntries
            wglGetProcAddress wglMakeCurrent wglRealizeLayerPalette wglSetLayerPaletteEntries wglShareLists
            wglSwapLayerBuffers wglUseFontBitmapsA wglUseFontBitmapsW wglUseFontOutlinesA wglUseFontOutlinesW
        """,
    },

    "tests/windows_opengl_glu_api.rs": {
        "glu_strings_matrices_projection_image_scaling_and_mipmaps_execute": """
            glLoadIdentity glMatrixMode gluBuild1DMipmaps gluBuild2DMipmaps gluErrorString
            gluErrorUnicodeStringEXT gluGetString gluLookAt gluOrtho2D gluPerspective gluPickMatrix gluProject
            gluScaleImage gluUnProject
        """,
        "glu_quadric_configuration_drawing_callback_and_delete_execute": """
            gluCylinder gluDeleteQuadric gluDisk gluNewQuadric gluPartialDisk gluQuadricCallback
            gluQuadricDrawStyle gluQuadricNormals gluQuadricOrientation gluQuadricTexture gluSphere
        """,
        "glu_tessellation_properties_callbacks_contours_and_delete_execute": """
            gluBeginPolygon gluDeleteTess gluEndPolygon gluGetTessProperty gluNewTess gluNextContour
            gluTessBeginContour gluTessBeginPolygon gluTessCallback gluTessEndContour gluTessEndPolygon
            gluTessNormal gluTessProperty gluTessVertex
        """,
        "glu_nurbs_curves_surfaces_trims_properties_callbacks_and_delete_execute": """
            glFlush gluBeginCurve gluBeginSurface gluBeginTrim gluDeleteNurbsRenderer gluEndCurve gluEndSurface
            gluEndTrim gluGetNurbsProperty gluLoadSamplingMatrices gluNewNurbsRenderer gluNurbsCallback
            gluNurbsCurve gluNurbsProperty gluNurbsSurface gluPwlCurve
        """,
    },

    "tests/windows_opengl_immediate_api.rs": {
        "opengl_immediate_mode_variants_edges_bitmaps_and_display_lists_execute": """
            glBegin glBitmap glCallList glCallLists glColor3b glColor3bv glColor3d glColor3dv glColor3f
            glColor3fv glColor3i glColor3iv glColor3s glColor3sv glColor3ub glColor3ubv glColor3ui glColor3uiv
            glColor3us glColor3usv glColor4b glColor4bv glColor4d glColor4dv glColor4f glColor4fv glColor4i
            glColor4iv glColor4s glColor4sv glColor4ub glColor4ubv glColor4ui glColor4uiv glColor4us
            glColor4usv glDeleteLists glEdgeFlag glEdgeFlagv glEnd glEndList glEvalCoord1d glEvalCoord1dv
            glEvalCoord1f glEvalCoord1fv glEvalCoord2d glEvalCoord2dv glEvalCoord2f glEvalCoord2fv glFlush
            glGenLists glIndexd glIndexdv glIndexf glIndexfv glIndexi glIndexiv glIndexs glIndexsv glIndexub
            glIndexubv glIsList glListBase glLoadIdentity glMatrixMode glNewList glNormal3b glNormal3bv
            glNormal3d glNormal3dv glNormal3f glNormal3fv glNormal3i glNormal3iv glNormal3s glNormal3sv glOrtho
            glRasterPos2d glRasterPos2dv glRasterPos2f glRasterPos2fv glRasterPos2i glRasterPos2iv
            glRasterPos2s glRasterPos2sv glRasterPos3d glRasterPos3dv glRasterPos3f glRasterPos3fv
            glRasterPos3i glRasterPos3iv glRasterPos3s glRasterPos3sv glRasterPos4d glRasterPos4dv
            glRasterPos4f glRasterPos4fv glRasterPos4i glRasterPos4iv glRasterPos4s glRasterPos4sv glRectd
            glRectdv glRectf glRectfv glRecti glRectiv glRects glRectsv glTexCoord1d glTexCoord1dv glTexCoord1f
            glTexCoord1fv glTexCoord1i glTexCoord1iv glTexCoord1s glTexCoord1sv glTexCoord2d glTexCoord2dv
            glTexCoord2f glTexCoord2fv glTexCoord2i glTexCoord2iv glTexCoord2s glTexCoord2sv glTexCoord3d
            glTexCoord3dv glTexCoord3f glTexCoord3fv glTexCoord3i glTexCoord3iv glTexCoord3s glTexCoord3sv
            glTexCoord4d glTexCoord4dv glTexCoord4f glTexCoord4fv glTexCoord4i glTexCoord4iv glTexCoord4s
            glTexCoord4sv glVertex2d glVertex2dv glVertex2f glVertex2fv glVertex2i glVertex2iv glVertex2s
            glVertex2sv glVertex3d glVertex3dv glVertex3f glVertex3fv glVertex3i glVertex3iv glVertex3s
            glVertex3sv glVertex4d glVertex4dv glVertex4f glVertex4fv glVertex4i glVertex4iv glVertex4s
            glVertex4sv
        """,
    },

    "tests/windows_opengl_pixels_texture_api.rs": {
        "opengl_pixel_transfer_draw_read_copy_and_texture_objects_execute": """
            glAreTexturesResident glBindTexture glCopyPixels glCopyTexImage1D glCopyTexImage2D
            glCopyTexSubImage1D glCopyTexSubImage2D glDeleteTextures glDrawPixels glFogf glFogfv glFogi glFogiv
            glGenTextures glGetPixelMapfv glGetPixelMapuiv glGetPixelMapusv glGetTexEnvfv glGetTexEnviv
            glGetTexGendv glGetTexGenfv glGetTexGeniv glGetTexImage glGetTexLevelParameterfv
            glGetTexLevelParameteriv glGetTexParameterfv glGetTexParameteriv glIsTexture glPixelMapfv
            glPixelMapuiv glPixelMapusv glPixelStoref glPixelStorei glPixelTransferf glPixelTransferi
            glPixelZoom glPrioritizeTextures glRasterPos2i glReadPixels glTexEnvf glTexEnvfv glTexEnvi
            glTexEnviv glTexGend glTexGendv glTexGenf glTexGenfv glTexGeni glTexGeniv glTexImage1D glTexImage2D
            glTexParameterf glTexParameterfv glTexParameteri glTexParameteriv glTexSubImage1D glTexSubImage2D
        """,
    },

    "tests/windows_opengl_state_api.rs": {
        "opengl_fixed_pipeline_state_lighting_stipple_and_queries_execute": """
            glAccum glAlphaFunc glBlendFunc glClear glClearAccum glClearColor glClearDepth glClearIndex
            glClearStencil glColorMask glColorMaterial glCullFace glDepthFunc glDepthMask glDepthRange
            glDisable glDrawBuffer glEnable glFrontFace glGetBooleanv glGetDoublev glGetError glGetFloatv
            glGetIntegerv glGetLightfv glGetLightiv glGetMaterialfv glGetMaterialiv glGetPolygonStipple
            glGetString glHint glIndexMask glIsEnabled glLightModelf glLightModelfv glLightModeli
            glLightModeliv glLightf glLightfv glLighti glLightiv glLineStipple glLineWidth glLogicOp
            glMaterialf glMaterialfv glMateriali glMaterialiv glPointSize glPolygonMode glPolygonOffset
            glPolygonStipple glReadBuffer glShadeModel glStencilFunc glStencilMask glStencilOp
        """,
    },

    "tests/windows_opengl_transform_api.rs": {
        "opengl_matrices_attributes_evaluators_selection_and_feedback_execute": """
            glBegin glClipPlane glEnable glEnd glEvalMesh1 glEvalMesh2 glEvalPoint1 glEvalPoint2
            glFeedbackBuffer glFinish glFrustum glGetClipPlane glGetMapdv glGetMapfv glGetMapiv glInitNames
            glLoadMatrixd glLoadMatrixf glLoadName glMap1d glMap1f glMap2d glMap2f glMapGrid1d glMapGrid1f
            glMapGrid2d glMapGrid2f glMatrixMode glMultMatrixd glMultMatrixf glPassThrough glPopAttrib
            glPopClientAttrib glPopMatrix glPopName glPushAttrib glPushClientAttrib glPushMatrix glPushName
            glRenderMode glRotated glRotatef glScaled glScalef glScissor glSelectBuffer glTranslated
            glTranslatef glVertex3f glViewport
        """,
    },

    "tests/windows_directmanipulation_api.rs": {
        "directmanipulation_manager_viewport_content_and_input_execute": """
            IDirectManipulationManager_Activate IDirectManipulationManager_Deactivate
            IDirectManipulationManager_RegisterHitTestTarget IDirectManipulationManager_ProcessInput
            IDirectManipulationManager_GetUpdateManager IDirectManipulationManager_CreateViewport
            IDirectManipulationViewport_Enable IDirectManipulationViewport_Disable
            IDirectManipulationViewport_SetContact IDirectManipulationViewport_ReleaseContact
            IDirectManipulationViewport_ReleaseAllContacts IDirectManipulationViewport_GetStatus
            IDirectManipulationViewport_GetTag IDirectManipulationViewport_SetTag
            IDirectManipulationViewport_GetViewportRect IDirectManipulationViewport_SetViewportRect
            IDirectManipulationViewport_ZoomToRect IDirectManipulationViewport_SetViewportTransform
            IDirectManipulationViewport_SyncDisplayTransform IDirectManipulationViewport_GetPrimaryContent
            IDirectManipulationViewport_SetViewportOptions IDirectManipulationViewport_AddConfiguration
            IDirectManipulationViewport_RemoveConfiguration IDirectManipulationViewport_ActivateConfiguration
            IDirectManipulationViewport_SetManualGesture IDirectManipulationViewport_SetChaining
            IDirectManipulationViewport_AddEventHandler IDirectManipulationViewport_RemoveEventHandler
            IDirectManipulationViewport_SetInputMode IDirectManipulationViewport_SetUpdateMode
            IDirectManipulationViewport_Stop IDirectManipulationViewport_Abandon
            IDirectManipulationContent_GetContentRect IDirectManipulationContent_SetContentRect
            IDirectManipulationContent_GetViewport IDirectManipulationContent_GetTag
            IDirectManipulationContent_SetTag IDirectManipulationContent_GetOutputTransform
            IDirectManipulationContent_GetContentTransform IDirectManipulationContent_SyncContentTransform
            IDirectManipulationPrimaryContent_SetSnapInterval IDirectManipulationPrimaryContent_SetSnapPoints
            IDirectManipulationPrimaryContent_SetSnapType IDirectManipulationPrimaryContent_SetSnapCoordinate
            IDirectManipulationPrimaryContent_SetZoomBoundaries IDirectManipulationPrimaryContent_SetHorizontalAlignment
            IDirectManipulationPrimaryContent_SetVerticalAlignment IDirectManipulationPrimaryContent_GetInertiaEndTransform
            IDirectManipulationPrimaryContent_GetCenterPoint
            IDirectManipulationViewportEventHandler_OnViewportStatusChanged
            IDirectManipulationViewportEventHandler_OnViewportUpdated
            IDirectManipulationViewportEventHandler_OnContentUpdated
            IDirectManipulationInteractionEventHandler_OnInteraction
            IDirectManipulationFrameInfoProvider_GetNextFrameInfo
            IDirectManipulationCompositor_AddContent IDirectManipulationCompositor_RemoveContent
            IDirectManipulationCompositor_SetUpdateManager IDirectManipulationCompositor_Flush
            IDirectManipulationUpdateManager_Update
        """,
        "directmanipulation_behaviors_deferrals_and_update_callbacks_execute": """
            IDirectManipulationManager_CreateContent
            IDirectManipulationManager2_CreateBehavior IDirectManipulationManager3_GetService
            IDirectManipulationViewport_AddContent IDirectManipulationViewport_RemoveContent
            IDirectManipulationViewport2_AddBehavior IDirectManipulationViewport2_RemoveBehavior
            IDirectManipulationViewport2_RemoveAllBehaviors
            IDirectManipulationUpdateManager_RegisterWaitHandleCallback
            IDirectManipulationUpdateManager_UnregisterWaitHandleCallback
            IDirectManipulationUpdateHandler_Update
            IDirectManipulationDeferContactService_DeferContact
            IDirectManipulationDeferContactService_CancelContact
            IDirectManipulationDeferContactService_CancelDeferral
            IDirectManipulationDragDropBehavior_SetConfiguration IDirectManipulationDragDropBehavior_GetStatus
            IDirectManipulationDragDropEventHandler_OnDragDropStatusChange
            IDirectManipulationAutoScrollBehavior_SetConfiguration
            IDirectManipulationCompositor2_AddContentWithCrossProcessChaining
        """,
    },

    "tests/windows_compositionswapchain_api.rs": {
        "presentation_factory_manager_surface_and_buffer_methods_execute": """
            CreatePresentationFactory
            IPresentationFactory_IsPresentationSupported IPresentationFactory_IsPresentationSupportedWithIndependentFlip
            IPresentationFactory_CreatePresentationManager
            IPresentationManager_AddBufferFromResource IPresentationManager_CreatePresentationSurface
            IPresentationManager_GetNextPresentId IPresentationManager_SetTargetTime
            IPresentationManager_SetPreferredPresentDuration IPresentationManager_ForceVSyncInterrupt
            IPresentationManager_GetPresentRetiringFence IPresentationManager_CancelPresentsFrom
            IPresentationManager_GetLostEvent IPresentationManager_GetPresentStatisticsAvailableEvent
            IPresentationManager_EnablePresentStatisticsKind
            IPresentationBuffer_GetAvailableEvent IPresentationBuffer_IsAvailable
            IPresentationContent_SetTag
            IPresentationSurface_SetBuffer IPresentationSurface_SetColorSpace IPresentationSurface_SetAlphaMode
            IPresentationSurface_SetSourceRect IPresentationSurface_SetTransform IPresentationSurface_RestrictToOutput
            IPresentationSurface_SetDisableReadback IPresentationSurface_SetLetterboxingMargins
            IPresentationSurface2_SetIsHdrContent
        """,
        "presentation_present_status_and_composition_frame_statistics_execute": """
            IPresentationManager_Present IPresentationManager_GetNextPresentStatistics
            IPresentStatistics_GetPresentId IPresentStatistics_GetKind
            IPresentStatusPresentStatistics_GetCompositionFrameId IPresentStatusPresentStatistics_GetPresentStatus
            ICompositionFramePresentStatistics_GetContentTag ICompositionFramePresentStatistics_GetCompositionFrameId
            ICompositionFramePresentStatistics_GetDisplayInstanceArray
            IIndependentFlipFramePresentStatistics_GetOutputAdapterLUID IIndependentFlipFramePresentStatistics_GetOutputVidPnSourceId
            IIndependentFlipFramePresentStatistics_GetContentTag IIndependentFlipFramePresentStatistics_GetDisplayedTime
            IIndependentFlipFramePresentStatistics_GetPresentDuration
        """,
    },

    "tests/windows_printing_invalid_api.rs": {
        "printing_spooler_invalid_handles_and_null_arguments_are_rejected": """
            AddFormA AddFormW AddJobA AddMonitorA
            AddMonitorW AddPortA AddPortW AddPrintDeviceObject
            AddPrintProcessorA AddPrintProcessorW AddPrintProvidorA AddPrintProvidorW
            AddPrinterA AddPrinterConnection2A AddPrinterConnection2W AddPrinterConnectionA
            AddPrinterConnectionW AddPrinterDriverA AddPrinterDriverExA AddPrinterDriverExW
            AddPrinterDriverW AddPrinterW AppendPrinterNotifyInfoData CallRouterFindFirstPrinterChangeNotification
            CloseSpoolFileHandle CommitSpoolData CommonPropertySheetUIA CommonPropertySheetUIW
            CorePrinterDriverInstalledA CorePrinterDriverInstalledW CreatePrintAsyncNotifyChannel DeleteFormA
            DeleteFormW DeleteMonitorA DeleteMonitorW DeletePortA
            DeletePortW DeletePrintProcessorA DeletePrintProcessorW DeletePrintProvidorA
            DeletePrintProvidorW DeletePrinter DeletePrinterConnectionA DeletePrinterConnectionW
            DeletePrinterDataA DeletePrinterDataExA DeletePrinterDataExW DeletePrinterDataW
            DeletePrinterDriverA DeletePrinterDriverExA DeletePrinterDriverExW DeletePrinterDriverPackageA
            DeletePrinterDriverPackageW DeletePrinterDriverW DeletePrinterKeyA DeletePrinterKeyW
            ExtDeviceMode FindClosePrinterChangeNotification FindFirstPrinterChangeNotification FindNextPrinterChangeNotification
            FreePrinterNotifyInfo GdiDeleteSpoolFileHandle GdiEndDocEMF GdiEndPageEMF
            GdiGetDC GdiGetDevmodeForPage GdiGetPageCount GdiGetPageHandle
            GdiGetSpoolFileHandle GdiPlayPageEMF GdiResetDCEMF GdiStartDocEMF
            GdiStartPageEMF GenerateCopyFilePaths GetCPSUIUserData GetCorePrinterDriversA
            GetCorePrinterDriversW GetPrinterDataA GetPrinterDataExA GetPrinterDataExW
            GetPrinterDataW GetPrinterDriverPackagePathA GetPrinterDriverPackagePathW GetSpoolFileHandle
            ImpersonatePrinterClient InstallPrinterDriverFromPackageA InstallPrinterDriverFromPackageW PartialReplyPrinterChangeNotification
            PlayGdiScriptOnPrinterIC PrinterProperties ProvidorFindClosePrinterChangeNotification ProvidorFindFirstPrinterChangeNotification
            ReadPrinter RegisterForPrintAsyncNotifications RemovePrintDeviceObject ReplyPrinterChangeNotification
            ReplyPrinterChangeNotificationEx ReportJobProcessingProgress ResetPrinterA ResetPrinterW
            RevertToPrinterSelf RouterAllocBidiResponseContainer RouterAllocPrinterNotifyInfo RouterFreePrinterNotifyInfo
            SetCPSUIUserData SetFormA
            SetFormW SetJobA SetPortA SetPortW
            SetPrinterA SetPrinterDataA SetPrinterDataExA SetPrinterDataExW
            SetPrinterDataW SetPrinterW SplIsSessionZero SpoolerCopyFileEvent
            SpoolerFindClosePrinterChangeNotification SpoolerFindFirstPrinterChangeNotification SpoolerFindNextPrinterChangeNotification SpoolerFreePrinterNotifyInfo
            SpoolerRefreshPrinterChangeNotification UnRegisterForPrintAsyncNotifications UpdatePrintDeviceObject UploadPrinterDriverPackageA
            UploadPrinterDriverPackageW WaitForPrinterChange XcvDataW
        """,
    },

    "tests/windows_printing_spooler_query_api.rs": {
        "printing_spooler_open_close_and_printer_info_queries": """
            OpenPrinterA OpenPrinterW OpenPrinter2A OpenPrinter2W
            ClosePrinter GetPrinterA GetPrinterW
        """,
        "printing_spooler_enumerates_spooler_configuration_read_only": """
            EnumPrintersA EnumPrintersW EnumMonitorsA EnumMonitorsW
            EnumPortsA EnumPortsW EnumPrintProcessorsA EnumPrintProcessorsW
            EnumPrintProcessorDatatypesA EnumPrintProcessorDatatypesW EnumPrinterDriversA EnumPrinterDriversW
            GetPrinterDriverDirectoryA GetPrinterDriverDirectoryW GetPrintProcessorDirectoryA GetPrintProcessorDirectoryW
        """,
        "printing_spooler_printer_specific_queries_are_read_only": """
            EnumFormsA EnumFormsW GetFormA GetFormW
            GetPrinterDriverA GetPrinterDriverW GetPrinterDriver2A GetPrinterDriver2W
            EnumPrinterDataA EnumPrinterDataW EnumPrinterDataExA EnumPrinterDataExW
            EnumPrinterKeyA EnumPrinterKeyW
        """,
        "printing_spooler_devmode_and_miscellaneous_queries": """
            DocumentPropertiesA DocumentPropertiesW AdvancedDocumentPropertiesA AdvancedDocumentPropertiesW
            IsValidDevmodeA IsValidDevmodeW DevQueryPrint DevQueryPrintEx
            GetJobAttributes GetJobAttributesEx GetPrintExecutionData GetDefaultPrinterA
            GetDefaultPrinterW SetDefaultPrinterA SetDefaultPrinterW CreatePrinterIC
            DeletePrinterIC
        """,
    },

    "tests/windows_printing_job_api.rs": {
        "printing_raw_job_lifecycle_writes_only_to_nul_port": """
            StartDocPrinterW StartPagePrinter WritePrinter FlushPrinter
            EndPagePrinter EndDocPrinter GetJobW EnumJobsW
            SetJobW
        """,
        "printing_raw_job_ansi_variant_and_abort": """
            StartDocPrinterA AbortPrinter GetJobA EnumJobsA
        """,
        "printing_job_named_properties_are_exercised_on_transient_job": """
            GetJobNamedPropertyValue SetJobNamedProperty DeleteJobNamedProperty EnumJobNamedProperties
            FreePrintNamedPropertyArray FreePrintPropertyValue
        """,
        "printing_add_job_and_schedule_job_write_only_to_nul_port": """
            AddJobW ScheduleJob
        """,
    },

    "tests/windows_printing_misc_api.rs": {
        "printing_ui_entry_points_reject_null_arguments_without_displaying_ui": """
            ConfigurePortA ConfigurePortW GetPrintOutputInfo PrinterMessageBoxA
            PrinterMessageBoxW SplPromptUIInUsersSession
        """,
        "printing_router_only_entry_points_reject_user_mode_null_inputs": """
            RouterFreeBidiResponseContainer RouterCreatePrintAsyncNotificationChannel RouterGetPrintClassObject RouterUnregisterForPrintAsyncNotifications
        """,
        "printing_connect_to_printer_dialog_runs_on_hidden_desktop": """
            ConnectToPrinterDlg
        """,
        "printing_router_bidi_memory_functions_run_in_child_processes": """
            RouterAllocBidiMem RouterFreeBidiMem
        """,
    },

    "tests/windows_printing_com_contracts_api.rs": {
        "printing_com_contract_vtables_dispatch_all_methods": """
            IAsyncGetSendNotificationCookie_FinishAsyncCallWithData IAsyncGetSrvReferralCookie_CancelAsyncCall IAsyncGetSrvReferralCookie_FinishAsyncCall IAsyncGetSrvReferralCookie_FinishAsyncCallWithData
            IBidiAsyncNotifyChannel_AsyncCloseChannel IBidiAsyncNotifyChannel_AsyncGetNotificationSendResponse IBidiAsyncNotifyChannel_CreateNotificationChannel IBidiAsyncNotifyChannel_GetChannelNotificationType
            IBidiAsyncNotifyChannel_GetPrintName IBidiRequest_GetEnumCount IBidiRequest_GetOutputData IBidiRequest_GetResult
            IBidiRequest_SetInputData IBidiRequest_SetSchema IBidiRequestContainer_AddRequest IBidiRequestContainer_GetEnumObject
            IBidiRequestContainer_GetRequestCount IBidiSpl_BindDevice IBidiSpl_MultiSendRecv IBidiSpl_SendRecv
            IBidiSpl_UnbindDevice IBidiSpl2_BindDevice IBidiSpl2_SendRecvXMLStream IBidiSpl2_SendRecvXMLString
            IBidiSpl2_UnbindDevice IFixedDocument_GetPrintTicket IFixedDocument_GetUri IFixedDocument_SetPrintTicket
            IFixedDocumentSequence_GetPrintTicket IFixedDocumentSequence_GetUri IFixedDocumentSequence_SetPrintTicket IFixedPage_DeleteResource
            IFixedPage_GetPagePart IFixedPage_GetPrintTicket IFixedPage_GetWriteStream IFixedPage_GetXpsPartIterator
            IFixedPage_SetPagePart IFixedPage_SetPrintTicket IImgCreateErrorInfo_AttachToErrorInfo IImgErrorInfo_DetachErrorInfo
            IImgErrorInfo_GetDeveloperDescription IImgErrorInfo_GetExceptionId IImgErrorInfo_GetUserErrorId IImgErrorInfo_GetUserFallback
            IImgErrorInfo_GetUserParameter IImgErrorInfo_GetUserParameterCount IInterFilterCommunicator_RequestReader IInterFilterCommunicator_RequestWriter
            IPartBase_GetPartCompression IPartBase_GetStream IPartBase_GetUri IPartBase_SetPartCompression
            IPartDiscardControl_GetDiscardProperties IPartFont_GetFontProperties IPartFont_SetFontContent IPartFont_SetFontOptions
            IPartFont2_GetFontRestriction IPartImage_GetImageProperties IPartImage_SetImageContent IPartThumbnail_GetThumbnailProperties
            IPartThumbnail_SetThumbnailContent IPrintAsyncCookie_CancelAsyncCall IPrintAsyncCookie_FinishAsyncCall IPrintAsyncNewChannelCookie_FinishAsyncCallWithData
            IPrintAsyncNotify_CreatePrintAsyncNotifyChannel IPrintAsyncNotify_CreatePrintAsyncNotifyRegistration IPrintAsyncNotifyCallback_ChannelClosed IPrintAsyncNotifyCallback_OnEventNotify
            IPrintAsyncNotifyChannel_CloseChannel IPrintAsyncNotifyChannel_SendNotification IPrintAsyncNotifyDataObject_AcquireData IPrintAsyncNotifyDataObject_ReleaseData
            IPrintAsyncNotifyRegistration_RegisterForNotifications IPrintAsyncNotifyRegistration_UnregisterForNotifications IPrintAsyncNotifyServerReferral_AsyncGetServerReferral IPrintAsyncNotifyServerReferral_GetServerReferral
            IPrintAsyncNotifyServerReferral_SetServerReferral IPrintBidiAsyncNotifyRegistration_AsyncGetNewChannel IPrintClassObjectFactory_GetPrintClassObject IPrintCoreHelper_CreateInstanceOfMSXMLObject
            IPrintCoreHelper_EnumConstrainedOptions IPrintCoreHelper_EnumFeatures IPrintCoreHelper_EnumOptions IPrintCoreHelper_GetFontSubstitution
            IPrintCoreHelper_GetOption IPrintCoreHelper_SetFontSubstitution IPrintCoreHelper_SetOptions IPrintCoreHelper_WhyConstrained
            IPrintCoreHelperPS_GetFeatureAttribute IPrintCoreHelperPS_GetGlobalAttribute IPrintCoreHelperPS_GetOptionAttribute IPrintCoreHelperUni_CreateDefaultGDLSnapshot
            IPrintCoreHelperUni_CreateGDLSnapshot IPrintCoreHelperUni2_GetNamedCommand IPrintCoreUI2_EnumConstrainedOptions IPrintCoreUI2_EnumFeatures
            IPrintCoreUI2_EnumOptions IPrintCoreUI2_GetFeatureAttribute IPrintCoreUI2_GetGlobalAttribute IPrintCoreUI2_GetOptionAttribute
            IPrintCoreUI2_GetOptions IPrintCoreUI2_QuerySimulationSupport IPrintCoreUI2_SetOptions IPrintCoreUI2_WhyConstrained
            IPrintJob_RequestCancel IPrintJob_get_Id IPrintJob_get_Name IPrintJob_get_PrintedPages
            IPrintJob_get_Status IPrintJob_get_SubmissionTime IPrintJob_get_TotalPages IPrintJobCollection_GetAt
            IPrintJobCollection_get_Count IPrintJobCollection_get__NewEnum IPrintOemCommon_DevMode IPrintOemCommon_GetInfo
            IPrintOemDriverUI_DrvGetDriverSetting IPrintOemDriverUI_DrvUpdateUISetting IPrintOemDriverUI_DrvUpgradeRegistrySetting IPrintOemUI_CommonUIProp
            IPrintOemUI_DevQueryPrintEx IPrintOemUI_DeviceCapabilitiesA IPrintOemUI_DevicePropertySheets IPrintOemUI_DocumentPropertySheets
            IPrintOemUI_DriverEvent IPrintOemUI_FontInstallerDlgProc IPrintOemUI_PrinterEvent IPrintOemUI_PublishDriverInterface
            IPrintOemUI_QueryColorProfile IPrintOemUI_UpdateExternalFonts IPrintOemUI_UpgradePrinter IPrintOemUI2_DocumentEvent
            IPrintOemUI2_HideStandardUI IPrintOemUI2_QueryJobAttributes IPrintOemUIMXDC_AdjustDPI IPrintOemUIMXDC_AdjustImageCompression
            IPrintOemUIMXDC_AdjustImageableArea IPrintPipelineFilter_InitializeFilter IPrintPipelineFilter_ShutdownOperation IPrintPipelineFilter_StartOperation
            IPrintPipelineManagerControl_FilterFinished IPrintPipelineManagerControl_RequestShutdown IPrintPipelineProgressReport_ReportProgress IPrintPipelinePropertyBag_AddProperty
            IPrintPipelinePropertyBag_DeleteProperty IPrintPipelinePropertyBag_GetProperty IPrintPreviewDxgiPackageTarget_DrawPage IPrintPreviewDxgiPackageTarget_InvalidatePreview
            IPrintPreviewDxgiPackageTarget_SetJobPageCount IPrintReadStream_ReadBytes IPrintReadStream_Seek IPrintReadStreamFactory_GetStream
            IPrintSchemaAsyncOperation_Cancel IPrintSchemaAsyncOperation_Start IPrintSchemaAsyncOperationEvent_Completed IPrintSchemaCapabilities_GetFeature
            IPrintSchemaCapabilities_GetFeatureByKeyName IPrintSchemaCapabilities_GetOptions IPrintSchemaCapabilities_GetSelectedOptionInPrintTicket IPrintSchemaCapabilities_get_JobCopiesAllDocumentsMaxValue
            IPrintSchemaCapabilities_get_JobCopiesAllDocumentsMinValue IPrintSchemaCapabilities_get_PageImageableSize IPrintSchemaCapabilities2_GetParameterDefinition IPrintSchemaDisplayableElement_get_DisplayName
            IPrintSchemaElement_get_Name IPrintSchemaElement_get_NamespaceUri IPrintSchemaElement_get_XmlNode IPrintSchemaFeature_GetOption
            IPrintSchemaFeature_get_DisplayUI IPrintSchemaFeature_get_SelectedOption IPrintSchemaFeature_get_SelectionType IPrintSchemaFeature_put_SelectedOption
            IPrintSchemaNUpOption_get_PagesPerSheet IPrintSchemaOption_GetPropertyValue IPrintSchemaOption_get_Constrained IPrintSchemaOption_get_Selected
            IPrintSchemaOptionCollection_GetAt IPrintSchemaOptionCollection_get_Count IPrintSchemaOptionCollection_get__NewEnum IPrintSchemaPageImageableSize_get_ExtentHeightInMicrons
            IPrintSchemaPageImageableSize_get_ExtentWidthInMicrons IPrintSchemaPageImageableSize_get_ImageableSizeHeightInMicrons IPrintSchemaPageImageableSize_get_ImageableSizeWidthInMicrons IPrintSchemaPageImageableSize_get_OriginHeightInMicrons
            IPrintSchemaPageImageableSize_get_OriginWidthInMicrons IPrintSchemaPageMediaSizeOption_get_HeightInMicrons IPrintSchemaPageMediaSizeOption_get_WidthInMicrons IPrintSchemaParameterDefinition_get_DataType
            IPrintSchemaParameterDefinition_get_RangeMax IPrintSchemaParameterDefinition_get_RangeMin IPrintSchemaParameterDefinition_get_UnitType IPrintSchemaParameterDefinition_get_UserInputRequired
            IPrintSchemaParameterInitializer_get_Value IPrintSchemaParameterInitializer_put_Value IPrintSchemaTicket_CommitAsync IPrintSchemaTicket_GetCapabilities
            IPrintSchemaTicket_GetFeature IPrintSchemaTicket_GetFeatureByKeyName IPrintSchemaTicket_NotifyXmlChanged IPrintSchemaTicket_ValidateAsync
            IPrintSchemaTicket_get_JobCopiesAllDocuments IPrintSchemaTicket_put_JobCopiesAllDocuments IPrintSchemaTicket2_GetParameterInitializer IPrintTicketProvider_BindPrinter
            IPrintTicketProvider_ConvertDevModeToPrintTicket IPrintTicketProvider_ConvertPrintTicketToDevMode IPrintTicketProvider_GetPrintCapabilities IPrintTicketProvider_GetSupportedVersions
            IPrintTicketProvider_QueryDeviceNamespace IPrintTicketProvider_ValidatePrintTicket IPrintTicketProvider2_GetPrintDeviceCapabilities IPrintTicketProvider2_GetPrintDeviceResources
            IPrintUnidiAsyncNotifyRegistration_AsyncGetNotification IPrintWriteStream_Close IPrintWriteStream_WriteBytes IPrintWriteStreamFlush_FlushData
            IPrinterBidiSetRequestCallback_Completed IPrinterExtensionAsyncOperation_Cancel IPrinterExtensionContext_get_DriverProperties IPrinterExtensionContext_get_PrintSchemaTicket
            IPrinterExtensionContext_get_PrinterQueue IPrinterExtensionContext_get_UserProperties IPrinterExtensionContextCollection_GetAt IPrinterExtensionContextCollection_get_Count
            IPrinterExtensionContextCollection_get__NewEnum IPrinterExtensionEvent_OnDriverEvent IPrinterExtensionEvent_OnPrinterQueuesEnumerated IPrinterExtensionEventArgs_get_BidiNotification
            IPrinterExtensionEventArgs_get_DetailedReasonId IPrinterExtensionEventArgs_get_ReasonId IPrinterExtensionEventArgs_get_Request IPrinterExtensionEventArgs_get_SourceApplication
            IPrinterExtensionEventArgs_get_WindowModal IPrinterExtensionEventArgs_get_WindowParent IPrinterExtensionManager_DisableEvents IPrinterExtensionManager_EnableEvents
            IPrinterExtensionRequest_Cancel IPrinterExtensionRequest_Complete IPrinterPropertyBag_GetBool IPrinterPropertyBag_GetBytes
            IPrinterPropertyBag_GetInt32 IPrinterPropertyBag_GetReadStream IPrinterPropertyBag_GetString IPrinterPropertyBag_GetWriteStream
            IPrinterPropertyBag_SetBool IPrinterPropertyBag_SetBytes IPrinterPropertyBag_SetInt32 IPrinterPropertyBag_SetString
            IPrinterQueue_GetProperties IPrinterQueue_SendBidiQuery IPrinterQueue_get_Handle IPrinterQueue_get_Name
            IPrinterQueue2_GetPrinterQueueView IPrinterQueue2_SendBidiSetRequestAsync IPrinterQueueEvent_OnBidiResponseReceived IPrinterQueueView_SetViewRange
            IPrinterQueueViewEvent_OnChanged IPrinterScriptContext_get_DriverProperties IPrinterScriptContext_get_QueueProperties IPrinterScriptContext_get_UserProperties
            IPrinterScriptablePropertyBag_GetBool IPrinterScriptablePropertyBag_GetBytes IPrinterScriptablePropertyBag_GetInt32 IPrinterScriptablePropertyBag_GetReadStream
            IPrinterScriptablePropertyBag_GetString IPrinterScriptablePropertyBag_GetWriteStream IPrinterScriptablePropertyBag_SetBool IPrinterScriptablePropertyBag_SetBytes
            IPrinterScriptablePropertyBag_SetInt32 IPrinterScriptablePropertyBag_SetString IPrinterScriptablePropertyBag2_GetReadStreamAsXML IPrinterScriptableSequentialStream_Read
            IPrinterScriptableSequentialStream_Write IPrinterScriptableStream_Commit IPrinterScriptableStream_Seek IPrinterScriptableStream_SetSize
            IXpsDocument_GetThumbnail IXpsDocument_SetThumbnail IXpsDocumentConsumer_CloseSender IXpsDocumentConsumer_GetNewEmptyPart
            IXpsDocumentConsumer_SendFixedDocument IXpsDocumentConsumer_SendFixedDocumentSequence IXpsDocumentConsumer_SendFixedPage IXpsDocumentConsumer_SendXpsDocument
            IXpsDocumentConsumer_SendXpsUnknown IXpsDocumentProvider_GetXpsPart IXpsPartIterator_Current IXpsPartIterator_IsDone
            IXpsPartIterator_Next IXpsPartIterator_Reset IXpsRasterizationFactory_CreateRasterizer IXpsRasterizationFactory1_CreateRasterizer
            IXpsRasterizationFactory2_CreateRasterizer IXpsRasterizer_RasterizeRect IXpsRasterizer_SetMinimalLineWidth IXpsRasterizerNotificationCallback_Continue
        """,
    },

    "tests/windows_xps_print_job_api.rs": {
        "xps_print_job_entry_points_reject_an_empty_printer_name": """
            StartXpsPrintJob StartXpsPrintJob1
        """,
        "xps_printing_contract_vtables_dispatch_all_methods": """
            IPrintDocumentPackageStatusEvent_PackageStatusUpdated IPrintDocumentPackageTarget_Cancel
            IPrintDocumentPackageTarget_GetPackageTarget IPrintDocumentPackageTarget_GetPackageTargetTypes
            IPrintDocumentPackageTarget2_GetIsTargetIppPrinter IPrintDocumentPackageTarget2_GetTargetIppPrintDevice
            IPrintDocumentPackageTargetFactory_CreateDocumentPackageTargetForPrintJob
            IXpsPrintJob_Cancel IXpsPrintJob_GetJobStatus IXpsPrintJobStream_Close
        """,
    },

    "tests/windows_xps_printing_api.rs": {
        "xps_printing_document_lifecycle_and_capabilities_execute": """
            AbortDoc DeviceCapabilitiesA DeviceCapabilitiesW EndDoc EndPage Escape ExtEscape
            SetAbortProc StartDocA StartDocW StartPage
        """,
        "xps_print_window_draws_a_desktop_window_into_a_memory_bitmap": """
            PrintWindow
        """,
    },

    "tests/windows_xps_com_contracts_api.rs": {
        "xps_com_contract_vtables_dispatch_all_methods": """
            IXpsDocumentPackageTarget_GetXpsOMPackageWriter IXpsDocumentPackageTarget_GetXpsOMFactory IXpsDocumentPackageTarget_GetXpsType IXpsDocumentPackageTarget3D_GetXpsOMPackageWriter3D
            IXpsDocumentPackageTarget3D_GetXpsOMFactory IXpsOMBrush_GetOpacity IXpsOMBrush_SetOpacity IXpsOMCanvas_GetVisuals
            IXpsOMCanvas_GetUseAliasedEdgeMode IXpsOMCanvas_SetUseAliasedEdgeMode IXpsOMCanvas_GetAccessibilityShortDescription IXpsOMCanvas_SetAccessibilityShortDescription
            IXpsOMCanvas_GetAccessibilityLongDescription IXpsOMCanvas_SetAccessibilityLongDescription IXpsOMCanvas_GetDictionary IXpsOMCanvas_GetDictionaryLocal
            IXpsOMCanvas_SetDictionaryLocal IXpsOMCanvas_GetDictionaryResource IXpsOMCanvas_SetDictionaryResource IXpsOMCanvas_Clone
            IXpsOMColorProfileResource_GetStream IXpsOMColorProfileResource_SetContent IXpsOMColorProfileResourceCollection_GetCount IXpsOMColorProfileResourceCollection_GetAt
            IXpsOMColorProfileResourceCollection_InsertAt IXpsOMColorProfileResourceCollection_RemoveAt IXpsOMColorProfileResourceCollection_SetAt IXpsOMColorProfileResourceCollection_Append
            IXpsOMColorProfileResourceCollection_GetByPartName IXpsOMCoreProperties_GetOwner IXpsOMCoreProperties_GetCategory IXpsOMCoreProperties_SetCategory
            IXpsOMCoreProperties_GetContentStatus IXpsOMCoreProperties_SetContentStatus IXpsOMCoreProperties_GetContentType IXpsOMCoreProperties_SetContentType
            IXpsOMCoreProperties_GetCreated IXpsOMCoreProperties_SetCreated IXpsOMCoreProperties_GetCreator IXpsOMCoreProperties_SetCreator
            IXpsOMCoreProperties_GetDescription IXpsOMCoreProperties_SetDescription IXpsOMCoreProperties_GetIdentifier IXpsOMCoreProperties_SetIdentifier
            IXpsOMCoreProperties_GetKeywords IXpsOMCoreProperties_SetKeywords IXpsOMCoreProperties_GetLanguage IXpsOMCoreProperties_SetLanguage
            IXpsOMCoreProperties_GetLastModifiedBy IXpsOMCoreProperties_SetLastModifiedBy IXpsOMCoreProperties_GetLastPrinted IXpsOMCoreProperties_SetLastPrinted
            IXpsOMCoreProperties_GetModified IXpsOMCoreProperties_SetModified IXpsOMCoreProperties_GetRevision IXpsOMCoreProperties_SetRevision
            IXpsOMCoreProperties_GetSubject IXpsOMCoreProperties_SetSubject IXpsOMCoreProperties_GetTitle IXpsOMCoreProperties_SetTitle
            IXpsOMCoreProperties_GetVersion IXpsOMCoreProperties_SetVersion IXpsOMCoreProperties_Clone IXpsOMDashCollection_GetCount
            IXpsOMDashCollection_GetAt IXpsOMDashCollection_InsertAt IXpsOMDashCollection_RemoveAt IXpsOMDashCollection_SetAt
            IXpsOMDashCollection_Append IXpsOMDictionary_GetOwner IXpsOMDictionary_GetCount IXpsOMDictionary_GetAt
            IXpsOMDictionary_GetByKey IXpsOMDictionary_GetIndex IXpsOMDictionary_Append IXpsOMDictionary_InsertAt
            IXpsOMDictionary_RemoveAt IXpsOMDictionary_SetAt IXpsOMDictionary_Clone IXpsOMDocument_GetOwner
            IXpsOMDocument_GetPageReferences IXpsOMDocument_GetPrintTicketResource IXpsOMDocument_SetPrintTicketResource IXpsOMDocument_GetDocumentStructureResource
            IXpsOMDocument_SetDocumentStructureResource IXpsOMDocument_GetSignatureBlockResources IXpsOMDocument_Clone IXpsOMDocumentCollection_GetCount
            IXpsOMDocumentCollection_GetAt IXpsOMDocumentCollection_InsertAt IXpsOMDocumentCollection_RemoveAt IXpsOMDocumentCollection_SetAt
            IXpsOMDocumentCollection_Append IXpsOMDocumentSequence_GetOwner IXpsOMDocumentSequence_GetDocuments IXpsOMDocumentSequence_GetPrintTicketResource
            IXpsOMDocumentSequence_SetPrintTicketResource IXpsOMDocumentStructureResource_GetOwner IXpsOMDocumentStructureResource_GetStream IXpsOMDocumentStructureResource_SetContent
            IXpsOMFontResource_GetStream IXpsOMFontResource_SetContent IXpsOMFontResource_GetEmbeddingOption IXpsOMFontResourceCollection_GetCount
            IXpsOMFontResourceCollection_GetAt IXpsOMFontResourceCollection_SetAt IXpsOMFontResourceCollection_InsertAt IXpsOMFontResourceCollection_Append
            IXpsOMFontResourceCollection_RemoveAt IXpsOMFontResourceCollection_GetByPartName IXpsOMGeometry_GetFigures IXpsOMGeometry_GetFillRule
            IXpsOMGeometry_SetFillRule IXpsOMGeometry_GetTransform IXpsOMGeometry_GetTransformLocal IXpsOMGeometry_SetTransformLocal
            IXpsOMGeometry_GetTransformLookup IXpsOMGeometry_SetTransformLookup IXpsOMGeometry_Clone IXpsOMGeometryFigure_GetOwner
            IXpsOMGeometryFigure_GetSegmentData IXpsOMGeometryFigure_GetSegmentTypes IXpsOMGeometryFigure_GetSegmentStrokes IXpsOMGeometryFigure_SetSegments
            IXpsOMGeometryFigure_GetStartPoint IXpsOMGeometryFigure_SetStartPoint IXpsOMGeometryFigure_GetIsClosed IXpsOMGeometryFigure_SetIsClosed
            IXpsOMGeometryFigure_GetIsFilled IXpsOMGeometryFigure_SetIsFilled IXpsOMGeometryFigure_GetSegmentCount IXpsOMGeometryFigure_GetSegmentDataCount
            IXpsOMGeometryFigure_GetSegmentStrokePattern IXpsOMGeometryFigure_Clone IXpsOMGeometryFigureCollection_GetCount IXpsOMGeometryFigureCollection_GetAt
            IXpsOMGeometryFigureCollection_InsertAt IXpsOMGeometryFigureCollection_RemoveAt IXpsOMGeometryFigureCollection_SetAt IXpsOMGeometryFigureCollection_Append
            IXpsOMGlyphs_GetUnicodeString IXpsOMGlyphs_GetGlyphIndexCount IXpsOMGlyphs_GetGlyphIndices IXpsOMGlyphs_GetGlyphMappingCount
            IXpsOMGlyphs_GetGlyphMappings IXpsOMGlyphs_GetProhibitedCaretStopCount IXpsOMGlyphs_GetProhibitedCaretStops IXpsOMGlyphs_GetBidiLevel
            IXpsOMGlyphs_GetIsSideways IXpsOMGlyphs_GetDeviceFontName IXpsOMGlyphs_GetStyleSimulations IXpsOMGlyphs_SetStyleSimulations
            IXpsOMGlyphs_GetOrigin IXpsOMGlyphs_SetOrigin IXpsOMGlyphs_GetFontRenderingEmSize IXpsOMGlyphs_SetFontRenderingEmSize
            IXpsOMGlyphs_GetFontResource IXpsOMGlyphs_SetFontResource IXpsOMGlyphs_GetFontFaceIndex IXpsOMGlyphs_SetFontFaceIndex
            IXpsOMGlyphs_GetFillBrush IXpsOMGlyphs_GetFillBrushLocal IXpsOMGlyphs_SetFillBrushLocal IXpsOMGlyphs_GetFillBrushLookup
            IXpsOMGlyphs_SetFillBrushLookup IXpsOMGlyphs_GetGlyphsEditor IXpsOMGlyphs_Clone IXpsOMGlyphsEditor_ApplyEdits
            IXpsOMGlyphsEditor_GetUnicodeString IXpsOMGlyphsEditor_SetUnicodeString IXpsOMGlyphsEditor_GetGlyphIndexCount IXpsOMGlyphsEditor_GetGlyphIndices
            IXpsOMGlyphsEditor_SetGlyphIndices IXpsOMGlyphsEditor_GetGlyphMappingCount IXpsOMGlyphsEditor_GetGlyphMappings IXpsOMGlyphsEditor_SetGlyphMappings
            IXpsOMGlyphsEditor_GetProhibitedCaretStopCount IXpsOMGlyphsEditor_GetProhibitedCaretStops IXpsOMGlyphsEditor_SetProhibitedCaretStops IXpsOMGlyphsEditor_GetBidiLevel
            IXpsOMGlyphsEditor_SetBidiLevel IXpsOMGlyphsEditor_GetIsSideways IXpsOMGlyphsEditor_SetIsSideways IXpsOMGlyphsEditor_GetDeviceFontName
            IXpsOMGlyphsEditor_SetDeviceFontName IXpsOMGradientBrush_GetGradientStops IXpsOMGradientBrush_GetTransform IXpsOMGradientBrush_GetTransformLocal
            IXpsOMGradientBrush_SetTransformLocal IXpsOMGradientBrush_GetTransformLookup IXpsOMGradientBrush_SetTransformLookup IXpsOMGradientBrush_GetSpreadMethod
            IXpsOMGradientBrush_SetSpreadMethod IXpsOMGradientBrush_GetColorInterpolationMode IXpsOMGradientBrush_SetColorInterpolationMode IXpsOMGradientStop_GetOwner
            IXpsOMGradientStop_GetOffset IXpsOMGradientStop_SetOffset IXpsOMGradientStop_GetColor IXpsOMGradientStop_SetColor
            IXpsOMGradientStop_Clone IXpsOMGradientStopCollection_GetCount IXpsOMGradientStopCollection_GetAt IXpsOMGradientStopCollection_InsertAt
            IXpsOMGradientStopCollection_RemoveAt IXpsOMGradientStopCollection_SetAt IXpsOMGradientStopCollection_Append IXpsOMImageBrush_GetImageResource
            IXpsOMImageBrush_SetImageResource IXpsOMImageBrush_GetColorProfileResource IXpsOMImageBrush_SetColorProfileResource IXpsOMImageBrush_Clone
            IXpsOMImageResource_GetStream IXpsOMImageResource_SetContent IXpsOMImageResource_GetImageType IXpsOMImageResourceCollection_GetCount
            IXpsOMImageResourceCollection_GetAt IXpsOMImageResourceCollection_InsertAt IXpsOMImageResourceCollection_RemoveAt IXpsOMImageResourceCollection_SetAt
            IXpsOMImageResourceCollection_Append IXpsOMImageResourceCollection_GetByPartName IXpsOMLinearGradientBrush_GetStartPoint IXpsOMLinearGradientBrush_SetStartPoint
            IXpsOMLinearGradientBrush_GetEndPoint IXpsOMLinearGradientBrush_SetEndPoint IXpsOMLinearGradientBrush_Clone IXpsOMMatrixTransform_GetMatrix
            IXpsOMMatrixTransform_SetMatrix IXpsOMMatrixTransform_Clone IXpsOMNameCollection_GetCount IXpsOMNameCollection_GetAt
            IXpsOMObjectFactory_CreatePackage IXpsOMObjectFactory_CreatePackageFromFile IXpsOMObjectFactory_CreatePackageFromStream IXpsOMObjectFactory_CreateStoryFragmentsResource
            IXpsOMObjectFactory_CreateDocumentStructureResource IXpsOMObjectFactory_CreateSignatureBlockResource IXpsOMObjectFactory_CreateRemoteDictionaryResource IXpsOMObjectFactory_CreateRemoteDictionaryResourceFromStream
            IXpsOMObjectFactory_CreatePartResources IXpsOMObjectFactory_CreateDocumentSequence IXpsOMObjectFactory_CreateDocument IXpsOMObjectFactory_CreatePageReference
            IXpsOMObjectFactory_CreatePage IXpsOMObjectFactory_CreatePageFromStream IXpsOMObjectFactory_CreateCanvas IXpsOMObjectFactory_CreateGlyphs
            IXpsOMObjectFactory_CreatePath IXpsOMObjectFactory_CreateGeometry IXpsOMObjectFactory_CreateGeometryFigure IXpsOMObjectFactory_CreateMatrixTransform
            IXpsOMObjectFactory_CreateSolidColorBrush IXpsOMObjectFactory_CreateColorProfileResource IXpsOMObjectFactory_CreateImageBrush IXpsOMObjectFactory_CreateVisualBrush
            IXpsOMObjectFactory_CreateImageResource IXpsOMObjectFactory_CreatePrintTicketResource IXpsOMObjectFactory_CreateFontResource IXpsOMObjectFactory_CreateGradientStop
            IXpsOMObjectFactory_CreateLinearGradientBrush IXpsOMObjectFactory_CreateRadialGradientBrush IXpsOMObjectFactory_CreateCoreProperties IXpsOMObjectFactory_CreateDictionary
            IXpsOMObjectFactory_CreatePartUriCollection IXpsOMObjectFactory_CreatePackageWriterOnFile IXpsOMObjectFactory_CreatePackageWriterOnStream IXpsOMObjectFactory_CreatePartUri
            IXpsOMObjectFactory_CreateReadOnlyStreamOnFile IXpsOMObjectFactory1_GetDocumentTypeFromFile IXpsOMObjectFactory1_GetDocumentTypeFromStream IXpsOMObjectFactory1_ConvertHDPhotoToJpegXR
            IXpsOMObjectFactory1_ConvertJpegXRToHDPhoto IXpsOMObjectFactory1_CreatePackageWriterOnFile1 IXpsOMObjectFactory1_CreatePackageWriterOnStream1 IXpsOMObjectFactory1_CreatePackage1
            IXpsOMObjectFactory1_CreatePackageFromStream1 IXpsOMObjectFactory1_CreatePackageFromFile1 IXpsOMObjectFactory1_CreatePage1 IXpsOMObjectFactory1_CreatePageFromStream1
            IXpsOMObjectFactory1_CreateRemoteDictionaryResourceFromStream1 IXpsOMPackage_GetDocumentSequence IXpsOMPackage_SetDocumentSequence IXpsOMPackage_GetCoreProperties
            IXpsOMPackage_SetCoreProperties IXpsOMPackage_GetDiscardControlPartName IXpsOMPackage_SetDiscardControlPartName IXpsOMPackage_GetThumbnailResource
            IXpsOMPackage_SetThumbnailResource IXpsOMPackage_WriteToFile IXpsOMPackage_WriteToStream IXpsOMPackage1_GetDocumentType
            IXpsOMPackage1_WriteToFile1 IXpsOMPackage1_WriteToStream1 IXpsOMPackageTarget_CreateXpsOMPackageWriter IXpsOMPackageWriter_StartNewDocument
            IXpsOMPackageWriter_AddPage IXpsOMPackageWriter_AddResource IXpsOMPackageWriter_Close IXpsOMPackageWriter_IsClosed
            IXpsOMPackageWriter3D_AddModelTexture IXpsOMPackageWriter3D_SetModelPrintTicket IXpsOMPage_GetOwner IXpsOMPage_GetVisuals
            IXpsOMPage_GetPageDimensions IXpsOMPage_SetPageDimensions IXpsOMPage_GetContentBox IXpsOMPage_SetContentBox
            IXpsOMPage_GetBleedBox IXpsOMPage_SetBleedBox IXpsOMPage_GetLanguage IXpsOMPage_SetLanguage
            IXpsOMPage_GetName IXpsOMPage_SetName IXpsOMPage_GetIsHyperlinkTarget IXpsOMPage_SetIsHyperlinkTarget
            IXpsOMPage_GetDictionary IXpsOMPage_GetDictionaryLocal IXpsOMPage_SetDictionaryLocal IXpsOMPage_GetDictionaryResource
            IXpsOMPage_SetDictionaryResource IXpsOMPage_Write IXpsOMPage_GenerateUnusedLookupKey IXpsOMPage_Clone
            IXpsOMPage1_GetDocumentType IXpsOMPage1_Write1 IXpsOMPageReference_GetOwner IXpsOMPageReference_GetPage
            IXpsOMPageReference_SetPage IXpsOMPageReference_DiscardPage IXpsOMPageReference_IsPageLoaded IXpsOMPageReference_GetAdvisoryPageDimensions
            IXpsOMPageReference_SetAdvisoryPageDimensions IXpsOMPageReference_GetStoryFragmentsResource IXpsOMPageReference_SetStoryFragmentsResource IXpsOMPageReference_GetPrintTicketResource
            IXpsOMPageReference_SetPrintTicketResource IXpsOMPageReference_GetThumbnailResource IXpsOMPageReference_SetThumbnailResource IXpsOMPageReference_CollectLinkTargets
            IXpsOMPageReference_CollectPartResources IXpsOMPageReference_HasRestrictedFonts IXpsOMPageReference_Clone IXpsOMPageReferenceCollection_GetCount
            IXpsOMPageReferenceCollection_GetAt IXpsOMPageReferenceCollection_InsertAt IXpsOMPageReferenceCollection_RemoveAt IXpsOMPageReferenceCollection_SetAt
            IXpsOMPageReferenceCollection_Append IXpsOMPart_GetPartName IXpsOMPart_SetPartName IXpsOMPartResources_GetFontResources
            IXpsOMPartResources_GetImageResources IXpsOMPartResources_GetColorProfileResources IXpsOMPartResources_GetRemoteDictionaryResources IXpsOMPartUriCollection_GetCount
            IXpsOMPartUriCollection_GetAt IXpsOMPartUriCollection_InsertAt IXpsOMPartUriCollection_RemoveAt IXpsOMPartUriCollection_SetAt
            IXpsOMPartUriCollection_Append IXpsOMPath_GetGeometry IXpsOMPath_GetGeometryLocal IXpsOMPath_SetGeometryLocal
            IXpsOMPath_GetGeometryLookup IXpsOMPath_SetGeometryLookup IXpsOMPath_GetAccessibilityShortDescription IXpsOMPath_SetAccessibilityShortDescription
            IXpsOMPath_GetAccessibilityLongDescription IXpsOMPath_SetAccessibilityLongDescription IXpsOMPath_GetSnapsToPixels IXpsOMPath_SetSnapsToPixels
            IXpsOMPath_GetStrokeBrush IXpsOMPath_GetStrokeBrushLocal IXpsOMPath_SetStrokeBrushLocal IXpsOMPath_GetStrokeBrushLookup
            IXpsOMPath_SetStrokeBrushLookup IXpsOMPath_GetStrokeDashes IXpsOMPath_GetStrokeDashCap IXpsOMPath_SetStrokeDashCap
            IXpsOMPath_GetStrokeDashOffset IXpsOMPath_SetStrokeDashOffset IXpsOMPath_GetStrokeStartLineCap IXpsOMPath_SetStrokeStartLineCap
            IXpsOMPath_GetStrokeEndLineCap IXpsOMPath_SetStrokeEndLineCap IXpsOMPath_GetStrokeLineJoin IXpsOMPath_SetStrokeLineJoin
            IXpsOMPath_GetStrokeMiterLimit IXpsOMPath_SetStrokeMiterLimit IXpsOMPath_GetStrokeThickness IXpsOMPath_SetStrokeThickness
            IXpsOMPath_GetFillBrush IXpsOMPath_GetFillBrushLocal IXpsOMPath_SetFillBrushLocal IXpsOMPath_GetFillBrushLookup
            IXpsOMPath_SetFillBrushLookup IXpsOMPath_Clone IXpsOMPrintTicketResource_GetStream IXpsOMPrintTicketResource_SetContent
            IXpsOMRadialGradientBrush_GetCenter IXpsOMRadialGradientBrush_SetCenter IXpsOMRadialGradientBrush_GetRadiiSizes IXpsOMRadialGradientBrush_SetRadiiSizes
            IXpsOMRadialGradientBrush_GetGradientOrigin IXpsOMRadialGradientBrush_SetGradientOrigin IXpsOMRadialGradientBrush_Clone IXpsOMRemoteDictionaryResource_GetDictionary
            IXpsOMRemoteDictionaryResource_SetDictionary IXpsOMRemoteDictionaryResource1_GetDocumentType IXpsOMRemoteDictionaryResource1_Write1 IXpsOMRemoteDictionaryResourceCollection_GetCount
            IXpsOMRemoteDictionaryResourceCollection_GetAt IXpsOMRemoteDictionaryResourceCollection_InsertAt IXpsOMRemoteDictionaryResourceCollection_RemoveAt IXpsOMRemoteDictionaryResourceCollection_SetAt
            IXpsOMRemoteDictionaryResourceCollection_Append IXpsOMRemoteDictionaryResourceCollection_GetByPartName IXpsOMShareable_GetOwner IXpsOMShareable_GetType
            IXpsOMSignatureBlockResource_GetOwner IXpsOMSignatureBlockResource_GetStream IXpsOMSignatureBlockResource_SetContent IXpsOMSignatureBlockResourceCollection_GetCount
            IXpsOMSignatureBlockResourceCollection_GetAt IXpsOMSignatureBlockResourceCollection_InsertAt IXpsOMSignatureBlockResourceCollection_RemoveAt IXpsOMSignatureBlockResourceCollection_SetAt
            IXpsOMSignatureBlockResourceCollection_Append IXpsOMSignatureBlockResourceCollection_GetByPartName IXpsOMSolidColorBrush_GetColor IXpsOMSolidColorBrush_SetColor
            IXpsOMSolidColorBrush_Clone IXpsOMStoryFragmentsResource_GetOwner IXpsOMStoryFragmentsResource_GetStream IXpsOMStoryFragmentsResource_SetContent
            IXpsOMThumbnailGenerator_GenerateThumbnail IXpsOMTileBrush_GetTransform IXpsOMTileBrush_GetTransformLocal IXpsOMTileBrush_SetTransformLocal
            IXpsOMTileBrush_GetTransformLookup IXpsOMTileBrush_SetTransformLookup IXpsOMTileBrush_GetViewbox IXpsOMTileBrush_SetViewbox
            IXpsOMTileBrush_GetViewport IXpsOMTileBrush_SetViewport IXpsOMTileBrush_GetTileMode IXpsOMTileBrush_SetTileMode
            IXpsOMVisual_GetTransform IXpsOMVisual_GetTransformLocal IXpsOMVisual_SetTransformLocal IXpsOMVisual_GetTransformLookup
            IXpsOMVisual_SetTransformLookup IXpsOMVisual_GetClipGeometry IXpsOMVisual_GetClipGeometryLocal IXpsOMVisual_SetClipGeometryLocal
            IXpsOMVisual_GetClipGeometryLookup IXpsOMVisual_SetClipGeometryLookup IXpsOMVisual_GetOpacity IXpsOMVisual_SetOpacity
            IXpsOMVisual_GetOpacityMaskBrush IXpsOMVisual_GetOpacityMaskBrushLocal IXpsOMVisual_SetOpacityMaskBrushLocal IXpsOMVisual_GetOpacityMaskBrushLookup
            IXpsOMVisual_SetOpacityMaskBrushLookup IXpsOMVisual_GetName IXpsOMVisual_SetName IXpsOMVisual_GetIsHyperlinkTarget
            IXpsOMVisual_SetIsHyperlinkTarget IXpsOMVisual_GetHyperlinkNavigateUri IXpsOMVisual_SetHyperlinkNavigateUri IXpsOMVisual_GetLanguage
            IXpsOMVisual_SetLanguage IXpsOMVisualBrush_GetVisual IXpsOMVisualBrush_GetVisualLocal IXpsOMVisualBrush_SetVisualLocal
            IXpsOMVisualBrush_GetVisualLookup IXpsOMVisualBrush_SetVisualLookup IXpsOMVisualBrush_Clone IXpsOMVisualCollection_GetCount
            IXpsOMVisualCollection_GetAt IXpsOMVisualCollection_InsertAt IXpsOMVisualCollection_RemoveAt IXpsOMVisualCollection_SetAt
            IXpsOMVisualCollection_Append IXpsSignature_GetSignatureId IXpsSignature_GetSignatureValue IXpsSignature_GetCertificateEnumerator
            IXpsSignature_GetSigningTime IXpsSignature_GetSigningTimeFormat IXpsSignature_GetSignaturePartName IXpsSignature_Verify
            IXpsSignature_GetPolicy IXpsSignature_GetCustomObjectEnumerator IXpsSignature_GetCustomReferenceEnumerator IXpsSignature_GetSignatureXml
            IXpsSignature_SetSignatureXml IXpsSignatureBlock_GetRequests IXpsSignatureBlock_GetPartName IXpsSignatureBlock_GetDocumentIndex
            IXpsSignatureBlock_GetDocumentName IXpsSignatureBlock_CreateRequest IXpsSignatureBlockCollection_GetCount IXpsSignatureBlockCollection_GetAt
            IXpsSignatureBlockCollection_RemoveAt IXpsSignatureCollection_GetCount IXpsSignatureCollection_GetAt IXpsSignatureCollection_RemoveAt
            IXpsSignatureManager_LoadPackageFile IXpsSignatureManager_LoadPackageStream IXpsSignatureManager_Sign IXpsSignatureManager_GetSignatureOriginPartName
            IXpsSignatureManager_SetSignatureOriginPartName IXpsSignatureManager_GetSignatures IXpsSignatureManager_AddSignatureBlock IXpsSignatureManager_GetSignatureBlocks
            IXpsSignatureManager_CreateSigningOptions IXpsSignatureManager_SavePackageToFile IXpsSignatureManager_SavePackageToStream IXpsSignatureRequest_GetIntent
            IXpsSignatureRequest_SetIntent IXpsSignatureRequest_GetRequestedSigner IXpsSignatureRequest_SetRequestedSigner IXpsSignatureRequest_GetRequestSignByDate
            IXpsSignatureRequest_SetRequestSignByDate IXpsSignatureRequest_GetSigningLocale IXpsSignatureRequest_SetSigningLocale IXpsSignatureRequest_GetSpotLocation
            IXpsSignatureRequest_SetSpotLocation IXpsSignatureRequest_GetRequestId IXpsSignatureRequest_GetSignature IXpsSignatureRequestCollection_GetCount
            IXpsSignatureRequestCollection_GetAt IXpsSignatureRequestCollection_RemoveAt IXpsSigningOptions_GetSignatureId IXpsSigningOptions_SetSignatureId
            IXpsSigningOptions_GetSignatureMethod IXpsSigningOptions_SetSignatureMethod IXpsSigningOptions_GetDigestMethod IXpsSigningOptions_SetDigestMethod
            IXpsSigningOptions_GetSignaturePartName IXpsSigningOptions_SetSignaturePartName IXpsSigningOptions_GetPolicy IXpsSigningOptions_SetPolicy
            IXpsSigningOptions_GetSigningTimeFormat IXpsSigningOptions_SetSigningTimeFormat IXpsSigningOptions_GetCustomObjects IXpsSigningOptions_GetCustomReferences
            IXpsSigningOptions_GetCertificateSet IXpsSigningOptions_GetFlags IXpsSigningOptions_SetFlags
        """,
    },

    "tests/windows_printticket_api.rs": {
        "printticket_provider_schema_capabilities_and_resources_execute": """
            PTQuerySchemaVersionSupport PTOpenProvider PTOpenProviderEx PTCloseProvider
            PTGetPrintCapabilities PTGetPrintDeviceCapabilities PTGetPrintDeviceResources
        """,
        "printticket_merge_validate_and_devmode_roundtrip_execute": """
            PTMergeAndValidatePrintTicket PTConvertPrintTicketToDevMode
            PTConvertDevModeToPrintTicket PTReleaseMemory
        """,
    },

    "tests/windows_dxcore_api.rs": {
        "dxcore_factory_lists_sorting_workloads_and_notifications_execute": """
            DXCoreCreateAdapterFactory IDXCoreAdapterFactory_CreateAdapterList
            IDXCoreAdapterFactory_IsNotificationTypeSupported
            IDXCoreAdapterFactory_RegisterEventNotification IDXCoreAdapterFactory_UnregisterEventNotification
            IDXCoreAdapterFactory1_CreateAdapterListByWorkload
            IDXCoreAdapterList_GetAdapterCount IDXCoreAdapterList_IsStale IDXCoreAdapterList_GetFactory
            IDXCoreAdapterList_IsAdapterPreferenceSupported IDXCoreAdapterList_Sort
        """,
        "dxcore_adapter_properties_states_luid_and_input_properties_execute": """
            IDXCoreAdapterFactory_GetAdapterByLuid IDXCoreAdapterList_GetAdapter
            IDXCoreAdapter_IsValid IDXCoreAdapter_IsAttributeSupported IDXCoreAdapter_IsPropertySupported
            IDXCoreAdapter_GetPropertySize IDXCoreAdapter_GetProperty IDXCoreAdapter_GetFactory
            IDXCoreAdapter_IsQueryStateSupported IDXCoreAdapter_QueryState
            IDXCoreAdapter_IsSetStateSupported IDXCoreAdapter_SetState
            IDXCoreAdapter1_GetPropertyWithInput
        """,
    },

    "tests/windows_dwm_api.rs": {
        "dwm_composition_window_attributes_and_timing_execute": """
            DwmIsCompositionEnabled DwmGetColorizationColor DwmGetCompositionTimingInfo
            DwmGetTransportAttributes DwmFlush DwmDefWindowProc DwmSetWindowAttribute
            DwmGetWindowAttribute DwmEnableBlurBehindWindow DwmExtendFrameIntoClientArea
            DwmEnableComposition DwmEnableMMCSS DwmGetUnmetTabRequirements
            DwmTransitionOwnedWindow
        """,
        "dwm_thumbnails_and_iconic_bitmaps_execute": """
            DwmRegisterThumbnail DwmQueryThumbnailSourceSize DwmUpdateThumbnailProperties
            DwmUnregisterThumbnail DwmSetIconicThumbnail DwmSetIconicLivePreviewBitmap
            DwmInvalidateIconicBitmaps
        """,
        "dwm_legacy_streams_present_parameters_and_contacts_execute": """
            DwmAttachMilContent DwmDetachMilContent DwmGetGraphicsStreamClient
            DwmGetGraphicsStreamTransformHint DwmSetDxFrameDuration
            DwmModifyPreviousDxFrameDuration DwmSetPresentParameters
            DwmRenderGesture DwmTetherContact DwmShowContact
        """,
    },

    "tests/windows_d3d9on12.rs": {
        "direct3d_create9_on12_returns_a_d3d9_interface": """
            Direct3DCreate9On12 IUnknown_Release
        """,
        "direct3d_create9_on12_ex_returns_a_d3d9ex_interface": """
            Direct3DCreate9On12Ex IUnknown_Release
        """,
        "device9_on12_exposes_device_and_resource_handoff_methods": """
            Direct3DCreate9On12 IDirect3D9_CreateDevice IUnknown_QueryInterface
            IDirect3DDevice9On12_GetD3D12Device ID3D12Device_CreateCommandQueue
            ID3D12Device_CreateFence IDirect3DDevice9_CreateTexture
            IDirect3DDevice9On12_UnwrapUnderlyingResource
            IDirect3DDevice9On12_ReturnUnderlyingResource
            ID3D12CommandQueue_Signal IUnknown_Release
        """,
    },
    "tests/windows_fxc_reflection_api.rs": {
        "d3dreflect_reports_shader_descriptor_and_resource_bindings": """
            D3DCompile D3DReflect ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize
            ID3DBlob_Release ID3D11ShaderReflection_GetDesc
            ID3D11ShaderReflection_GetResourceBindingDesc IUnknown_Release
        """,
    },
    "tests/windows_fxc_reflection_cbuffer_api.rs": {
        "fxc_reflection_reads_constant_buffer_and_variable_descriptors": """
            D3DCompile D3DReflect
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize ID3DBlob_Release
            ID3D11ShaderReflection_GetDesc
            ID3D11ShaderReflection_GetConstantBufferByIndex
            ID3D11ShaderReflectionConstantBuffer_GetDesc
            ID3D11ShaderReflectionConstantBuffer_GetVariableByIndex
            ID3D11ShaderReflectionVariable_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_fxc_linking_api.rs": {
        "fxc_function_linking_graph_module_load_and_link": """
            D3DCompile D3DCreateFunctionLinkingGraph D3DCreateLinker D3DLoadModule
            ID3D11FunctionLinkingGraph_SetInputSignature
            ID3D11FunctionLinkingGraph_SetOutputSignature
            ID3D11FunctionLinkingGraph_PassValue
            ID3D11FunctionLinkingGraph_CreateModuleInstance
            ID3D11Module_CreateInstance ID3D11Linker_UseLibrary
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize
            ID3DBlob_Release IUnknown_QueryInterface IUnknown_Release
        """,
    },
    "tests/windows_fxc_advanced_api.rs": {
        "fxc_trace_region_disassembly_and_library_reflection": """
            D3DCompile D3DGetTraceInstructionOffsets D3DDisassembleRegion
            D3DReflectLibrary ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize
            ID3DBlob_Release ID3D12LibraryReflection_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_fxc_include_api.rs": {
        "fxc_compile_invokes_id3dinclude_open_and_close": """
            D3DCompile ID3DInclude_Open ID3DInclude_Close
            ID3DBlob_GetBufferPointer ID3DBlob_GetBufferSize ID3DBlob_Release
        """,
    },
    "tests/windows_fxc_debug_info_api.rs": {
        "d3dgetdebuginfo_returns_debug_blob_or_null_for_shader_without_debug_data": """
            D3DCompile D3DGetDebugInfo ID3DBlob_GetBufferPointer
            ID3DBlob_GetBufferSize ID3DBlob_Release
        """,
    },
    "tests/windows_fxc_disassemble10effect_api.rs": {
        "fxc_disassemble10effect_accepts_a_live_warp_effect": """
            D3DCompile D3DDisassemble10Effect D3D10CreateDevice
            D3D10CreateEffectFromMemory ID3DBlob_GetBufferPointer
            ID3DBlob_GetBufferSize ID3DBlob_Release
            ID3D10Effect_IsValid ID3D10Effect_GetDesc
            ID3D10Effect_GetTechniqueByIndex ID3D10Effect_GetVariableByName
            ID3D10Effect_GetTechniqueByName
            ID3D10EffectTechnique_IsValid ID3D10EffectTechnique_GetDesc
            ID3D10EffectTechnique_GetPassByIndex
            ID3D10EffectTechnique_GetPassByName
            ID3D10EffectVariable_IsValid ID3D10EffectPass_IsValid
            IUnknown_Release
        """,
    },
    "tests/windows_dxc_container_api.rs": {
        "dxc_container_reflection_and_builder_round_trip": """
            DxcCreateInstance IDxcCompiler3_Compile IDxcOperationResult_GetStatus
            IDxcResult_HasOutput IDxcResult_GetOutput IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcContainerReflection_Load
            IDxcContainerReflection_GetPartCount
            IDxcContainerReflection_FindFirstPartKind
            IDxcContainerReflection_GetPartKind
            IDxcContainerReflection_GetPartContent IDxcContainerBuilder_Load
            IDxcUtils_CreateBlob IDxcContainerBuilder_AddPart
            IDxcContainerBuilder_RemovePart IDxcContainerBuilder_SerializeContainer
            IDxcOperationResult_GetResult
            IUnknown_Release
        """,
    },
    "tests/windows_dxc_validation_api.rs": {
        "dxc_validator_status_and_optimizer_pass_discovery": """
            DxcCreateInstance IDxcCompiler3_Compile IDxcOperationResult_GetStatus
            IDxcOperationResult_GetResult IDxcValidator_Validate
            IDxcValidator2_ValidateWithDebug
            IDxcOptimizer_GetAvailablePassCount IDxcOptimizer_GetAvailablePass
            IDxcOptimizer_RunOptimizer IDxcOptimizerPass_GetOptionName
            IDxcOptimizerPass_GetDescription
            IDxcOptimizerPass_GetOptionArgCount
            IDxcOptimizerPass_GetOptionArgName
            IDxcOptimizerPass_GetOptionArgDescription
            IUnknown_Release
        """,
    },
    "tests/windows_dxc_disassemble_api.rs": {
        "dxc_compiler3_disassemble_accepts_compiler_produced_dxil": """
            DxcCreateInstance IDxcCompiler3_Compile
            IDxcOperationResult_GetStatus IDxcResult_GetOutput
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
            IDxcCompiler3_Disassemble IUnknown_Release
        """,
    },
    "tests/windows_dxc_version_api.rs": {
        "dxc_version_info_interfaces_report_sane_metadata": """
            DxcCreateInstance IDxcVersionInfo_GetVersion IDxcVersionInfo_GetFlags
            IDxcVersionInfo2_GetCommitInfo IUnknown_Release
        """,
    },
    "tests/windows_dxc_version3_api.rs": {
        "dxc_version_info3_returns_a_custom_version_string": """
            DxcCreateInstance IDxcVersionInfo3_GetCustomVersionString
            IUnknown_Release
        """,
    },
    "tests/windows_dxc_create_instance2_api.rs": {
        "dxc_create_instance2_uses_caller_allocator_to_create_utils": """
            DxcCreateInstance2 IDxcUtils_CreateBlob
            IDxcLibrary_CreateBlobWithEncodingOnHeapCopy
            IUnknown_QueryInterface IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IUnknown_Release
        """,
    },
    "tests/windows_dxc_compile_debug_api.rs": {
        "dxc_compiler2_compile_with_debug_returns_successful_object_and_name": """
            DxcCreateInstance IDxcUtils_CreateBlob IDxcCompiler2_CompileWithDebug
            IDxcOperationResult_GetStatus IDxcOperationResult_GetResult
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize IUnknown_Release
        """,
    },
    "tests/windows_dxc_diagnostics_api.rs": {
        "dxc_operation_result_returns_diagnostics_for_invalid_hlsl": """
            DxcCreateInstance IDxcCompiler3_Compile IUnknown_QueryInterface
            IDxcOperationResult_GetStatus IDxcOperationResult_GetErrorBuffer
            IDxcBlob_GetBufferSize IDxcBlob_GetBufferPointer IUnknown_Release
        """,
    },
    "tests/windows_dxc_assembler_api.rs": {
        "dxc_assembler_assembles_compiler_disassembly_text": """
            DxcCreateInstance IDxcCompiler3_Compile
            IDxcOperationResult_GetStatus IDxcResult_GetOutput
            IDxcBlob_GetBufferPointer IDxcBlob_GetBufferSize
            IDxcCompiler3_Disassemble IDxcAssembler_AssembleToContainer
            IDxcOperationResult_GetResult IUnknown_Release
        """,
    },
    "tests/windows_dxc_reflection_api.rs": {
        "dxc_utils_create_reflection_from_compiled_shader_output": """
            DxcCreateInstance IDxcCompiler3_Compile
            IDxcOperationResult_GetStatus IDxcResult_HasOutput
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcUtils_CreateReflection
            ID3D12ShaderReflection_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_dxc_reflection_cbuffer_api.rs": {
        "dxc_reflection_reads_constant_buffer_and_variable_descriptors": """
            DxcCreateInstance IDxcCompiler3_Compile
            IDxcOperationResult_GetStatus IDxcResult_HasOutput
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcUtils_CreateReflection
            ID3D12ShaderReflection_GetDesc
            ID3D12ShaderReflection_GetConstantBufferByIndex
            ID3D12ShaderReflectionConstantBuffer_GetDesc
            ID3D12ShaderReflectionConstantBuffer_GetVariableByIndex
            ID3D12ShaderReflectionVariable_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_dxc_container_reflection_api.rs": {
        "dxc_container_reflection_get_part_reflection": """
            DxcCreateInstance IDxcCompiler3_Compile
            IDxcOperationResult_GetStatus IDxcResult_HasOutput
            IDxcResult_GetOutput IDxcBlob_GetBufferPointer
            IDxcBlob_GetBufferSize IDxcContainerReflection_Load
            IDxcContainerReflection_GetPartCount
            IDxcContainerReflection_FindFirstPartKind
            IDxcContainerReflection_GetPartKind
            IDxcContainerReflection_GetPartReflection
            ID3D12ShaderReflection_GetDesc IUnknown_Release
        """,
    },
    "tests/windows_ui_animation_com_contracts_api.rs": {
        "ui_animation_com_contract_vtables_dispatch_all_methods": """
            IUIAnimationInterpolator_SetInitialValueAndVelocity IUIAnimationInterpolator_SetDuration IUIAnimationInterpolator_GetDuration IUIAnimationInterpolator_GetFinalValue IUIAnimationInterpolator_InterpolateValue IUIAnimationInterpolator_InterpolateVelocity IUIAnimationInterpolator_GetDependencies
            IUIAnimationInterpolator2_GetDimension IUIAnimationInterpolator2_SetInitialValueAndVelocity IUIAnimationInterpolator2_SetDuration IUIAnimationInterpolator2_GetDuration IUIAnimationInterpolator2_GetFinalValue IUIAnimationInterpolator2_InterpolateValue IUIAnimationInterpolator2_InterpolateVelocity IUIAnimationInterpolator2_GetPrimitiveInterpolation IUIAnimationInterpolator2_GetDependencies
            IUIAnimationLoopIterationChangeHandler2_OnLoopIterationChanged
            IUIAnimationManager_CreateAnimationVariable IUIAnimationManager_ScheduleTransition IUIAnimationManager_CreateStoryboard IUIAnimationManager_FinishAllStoryboards IUIAnimationManager_AbandonAllStoryboards IUIAnimationManager_Update IUIAnimationManager_GetVariableFromTag IUIAnimationManager_GetStoryboardFromTag IUIAnimationManager_GetStatus IUIAnimationManager_SetAnimationMode IUIAnimationManager_Pause IUIAnimationManager_Resume IUIAnimationManager_SetManagerEventHandler IUIAnimationManager_SetCancelPriorityComparison IUIAnimationManager_SetTrimPriorityComparison IUIAnimationManager_SetCompressPriorityComparison IUIAnimationManager_SetConcludePriorityComparison IUIAnimationManager_SetDefaultLongestAcceptableDelay IUIAnimationManager_Shutdown
            IUIAnimationManager2_CreateAnimationVectorVariable IUIAnimationManager2_CreateAnimationVariable IUIAnimationManager2_ScheduleTransition IUIAnimationManager2_CreateStoryboard IUIAnimationManager2_FinishAllStoryboards IUIAnimationManager2_AbandonAllStoryboards IUIAnimationManager2_Update IUIAnimationManager2_GetVariableFromTag IUIAnimationManager2_GetStoryboardFromTag IUIAnimationManager2_EstimateNextEventTime IUIAnimationManager2_GetStatus IUIAnimationManager2_SetAnimationMode IUIAnimationManager2_Pause IUIAnimationManager2_Resume IUIAnimationManager2_SetManagerEventHandler IUIAnimationManager2_SetCancelPriorityComparison IUIAnimationManager2_SetTrimPriorityComparison IUIAnimationManager2_SetCompressPriorityComparison IUIAnimationManager2_SetConcludePriorityComparison IUIAnimationManager2_SetDefaultLongestAcceptableDelay IUIAnimationManager2_Shutdown
            IUIAnimationManagerEventHandler_OnManagerStatusChanged
            IUIAnimationManagerEventHandler2_OnManagerStatusChanged
            IUIAnimationPrimitiveInterpolation_AddCubic IUIAnimationPrimitiveInterpolation_AddSinusoidal
            IUIAnimationPriorityComparison_HasPriority
            IUIAnimationPriorityComparison2_HasPriority
            IUIAnimationStoryboard_AddTransition IUIAnimationStoryboard_AddKeyframeAtOffset IUIAnimationStoryboard_AddKeyframeAfterTransition IUIAnimationStoryboard_AddTransitionAtKeyframe IUIAnimationStoryboard_AddTransitionBetweenKeyframes IUIAnimationStoryboard_RepeatBetweenKeyframes IUIAnimationStoryboard_HoldVariable IUIAnimationStoryboard_SetLongestAcceptableDelay IUIAnimationStoryboard_Schedule IUIAnimationStoryboard_Conclude IUIAnimationStoryboard_Finish IUIAnimationStoryboard_Abandon IUIAnimationStoryboard_SetTag IUIAnimationStoryboard_GetTag IUIAnimationStoryboard_GetStatus IUIAnimationStoryboard_GetElapsedTime IUIAnimationStoryboard_SetStoryboardEventHandler
            IUIAnimationStoryboard2_AddTransition IUIAnimationStoryboard2_AddKeyframeAtOffset IUIAnimationStoryboard2_AddKeyframeAfterTransition IUIAnimationStoryboard2_AddTransitionAtKeyframe IUIAnimationStoryboard2_AddTransitionBetweenKeyframes IUIAnimationStoryboard2_RepeatBetweenKeyframes IUIAnimationStoryboard2_HoldVariable IUIAnimationStoryboard2_SetLongestAcceptableDelay IUIAnimationStoryboard2_SetSkipDuration IUIAnimationStoryboard2_Schedule IUIAnimationStoryboard2_Conclude IUIAnimationStoryboard2_Finish IUIAnimationStoryboard2_Abandon IUIAnimationStoryboard2_SetTag IUIAnimationStoryboard2_GetTag IUIAnimationStoryboard2_GetStatus IUIAnimationStoryboard2_GetElapsedTime IUIAnimationStoryboard2_SetStoryboardEventHandler
            IUIAnimationStoryboardEventHandler_OnStoryboardStatusChanged IUIAnimationStoryboardEventHandler_OnStoryboardUpdated
            IUIAnimationStoryboardEventHandler2_OnStoryboardStatusChanged IUIAnimationStoryboardEventHandler2_OnStoryboardUpdated
            IUIAnimationTimer_SetTimerUpdateHandler IUIAnimationTimer_SetTimerEventHandler IUIAnimationTimer_Enable IUIAnimationTimer_Disable IUIAnimationTimer_IsEnabled IUIAnimationTimer_GetTime IUIAnimationTimer_SetFrameRateThreshold
            IUIAnimationTimerClientEventHandler_OnTimerClientStatusChanged
            IUIAnimationTimerEventHandler_OnPreUpdate IUIAnimationTimerEventHandler_OnPostUpdate IUIAnimationTimerEventHandler_OnRenderingTooSlow
            IUIAnimationTimerUpdateHandler_OnUpdate IUIAnimationTimerUpdateHandler_SetTimerClientEventHandler IUIAnimationTimerUpdateHandler_ClearTimerClientEventHandler
            IUIAnimationTransition_SetInitialValue IUIAnimationTransition_SetInitialVelocity IUIAnimationTransition_IsDurationKnown IUIAnimationTransition_GetDuration
            IUIAnimationTransition2_GetDimension IUIAnimationTransition2_SetInitialValue IUIAnimationTransition2_SetInitialVectorValue IUIAnimationTransition2_SetInitialVelocity IUIAnimationTransition2_SetInitialVectorVelocity IUIAnimationTransition2_IsDurationKnown IUIAnimationTransition2_GetDuration
            IUIAnimationTransitionFactory_CreateTransition
            IUIAnimationTransitionFactory2_CreateTransition
            IUIAnimationTransitionLibrary_CreateInstantaneousTransition IUIAnimationTransitionLibrary_CreateConstantTransition IUIAnimationTransitionLibrary_CreateDiscreteTransition IUIAnimationTransitionLibrary_CreateLinearTransition IUIAnimationTransitionLibrary_CreateLinearTransitionFromSpeed IUIAnimationTransitionLibrary_CreateSinusoidalTransitionFromVelocity IUIAnimationTransitionLibrary_CreateSinusoidalTransitionFromRange IUIAnimationTransitionLibrary_CreateAccelerateDecelerateTransition IUIAnimationTransitionLibrary_CreateReversalTransition IUIAnimationTransitionLibrary_CreateCubicTransition IUIAnimationTransitionLibrary_CreateSmoothStopTransition IUIAnimationTransitionLibrary_CreateParabolicTransitionFromAcceleration
            IUIAnimationTransitionLibrary2_CreateInstantaneousTransition IUIAnimationTransitionLibrary2_CreateInstantaneousVectorTransition IUIAnimationTransitionLibrary2_CreateConstantTransition IUIAnimationTransitionLibrary2_CreateDiscreteTransition IUIAnimationTransitionLibrary2_CreateDiscreteVectorTransition IUIAnimationTransitionLibrary2_CreateLinearTransition IUIAnimationTransitionLibrary2_CreateLinearVectorTransition IUIAnimationTransitionLibrary2_CreateLinearTransitionFromSpeed IUIAnimationTransitionLibrary2_CreateLinearVectorTransitionFromSpeed IUIAnimationTransitionLibrary2_CreateSinusoidalTransitionFromVelocity IUIAnimationTransitionLibrary2_CreateSinusoidalTransitionFromRange IUIAnimationTransitionLibrary2_CreateAccelerateDecelerateTransition IUIAnimationTransitionLibrary2_CreateReversalTransition IUIAnimationTransitionLibrary2_CreateCubicTransition IUIAnimationTransitionLibrary2_CreateCubicVectorTransition IUIAnimationTransitionLibrary2_CreateSmoothStopTransition IUIAnimationTransitionLibrary2_CreateParabolicTransitionFromAcceleration IUIAnimationTransitionLibrary2_CreateCubicBezierLinearTransition IUIAnimationTransitionLibrary2_CreateCubicBezierLinearVectorTransition
            IUIAnimationVariable_GetValue IUIAnimationVariable_GetFinalValue IUIAnimationVariable_GetPreviousValue IUIAnimationVariable_GetIntegerValue IUIAnimationVariable_GetFinalIntegerValue IUIAnimationVariable_GetPreviousIntegerValue IUIAnimationVariable_GetCurrentStoryboard IUIAnimationVariable_SetLowerBound IUIAnimationVariable_SetUpperBound IUIAnimationVariable_SetRoundingMode IUIAnimationVariable_SetTag IUIAnimationVariable_GetTag IUIAnimationVariable_SetVariableChangeHandler IUIAnimationVariable_SetVariableIntegerChangeHandler
            IUIAnimationVariable2_GetDimension IUIAnimationVariable2_GetValue IUIAnimationVariable2_GetVectorValue IUIAnimationVariable2_GetCurve IUIAnimationVariable2_GetVectorCurve IUIAnimationVariable2_GetFinalValue IUIAnimationVariable2_GetFinalVectorValue IUIAnimationVariable2_GetPreviousValue IUIAnimationVariable2_GetPreviousVectorValue IUIAnimationVariable2_GetIntegerValue IUIAnimationVariable2_GetIntegerVectorValue IUIAnimationVariable2_GetFinalIntegerValue IUIAnimationVariable2_GetFinalIntegerVectorValue IUIAnimationVariable2_GetPreviousIntegerValue IUIAnimationVariable2_GetPreviousIntegerVectorValue IUIAnimationVariable2_GetCurrentStoryboard IUIAnimationVariable2_SetLowerBound IUIAnimationVariable2_SetLowerBoundVector IUIAnimationVariable2_SetUpperBound IUIAnimationVariable2_SetUpperBoundVector IUIAnimationVariable2_SetRoundingMode IUIAnimationVariable2_SetTag IUIAnimationVariable2_GetTag IUIAnimationVariable2_SetVariableChangeHandler IUIAnimationVariable2_SetVariableIntegerChangeHandler IUIAnimationVariable2_SetVariableCurveChangeHandler
            IUIAnimationVariableChangeHandler_OnValueChanged
            IUIAnimationVariableChangeHandler2_OnValueChanged
            IUIAnimationVariableCurveChangeHandler2_OnCurveChanged
            IUIAnimationVariableIntegerChangeHandler_OnIntegerValueChanged
            IUIAnimationVariableIntegerChangeHandler2_OnIntegerValueChanged
        """,
    },
    "tests/windows_system_windowsync_com_contracts_api.rs": {
        "windows_sync_com_contract_vtables_dispatch_all_methods": """
            IAsynchronousDataRetriever_GetIdParameters IAsynchronousDataRetriever_RegisterCallback IAsynchronousDataRetriever_RevokeCallback IAsynchronousDataRetriever_LoadChangeData
            IChangeConflict_GetDestinationProviderConflictingChange IChangeConflict_GetSourceProviderConflictingChange IChangeConflict_GetDestinationProviderConflictingData IChangeConflict_GetSourceProviderConflictingData IChangeConflict_GetResolveActionForChange IChangeConflict_SetResolveActionForChange IChangeConflict_GetResolveActionForChangeUnit IChangeConflict_SetResolveActionForChangeUnit
            IChangeUnitException_GetItemId IChangeUnitException_GetChangeUnitId IChangeUnitException_GetClockVector
            IChangeUnitListFilterInfo_Initialize IChangeUnitListFilterInfo_GetChangeUnitIdCount IChangeUnitListFilterInfo_GetChangeUnitId
            ISyncFilterInfo_Serialize
            IClockVector_GetClockVectorElements IClockVector_GetClockVectorElementCount
            IClockVectorElement_GetReplicaKey IClockVectorElement_GetTickCount
            ICombinedFilterInfo_GetFilterCount ICombinedFilterInfo_GetFilterInfo ICombinedFilterInfo_GetFilterCombinationType
            IConstraintConflict_GetDestinationProviderConflictingChange IConstraintConflict_GetSourceProviderConflictingChange IConstraintConflict_GetDestinationProviderOriginalChange IConstraintConflict_GetDestinationProviderConflictingData IConstraintConflict_GetSourceProviderConflictingData IConstraintConflict_GetDestinationProviderOriginalData IConstraintConflict_GetConstraintResolveActionForChange IConstraintConflict_SetConstraintResolveActionForChange IConstraintConflict_GetConstraintResolveActionForChangeUnit IConstraintConflict_SetConstraintResolveActionForChangeUnit IConstraintConflict_GetConstraintConflictReason IConstraintConflict_IsTemporary
            IConstructReplicaKeyMap_FindOrAddReplica
            ICoreFragment_NextColumn ICoreFragment_NextRange ICoreFragment_Reset ICoreFragment_GetColumnCount ICoreFragment_GetRangeCount
            ICoreFragmentInspector_NextCoreFragments ICoreFragmentInspector_Reset
            ICustomFilterInfo_GetSyncFilter
            IDataRetrieverCallback_LoadChangeDataComplete IDataRetrieverCallback_LoadChangeDataError
            IEnumChangeUnitExceptions_Next IEnumChangeUnitExceptions_Skip IEnumChangeUnitExceptions_Reset IEnumChangeUnitExceptions_Clone
            IEnumClockVector_Next IEnumClockVector_Skip IEnumClockVector_Reset IEnumClockVector_Clone
            IEnumFeedClockVector_Next IEnumFeedClockVector_Skip IEnumFeedClockVector_Reset IEnumFeedClockVector_Clone
            IEnumItemIds_Next
            IEnumRangeExceptions_Next IEnumRangeExceptions_Skip IEnumRangeExceptions_Reset IEnumRangeExceptions_Clone
            IEnumSingleItemExceptions_Next IEnumSingleItemExceptions_Skip IEnumSingleItemExceptions_Reset IEnumSingleItemExceptions_Clone
            IEnumSyncChangeUnits_Next IEnumSyncChangeUnits_Skip IEnumSyncChangeUnits_Reset IEnumSyncChangeUnits_Clone
            IEnumSyncChanges_Next IEnumSyncChanges_Skip IEnumSyncChanges_Reset IEnumSyncChanges_Clone
            IEnumSyncProviderConfigUIInfos_Next IEnumSyncProviderConfigUIInfos_Skip IEnumSyncProviderConfigUIInfos_Reset IEnumSyncProviderConfigUIInfos_Clone
            IEnumSyncProviderInfos_Next IEnumSyncProviderInfos_Skip IEnumSyncProviderInfos_Reset IEnumSyncProviderInfos_Clone
            IFeedClockVector_GetUpdateCount IFeedClockVector_IsNoConflictsSpecified
            IFeedClockVectorElement_GetSyncTime IFeedClockVectorElement_GetFlags
            IFilterKeyMap_GetCount IFilterKeyMap_AddFilter IFilterKeyMap_GetFilter IFilterKeyMap_Serialize
            IFilterRequestCallback_RequestFilter
            IFilterTrackingProvider_SpecifyTrackedFilters IFilterTrackingProvider_AddTrackedFilter
            IFilterTrackingRequestCallback_RequestTrackedFilter
            IFilterTrackingSyncChangeBuilder_AddFilterChange IFilterTrackingSyncChangeBuilder_SetAllChangeUnitsPresentFlag
            IForgottenKnowledge_ForgetToVersion
            ISyncKnowledge_GetOwnerReplicaId ISyncKnowledge_Serialize ISyncKnowledge_SetLocalTickCount ISyncKnowledge_ContainsChange ISyncKnowledge_ContainsChangeUnit ISyncKnowledge_GetScopeVector ISyncKnowledge_GetReplicaKeyMap ISyncKnowledge_Clone ISyncKnowledge_ConvertVersion ISyncKnowledge_MapRemoteToLocal ISyncKnowledge_Union ISyncKnowledge_ProjectOntoItem ISyncKnowledge_ProjectOntoChangeUnit ISyncKnowledge_ProjectOntoRange ISyncKnowledge_ExcludeItem ISyncKnowledge_ExcludeChangeUnit ISyncKnowledge_ContainsKnowledge ISyncKnowledge_FindMinTickCountForReplica ISyncKnowledge_GetRangeExceptions ISyncKnowledge_GetSingleItemExceptions ISyncKnowledge_GetChangeUnitExceptions ISyncKnowledge_FindClockVectorForItem ISyncKnowledge_FindClockVectorForChangeUnit ISyncKnowledge_GetVersion
            IKnowledgeSyncProvider_BeginSession IKnowledgeSyncProvider_GetSyncBatchParameters IKnowledgeSyncProvider_GetChangeBatch IKnowledgeSyncProvider_GetFullEnumerationChangeBatch IKnowledgeSyncProvider_ProcessChangeBatch IKnowledgeSyncProvider_ProcessFullEnumerationChangeBatch IKnowledgeSyncProvider_EndSession
            ISyncProvider_GetIdParameters
            ILoadChangeContext_GetSyncChange ILoadChangeContext_SetRecoverableErrorOnChange ILoadChangeContext_SetRecoverableErrorOnChangeUnit
            IProviderConverter_Initialize
            IRangeException_GetClosedRangeStart IRangeException_GetClosedRangeEnd IRangeException_GetClockVector
            IRecoverableError_GetStage IRecoverableError_GetProvider IRecoverableError_GetChangeWithRecoverableError IRecoverableError_GetRecoverableErrorDataForChange IRecoverableError_GetRecoverableErrorDataForChangeUnit
            IRecoverableErrorData_Initialize IRecoverableErrorData_GetItemDisplayName IRecoverableErrorData_GetErrorDescription
            IRegisteredSyncProvider_Init IRegisteredSyncProvider_GetInstanceId IRegisteredSyncProvider_Reset
            IReplicaKeyMap_LookupReplicaKey IReplicaKeyMap_LookupReplicaId IReplicaKeyMap_Serialize
            IRequestFilteredSync_SpecifyFilter
            ISingleItemException_GetItemId ISingleItemException_GetClockVector
            ISupportFilteredSync_AddFilter
            ISupportLastWriteTime_GetItemChangeTime ISupportLastWriteTime_GetChangeUnitChangeTime
            ISyncCallback_OnProgress ISyncCallback_OnChange ISyncCallback_OnConflict ISyncCallback_OnFullEnumerationNeeded ISyncCallback_OnRecoverableError
            ISyncCallback2_OnChangeApplied ISyncCallback2_OnChangeFailed
            ISyncChange_GetOwnerReplicaId ISyncChange_GetRootItemId ISyncChange_GetChangeVersion ISyncChange_GetCreationVersion ISyncChange_GetFlags ISyncChange_GetWorkEstimate ISyncChange_GetChangeUnits ISyncChange_GetMadeWithKnowledge ISyncChange_GetLearnedKnowledge ISyncChange_SetWorkEstimate
            ISyncChangeBatch_BeginUnorderedGroup ISyncChangeBatch_EndUnorderedGroup ISyncChangeBatch_AddLoggedConflict
            ISyncChangeBatchBase_GetChangeEnumerator ISyncChangeBatchBase_GetIsLastBatch ISyncChangeBatchBase_GetWorkEstimateForBatch ISyncChangeBatchBase_GetRemainingWorkEstimateForSession ISyncChangeBatchBase_BeginOrderedGroup ISyncChangeBatchBase_EndOrderedGroup ISyncChangeBatchBase_AddItemMetadataToGroup ISyncChangeBatchBase_GetLearnedKnowledge ISyncChangeBatchBase_GetPrerequisiteKnowledge ISyncChangeBatchBase_GetSourceForgottenKnowledge ISyncChangeBatchBase_SetLastBatch ISyncChangeBatchBase_SetWorkEstimateForBatch ISyncChangeBatchBase_SetRemainingWorkEstimateForSession ISyncChangeBatchBase_Serialize
            ISyncChangeBatch2_AddMergeTombstoneMetadataToGroup ISyncChangeBatch2_AddMergeTombstoneLoggedConflict
            ISyncChangeBatchAdvanced_GetFilterInfo ISyncChangeBatchAdvanced_ConvertFullEnumerationChangeBatchToRegularChangeBatch ISyncChangeBatchAdvanced_GetUpperBoundItemId ISyncChangeBatchAdvanced_GetBatchLevelKnowledgeShouldBeApplied
            ISyncChangeBatchBase2_SerializeWithOptions
            ISyncChangeBatchWithFilterKeyMap_GetFilterKeyMap ISyncChangeBatchWithFilterKeyMap_SetFilterKeyMap ISyncChangeBatchWithFilterKeyMap_SetFilterForgottenKnowledge ISyncChangeBatchWithFilterKeyMap_GetFilteredReplicaLearnedKnowledge ISyncChangeBatchWithFilterKeyMap_GetLearnedFilterForgottenKnowledge ISyncChangeBatchWithFilterKeyMap_GetFilteredReplicaLearnedForgottenKnowledge ISyncChangeBatchWithFilterKeyMap_GetFilteredReplicaLearnedForgottenKnowledgeAfterRecoveryComplete ISyncChangeBatchWithFilterKeyMap_GetLearnedFilterForgottenKnowledgeAfterRecoveryComplete
            ISyncChangeBatchWithPrerequisite_SetPrerequisiteKnowledge ISyncChangeBatchWithPrerequisite_GetLearnedKnowledgeWithPrerequisite ISyncChangeBatchWithPrerequisite_GetLearnedForgottenKnowledge
            ISyncChangeBuilder_AddChangeUnitMetadata
            ISyncChangeUnit_GetItemChange ISyncChangeUnit_GetChangeUnitId ISyncChangeUnit_GetChangeUnitVersion
            ISyncChangeWithFilterKeyMap_GetFilterCount ISyncChangeWithFilterKeyMap_GetFilterChange ISyncChangeWithFilterKeyMap_GetAllChangeUnitsPresentFlag ISyncChangeWithFilterKeyMap_GetFilterForgottenKnowledge ISyncChangeWithFilterKeyMap_GetFilteredReplicaLearnedKnowledge ISyncChangeWithFilterKeyMap_GetLearnedFilterForgottenKnowledge ISyncChangeWithFilterKeyMap_GetFilteredReplicaLearnedForgottenKnowledge ISyncChangeWithFilterKeyMap_GetFilteredReplicaLearnedForgottenKnowledgeAfterRecoveryComplete ISyncChangeWithFilterKeyMap_GetLearnedFilterForgottenKnowledgeAfterRecoveryComplete
            ISyncChangeWithPrerequisite_GetPrerequisiteKnowledge ISyncChangeWithPrerequisite_GetLearnedKnowledgeWithPrerequisite
            ISyncConstraintCallback_OnConstraintConflict
            ISyncDataConverter_ConvertDataRetrieverFromProviderFormat ISyncDataConverter_ConvertDataRetrieverToProviderFormat ISyncDataConverter_ConvertDataFromProviderFormat ISyncDataConverter_ConvertDataToProviderFormat
            ISyncFilter_IsIdentical ISyncFilter_Serialize
            ISyncFilterDeserializer_DeserializeSyncFilter
            ISyncFilterInfo2_GetFlags
            ISyncFullEnumerationChange_GetLearnedKnowledgeAfterRecoveryComplete ISyncFullEnumerationChange_GetLearnedForgottenKnowledge
            ISyncFullEnumerationChangeBatch_GetLearnedKnowledgeAfterRecoveryComplete ISyncFullEnumerationChangeBatch_GetClosedLowerBoundItemId ISyncFullEnumerationChangeBatch_GetClosedUpperBoundItemId
            ISyncFullEnumerationChangeBatch2_AddMergeTombstoneMetadataToGroup
            ISyncKnowledge2_GetIdParameters ISyncKnowledge2_ProjectOntoColumnSet ISyncKnowledge2_SerializeWithOptions ISyncKnowledge2_GetLowestUncontainedId ISyncKnowledge2_GetInspector ISyncKnowledge2_GetMinimumSupportedVersion ISyncKnowledge2_GetStatistics ISyncKnowledge2_ContainsKnowledgeForItem ISyncKnowledge2_ContainsKnowledgeForChangeUnit ISyncKnowledge2_ProjectOntoKnowledgeWithPrerequisite ISyncKnowledge2_Complement ISyncKnowledge2_IntersectsWithKnowledge ISyncKnowledge2_GetKnowledgeCookie ISyncKnowledge2_CompareToKnowledgeCookie
            ISyncMergeTombstoneChange_GetWinnerItemId
            ISyncProviderConfigUI_Init ISyncProviderConfigUI_GetRegisteredProperties ISyncProviderConfigUI_CreateAndRegisterNewSyncProvider ISyncProviderConfigUI_ModifySyncProvider
            ISyncProviderConfigUIInfo_GetSyncProviderConfigUI
            IPropertyStore_GetCount IPropertyStore_GetAt IPropertyStore_GetValue IPropertyStore_SetValue IPropertyStore_Commit
            ISyncProviderInfo_GetSyncProvider
            ISyncProviderRegistration_CreateSyncProviderConfigUIRegistrationInstance ISyncProviderRegistration_UnregisterSyncProviderConfigUI ISyncProviderRegistration_EnumerateSyncProviderConfigUIs ISyncProviderRegistration_CreateSyncProviderRegistrationInstance ISyncProviderRegistration_UnregisterSyncProvider ISyncProviderRegistration_GetSyncProviderConfigUIInfoforProvider ISyncProviderRegistration_EnumerateSyncProviders ISyncProviderRegistration_GetSyncProviderInfo ISyncProviderRegistration_GetSyncProviderFromInstanceId ISyncProviderRegistration_GetSyncProviderConfigUIInfo ISyncProviderRegistration_GetSyncProviderConfigUIFromInstanceId ISyncProviderRegistration_GetSyncProviderState ISyncProviderRegistration_SetSyncProviderState ISyncProviderRegistration_RegisterForEvent ISyncProviderRegistration_RevokeEvent ISyncProviderRegistration_GetChange
            ISyncRegistrationChange_GetEvent ISyncRegistrationChange_GetInstanceId
            ISyncSessionExtendedErrorInfo_GetSyncProviderWithError
            ISyncSessionState_IsCanceled ISyncSessionState_GetInfoForChangeApplication ISyncSessionState_LoadInfoFromChangeApplication ISyncSessionState_GetForgottenKnowledgeRecoveryRangeStart ISyncSessionState_GetForgottenKnowledgeRecoveryRangeEnd ISyncSessionState_SetForgottenKnowledgeRecoveryRange ISyncSessionState_OnProgress
            ISyncSessionState2_SetProviderWithError ISyncSessionState2_GetSessionErrorStatus
            ISynchronousDataRetriever_GetIdParameters ISynchronousDataRetriever_LoadChangeData
        """,
    },
    "tests/windows_storage_vds_com_contracts_api.rs": {
        "vds_com_contract_vtables_dispatch_all_methods": """
            IEnumVdsObject_Next IEnumVdsObject_Skip IEnumVdsObject_Reset IEnumVdsObject_Clone
            IVdsAdmin_RegisterProvider IVdsAdmin_UnregisterProvider
            IVdsAdvancedDisk_GetPartitionProperties IVdsAdvancedDisk_QueryPartitions IVdsAdvancedDisk_CreatePartition IVdsAdvancedDisk_DeletePartition IVdsAdvancedDisk_ChangeAttributes IVdsAdvancedDisk_AssignDriveLetter IVdsAdvancedDisk_DeleteDriveLetter IVdsAdvancedDisk_GetDriveLetter IVdsAdvancedDisk_FormatPartition IVdsAdvancedDisk_Clean
            IVdsAdvancedDisk2_ChangePartitionType
            IVdsAdvancedDisk3_GetProperties IVdsAdvancedDisk3_GetUniqueId
            IVdsAdviseSink_OnNotify
            IVdsAsync_Cancel IVdsAsync_Wait IVdsAsync_QueryStatus
            IVdsController_GetProperties IVdsController_GetSubSystem IVdsController_GetPortProperties IVdsController_FlushCache IVdsController_InvalidateCache IVdsController_Reset IVdsController_QueryAssociatedLuns IVdsController_SetStatus
            IVdsControllerControllerPort_QueryControllerPorts
            IVdsControllerPort_GetProperties IVdsControllerPort_GetController IVdsControllerPort_QueryAssociatedLuns IVdsControllerPort_Reset IVdsControllerPort_SetStatus
            IVdsCreatePartitionEx_CreatePartitionEx
            IVdsDisk_GetProperties IVdsDisk_GetPack IVdsDisk_GetIdentificationData IVdsDisk_QueryExtents IVdsDisk_ConvertStyle IVdsDisk_SetFlags IVdsDisk_ClearFlags
            IVdsDisk2_SetSANMode
            IVdsDisk3_GetProperties2 IVdsDisk3_QueryFreeExtents
            IVdsDiskOnline_Online IVdsDiskOnline_Offline
            IVdsDiskPartitionMF_GetPartitionFileSystemProperties IVdsDiskPartitionMF_GetPartitionFileSystemTypeName IVdsDiskPartitionMF_QueryPartitionFileSystemFormatSupport IVdsDiskPartitionMF_FormatPartitionEx
            IVdsDiskPartitionMF2_FormatPartitionEx2
            IVdsDrive_GetProperties IVdsDrive_GetSubSystem IVdsDrive_QueryExtents IVdsDrive_SetFlags IVdsDrive_ClearFlags IVdsDrive_SetStatus
            IVdsDrive2_GetProperties2
            IVdsHbaPort_GetProperties IVdsHbaPort_SetAllPathStatuses
            IVdsHwProvider_QuerySubSystems IVdsHwProvider_Reenumerate IVdsHwProvider_Refresh
            IVdsHwProviderPrivate_QueryIfCreatedLun
            IVdsHwProviderPrivateMpio_SetAllPathStatusesFromHbaPort
            IVdsHwProviderStoragePools_QueryStoragePools IVdsHwProviderStoragePools_CreateLunInStoragePool IVdsHwProviderStoragePools_QueryMaxLunCreateSizeInStoragePool
            IVdsHwProviderType_GetProviderType
            IVdsHwProviderType2_GetProviderType2
            IVdsIscsiInitiatorAdapter_GetProperties IVdsIscsiInitiatorAdapter_QueryInitiatorPortals IVdsIscsiInitiatorAdapter_LoginToTarget IVdsIscsiInitiatorAdapter_LogoutFromTarget
            IVdsIscsiInitiatorPortal_GetProperties IVdsIscsiInitiatorPortal_GetInitiatorAdapter IVdsIscsiInitiatorPortal_SetIpsecTunnelAddress IVdsIscsiInitiatorPortal_GetIpsecSecurity IVdsIscsiInitiatorPortal_SetIpsecSecurity
            IVdsIscsiPortal_GetProperties IVdsIscsiPortal_GetSubSystem IVdsIscsiPortal_QueryAssociatedPortalGroups IVdsIscsiPortal_SetStatus IVdsIscsiPortal_SetIpsecTunnelAddress IVdsIscsiPortal_GetIpsecSecurity IVdsIscsiPortal_SetIpsecSecurity
            IVdsIscsiPortalGroup_GetProperties IVdsIscsiPortalGroup_GetTarget IVdsIscsiPortalGroup_QueryAssociatedPortals IVdsIscsiPortalGroup_AddPortal IVdsIscsiPortalGroup_RemovePortal IVdsIscsiPortalGroup_Delete
            IVdsIscsiPortalLocal_SetIpsecSecurityLocal
            IVdsIscsiTarget_GetProperties IVdsIscsiTarget_GetSubSystem IVdsIscsiTarget_QueryPortalGroups IVdsIscsiTarget_QueryAssociatedLuns IVdsIscsiTarget_CreatePortalGroup IVdsIscsiTarget_Delete IVdsIscsiTarget_SetFriendlyName IVdsIscsiTarget_SetSharedSecret IVdsIscsiTarget_RememberInitiatorSharedSecret IVdsIscsiTarget_GetConnectedInitiators
            IVdsLun_GetProperties IVdsLun_GetSubSystem IVdsLun_GetIdentificationData IVdsLun_QueryActiveControllers IVdsLun_Extend IVdsLun_Shrink IVdsLun_QueryPlexes IVdsLun_AddPlex IVdsLun_RemovePlex IVdsLun_Recover IVdsLun_SetMask IVdsLun_Delete IVdsLun_AssociateControllers IVdsLun_QueryHints IVdsLun_ApplyHints IVdsLun_SetStatus IVdsLun_QueryMaxLunExtendSize
            IVdsLun2_QueryHints2 IVdsLun2_ApplyHints2
            IVdsLunControllerPorts_AssociateControllerPorts IVdsLunControllerPorts_QueryActiveControllerPorts
            IVdsLunIscsi_AssociateTargets IVdsLunIscsi_QueryAssociatedTargets
            IVdsLunMpio_GetPathInfo IVdsLunMpio_GetLoadBalancePolicy IVdsLunMpio_SetLoadBalancePolicy IVdsLunMpio_GetSupportedLbPolicies
            IVdsLunNaming_SetFriendlyName
            IVdsLunNumber_GetLunNumber
            IVdsLunPlex_GetProperties IVdsLunPlex_GetLun IVdsLunPlex_QueryExtents IVdsLunPlex_QueryHints IVdsLunPlex_ApplyHints
            IVdsMaintenance_StartMaintenance IVdsMaintenance_StopMaintenance IVdsMaintenance_PulseMaintenance
            IVdsOpenVDisk_Attach IVdsOpenVDisk_Detach IVdsOpenVDisk_DetachAndDelete IVdsOpenVDisk_Compact IVdsOpenVDisk_Merge IVdsOpenVDisk_Expand
            IVdsPack_GetProperties IVdsPack_GetProvider IVdsPack_QueryVolumes IVdsPack_QueryDisks IVdsPack_CreateVolume IVdsPack_AddDisk IVdsPack_MigrateDisks IVdsPack_ReplaceDisk IVdsPack_RemoveMissingDisk IVdsPack_Recover
            IVdsPack2_CreateVolume2
            IVdsProvider_GetProperties
            IVdsProviderPrivate_GetObject IVdsProviderPrivate_OnLoad IVdsProviderPrivate_OnUnload
            IVdsProviderSupport_GetVersionSupport
            IVdsRemovable_QueryMedia IVdsRemovable_Eject
            IVdsService_IsServiceReady IVdsService_WaitForServiceReady IVdsService_GetProperties IVdsService_QueryProviders IVdsService_QueryMaskedDisks IVdsService_QueryUnallocatedDisks IVdsService_GetObject IVdsService_QueryDriveLetters IVdsService_QueryFileSystemTypes IVdsService_Reenumerate IVdsService_Refresh IVdsService_CleanupObsoleteMountPoints IVdsService_Advise IVdsService_Unadvise IVdsService_Reboot IVdsService_SetFlags IVdsService_ClearFlags
            IVdsServiceHba_QueryHbaPorts
            IVdsServiceInitialization_Initialize
            IVdsServiceIscsi_GetInitiatorName IVdsServiceIscsi_QueryInitiatorAdapters IVdsServiceIscsi_SetIpsecGroupPresharedKey IVdsServiceIscsi_SetAllIpsecTunnelAddresses IVdsServiceIscsi_SetAllIpsecSecurity IVdsServiceIscsi_SetInitiatorSharedSecret IVdsServiceIscsi_RememberTargetSharedSecret
            IVdsServiceLoader_LoadService
            IVdsServiceSAN_GetSANPolicy IVdsServiceSAN_SetSANPolicy
            IVdsServiceSw_GetDiskObject
            IVdsServiceUninstallDisk_GetDiskIdFromLunInfo IVdsServiceUninstallDisk_UninstallDisks
            IVdsStoragePool_GetProvider IVdsStoragePool_GetProperties IVdsStoragePool_GetAttributes IVdsStoragePool_QueryDriveExtents IVdsStoragePool_QueryAllocatedLuns IVdsStoragePool_QueryAllocatedStoragePools
            IVdsSubSystem_GetProperties IVdsSubSystem_GetProvider IVdsSubSystem_QueryControllers IVdsSubSystem_QueryLuns IVdsSubSystem_QueryDrives IVdsSubSystem_GetDrive IVdsSubSystem_Reenumerate IVdsSubSystem_SetControllerStatus IVdsSubSystem_CreateLun IVdsSubSystem_ReplaceDrive IVdsSubSystem_SetStatus IVdsSubSystem_QueryMaxLunCreateSize
            IVdsSubSystem2_GetProperties2 IVdsSubSystem2_GetDrive2 IVdsSubSystem2_CreateLun2 IVdsSubSystem2_QueryMaxLunCreateSize2
            IVdsSubSystemImportTarget_GetImportTarget IVdsSubSystemImportTarget_SetImportTarget
            IVdsSubSystemInterconnect_GetSupportedInterconnects
            IVdsSubSystemIscsi_QueryTargets IVdsSubSystemIscsi_QueryPortals IVdsSubSystemIscsi_CreateTarget IVdsSubSystemIscsi_SetIpsecGroupPresharedKey
            IVdsSubSystemNaming_SetFriendlyName
            IVdsSwProvider_QueryPacks IVdsSwProvider_CreatePack
            IVdsVDisk_Open IVdsVDisk_GetProperties IVdsVDisk_GetHostVolume IVdsVDisk_GetDeviceName
            IVdsVdProvider_QueryVDisks IVdsVdProvider_CreateVDisk IVdsVdProvider_AddVDisk IVdsVdProvider_GetDiskFromVDisk IVdsVdProvider_GetVDiskFromDisk
            IVdsVolume_GetProperties IVdsVolume_GetPack IVdsVolume_QueryPlexes IVdsVolume_Extend IVdsVolume_Shrink IVdsVolume_AddPlex IVdsVolume_BreakPlex IVdsVolume_RemovePlex IVdsVolume_Delete IVdsVolume_SetFlags IVdsVolume_ClearFlags
            IVdsVolume2_GetProperties2
            IVdsVolumeMF_GetFileSystemProperties IVdsVolumeMF_Format IVdsVolumeMF_AddAccessPath IVdsVolumeMF_QueryAccessPaths IVdsVolumeMF_QueryReparsePoints IVdsVolumeMF_DeleteAccessPath IVdsVolumeMF_Mount IVdsVolumeMF_Dismount IVdsVolumeMF_SetFileSystemFlags IVdsVolumeMF_ClearFileSystemFlags
            IVdsVolumeMF2_GetFileSystemTypeName IVdsVolumeMF2_QueryFileSystemFormatSupport IVdsVolumeMF2_FormatEx
            IVdsVolumeMF3_QueryVolumeGuidPathnames IVdsVolumeMF3_FormatEx2 IVdsVolumeMF3_OfflineVolume
            IVdsVolumeOnline_Online
            IVdsVolumePlex_GetProperties IVdsVolumePlex_GetVolume IVdsVolumePlex_QueryExtents IVdsVolumePlex_Repair
            IVdsVolumeShrink_QueryMaxReclaimableBytes IVdsVolumeShrink_Shrink
        """,
    },
    "tests/windows_system_contacts_com_contracts_api.rs": {
        "contacts_com_contract_vtables_dispatch_all_methods": """
            IContact_GetContactID IContact_GetPath IContact_CommitChanges
            IContactAggregationAggregate_Save IContactAggregationAggregate_GetComponentItems IContactAggregationAggregate_Link IContactAggregationAggregate_get_Groups IContactAggregationAggregate_get_AntiLink IContactAggregationAggregate_put_AntiLink IContactAggregationAggregate_get_FavoriteOrder IContactAggregationAggregate_put_FavoriteOrder IContactAggregationAggregate_get_Id
            IContactAggregationAggregateCollection_FindFirst IContactAggregationAggregateCollection_FindFirstByAntiLinkId IContactAggregationAggregateCollection_FindNext IContactAggregationAggregateCollection_get_Count
            IContactAggregationContact_Delete IContactAggregationContact_Save IContactAggregationContact_MoveToAggregate IContactAggregationContact_Unlink IContactAggregationContact_get_AccountId IContactAggregationContact_put_AccountId IContactAggregationContact_get_AggregateId IContactAggregationContact_get_Id IContactAggregationContact_get_IsMe IContactAggregationContact_get_IsExternal IContactAggregationContact_get_NetworkSourceId IContactAggregationContact_put_NetworkSourceId IContactAggregationContact_get_NetworkSourceIdString IContactAggregationContact_put_NetworkSourceIdString IContactAggregationContact_get_RemoteObjectId IContactAggregationContact_put_RemoteObjectId IContactAggregationContact_get_SyncIdentityHash IContactAggregationContact_put_SyncIdentityHash
            IContactAggregationContactCollection_FindFirst IContactAggregationContactCollection_FindNext IContactAggregationContactCollection_FindFirstByIdentityHash IContactAggregationContactCollection_get_Count IContactAggregationContactCollection_FindFirstByRemoteId
            IContactAggregationGroup_Delete IContactAggregationGroup_Save IContactAggregationGroup_Add IContactAggregationGroup_Remove IContactAggregationGroup_get_Members IContactAggregationGroup_get_GlobalObjectId IContactAggregationGroup_put_GlobalObjectId IContactAggregationGroup_get_Id IContactAggregationGroup_get_Name IContactAggregationGroup_put_Name
            IContactAggregationGroupCollection_FindFirst IContactAggregationGroupCollection_FindFirstByGlobalObjectId IContactAggregationGroupCollection_FindNext IContactAggregationGroupCollection_get_Count
            IContactAggregationLink_Delete IContactAggregationLink_Save IContactAggregationLink_get_AccountId IContactAggregationLink_put_AccountId IContactAggregationLink_get_Id IContactAggregationLink_get_IsLinkResolved IContactAggregationLink_put_IsLinkResolved IContactAggregationLink_get_NetworkSourceIdString IContactAggregationLink_put_NetworkSourceIdString IContactAggregationLink_get_RemoteObjectId IContactAggregationLink_put_RemoteObjectId IContactAggregationLink_get_ServerPerson IContactAggregationLink_put_ServerPerson IContactAggregationLink_get_ServerPersonBaseline IContactAggregationLink_put_ServerPersonBaseline IContactAggregationLink_get_SyncIdentityHash IContactAggregationLink_put_SyncIdentityHash
            IContactAggregationLinkCollection_FindFirst IContactAggregationLinkCollection_FindFirstByRemoteId IContactAggregationLinkCollection_FindNext IContactAggregationLinkCollection_get_Count
            IContactAggregationManager_GetVersionInfo IContactAggregationManager_CreateOrOpenGroup IContactAggregationManager_CreateExternalContact IContactAggregationManager_CreateServerPerson IContactAggregationManager_CreateServerContactLink IContactAggregationManager_Flush IContactAggregationManager_OpenAggregateContact IContactAggregationManager_OpenContact IContactAggregationManager_OpenServerContactLink IContactAggregationManager_OpenServerPerson IContactAggregationManager_get_Contacts IContactAggregationManager_get_AggregateContacts IContactAggregationManager_get_Groups IContactAggregationManager_get_ServerPersons IContactAggregationManager_get_ServerContactLinks
            IContactAggregationServerPerson_Delete IContactAggregationServerPerson_Save IContactAggregationServerPerson_get_AggregateId IContactAggregationServerPerson_put_AggregateId IContactAggregationServerPerson_get_AntiLink IContactAggregationServerPerson_put_AntiLink IContactAggregationServerPerson_get_AntiLinkBaseline IContactAggregationServerPerson_put_AntiLinkBaseline IContactAggregationServerPerson_get_FavoriteOrder IContactAggregationServerPerson_put_FavoriteOrder IContactAggregationServerPerson_get_FavoriteOrderBaseline IContactAggregationServerPerson_put_FavoriteOrderBaseline IContactAggregationServerPerson_get_Groups IContactAggregationServerPerson_put_Groups IContactAggregationServerPerson_get_GroupsBaseline IContactAggregationServerPerson_put_GroupsBaseline IContactAggregationServerPerson_get_Id IContactAggregationServerPerson_get_IsTombstone IContactAggregationServerPerson_put_IsTombstone IContactAggregationServerPerson_get_LinkedAggregateId IContactAggregationServerPerson_put_LinkedAggregateId IContactAggregationServerPerson_get_ObjectId IContactAggregationServerPerson_put_ObjectId
            IContactAggregationServerPersonCollection_FindFirst IContactAggregationServerPersonCollection_FindFirstByServerId IContactAggregationServerPersonCollection_FindFirstByAggregateId IContactAggregationServerPersonCollection_FindFirstByLinkedAggregateId IContactAggregationServerPersonCollection_FindNext IContactAggregationServerPersonCollection_get_Count
            IContactCollection_Reset IContactCollection_Next IContactCollection_GetCurrent
            IContactManager_Initialize IContactManager_Load IContactManager_MergeContactIDs IContactManager_GetMeContact IContactManager_SetMeContact IContactManager_GetContactCollection
            IContactProperties_GetString IContactProperties_GetDate IContactProperties_GetBinary IContactProperties_GetLabels IContactProperties_SetString IContactProperties_SetDate IContactProperties_SetBinary IContactProperties_SetLabels IContactProperties_CreateArrayNode IContactProperties_DeleteProperty IContactProperties_DeleteArrayNode IContactProperties_DeleteLabels IContactProperties_GetPropertyCollection
            IContactPropertyCollection_Reset IContactPropertyCollection_Next IContactPropertyCollection_GetPropertyName IContactPropertyCollection_GetPropertyType IContactPropertyCollection_GetPropertyVersion IContactPropertyCollection_GetPropertyModificationDate IContactPropertyCollection_GetPropertyArrayElementID
        """,
    },
    "tests/windows_system_dtc_api.rs": {
        "DtcGetTransactionManager": "DtcGetTransactionManager",
        "DtcGetTransactionManagerC": "DtcGetTransactionManagerC",
        "DtcGetTransactionManagerExA": "DtcGetTransactionManagerExA",
        "DtcGetTransactionManagerExW": "DtcGetTransactionManagerExW",
    },
    "tests/windows_system_dtc_com_contracts_api.rs": {
        "dtc_com_contract_vtables_dispatch_all_methods": """
            IDtcLuConfigure_Add IDtcLuConfigure_Delete
            IDtcLuRecoveryFactory_Create
            IDtcLuRecoveryInitiatedByDtc_GetWork
            IDtcLuRecoveryInitiatedByDtcStatusWork_HandleCheckLuStatus
            IDtcLuRecoveryInitiatedByDtcTransWork_GetLogNameSizes IDtcLuRecoveryInitiatedByDtcTransWork_GetOurXln IDtcLuRecoveryInitiatedByDtcTransWork_HandleConfirmationFromOurXln IDtcLuRecoveryInitiatedByDtcTransWork_HandleTheirXlnResponse IDtcLuRecoveryInitiatedByDtcTransWork_HandleErrorFromOurXln IDtcLuRecoveryInitiatedByDtcTransWork_CheckForCompareStates IDtcLuRecoveryInitiatedByDtcTransWork_GetOurTransIdSize IDtcLuRecoveryInitiatedByDtcTransWork_GetOurCompareStates IDtcLuRecoveryInitiatedByDtcTransWork_HandleTheirCompareStatesResponse IDtcLuRecoveryInitiatedByDtcTransWork_HandleErrorFromOurCompareStates IDtcLuRecoveryInitiatedByDtcTransWork_ConversationLost IDtcLuRecoveryInitiatedByDtcTransWork_GetRecoverySeqNum IDtcLuRecoveryInitiatedByDtcTransWork_ObsoleteRecoverySeqNum
            IDtcLuRecoveryInitiatedByLu_GetObjectToHandleWorkFromLu
            IDtcLuRecoveryInitiatedByLuWork_HandleTheirXln IDtcLuRecoveryInitiatedByLuWork_GetOurLogNameSize IDtcLuRecoveryInitiatedByLuWork_GetOurXln IDtcLuRecoveryInitiatedByLuWork_HandleConfirmationOfOurXln IDtcLuRecoveryInitiatedByLuWork_HandleTheirCompareStates IDtcLuRecoveryInitiatedByLuWork_HandleConfirmationOfOurCompareStates IDtcLuRecoveryInitiatedByLuWork_HandleErrorFromOurCompareStates IDtcLuRecoveryInitiatedByLuWork_ConversationLost
            IDtcLuRmEnlistment_Unplug IDtcLuRmEnlistment_BackedOut IDtcLuRmEnlistment_BackOut IDtcLuRmEnlistment_Committed IDtcLuRmEnlistment_Forget IDtcLuRmEnlistment_RequestCommit
            IDtcLuRmEnlistmentFactory_Create
            IDtcLuRmEnlistmentSink_AckUnplug IDtcLuRmEnlistmentSink_TmDown IDtcLuRmEnlistmentSink_SessionLost IDtcLuRmEnlistmentSink_BackedOut IDtcLuRmEnlistmentSink_BackOut IDtcLuRmEnlistmentSink_Committed IDtcLuRmEnlistmentSink_Forget IDtcLuRmEnlistmentSink_Prepare IDtcLuRmEnlistmentSink_RequestCommit
            IDtcLuSubordinateDtc_Unplug IDtcLuSubordinateDtc_BackedOut IDtcLuSubordinateDtc_BackOut IDtcLuSubordinateDtc_Committed IDtcLuSubordinateDtc_Forget IDtcLuSubordinateDtc_Prepare IDtcLuSubordinateDtc_RequestCommit
            IDtcLuSubordinateDtcFactory_Create
            IDtcLuSubordinateDtcSink_AckUnplug IDtcLuSubordinateDtcSink_TmDown IDtcLuSubordinateDtcSink_SessionLost IDtcLuSubordinateDtcSink_BackedOut IDtcLuSubordinateDtcSink_BackOut IDtcLuSubordinateDtcSink_Committed IDtcLuSubordinateDtcSink_Forget IDtcLuSubordinateDtcSink_RequestCommit
            IDtcNetworkAccessConfig_GetAnyNetworkAccess IDtcNetworkAccessConfig_SetAnyNetworkAccess IDtcNetworkAccessConfig_GetNetworkAdministrationAccess IDtcNetworkAccessConfig_SetNetworkAdministrationAccess IDtcNetworkAccessConfig_GetNetworkTransactionAccess IDtcNetworkAccessConfig_SetNetworkTransactionAccess IDtcNetworkAccessConfig_GetNetworkClientAccess IDtcNetworkAccessConfig_SetNetworkClientAccess IDtcNetworkAccessConfig_GetNetworkTIPAccess IDtcNetworkAccessConfig_SetNetworkTIPAccess IDtcNetworkAccessConfig_GetXAAccess IDtcNetworkAccessConfig_SetXAAccess IDtcNetworkAccessConfig_RestartDtcService
            IDtcNetworkAccessConfig2_GetNetworkInboundAccess IDtcNetworkAccessConfig2_GetNetworkOutboundAccess IDtcNetworkAccessConfig2_SetNetworkInboundAccess IDtcNetworkAccessConfig2_SetNetworkOutboundAccess IDtcNetworkAccessConfig2_GetAuthenticationLevel IDtcNetworkAccessConfig2_SetAuthenticationLevel
            IDtcNetworkAccessConfig3_GetLUAccess IDtcNetworkAccessConfig3_SetLUAccess
            IDtcToXaHelper_Close IDtcToXaHelper_TranslateTridToXid
            IDtcToXaHelperFactory_Create
            IDtcToXaHelperSinglePipe_XARMCreate IDtcToXaHelperSinglePipe_ConvertTridToXID IDtcToXaHelperSinglePipe_EnlistWithRM IDtcToXaHelperSinglePipe_ReleaseRMCookie
            IDtcToXaMapper_RequestNewResourceManager IDtcToXaMapper_TranslateTridToXid IDtcToXaMapper_EnlistResourceManager IDtcToXaMapper_ReleaseResourceManager
            IGetDispenser_GetDispenser
            IKernelTransaction_GetHandle
            ILastResourceManager_TransactionCommitted ILastResourceManager_RecoveryDone
            IPrepareInfo_GetPrepareInfoSize IPrepareInfo_GetPrepareInfo
            IPrepareInfo2_GetPrepareInfoSize IPrepareInfo2_GetPrepareInfo
            IRMHelper_RMCount IRMHelper_RMInfo
            IResourceManager_Enlist IResourceManager_Reenlist IResourceManager_ReenlistmentComplete IResourceManager_GetDistributedTransactionManager
            IResourceManager2_Enlist2 IResourceManager2_Reenlist2
            IResourceManagerFactory_Create
            IResourceManagerFactory2_CreateEx
            IResourceManagerRejoinable_Rejoin
            IResourceManagerSink_TMDown
            ITipHelper_Pull ITipHelper_PullAsync ITipHelper_GetLocalTmUrl
            ITipPullSink_PullComplete
            ITipTransaction_Push ITipTransaction_GetTransactionUrl
            ITmNodeName_GetNodeNameSize ITmNodeName_GetNodeName
            ITransaction_Commit ITransaction_Abort ITransaction_GetTransactionInfo
            ITransaction2_GetTransactionInfo2
            ITransactionCloner_CloneWithCommitDisabled
            ITransactionDispenser_GetOptionsObject ITransactionDispenser_BeginTransaction
            ITransactionEnlistmentAsync_PrepareRequestDone ITransactionEnlistmentAsync_CommitRequestDone ITransactionEnlistmentAsync_AbortRequestDone
            ITransactionExport_Export ITransactionExport_GetTransactionCookie
            ITransactionExportFactory_GetRemoteClassId ITransactionExportFactory_Create
            ITransactionImport_Import
            ITransactionImportWhereabouts_GetWhereaboutsSize ITransactionImportWhereabouts_GetWhereabouts
            ITransactionLastEnlistmentAsync_TransactionOutcome
            ITransactionLastResourceAsync_DelegateCommit ITransactionLastResourceAsync_ForgetRequest
            ITransactionOptions_SetOptions ITransactionOptions_GetOptions
            ITransactionOutcomeEvents_Committed ITransactionOutcomeEvents_Aborted ITransactionOutcomeEvents_HeuristicDecision ITransactionOutcomeEvents_Indoubt
            ITransactionPhase0EnlistmentAsync_Enable ITransactionPhase0EnlistmentAsync_WaitForEnlistment ITransactionPhase0EnlistmentAsync_Phase0Done ITransactionPhase0EnlistmentAsync_Unenlist ITransactionPhase0EnlistmentAsync_GetTransaction
            ITransactionPhase0Factory_Create
            ITransactionPhase0NotifyAsync_Phase0Request ITransactionPhase0NotifyAsync_EnlistCompleted
            ITransactionReceiver_UnmarshalPropagationToken ITransactionReceiver_GetReturnTokenSize ITransactionReceiver_MarshalReturnToken ITransactionReceiver_Reset
            ITransactionReceiverFactory_Create
            ITransactionResource_PrepareRequest ITransactionResource_CommitRequest ITransactionResource_AbortRequest ITransactionResource_TMDown
            ITransactionResourceAsync_PrepareRequest ITransactionResourceAsync_CommitRequest ITransactionResourceAsync_AbortRequest ITransactionResourceAsync_TMDown
            ITransactionTransmitter_Set ITransactionTransmitter_GetPropagationTokenSize ITransactionTransmitter_MarshalPropagationToken ITransactionTransmitter_UnmarshalReturnToken ITransactionTransmitter_Reset
            ITransactionTransmitterFactory_Create
            ITransactionVoterBallotAsync2_VoteRequestDone
            ITransactionVoterFactory2_Create
            ITransactionVoterNotifyAsync2_VoteRequest
            IXAConfig_Initialize IXAConfig_Terminate
            IXAObtainRMInfo_ObtainRMInfo
            IXATransLookup_Lookup
            IXATransLookup2_Lookup
        """,
    },
    "tests/windows_network_mobile_broadband_com_contracts_api.rs": {
        "mobile_broadband_com_contract_vtables_dispatch_all_methods": """
            IMbnConnection_get_ConnectionID IMbnConnection_get_InterfaceID IMbnConnection_Connect IMbnConnection_Disconnect IMbnConnection_GetConnectionState IMbnConnection_GetVoiceCallState IMbnConnection_GetActivationNetworkError
            IMbnConnectionContext_GetProvisionedContexts IMbnConnectionContext_SetProvisionedContext
            IMbnConnectionContextEvents_OnProvisionedContextListChange IMbnConnectionContextEvents_OnSetProvisionedContextComplete
            IMbnConnectionEvents_OnConnectComplete IMbnConnectionEvents_OnDisconnectComplete IMbnConnectionEvents_OnConnectStateChange IMbnConnectionEvents_OnVoiceCallStateChange
            IMbnConnectionManager_GetConnection IMbnConnectionManager_GetConnections
            IMbnConnectionManagerEvents_OnConnectionArrival IMbnConnectionManagerEvents_OnConnectionRemoval
            IMbnConnectionProfile_GetProfileXmlData IMbnConnectionProfile_UpdateProfile IMbnConnectionProfile_Delete
            IMbnConnectionProfileEvents_OnProfileUpdate
            IMbnConnectionProfileManager_GetConnectionProfiles IMbnConnectionProfileManager_GetConnectionProfile IMbnConnectionProfileManager_CreateConnectionProfile
            IMbnConnectionProfileManagerEvents_OnConnectionProfileArrival IMbnConnectionProfileManagerEvents_OnConnectionProfileRemoval
            IMbnDeviceService_QuerySupportedCommands IMbnDeviceService_OpenCommandSession IMbnDeviceService_CloseCommandSession IMbnDeviceService_SetCommand IMbnDeviceService_QueryCommand IMbnDeviceService_OpenDataSession IMbnDeviceService_CloseDataSession IMbnDeviceService_WriteData IMbnDeviceService_get_InterfaceID IMbnDeviceService_get_DeviceServiceID IMbnDeviceService_get_IsCommandSessionOpen IMbnDeviceService_get_IsDataSessionOpen
            IMbnDeviceServiceStateEvents_OnSessionsStateChange
            IMbnDeviceServicesContext_EnumerateDeviceServices IMbnDeviceServicesContext_GetDeviceService IMbnDeviceServicesContext_get_MaxCommandSize IMbnDeviceServicesContext_get_MaxDataSize
            IMbnDeviceServicesEvents_OnQuerySupportedCommandsComplete IMbnDeviceServicesEvents_OnOpenCommandSessionComplete IMbnDeviceServicesEvents_OnCloseCommandSessionComplete IMbnDeviceServicesEvents_OnSetCommandComplete IMbnDeviceServicesEvents_OnQueryCommandComplete IMbnDeviceServicesEvents_OnEventNotification IMbnDeviceServicesEvents_OnOpenDataSessionComplete IMbnDeviceServicesEvents_OnCloseDataSessionComplete IMbnDeviceServicesEvents_OnWriteDataComplete IMbnDeviceServicesEvents_OnReadData IMbnDeviceServicesEvents_OnInterfaceStateChange
            IMbnDeviceServicesManager_GetDeviceServicesContext
            IMbnInterface_get_InterfaceID IMbnInterface_GetInterfaceCapability IMbnInterface_GetSubscriberInformation IMbnInterface_GetReadyState IMbnInterface_InEmergencyMode IMbnInterface_GetHomeProvider IMbnInterface_GetPreferredProviders IMbnInterface_SetPreferredProviders IMbnInterface_GetVisibleProviders IMbnInterface_ScanNetwork IMbnInterface_GetConnection
            IMbnInterfaceEvents_OnInterfaceCapabilityAvailable IMbnInterfaceEvents_OnSubscriberInformationChange IMbnInterfaceEvents_OnReadyStateChange IMbnInterfaceEvents_OnEmergencyModeChange IMbnInterfaceEvents_OnHomeProviderAvailable IMbnInterfaceEvents_OnPreferredProvidersChange IMbnInterfaceEvents_OnSetPreferredProvidersComplete IMbnInterfaceEvents_OnScanNetworkComplete
            IMbnInterfaceManager_GetInterface IMbnInterfaceManager_GetInterfaces
            IMbnInterfaceManagerEvents_OnInterfaceArrival IMbnInterfaceManagerEvents_OnInterfaceRemoval
            IMbnMultiCarrier_SetHomeProvider IMbnMultiCarrier_GetPreferredProviders IMbnMultiCarrier_GetVisibleProviders IMbnMultiCarrier_GetSupportedCellularClasses IMbnMultiCarrier_GetCurrentCellularClass IMbnMultiCarrier_ScanNetwork
            IMbnMultiCarrierEvents_OnSetHomeProviderComplete IMbnMultiCarrierEvents_OnCurrentCellularClassChange IMbnMultiCarrierEvents_OnPreferredProvidersChange IMbnMultiCarrierEvents_OnScanNetworkComplete IMbnMultiCarrierEvents_OnInterfaceCapabilityChange
            IMbnPin_get_PinType IMbnPin_get_PinFormat IMbnPin_get_PinLengthMin IMbnPin_get_PinLengthMax IMbnPin_get_PinMode IMbnPin_Enable IMbnPin_Disable IMbnPin_Enter IMbnPin_Change IMbnPin_Unblock IMbnPin_GetPinManager
            IMbnPinEvents_OnEnableComplete IMbnPinEvents_OnDisableComplete IMbnPinEvents_OnEnterComplete IMbnPinEvents_OnChangeComplete IMbnPinEvents_OnUnblockComplete
            IMbnPinManager_GetPinList IMbnPinManager_GetPin IMbnPinManager_GetPinState
            IMbnPinManagerEvents_OnPinListAvailable IMbnPinManagerEvents_OnGetPinStateComplete
            IMbnRadio_get_SoftwareRadioState IMbnRadio_get_HardwareRadioState IMbnRadio_SetSoftwareRadioState
            IMbnRadioEvents_OnRadioStateChange IMbnRadioEvents_OnSetSoftwareRadioStateComplete
            IMbnRegistration_GetRegisterState IMbnRegistration_GetRegisterMode IMbnRegistration_GetProviderID IMbnRegistration_GetProviderName IMbnRegistration_GetRoamingText IMbnRegistration_GetAvailableDataClasses IMbnRegistration_GetCurrentDataClass IMbnRegistration_GetRegistrationNetworkError IMbnRegistration_GetPacketAttachNetworkError IMbnRegistration_SetRegisterMode
            IMbnRegistrationEvents_OnRegisterModeAvailable IMbnRegistrationEvents_OnRegisterStateChange IMbnRegistrationEvents_OnPacketServiceStateChange IMbnRegistrationEvents_OnSetRegisterModeComplete
            IMbnServiceActivation_Activate
            IMbnServiceActivationEvents_OnActivationComplete
            IMbnSignal_GetSignalStrength IMbnSignal_GetSignalError
            IMbnSignalEvents_OnSignalStateChange
            IMbnSms_GetSmsConfiguration IMbnSms_SetSmsConfiguration IMbnSms_SmsSendPdu IMbnSms_SmsSendCdma IMbnSms_SmsSendCdmaPdu IMbnSms_SmsRead IMbnSms_SmsDelete IMbnSms_GetSmsStatus
            IMbnSmsConfiguration_get_ServiceCenterAddress IMbnSmsConfiguration_put_ServiceCenterAddress IMbnSmsConfiguration_get_MaxMessageIndex IMbnSmsConfiguration_get_CdmaShortMsgSize IMbnSmsConfiguration_get_SmsFormat IMbnSmsConfiguration_put_SmsFormat
            IMbnSmsEvents_OnSmsConfigurationChange IMbnSmsEvents_OnSetSmsConfigurationComplete IMbnSmsEvents_OnSmsSendComplete IMbnSmsEvents_OnSmsReadComplete IMbnSmsEvents_OnSmsNewClass0Message IMbnSmsEvents_OnSmsDeleteComplete IMbnSmsEvents_OnSmsStatusChange
            IMbnSmsReadMsgPdu_get_Index IMbnSmsReadMsgPdu_get_Status IMbnSmsReadMsgPdu_get_PduData IMbnSmsReadMsgPdu_get_Message
            IMbnSmsReadMsgTextCdma_get_Index IMbnSmsReadMsgTextCdma_get_Status IMbnSmsReadMsgTextCdma_get_Address IMbnSmsReadMsgTextCdma_get_Timestamp IMbnSmsReadMsgTextCdma_get_EncodingID IMbnSmsReadMsgTextCdma_get_LanguageID IMbnSmsReadMsgTextCdma_get_SizeInCharacters IMbnSmsReadMsgTextCdma_get_Message
            IMbnSubscriberInformation_get_SubscriberID IMbnSubscriberInformation_get_SimIccID IMbnSubscriberInformation_get_TelephoneNumbers
            IMbnVendorSpecificEvents_OnEventNotification IMbnVendorSpecificEvents_OnSetVendorSpecificComplete
            IMbnVendorSpecificOperation_SetVendorSpecific
        """,
    },
    "tests/windows_system_wmi_api.rs": {
        "mi_application_initialize_v1_opens_and_closes": """
            MI_Application_InitializeV1
        """,
    },
    "tests/windows_system_wmi_com_contracts_api.rs": {
        "wmi_com_contract_vtables_dispatch_all_methods": """
            IEnumWbemClassObject_Reset IEnumWbemClassObject_Next IEnumWbemClassObject_NextAsync IEnumWbemClassObject_Clone IEnumWbemClassObject_Skip
            IMofCompiler_CompileFile IMofCompiler_CompileBuffer IMofCompiler_CreateBMOF
            ISWbemDateTime_get_Value ISWbemDateTime_put_Value ISWbemDateTime_get_Year ISWbemDateTime_put_Year ISWbemDateTime_get_YearSpecified ISWbemDateTime_put_YearSpecified ISWbemDateTime_get_Month ISWbemDateTime_put_Month ISWbemDateTime_get_MonthSpecified ISWbemDateTime_put_MonthSpecified ISWbemDateTime_get_Day ISWbemDateTime_put_Day ISWbemDateTime_get_DaySpecified ISWbemDateTime_put_DaySpecified ISWbemDateTime_get_Hours ISWbemDateTime_put_Hours ISWbemDateTime_get_HoursSpecified ISWbemDateTime_put_HoursSpecified ISWbemDateTime_get_Minutes ISWbemDateTime_put_Minutes ISWbemDateTime_get_MinutesSpecified ISWbemDateTime_put_MinutesSpecified ISWbemDateTime_get_Seconds ISWbemDateTime_put_Seconds ISWbemDateTime_get_SecondsSpecified ISWbemDateTime_put_SecondsSpecified ISWbemDateTime_get_Microseconds ISWbemDateTime_put_Microseconds ISWbemDateTime_get_MicrosecondsSpecified ISWbemDateTime_put_MicrosecondsSpecified ISWbemDateTime_get_UTC ISWbemDateTime_put_UTC ISWbemDateTime_get_UTCSpecified ISWbemDateTime_put_UTCSpecified ISWbemDateTime_get_IsInterval ISWbemDateTime_put_IsInterval ISWbemDateTime_GetVarDate ISWbemDateTime_SetVarDate ISWbemDateTime_GetFileTime ISWbemDateTime_SetFileTime
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            ISWbemEventSource_NextEvent ISWbemEventSource_get_Security_
            ISWbemLocator_ConnectServer ISWbemLocator_get_Security_
            ISWbemMethod_get_Name ISWbemMethod_get_Origin ISWbemMethod_get_InParameters ISWbemMethod_get_OutParameters ISWbemMethod_get_Qualifiers_
            ISWbemMethodSet_get__NewEnum ISWbemMethodSet_Item ISWbemMethodSet_get_Count
            ISWbemNamedValue_get_Value ISWbemNamedValue_put_Value ISWbemNamedValue_get_Name
            ISWbemNamedValueSet_get__NewEnum ISWbemNamedValueSet_Item ISWbemNamedValueSet_get_Count ISWbemNamedValueSet_Add ISWbemNamedValueSet_Remove ISWbemNamedValueSet_Clone ISWbemNamedValueSet_DeleteAll
            ISWbemObject_Put_ ISWbemObject_PutAsync_ ISWbemObject_Delete_ ISWbemObject_DeleteAsync_ ISWbemObject_Instances_ ISWbemObject_InstancesAsync_ ISWbemObject_Subclasses_ ISWbemObject_SubclassesAsync_ ISWbemObject_Associators_ ISWbemObject_AssociatorsAsync_ ISWbemObject_References_ ISWbemObject_ReferencesAsync_ ISWbemObject_ExecMethod_ ISWbemObject_ExecMethodAsync_ ISWbemObject_Clone_ ISWbemObject_GetObjectText_ ISWbemObject_SpawnDerivedClass_ ISWbemObject_SpawnInstance_ ISWbemObject_CompareTo_ ISWbemObject_get_Qualifiers_ ISWbemObject_get_Properties_ ISWbemObject_get_Methods_ ISWbemObject_get_Derivation_ ISWbemObject_get_Path_ ISWbemObject_get_Security_
            ISWbemObjectEx_Refresh_ ISWbemObjectEx_get_SystemProperties_ ISWbemObjectEx_GetText_ ISWbemObjectEx_SetFromText_
            ISWbemObjectPath_get_Path ISWbemObjectPath_put_Path ISWbemObjectPath_get_RelPath ISWbemObjectPath_put_RelPath ISWbemObjectPath_get_Server ISWbemObjectPath_put_Server ISWbemObjectPath_get_Namespace ISWbemObjectPath_put_Namespace ISWbemObjectPath_get_ParentNamespace ISWbemObjectPath_get_DisplayName ISWbemObjectPath_put_DisplayName ISWbemObjectPath_get_Class ISWbemObjectPath_put_Class ISWbemObjectPath_get_IsClass ISWbemObjectPath_SetAsClass ISWbemObjectPath_get_IsSingleton ISWbemObjectPath_SetAsSingleton ISWbemObjectPath_get_Keys ISWbemObjectPath_get_Security_ ISWbemObjectPath_get_Locale ISWbemObjectPath_put_Locale ISWbemObjectPath_get_Authority ISWbemObjectPath_put_Authority
            ISWbemObjectSet_get__NewEnum ISWbemObjectSet_Item ISWbemObjectSet_get_Count ISWbemObjectSet_get_Security_ ISWbemObjectSet_ItemIndex
            ISWbemPrivilege_get_IsEnabled ISWbemPrivilege_put_IsEnabled ISWbemPrivilege_get_Name ISWbemPrivilege_get_DisplayName ISWbemPrivilege_get_Identifier
            ISWbemPrivilegeSet_get__NewEnum ISWbemPrivilegeSet_Item ISWbemPrivilegeSet_get_Count ISWbemPrivilegeSet_Add ISWbemPrivilegeSet_Remove ISWbemPrivilegeSet_DeleteAll ISWbemPrivilegeSet_AddAsString
            ISWbemProperty_get_Value ISWbemProperty_put_Value ISWbemProperty_get_Name ISWbemProperty_get_IsLocal ISWbemProperty_get_Origin ISWbemProperty_get_CIMType ISWbemProperty_get_Qualifiers_ ISWbemProperty_get_IsArray
            ISWbemPropertySet_get__NewEnum ISWbemPropertySet_Item ISWbemPropertySet_get_Count ISWbemPropertySet_Add ISWbemPropertySet_Remove
            ISWbemQualifier_get_Value ISWbemQualifier_put_Value ISWbemQualifier_get_Name ISWbemQualifier_get_IsLocal ISWbemQualifier_get_PropagatesToSubclass ISWbemQualifier_put_PropagatesToSubclass ISWbemQualifier_get_PropagatesToInstance ISWbemQualifier_put_PropagatesToInstance ISWbemQualifier_get_IsOverridable ISWbemQualifier_put_IsOverridable ISWbemQualifier_get_IsAmended
            ISWbemQualifierSet_get__NewEnum ISWbemQualifierSet_Item ISWbemQualifierSet_get_Count ISWbemQualifierSet_Add ISWbemQualifierSet_Remove
            ISWbemRefreshableItem_get_Index ISWbemRefreshableItem_get_Refresher ISWbemRefreshableItem_get_IsSet ISWbemRefreshableItem_get_Object ISWbemRefreshableItem_get_ObjectSet ISWbemRefreshableItem_Remove
            ISWbemRefresher_get__NewEnum ISWbemRefresher_Item ISWbemRefresher_get_Count ISWbemRefresher_Add ISWbemRefresher_AddEnum ISWbemRefresher_Remove ISWbemRefresher_Refresh ISWbemRefresher_get_AutoReconnect ISWbemRefresher_put_AutoReconnect ISWbemRefresher_DeleteAll
            ISWbemSecurity_get_ImpersonationLevel ISWbemSecurity_put_ImpersonationLevel ISWbemSecurity_get_AuthenticationLevel ISWbemSecurity_put_AuthenticationLevel ISWbemSecurity_get_Privileges
            ISWbemServices_Get ISWbemServices_GetAsync ISWbemServices_Delete ISWbemServices_DeleteAsync ISWbemServices_InstancesOf ISWbemServices_InstancesOfAsync ISWbemServices_SubclassesOf ISWbemServices_SubclassesOfAsync ISWbemServices_ExecQuery ISWbemServices_ExecQueryAsync ISWbemServices_AssociatorsOf ISWbemServices_AssociatorsOfAsync ISWbemServices_ReferencesTo ISWbemServices_ReferencesToAsync ISWbemServices_ExecNotificationQuery ISWbemServices_ExecNotificationQueryAsync ISWbemServices_ExecMethod ISWbemServices_ExecMethodAsync ISWbemServices_get_Security_
            ISWbemServicesEx_Put ISWbemServicesEx_PutAsync
            ISWbemSink_Cancel
            IUnsecuredApartment_CreateObjectStub
            IWMIExtension_get_WMIObjectPath IWMIExtension_GetWMIObject IWMIExtension_GetWMIServices
            IWbemAddressResolution_Resolve
            IWbemBackupRestore_Backup IWbemBackupRestore_Restore
            IWbemBackupRestoreEx_Pause IWbemBackupRestoreEx_Resume
            IWbemCallResult_GetResultObject IWbemCallResult_GetResultString IWbemCallResult_GetResultServices IWbemCallResult_GetCallStatus
            IWbemClassObject_GetQualifierSet IWbemClassObject_Get IWbemClassObject_Put IWbemClassObject_Delete IWbemClassObject_GetNames IWbemClassObject_BeginEnumeration IWbemClassObject_Next IWbemClassObject_EndEnumeration IWbemClassObject_GetPropertyQualifierSet IWbemClassObject_Clone IWbemClassObject_GetObjectText IWbemClassObject_SpawnDerivedClass IWbemClassObject_SpawnInstance IWbemClassObject_CompareTo IWbemClassObject_GetPropertyOrigin IWbemClassObject_InheritsFrom IWbemClassObject_GetMethod IWbemClassObject_PutMethod IWbemClassObject_DeleteMethod IWbemClassObject_BeginMethodEnumeration IWbemClassObject_NextMethod IWbemClassObject_EndMethodEnumeration IWbemClassObject_GetMethodQualifierSet IWbemClassObject_GetMethodOrigin
            IWbemClientConnectionTransport_Open IWbemClientConnectionTransport_OpenAsync IWbemClientConnectionTransport_Cancel
            IWbemClientTransport_ConnectServer
            IWbemConfigureRefresher_AddObjectByPath IWbemConfigureRefresher_AddObjectByTemplate IWbemConfigureRefresher_AddRefresher IWbemConfigureRefresher_Remove IWbemConfigureRefresher_AddEnum
            IWbemConnectorLogin_ConnectorLogin
            IWbemConstructClassObject_SetInheritanceChain IWbemConstructClassObject_SetPropertyOrigin IWbemConstructClassObject_SetMethodOrigin IWbemConstructClassObject_SetServerNamespace
            IWbemContext_Clone IWbemContext_GetNames IWbemContext_BeginEnumeration IWbemContext_Next IWbemContext_EndEnumeration IWbemContext_SetValue IWbemContext_GetValue IWbemContext_DeleteValue IWbemContext_DeleteAll
            IWbemDecoupledBasicEventProvider_GetSink IWbemDecoupledBasicEventProvider_GetService
            IWbemDecoupledRegistrar_Register IWbemDecoupledRegistrar_UnRegister
            IWbemEventConsumerProvider_FindConsumer
            IWbemEventProvider_ProvideEvents
            IWbemEventProviderQuerySink_NewQuery IWbemEventProviderQuerySink_CancelQuery
            IWbemEventProviderSecurity_AccessCheck
            IWbemEventSink_SetSinkSecurity IWbemEventSink_IsActive IWbemEventSink_GetRestrictedSink IWbemEventSink_SetBatchingParameters
            IWbemObjectSink_Indicate IWbemObjectSink_SetStatus
            IWbemHiPerfEnum_AddObjects IWbemHiPerfEnum_RemoveObjects IWbemHiPerfEnum_GetObjects IWbemHiPerfEnum_RemoveAll
            IWbemHiPerfProvider_QueryInstances IWbemHiPerfProvider_CreateRefresher IWbemHiPerfProvider_CreateRefreshableObject IWbemHiPerfProvider_StopRefreshing IWbemHiPerfProvider_CreateRefreshableEnum IWbemHiPerfProvider_GetObjects
            IWbemLevel1Login_EstablishPosition IWbemLevel1Login_RequestChallenge IWbemLevel1Login_WBEMLogin IWbemLevel1Login_NTLMLogin
            IWbemLocator_ConnectServer
            IWbemObjectAccess_GetPropertyHandle IWbemObjectAccess_WritePropertyValue IWbemObjectAccess_ReadPropertyValue IWbemObjectAccess_ReadDWORD IWbemObjectAccess_WriteDWORD IWbemObjectAccess_ReadQWORD IWbemObjectAccess_WriteQWORD IWbemObjectAccess_GetPropertyInfoByHandle IWbemObjectAccess_Lock IWbemObjectAccess_Unlock
            IWbemObjectSinkEx_WriteMessage IWbemObjectSinkEx_WriteError IWbemObjectSinkEx_PromptUser IWbemObjectSinkEx_WriteProgress IWbemObjectSinkEx_WriteStreamParameter
            IWbemObjectTextSrc_GetText IWbemObjectTextSrc_CreateFromText
            IWbemPath_SetText IWbemPath_GetText IWbemPath_GetInfo IWbemPath_SetServer IWbemPath_GetServer IWbemPath_GetNamespaceCount IWbemPath_SetNamespaceAt IWbemPath_GetNamespaceAt IWbemPath_RemoveNamespaceAt IWbemPath_RemoveAllNamespaces IWbemPath_GetScopeCount IWbemPath_SetScope IWbemPath_SetScopeFromText IWbemPath_GetScope IWbemPath_GetScopeAsText IWbemPath_RemoveScope IWbemPath_RemoveAllScopes IWbemPath_SetClassName IWbemPath_GetClassName IWbemPath_GetKeyList IWbemPath_CreateClassPart IWbemPath_DeleteClassPart IWbemPath_IsRelative IWbemPath_IsRelativeOrChild IWbemPath_IsLocal IWbemPath_IsSameClassName
            IWbemPathKeyList_GetCount IWbemPathKeyList_SetKey IWbemPathKeyList_SetKey2 IWbemPathKeyList_GetKey IWbemPathKeyList_GetKey2 IWbemPathKeyList_RemoveKey IWbemPathKeyList_RemoveAllKeys IWbemPathKeyList_MakeSingleton IWbemPathKeyList_GetInfo IWbemPathKeyList_GetText
            IWbemPropertyProvider_GetProperty IWbemPropertyProvider_PutProperty
            IWbemProviderIdentity_SetRegistrationObject
            IWbemProviderInit_Initialize
            IWbemProviderInitSink_SetStatus
            IWbemQualifierSet_Get IWbemQualifierSet_Put IWbemQualifierSet_Delete IWbemQualifierSet_GetNames IWbemQualifierSet_BeginEnumeration IWbemQualifierSet_Next IWbemQualifierSet_EndEnumeration
            IWbemQuery_Empty IWbemQuery_SetLanguageFeatures IWbemQuery_TestLanguageFeatures IWbemQuery_Parse IWbemQuery_GetAnalysis IWbemQuery_FreeMemory IWbemQuery_GetQueryInfo
            IWbemRefresher_Refresh
            IWbemServices_OpenNamespace IWbemServices_CancelAsyncCall IWbemServices_QueryObjectSink IWbemServices_GetObject IWbemServices_GetObjectAsync IWbemServices_PutClass IWbemServices_PutClassAsync IWbemServices_DeleteClass IWbemServices_DeleteClassAsync IWbemServices_CreateClassEnum IWbemServices_CreateClassEnumAsync IWbemServices_PutInstance IWbemServices_PutInstanceAsync IWbemServices_DeleteInstance IWbemServices_DeleteInstanceAsync IWbemServices_CreateInstanceEnum IWbemServices_CreateInstanceEnumAsync IWbemServices_ExecQuery IWbemServices_ExecQueryAsync IWbemServices_ExecNotificationQuery IWbemServices_ExecNotificationQueryAsync IWbemServices_ExecMethod IWbemServices_ExecMethodAsync
            IWbemShutdown_Shutdown
            IWbemStatusCodeText_GetErrorCodeText IWbemStatusCodeText_GetFacilityCodeText
            IWbemTransport_Initialize
            IWbemUnboundObjectSink_IndicateToConsumer
            IWbemUnsecuredApartment_CreateSinkStub
        """,
    },
    "tests/windows_system_mmc_com_contracts_api.rs": {
        "mmc_com_contract_vtables_dispatch_all_methods": """
            Column_Name Column_get_Width Column_put_Width Column_get_DisplayPosition Column_put_DisplayPosition Column_get_Hidden Column_put_Hidden Column_SetAsSortColumn Column_IsSortColumn
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            Columns_Item Columns_get_Count Columns_get__NewEnum
            ContextMenu_get__NewEnum ContextMenu_get_Item ContextMenu_get_Count
            Document_Save Document_SaveAs Document_Close Document_get_Views Document_get_SnapIns Document_get_ActiveView Document_get_Name Document_put_Name Document_get_Location Document_get_IsSaved Document_get_Mode Document_put_Mode Document_get_RootNode Document_get_ScopeNamespace Document_CreateProperties Document_get_Application
            Extension_get_Name Extension_get_Vendor Extension_get_Version Extension_get_Extensions Extension_get_SnapinCLSID Extension_EnableAllExtensions Extension_Enable
            Extensions_get__NewEnum Extensions_Item Extensions_get_Count
            Frame_Maximize Frame_Minimize Frame_Restore Frame_get_Top Frame_put_Top Frame_get_Bottom Frame_put_Bottom Frame_get_Left Frame_put_Left Frame_get_Right Frame_put_Right
            IColumnData_SetColumnConfigData IColumnData_GetColumnConfigData IColumnData_SetColumnSortData IColumnData_GetColumnSortData
            IComponent_Initialize IComponent_Notify IComponent_Destroy IComponent_QueryDataObject IComponent_GetResultViewType IComponent_GetDisplayInfo IComponent_CompareObjects
            IComponent2_QueryDispatch IComponent2_GetResultViewType2 IComponent2_RestoreResultView
            IComponentData_Initialize IComponentData_CreateComponent IComponentData_Notify IComponentData_Destroy IComponentData_QueryDataObject IComponentData_GetDisplayInfo IComponentData_CompareObjects
            IComponentData2_QueryDispatch
            IConsole_SetHeader IConsole_SetToolbar IConsole_QueryResultView IConsole_QueryScopeImageList IConsole_QueryResultImageList IConsole_UpdateAllViews IConsole_MessageBox IConsole_QueryConsoleVerb IConsole_SelectScopeItem IConsole_GetMainWindow IConsole_NewWindow
            IConsole2_Expand IConsole2_IsTaskpadViewPreferred IConsole2_SetStatusText
            IConsole3_RenameScopeItem
            IConsoleNameSpace_InsertItem IConsoleNameSpace_DeleteItem IConsoleNameSpace_SetItem IConsoleNameSpace_GetItem IConsoleNameSpace_GetChildItem IConsoleNameSpace_GetNextItem IConsoleNameSpace_GetParentItem
            IConsoleNameSpace2_Expand IConsoleNameSpace2_AddExtension
            IConsolePower_SetExecutionState IConsolePower_ResetIdleTimer
            IConsolePowerSink_OnPowerBroadcast
            IConsoleVerb_GetVerbState IConsoleVerb_SetVerbState IConsoleVerb_SetDefaultVerb IConsoleVerb_GetDefaultVerb
            IContextMenuCallback_AddItem
            IContextMenuCallback2_AddItem
            IContextMenuProvider_EmptyMenuList IContextMenuProvider_AddPrimaryExtensionItems IContextMenuProvider_AddThirdPartyExtensionItems IContextMenuProvider_ShowContextMenu
            IControlbar_Create IControlbar_Attach IControlbar_Detach
            IDisplayHelp_ShowTopic
            IEnumTASK_Next IEnumTASK_Skip IEnumTASK_Reset IEnumTASK_Clone
            IExtendContextMenu_AddMenuItems IExtendContextMenu_Command
            IExtendControlbar_SetControlbar IExtendControlbar_ControlbarNotify
            IExtendPropertySheet_CreatePropertyPages IExtendPropertySheet_QueryPagesFor
            IExtendPropertySheet2_GetWatermarks
            IExtendTaskPad_TaskNotify IExtendTaskPad_EnumTasks IExtendTaskPad_GetTitle IExtendTaskPad_GetDescriptiveText IExtendTaskPad_GetBackground IExtendTaskPad_GetListPadInfo
            IExtendView_GetViews
            IHeaderCtrl_InsertColumn IHeaderCtrl_DeleteColumn IHeaderCtrl_SetColumnText IHeaderCtrl_GetColumnText IHeaderCtrl_SetColumnWidth IHeaderCtrl_GetColumnWidth
            IHeaderCtrl2_SetChangeTimeOut IHeaderCtrl2_SetColumnFilter IHeaderCtrl2_GetColumnFilter
            IImageList_ImageListSetIcon IImageList_ImageListSetStrip
            IMMCVersionInfo_GetMMCVersion
            IMenuButton_AddButton IMenuButton_SetButton IMenuButton_SetButtonState
            IMessageView_SetTitleText IMessageView_SetBodyText IMessageView_SetIcon IMessageView_Clear
            INodeProperties_GetProperty
            IPropertySheetCallback_AddPage IPropertySheetCallback_RemovePage
            IPropertySheetProvider_CreatePropertySheet IPropertySheetProvider_FindPropertySheet IPropertySheetProvider_AddPrimaryPages IPropertySheetProvider_AddExtensionPages IPropertySheetProvider_Show
            IRequiredExtensions_EnableAllExtensions IRequiredExtensions_GetFirstExtension IRequiredExtensions_GetNextExtension
            IResultData_InsertItem IResultData_DeleteItem IResultData_FindItemByLParam IResultData_DeleteAllRsltItems IResultData_SetItem IResultData_GetItem IResultData_GetNextItem IResultData_ModifyItemState IResultData_ModifyViewStyle IResultData_SetViewMode IResultData_GetViewMode IResultData_UpdateItem IResultData_Sort IResultData_SetDescBarText IResultData_SetItemCount
            IResultData2_RenameResultItem
            IResultDataCompare_Compare
            IResultDataCompareEx_Compare
            IResultOwnerData_FindItem IResultOwnerData_CacheHint IResultOwnerData_SortItems
            ISnapinAbout_GetSnapinDescription ISnapinAbout_GetProvider ISnapinAbout_GetSnapinVersion ISnapinAbout_GetSnapinImage ISnapinAbout_GetStaticFolderImage
            ISnapinHelp_GetHelpTopic
            ISnapinHelp2_GetLinkedTopics
            ISnapinProperties_Initialize ISnapinProperties_QueryPropertyNames ISnapinProperties_PropertiesChanged
            ISnapinPropertiesCallback_AddPropertyName
            IStringTable_AddString IStringTable_GetString IStringTable_GetStringLength IStringTable_DeleteString IStringTable_DeleteAllStrings IStringTable_FindString IStringTable_Enumerate
            IToolbar_AddBitmap IToolbar_AddButtons IToolbar_InsertButton IToolbar_DeleteButton IToolbar_GetButtonState IToolbar_SetButtonState
            IViewExtensionCallback_AddView
            MenuItem_get_DisplayName MenuItem_get_LanguageIndependentName MenuItem_get_Path MenuItem_get_LanguageIndependentPath MenuItem_Execute MenuItem_get_Enabled
            Node_get_Name Node_get_Property Node_get_Bookmark Node_IsScopeNode Node_get_Nodetype
            Nodes_get__NewEnum Nodes_Item Nodes_get_Count
            Properties_get__NewEnum Properties_Item Properties_get_Count Properties_Remove
            Property_get_Value Property_put_Value Property_get_Name
            ScopeNamespace_GetParent ScopeNamespace_GetChild ScopeNamespace_GetNext ScopeNamespace_GetRoot ScopeNamespace_Expand
            SnapIn_get_Name SnapIn_get_Vendor SnapIn_get_Version SnapIn_get_Extensions SnapIn_get_SnapinCLSID SnapIn_get_Properties SnapIn_EnableAllExtensions
            SnapIns_get__NewEnum SnapIns_Item SnapIns_get_Count SnapIns_Add SnapIns_Remove
            View_get_ActiveScopeNode View_put_ActiveScopeNode View_get_Selection View_get_ListItems View_SnapinScopeObject View_SnapinSelectionObject View_Is View_get_Document View_SelectAll View_Select View_Deselect View_IsSelected View_DisplayScopeNodePropertySheet View_DisplaySelectionPropertySheet View_CopyScopeNode View_CopySelection View_DeleteScopeNode View_DeleteSelection View_RenameScopeNode View_RenameSelectedItem View_get_ScopeNodeContextMenu View_get_SelectionContextMenu View_RefreshScopeNode View_RefreshSelection View_ExecuteSelectionMenuItem View_ExecuteScopeNodeMenuItem View_ExecuteShellCommand View_get_Frame View_Close View_get_ScopeTreeVisible View_put_ScopeTreeVisible View_Back View_Forward View_put_StatusBarText View_get_Memento View_ViewMemento View_get_Columns View_get_CellContents View_ExportList View_get_ListViewMode View_put_ListViewMode View_get_ControlObject
            Views_Item Views_get_Count Views_Add Views_get__NewEnum
            Windows.Win32.System.Mmc._AppEvents.OnQuit Windows.Win32.System.Mmc._AppEvents.OnDocumentOpen Windows.Win32.System.Mmc._AppEvents.OnDocumentClose Windows.Win32.System.Mmc._AppEvents.OnSnapInAdded Windows.Win32.System.Mmc._AppEvents.OnSnapInRemoved Windows.Win32.System.Mmc._AppEvents.OnNewView Windows.Win32.System.Mmc._AppEvents.OnViewClose Windows.Win32.System.Mmc._AppEvents.OnViewChange Windows.Win32.System.Mmc._AppEvents.OnSelectionChange Windows.Win32.System.Mmc._AppEvents.OnContextMenuExecuted Windows.Win32.System.Mmc._AppEvents.OnToolbarButtonClicked Windows.Win32.System.Mmc._AppEvents.OnListUpdated
            Windows.Win32.System.Mmc._Application.Help Windows.Win32.System.Mmc._Application.Quit Windows.Win32.System.Mmc._Application.get_Document Windows.Win32.System.Mmc._Application.Load Windows.Win32.System.Mmc._Application.get_Frame Windows.Win32.System.Mmc._Application.get_Visible Windows.Win32.System.Mmc._Application.Show Windows.Win32.System.Mmc._Application.Hide Windows.Win32.System.Mmc._Application.get_UserControl Windows.Win32.System.Mmc._Application.put_UserControl Windows.Win32.System.Mmc._Application.get_VersionMajor Windows.Win32.System.Mmc._Application.get_VersionMinor
            Windows.Win32.System.Mmc._EventConnector.ConnectTo Windows.Win32.System.Mmc._EventConnector.Disconnect
        """,
    },
    "tests/windows_system_task_scheduler_com_contracts_api.rs": {
        "task_scheduler_com_contract_vtables_dispatch_all_methods": """
            IAction_get_Id IAction_put_Id IAction_get_Type
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IActionCollection_get_Count IActionCollection_get_Item IActionCollection_get__NewEnum IActionCollection_get_XmlText IActionCollection_put_XmlText IActionCollection_Create IActionCollection_Remove IActionCollection_Clear IActionCollection_get_Context IActionCollection_put_Context
            IBootTrigger_get_Delay IBootTrigger_put_Delay
            ITrigger_get_Type ITrigger_get_Id ITrigger_put_Id ITrigger_get_Repetition ITrigger_put_Repetition ITrigger_get_ExecutionTimeLimit ITrigger_put_ExecutionTimeLimit ITrigger_get_StartBoundary ITrigger_put_StartBoundary ITrigger_get_EndBoundary ITrigger_put_EndBoundary ITrigger_get_Enabled ITrigger_put_Enabled
            IComHandlerAction_get_ClassId IComHandlerAction_put_ClassId IComHandlerAction_get_Data IComHandlerAction_put_Data
            IDailyTrigger_get_DaysInterval IDailyTrigger_put_DaysInterval IDailyTrigger_get_RandomDelay IDailyTrigger_put_RandomDelay
            IEmailAction_get_Server IEmailAction_put_Server IEmailAction_get_Subject IEmailAction_put_Subject IEmailAction_get_To IEmailAction_put_To IEmailAction_get_Cc IEmailAction_put_Cc IEmailAction_get_Bcc IEmailAction_put_Bcc IEmailAction_get_ReplyTo IEmailAction_put_ReplyTo IEmailAction_get_From IEmailAction_put_From IEmailAction_get_HeaderFields IEmailAction_put_HeaderFields IEmailAction_get_Body IEmailAction_put_Body IEmailAction_get_Attachments IEmailAction_put_Attachments
            IEnumWorkItems_Next IEnumWorkItems_Skip IEnumWorkItems_Reset IEnumWorkItems_Clone
            IEventTrigger_get_Subscription IEventTrigger_put_Subscription IEventTrigger_get_Delay IEventTrigger_put_Delay IEventTrigger_get_ValueQueries IEventTrigger_put_ValueQueries
            IExecAction_get_Path IExecAction_put_Path IExecAction_get_Arguments IExecAction_put_Arguments IExecAction_get_WorkingDirectory IExecAction_put_WorkingDirectory
            IExecAction2_get_HideAppWindow IExecAction2_put_HideAppWindow
            IIdleSettings_get_IdleDuration IIdleSettings_put_IdleDuration IIdleSettings_get_WaitTimeout IIdleSettings_put_WaitTimeout IIdleSettings_get_StopOnIdleEnd IIdleSettings_put_StopOnIdleEnd IIdleSettings_get_RestartOnIdle IIdleSettings_put_RestartOnIdle
            ILogonTrigger_get_Delay ILogonTrigger_put_Delay ILogonTrigger_get_UserId ILogonTrigger_put_UserId
            IMaintenanceSettings_put_Period IMaintenanceSettings_get_Period IMaintenanceSettings_put_Deadline IMaintenanceSettings_get_Deadline IMaintenanceSettings_put_Exclusive IMaintenanceSettings_get_Exclusive
            IMonthlyDOWTrigger_get_DaysOfWeek IMonthlyDOWTrigger_put_DaysOfWeek IMonthlyDOWTrigger_get_WeeksOfMonth IMonthlyDOWTrigger_put_WeeksOfMonth IMonthlyDOWTrigger_get_MonthsOfYear IMonthlyDOWTrigger_put_MonthsOfYear IMonthlyDOWTrigger_get_RunOnLastWeekOfMonth IMonthlyDOWTrigger_put_RunOnLastWeekOfMonth IMonthlyDOWTrigger_get_RandomDelay IMonthlyDOWTrigger_put_RandomDelay
            IMonthlyTrigger_get_DaysOfMonth IMonthlyTrigger_put_DaysOfMonth IMonthlyTrigger_get_MonthsOfYear IMonthlyTrigger_put_MonthsOfYear IMonthlyTrigger_get_RunOnLastDayOfMonth IMonthlyTrigger_put_RunOnLastDayOfMonth IMonthlyTrigger_get_RandomDelay IMonthlyTrigger_put_RandomDelay
            INetworkSettings_get_Name INetworkSettings_put_Name INetworkSettings_get_Id INetworkSettings_put_Id
            IPrincipal_get_Id IPrincipal_put_Id IPrincipal_get_DisplayName IPrincipal_put_DisplayName IPrincipal_get_UserId IPrincipal_put_UserId IPrincipal_get_LogonType IPrincipal_put_LogonType IPrincipal_get_GroupId IPrincipal_put_GroupId IPrincipal_get_RunLevel IPrincipal_put_RunLevel
            IPrincipal2_get_ProcessTokenSidType IPrincipal2_put_ProcessTokenSidType IPrincipal2_get_RequiredPrivilegeCount IPrincipal2_get_RequiredPrivilege IPrincipal2_AddRequiredPrivilege
            IProvideTaskPage_GetPage
            IRegisteredTask_get_Name IRegisteredTask_get_Path IRegisteredTask_get_State IRegisteredTask_get_Enabled IRegisteredTask_put_Enabled IRegisteredTask_Run IRegisteredTask_RunEx IRegisteredTask_GetInstances IRegisteredTask_get_LastRunTime IRegisteredTask_get_LastTaskResult IRegisteredTask_get_NumberOfMissedRuns IRegisteredTask_get_NextRunTime IRegisteredTask_get_Definition IRegisteredTask_get_Xml IRegisteredTask_GetSecurityDescriptor IRegisteredTask_SetSecurityDescriptor IRegisteredTask_Stop IRegisteredTask_GetRunTimes
            IRegisteredTaskCollection_get_Count IRegisteredTaskCollection_get_Item IRegisteredTaskCollection_get__NewEnum
            IRegistrationInfo_get_Description IRegistrationInfo_put_Description IRegistrationInfo_get_Author IRegistrationInfo_put_Author IRegistrationInfo_get_Version IRegistrationInfo_put_Version IRegistrationInfo_get_Date IRegistrationInfo_put_Date IRegistrationInfo_get_Documentation IRegistrationInfo_put_Documentation IRegistrationInfo_get_XmlText IRegistrationInfo_put_XmlText IRegistrationInfo_get_URI IRegistrationInfo_put_URI IRegistrationInfo_get_SecurityDescriptor IRegistrationInfo_put_SecurityDescriptor IRegistrationInfo_get_Source IRegistrationInfo_put_Source
            IRegistrationTrigger_get_Delay IRegistrationTrigger_put_Delay
            IRepetitionPattern_get_Interval IRepetitionPattern_put_Interval IRepetitionPattern_get_Duration IRepetitionPattern_put_Duration IRepetitionPattern_get_StopAtDurationEnd IRepetitionPattern_put_StopAtDurationEnd
            IRunningTask_get_Name IRunningTask_get_InstanceGuid IRunningTask_get_Path IRunningTask_get_State IRunningTask_get_CurrentAction IRunningTask_Stop IRunningTask_Refresh IRunningTask_get_EnginePID
            IRunningTaskCollection_get_Count IRunningTaskCollection_get_Item IRunningTaskCollection_get__NewEnum
            IScheduledWorkItem_CreateTrigger IScheduledWorkItem_DeleteTrigger IScheduledWorkItem_GetTriggerCount IScheduledWorkItem_GetTrigger IScheduledWorkItem_GetTriggerString IScheduledWorkItem_GetRunTimes IScheduledWorkItem_GetNextRunTime IScheduledWorkItem_SetIdleWait IScheduledWorkItem_GetIdleWait IScheduledWorkItem_Run IScheduledWorkItem_Terminate IScheduledWorkItem_EditWorkItem IScheduledWorkItem_GetMostRecentRunTime IScheduledWorkItem_GetStatus IScheduledWorkItem_GetExitCode IScheduledWorkItem_SetComment IScheduledWorkItem_GetComment IScheduledWorkItem_SetCreator IScheduledWorkItem_GetCreator IScheduledWorkItem_SetWorkItemData IScheduledWorkItem_GetWorkItemData IScheduledWorkItem_SetErrorRetryCount IScheduledWorkItem_GetErrorRetryCount IScheduledWorkItem_SetErrorRetryInterval IScheduledWorkItem_GetErrorRetryInterval IScheduledWorkItem_SetFlags IScheduledWorkItem_GetFlags IScheduledWorkItem_SetAccountInformation IScheduledWorkItem_GetAccountInformation
            ISessionStateChangeTrigger_get_Delay ISessionStateChangeTrigger_put_Delay ISessionStateChangeTrigger_get_UserId ISessionStateChangeTrigger_put_UserId ISessionStateChangeTrigger_get_StateChange ISessionStateChangeTrigger_put_StateChange
            IShowMessageAction_get_Title IShowMessageAction_put_Title IShowMessageAction_get_MessageBody IShowMessageAction_put_MessageBody
            ITask_SetApplicationName ITask_GetApplicationName ITask_SetParameters ITask_GetParameters ITask_SetWorkingDirectory ITask_GetWorkingDirectory ITask_SetPriority ITask_GetPriority ITask_SetTaskFlags ITask_GetTaskFlags ITask_SetMaxRunTime ITask_GetMaxRunTime
            ITaskDefinition_get_RegistrationInfo ITaskDefinition_put_RegistrationInfo ITaskDefinition_get_Triggers ITaskDefinition_put_Triggers ITaskDefinition_get_Settings ITaskDefinition_put_Settings ITaskDefinition_get_Data ITaskDefinition_put_Data ITaskDefinition_get_Principal ITaskDefinition_put_Principal ITaskDefinition_get_Actions ITaskDefinition_put_Actions ITaskDefinition_get_XmlText ITaskDefinition_put_XmlText
            ITaskFolder_get_Name ITaskFolder_get_Path ITaskFolder_GetFolder ITaskFolder_GetFolders ITaskFolder_CreateFolder ITaskFolder_DeleteFolder ITaskFolder_GetTask ITaskFolder_GetTasks ITaskFolder_DeleteTask ITaskFolder_RegisterTask ITaskFolder_RegisterTaskDefinition ITaskFolder_GetSecurityDescriptor ITaskFolder_SetSecurityDescriptor
            ITaskFolderCollection_get_Count ITaskFolderCollection_get_Item ITaskFolderCollection_get__NewEnum
            ITaskHandler_Start ITaskHandler_Stop ITaskHandler_Pause ITaskHandler_Resume
            ITaskHandlerStatus_UpdateStatus ITaskHandlerStatus_TaskCompleted
            ITaskNamedValueCollection_get_Count ITaskNamedValueCollection_get_Item ITaskNamedValueCollection_get__NewEnum ITaskNamedValueCollection_Create ITaskNamedValueCollection_Remove ITaskNamedValueCollection_Clear
            ITaskNamedValuePair_get_Name ITaskNamedValuePair_put_Name ITaskNamedValuePair_get_Value ITaskNamedValuePair_put_Value
            ITaskScheduler_SetTargetComputer ITaskScheduler_GetTargetComputer ITaskScheduler_Enum ITaskScheduler_Activate ITaskScheduler_Delete ITaskScheduler_NewWorkItem ITaskScheduler_AddWorkItem ITaskScheduler_IsOfType
            ITaskService_GetFolder ITaskService_GetRunningTasks ITaskService_NewTask ITaskService_Connect ITaskService_get_Connected ITaskService_get_TargetServer ITaskService_get_ConnectedUser ITaskService_get_ConnectedDomain ITaskService_get_HighestVersion
            ITaskSettings_get_AllowDemandStart ITaskSettings_put_AllowDemandStart ITaskSettings_get_RestartInterval ITaskSettings_put_RestartInterval ITaskSettings_get_RestartCount ITaskSettings_put_RestartCount ITaskSettings_get_MultipleInstances ITaskSettings_put_MultipleInstances ITaskSettings_get_StopIfGoingOnBatteries ITaskSettings_put_StopIfGoingOnBatteries ITaskSettings_get_DisallowStartIfOnBatteries ITaskSettings_put_DisallowStartIfOnBatteries ITaskSettings_get_AllowHardTerminate ITaskSettings_put_AllowHardTerminate ITaskSettings_get_StartWhenAvailable ITaskSettings_put_StartWhenAvailable ITaskSettings_get_XmlText ITaskSettings_put_XmlText ITaskSettings_get_RunOnlyIfNetworkAvailable ITaskSettings_put_RunOnlyIfNetworkAvailable ITaskSettings_get_ExecutionTimeLimit ITaskSettings_put_ExecutionTimeLimit ITaskSettings_get_Enabled ITaskSettings_put_Enabled ITaskSettings_get_DeleteExpiredTaskAfter ITaskSettings_put_DeleteExpiredTaskAfter ITaskSettings_get_Priority ITaskSettings_put_Priority ITaskSettings_get_Compatibility ITaskSettings_put_Compatibility ITaskSettings_get_Hidden ITaskSettings_put_Hidden ITaskSettings_get_IdleSettings ITaskSettings_put_IdleSettings ITaskSettings_get_RunOnlyIfIdle ITaskSettings_put_RunOnlyIfIdle ITaskSettings_get_WakeToRun ITaskSettings_put_WakeToRun ITaskSettings_get_NetworkSettings ITaskSettings_put_NetworkSettings
            ITaskSettings2_get_DisallowStartOnRemoteAppSession ITaskSettings2_put_DisallowStartOnRemoteAppSession ITaskSettings2_get_UseUnifiedSchedulingEngine ITaskSettings2_put_UseUnifiedSchedulingEngine
            ITaskSettings3_get_DisallowStartOnRemoteAppSession ITaskSettings3_put_DisallowStartOnRemoteAppSession ITaskSettings3_get_UseUnifiedSchedulingEngine ITaskSettings3_put_UseUnifiedSchedulingEngine ITaskSettings3_get_MaintenanceSettings ITaskSettings3_put_MaintenanceSettings ITaskSettings3_CreateMaintenanceSettings ITaskSettings3_get_Volatile ITaskSettings3_put_Volatile
            ITaskTrigger_SetTrigger ITaskTrigger_GetTrigger ITaskTrigger_GetTriggerString
            ITaskVariables_GetInput ITaskVariables_SetOutput ITaskVariables_GetContext
            ITimeTrigger_get_RandomDelay ITimeTrigger_put_RandomDelay
            ITriggerCollection_get_Count ITriggerCollection_get_Item ITriggerCollection_get__NewEnum ITriggerCollection_Create ITriggerCollection_Remove ITriggerCollection_Clear
            IWeeklyTrigger_get_DaysOfWeek IWeeklyTrigger_put_DaysOfWeek IWeeklyTrigger_get_WeeksInterval IWeeklyTrigger_put_WeeksInterval IWeeklyTrigger_get_RandomDelay IWeeklyTrigger_put_RandomDelay
        """,
    },
    "tests/windows_network_windows_firewall_com_contracts_api.rs": {
        "windows_firewall_com_contract_vtables_dispatch_all_methods": """
            IDynamicPortMapping_get_ExternalIPAddress IDynamicPortMapping_get_RemoteHost IDynamicPortMapping_get_ExternalPort IDynamicPortMapping_get_Protocol IDynamicPortMapping_get_InternalPort IDynamicPortMapping_get_InternalClient IDynamicPortMapping_get_Enabled IDynamicPortMapping_get_Description IDynamicPortMapping_get_LeaseDuration IDynamicPortMapping_RenewLease IDynamicPortMapping_EditInternalClient IDynamicPortMapping_Enable IDynamicPortMapping_EditDescription IDynamicPortMapping_EditInternalPort
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IDynamicPortMappingCollection_get__NewEnum IDynamicPortMappingCollection_get_Item IDynamicPortMappingCollection_get_Count IDynamicPortMappingCollection_Remove IDynamicPortMappingCollection_Add
            IEnumNetConnection_Next IEnumNetConnection_Skip IEnumNetConnection_Reset IEnumNetConnection_Clone
            IEnumNetSharingEveryConnection_Next IEnumNetSharingEveryConnection_Skip IEnumNetSharingEveryConnection_Reset IEnumNetSharingEveryConnection_Clone
            IEnumNetSharingPortMapping_Next IEnumNetSharingPortMapping_Skip IEnumNetSharingPortMapping_Reset IEnumNetSharingPortMapping_Clone
            IEnumNetSharingPrivateConnection_Next IEnumNetSharingPrivateConnection_Skip IEnumNetSharingPrivateConnection_Reset IEnumNetSharingPrivateConnection_Clone
            IEnumNetSharingPublicConnection_Next IEnumNetSharingPublicConnection_Skip IEnumNetSharingPublicConnection_Reset IEnumNetSharingPublicConnection_Clone
            INATEventManager_put_ExternalIPAddressCallback INATEventManager_put_NumberOfEntriesCallback
            INATExternalIPAddressCallback_NewExternalIPAddress
            INATNumberOfEntriesCallback_NewNumberOfEntries
            INetConnection_Connect INetConnection_Disconnect INetConnection_Delete INetConnection_Duplicate INetConnection_GetProperties INetConnection_GetUiObjectClassId INetConnection_Rename
            INetConnectionConnectUi_SetConnection INetConnectionConnectUi_Connect INetConnectionConnectUi_Disconnect
            INetConnectionManager_EnumConnections
            INetConnectionProps_get_Guid INetConnectionProps_get_Name INetConnectionProps_get_DeviceName INetConnectionProps_get_Status INetConnectionProps_get_MediaType INetConnectionProps_get_Characteristics
            INetFwAuthorizedApplication_get_Name INetFwAuthorizedApplication_put_Name INetFwAuthorizedApplication_get_ProcessImageFileName INetFwAuthorizedApplication_put_ProcessImageFileName INetFwAuthorizedApplication_get_IpVersion INetFwAuthorizedApplication_put_IpVersion INetFwAuthorizedApplication_get_Scope INetFwAuthorizedApplication_put_Scope INetFwAuthorizedApplication_get_RemoteAddresses INetFwAuthorizedApplication_put_RemoteAddresses INetFwAuthorizedApplication_get_Enabled INetFwAuthorizedApplication_put_Enabled
            INetFwAuthorizedApplications_get_Count INetFwAuthorizedApplications_Add INetFwAuthorizedApplications_Remove INetFwAuthorizedApplications_Item INetFwAuthorizedApplications_get__NewEnum
            INetFwIcmpSettings_get_AllowOutboundDestinationUnreachable INetFwIcmpSettings_put_AllowOutboundDestinationUnreachable INetFwIcmpSettings_get_AllowRedirect INetFwIcmpSettings_put_AllowRedirect INetFwIcmpSettings_get_AllowInboundEchoRequest INetFwIcmpSettings_put_AllowInboundEchoRequest INetFwIcmpSettings_get_AllowOutboundTimeExceeded INetFwIcmpSettings_put_AllowOutboundTimeExceeded INetFwIcmpSettings_get_AllowOutboundParameterProblem INetFwIcmpSettings_put_AllowOutboundParameterProblem INetFwIcmpSettings_get_AllowOutboundSourceQuench INetFwIcmpSettings_put_AllowOutboundSourceQuench INetFwIcmpSettings_get_AllowInboundRouterRequest INetFwIcmpSettings_put_AllowInboundRouterRequest INetFwIcmpSettings_get_AllowInboundTimestampRequest INetFwIcmpSettings_put_AllowInboundTimestampRequest INetFwIcmpSettings_get_AllowInboundMaskRequest INetFwIcmpSettings_put_AllowInboundMaskRequest INetFwIcmpSettings_get_AllowOutboundPacketTooBig INetFwIcmpSettings_put_AllowOutboundPacketTooBig
            INetFwMgr_get_LocalPolicy INetFwMgr_get_CurrentProfileType INetFwMgr_RestoreDefaults INetFwMgr_IsPortAllowed INetFwMgr_IsIcmpTypeAllowed
            INetFwOpenPort_get_Name INetFwOpenPort_put_Name INetFwOpenPort_get_IpVersion INetFwOpenPort_put_IpVersion INetFwOpenPort_get_Protocol INetFwOpenPort_put_Protocol INetFwOpenPort_get_Port INetFwOpenPort_put_Port INetFwOpenPort_get_Scope INetFwOpenPort_put_Scope INetFwOpenPort_get_RemoteAddresses INetFwOpenPort_put_RemoteAddresses INetFwOpenPort_get_Enabled INetFwOpenPort_put_Enabled INetFwOpenPort_get_BuiltIn
            INetFwOpenPorts_get_Count INetFwOpenPorts_Add INetFwOpenPorts_Remove INetFwOpenPorts_Item INetFwOpenPorts_get__NewEnum
            INetFwPolicy_get_CurrentProfile INetFwPolicy_GetProfileByType
            INetFwPolicy2_get_CurrentProfileTypes INetFwPolicy2_get_FirewallEnabled INetFwPolicy2_put_FirewallEnabled INetFwPolicy2_get_ExcludedInterfaces INetFwPolicy2_put_ExcludedInterfaces INetFwPolicy2_get_BlockAllInboundTraffic INetFwPolicy2_put_BlockAllInboundTraffic INetFwPolicy2_get_NotificationsDisabled INetFwPolicy2_put_NotificationsDisabled INetFwPolicy2_get_UnicastResponsesToMulticastBroadcastDisabled INetFwPolicy2_put_UnicastResponsesToMulticastBroadcastDisabled INetFwPolicy2_get_Rules INetFwPolicy2_get_ServiceRestriction INetFwPolicy2_EnableRuleGroup INetFwPolicy2_IsRuleGroupEnabled INetFwPolicy2_RestoreLocalFirewallDefaults INetFwPolicy2_get_DefaultInboundAction INetFwPolicy2_put_DefaultInboundAction INetFwPolicy2_get_DefaultOutboundAction INetFwPolicy2_put_DefaultOutboundAction INetFwPolicy2_get_IsRuleGroupCurrentlyEnabled INetFwPolicy2_get_LocalPolicyModifyState
            INetFwProduct_get_RuleCategories INetFwProduct_put_RuleCategories INetFwProduct_get_DisplayName INetFwProduct_put_DisplayName INetFwProduct_get_PathToSignedProductExe
            INetFwProducts_get_Count INetFwProducts_Register INetFwProducts_Item INetFwProducts_get__NewEnum
            INetFwProfile_get_Type INetFwProfile_get_FirewallEnabled INetFwProfile_put_FirewallEnabled INetFwProfile_get_ExceptionsNotAllowed INetFwProfile_put_ExceptionsNotAllowed INetFwProfile_get_NotificationsDisabled INetFwProfile_put_NotificationsDisabled INetFwProfile_get_UnicastResponsesToMulticastBroadcastDisabled INetFwProfile_put_UnicastResponsesToMulticastBroadcastDisabled INetFwProfile_get_RemoteAdminSettings INetFwProfile_get_IcmpSettings INetFwProfile_get_GloballyOpenPorts INetFwProfile_get_Services INetFwProfile_get_AuthorizedApplications
            INetFwRemoteAdminSettings_get_IpVersion INetFwRemoteAdminSettings_put_IpVersion INetFwRemoteAdminSettings_get_Scope INetFwRemoteAdminSettings_put_Scope INetFwRemoteAdminSettings_get_RemoteAddresses INetFwRemoteAdminSettings_put_RemoteAddresses INetFwRemoteAdminSettings_get_Enabled INetFwRemoteAdminSettings_put_Enabled
            INetFwRule_get_Name INetFwRule_put_Name INetFwRule_get_Description INetFwRule_put_Description INetFwRule_get_ApplicationName INetFwRule_put_ApplicationName INetFwRule_get_ServiceName INetFwRule_put_ServiceName INetFwRule_get_Protocol INetFwRule_put_Protocol INetFwRule_get_LocalPorts INetFwRule_put_LocalPorts INetFwRule_get_RemotePorts INetFwRule_put_RemotePorts INetFwRule_get_LocalAddresses INetFwRule_put_LocalAddresses INetFwRule_get_RemoteAddresses INetFwRule_put_RemoteAddresses INetFwRule_get_IcmpTypesAndCodes INetFwRule_put_IcmpTypesAndCodes INetFwRule_get_Direction INetFwRule_put_Direction INetFwRule_get_Interfaces INetFwRule_put_Interfaces INetFwRule_get_InterfaceTypes INetFwRule_put_InterfaceTypes INetFwRule_get_Enabled INetFwRule_put_Enabled INetFwRule_get_Grouping INetFwRule_put_Grouping INetFwRule_get_Profiles INetFwRule_put_Profiles INetFwRule_get_EdgeTraversal INetFwRule_put_EdgeTraversal INetFwRule_get_Action INetFwRule_put_Action
            INetFwRule2_get_EdgeTraversalOptions INetFwRule2_put_EdgeTraversalOptions
            INetFwRule3_get_LocalAppPackageId INetFwRule3_put_LocalAppPackageId INetFwRule3_get_LocalUserOwner INetFwRule3_put_LocalUserOwner INetFwRule3_get_LocalUserAuthorizedList INetFwRule3_put_LocalUserAuthorizedList INetFwRule3_get_RemoteUserAuthorizedList INetFwRule3_put_RemoteUserAuthorizedList INetFwRule3_get_RemoteMachineAuthorizedList INetFwRule3_put_RemoteMachineAuthorizedList INetFwRule3_get_SecureFlags INetFwRule3_put_SecureFlags
            INetFwRules_get_Count INetFwRules_Add INetFwRules_Remove INetFwRules_Item INetFwRules_get__NewEnum
            INetFwService_get_Name INetFwService_get_Type INetFwService_get_Customized INetFwService_get_IpVersion INetFwService_put_IpVersion INetFwService_get_Scope INetFwService_put_Scope INetFwService_get_RemoteAddresses INetFwService_put_RemoteAddresses INetFwService_get_Enabled INetFwService_put_Enabled INetFwService_get_GloballyOpenPorts
            INetFwServiceRestriction_RestrictService INetFwServiceRestriction_ServiceRestricted INetFwServiceRestriction_get_Rules
            INetFwServices_get_Count INetFwServices_Item INetFwServices_get__NewEnum
            INetSharingConfiguration_get_SharingEnabled INetSharingConfiguration_get_SharingConnectionType INetSharingConfiguration_DisableSharing INetSharingConfiguration_EnableSharing INetSharingConfiguration_get_InternetFirewallEnabled INetSharingConfiguration_DisableInternetFirewall INetSharingConfiguration_EnableInternetFirewall INetSharingConfiguration_get_EnumPortMappings INetSharingConfiguration_AddPortMapping INetSharingConfiguration_RemovePortMapping
            INetSharingEveryConnectionCollection_get__NewEnum INetSharingEveryConnectionCollection_get_Count
            INetSharingManager_get_SharingInstalled INetSharingManager_get_EnumPublicConnections INetSharingManager_get_EnumPrivateConnections INetSharingManager_get_INetSharingConfigurationForINetConnection INetSharingManager_get_EnumEveryConnection INetSharingManager_get_NetConnectionProps
            INetSharingPortMapping_Disable INetSharingPortMapping_Enable INetSharingPortMapping_get_Properties INetSharingPortMapping_Delete
            INetSharingPortMappingCollection_get__NewEnum INetSharingPortMappingCollection_get_Count
            INetSharingPortMappingProps_get_Name INetSharingPortMappingProps_get_IPProtocol INetSharingPortMappingProps_get_ExternalPort INetSharingPortMappingProps_get_InternalPort INetSharingPortMappingProps_get_Options INetSharingPortMappingProps_get_TargetName INetSharingPortMappingProps_get_TargetIPAddress INetSharingPortMappingProps_get_Enabled
            INetSharingPrivateConnectionCollection_get__NewEnum INetSharingPrivateConnectionCollection_get_Count
            INetSharingPublicConnectionCollection_get__NewEnum INetSharingPublicConnectionCollection_get_Count
            IStaticPortMapping_get_ExternalIPAddress IStaticPortMapping_get_ExternalPort IStaticPortMapping_get_InternalPort IStaticPortMapping_get_Protocol IStaticPortMapping_get_InternalClient IStaticPortMapping_get_Enabled IStaticPortMapping_get_Description IStaticPortMapping_EditInternalClient IStaticPortMapping_Enable IStaticPortMapping_EditDescription IStaticPortMapping_EditInternalPort
            IStaticPortMappingCollection_get__NewEnum IStaticPortMappingCollection_get_Item IStaticPortMappingCollection_get_Count IStaticPortMappingCollection_Remove IStaticPortMappingCollection_Add
            IUPnPNAT_get_StaticPortMappingCollection IUPnPNAT_get_DynamicPortMappingCollection IUPnPNAT_get_NATEventManager
        """,
    },
    "tests/windows_system_update_agent_com_contracts_api.rs": {
        "update_agent_com_contract_vtables_dispatch_all_methods": """
            IAutomaticUpdates_DetectNow IAutomaticUpdates_Pause IAutomaticUpdates_Resume IAutomaticUpdates_ShowSettingsDialog IAutomaticUpdates_get_Settings IAutomaticUpdates_get_ServiceEnabled IAutomaticUpdates_EnableService
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IAutomaticUpdates2_get_Results
            IAutomaticUpdatesResults_get_LastSearchSuccessDate IAutomaticUpdatesResults_get_LastInstallationSuccessDate
            IAutomaticUpdatesSettings_get_NotificationLevel IAutomaticUpdatesSettings_put_NotificationLevel IAutomaticUpdatesSettings_get_ReadOnly IAutomaticUpdatesSettings_get_Required IAutomaticUpdatesSettings_get_ScheduledInstallationDay IAutomaticUpdatesSettings_put_ScheduledInstallationDay IAutomaticUpdatesSettings_get_ScheduledInstallationTime IAutomaticUpdatesSettings_put_ScheduledInstallationTime IAutomaticUpdatesSettings_Refresh IAutomaticUpdatesSettings_Save
            IAutomaticUpdatesSettings2_get_IncludeRecommendedUpdates IAutomaticUpdatesSettings2_put_IncludeRecommendedUpdates IAutomaticUpdatesSettings2_CheckPermission
            IAutomaticUpdatesSettings3_get_NonAdministratorsElevated IAutomaticUpdatesSettings3_put_NonAdministratorsElevated IAutomaticUpdatesSettings3_get_FeaturedUpdatesEnabled IAutomaticUpdatesSettings3_put_FeaturedUpdatesEnabled
            ICategory_get_Name ICategory_get_CategoryID ICategory_get_Children ICategory_get_Description ICategory_get_Image ICategory_get_Order ICategory_get_Parent ICategory_get_Type ICategory_get_Updates
            ICategoryCollection_get_Item ICategoryCollection_get__NewEnum ICategoryCollection_get_Count
            IDownloadCompletedCallback_Invoke
            IDownloadJob_get_AsyncState IDownloadJob_get_IsCompleted IDownloadJob_get_Updates IDownloadJob_CleanUp IDownloadJob_GetProgress IDownloadJob_RequestAbort
            IDownloadProgress_get_CurrentUpdateBytesDownloaded IDownloadProgress_get_CurrentUpdateBytesToDownload IDownloadProgress_get_CurrentUpdateIndex IDownloadProgress_get_PercentComplete IDownloadProgress_get_TotalBytesDownloaded IDownloadProgress_get_TotalBytesToDownload IDownloadProgress_GetUpdateResult IDownloadProgress_get_CurrentUpdateDownloadPhase IDownloadProgress_get_CurrentUpdatePercentComplete
            IDownloadProgressChangedCallback_Invoke
            IDownloadProgressChangedCallbackArgs_get_Progress
            IDownloadResult_get_HResult IDownloadResult_get_ResultCode IDownloadResult_GetUpdateResult
            IImageInformation_get_AltText IImageInformation_get_Height IImageInformation_get_Source IImageInformation_get_Width
            IInstallationAgent_RecordInstallationResult
            IInstallationBehavior_get_CanRequestUserInput IInstallationBehavior_get_Impact IInstallationBehavior_get_RebootBehavior IInstallationBehavior_get_RequiresNetworkConnectivity
            IInstallationCompletedCallback_Invoke
            IInstallationJob_get_AsyncState IInstallationJob_get_IsCompleted IInstallationJob_get_Updates IInstallationJob_CleanUp IInstallationJob_GetProgress IInstallationJob_RequestAbort
            IInstallationProgress_get_CurrentUpdateIndex IInstallationProgress_get_CurrentUpdatePercentComplete IInstallationProgress_get_PercentComplete IInstallationProgress_GetUpdateResult
            IInstallationProgressChangedCallback_Invoke
            IInstallationProgressChangedCallbackArgs_get_Progress
            IInstallationResult_get_HResult IInstallationResult_get_RebootRequired IInstallationResult_get_ResultCode IInstallationResult_GetUpdateResult
            IInvalidProductLicenseException_get_Product
            IUpdateException_get_Message IUpdateException_get_HResult IUpdateException_get_Context
            ISearchCompletedCallback_Invoke
            ISearchJob_get_AsyncState ISearchJob_get_IsCompleted ISearchJob_CleanUp ISearchJob_RequestAbort
            ISearchResult_get_ResultCode ISearchResult_get_RootCategories ISearchResult_get_Updates ISearchResult_get_Warnings
            IStringCollection_get_Item IStringCollection_put_Item IStringCollection_get__NewEnum IStringCollection_get_Count IStringCollection_get_ReadOnly IStringCollection_Add IStringCollection_Clear IStringCollection_Copy IStringCollection_Insert IStringCollection_RemoveAt
            ISystemInformation_get_OemHardwareSupportLink ISystemInformation_get_RebootRequired
            IUpdate_get_Title IUpdate_get_AutoSelectOnWebSites IUpdate_get_BundledUpdates IUpdate_get_CanRequireSource IUpdate_get_Categories IUpdate_get_Deadline IUpdate_get_DeltaCompressedContentAvailable IUpdate_get_DeltaCompressedContentPreferred IUpdate_get_Description IUpdate_get_EulaAccepted IUpdate_get_EulaText IUpdate_get_HandlerID IUpdate_get_Identity IUpdate_get_Image IUpdate_get_InstallationBehavior IUpdate_get_IsBeta IUpdate_get_IsDownloaded IUpdate_get_IsHidden IUpdate_put_IsHidden IUpdate_get_IsInstalled IUpdate_get_IsMandatory IUpdate_get_IsUninstallable IUpdate_get_Languages IUpdate_get_LastDeploymentChangeTime IUpdate_get_MaxDownloadSize IUpdate_get_MinDownloadSize IUpdate_get_MoreInfoUrls IUpdate_get_MsrcSeverity IUpdate_get_RecommendedCpuSpeed IUpdate_get_RecommendedHardDiskSpace IUpdate_get_RecommendedMemory IUpdate_get_ReleaseNotes IUpdate_get_SecurityBulletinIDs IUpdate_get_SupersededUpdateIDs IUpdate_get_SupportUrl IUpdate_get_Type IUpdate_get_UninstallationNotes IUpdate_get_UninstallationBehavior IUpdate_get_UninstallationSteps IUpdate_get_KBArticleIDs IUpdate_AcceptEula IUpdate_get_DeploymentAction IUpdate_CopyFromCache IUpdate_get_DownloadPriority IUpdate_get_DownloadContents
            IUpdate2_get_RebootRequired IUpdate2_get_IsPresent IUpdate2_get_CveIDs IUpdate2_CopyToCache
            IUpdate3_get_BrowseOnly
            IUpdate4_get_PerUser
            IUpdate5_get_AutoSelection IUpdate5_get_AutoDownload
            IUpdateCollection_get_Item IUpdateCollection_put_Item IUpdateCollection_get__NewEnum IUpdateCollection_get_Count IUpdateCollection_get_ReadOnly IUpdateCollection_Add IUpdateCollection_Clear IUpdateCollection_Copy IUpdateCollection_Insert IUpdateCollection_RemoveAt
            IUpdateDownloadContent_get_DownloadUrl
            IUpdateDownloadContent2_get_IsDeltaCompressedContent
            IUpdateDownloadContentCollection_get_Item IUpdateDownloadContentCollection_get__NewEnum IUpdateDownloadContentCollection_get_Count
            IUpdateDownloadResult_get_HResult IUpdateDownloadResult_get_ResultCode
            IUpdateDownloader_get_ClientApplicationID IUpdateDownloader_put_ClientApplicationID IUpdateDownloader_get_IsForced IUpdateDownloader_put_IsForced IUpdateDownloader_get_Priority IUpdateDownloader_put_Priority IUpdateDownloader_get_Updates IUpdateDownloader_put_Updates IUpdateDownloader_BeginDownload IUpdateDownloader_Download IUpdateDownloader_EndDownload
            IUpdateExceptionCollection_get_Item IUpdateExceptionCollection_get__NewEnum IUpdateExceptionCollection_get_Count
            IUpdateHistoryEntry_get_Operation IUpdateHistoryEntry_get_ResultCode IUpdateHistoryEntry_get_HResult IUpdateHistoryEntry_get_Date IUpdateHistoryEntry_get_UpdateIdentity IUpdateHistoryEntry_get_Title IUpdateHistoryEntry_get_Description IUpdateHistoryEntry_get_UnmappedResultCode IUpdateHistoryEntry_get_ClientApplicationID IUpdateHistoryEntry_get_ServerSelection IUpdateHistoryEntry_get_ServiceID IUpdateHistoryEntry_get_UninstallationSteps IUpdateHistoryEntry_get_UninstallationNotes IUpdateHistoryEntry_get_SupportUrl
            IUpdateHistoryEntry2_get_Categories
            IUpdateHistoryEntryCollection_get_Item IUpdateHistoryEntryCollection_get__NewEnum IUpdateHistoryEntryCollection_get_Count
            IUpdateIdentity_get_RevisionNumber IUpdateIdentity_get_UpdateID
            IUpdateInstallationResult_get_HResult IUpdateInstallationResult_get_RebootRequired IUpdateInstallationResult_get_ResultCode
            IUpdateInstaller_get_ClientApplicationID IUpdateInstaller_put_ClientApplicationID IUpdateInstaller_get_IsForced IUpdateInstaller_put_IsForced IUpdateInstaller_get_ParentHwnd IUpdateInstaller_put_ParentHwnd IUpdateInstaller_put_ParentWindow IUpdateInstaller_get_ParentWindow IUpdateInstaller_get_Updates IUpdateInstaller_put_Updates IUpdateInstaller_BeginInstall IUpdateInstaller_BeginUninstall IUpdateInstaller_EndInstall IUpdateInstaller_EndUninstall IUpdateInstaller_Install IUpdateInstaller_RunWizard IUpdateInstaller_get_IsBusy IUpdateInstaller_Uninstall IUpdateInstaller_get_AllowSourcePrompts IUpdateInstaller_put_AllowSourcePrompts IUpdateInstaller_get_RebootRequiredBeforeInstallation
            IUpdateInstaller2_get_ForceQuiet IUpdateInstaller2_put_ForceQuiet
            IUpdateInstaller3_get_AttemptCloseAppsIfNecessary IUpdateInstaller3_put_AttemptCloseAppsIfNecessary
            IUpdateInstaller4_Commit
            IUpdateLockdown_LockDown
            IUpdateSearcher_get_CanAutomaticallyUpgradeService IUpdateSearcher_put_CanAutomaticallyUpgradeService IUpdateSearcher_get_ClientApplicationID IUpdateSearcher_put_ClientApplicationID IUpdateSearcher_get_IncludePotentiallySupersededUpdates IUpdateSearcher_put_IncludePotentiallySupersededUpdates IUpdateSearcher_get_ServerSelection IUpdateSearcher_put_ServerSelection IUpdateSearcher_BeginSearch IUpdateSearcher_EndSearch IUpdateSearcher_EscapeString IUpdateSearcher_QueryHistory IUpdateSearcher_Search IUpdateSearcher_get_Online IUpdateSearcher_put_Online IUpdateSearcher_GetTotalHistoryCount IUpdateSearcher_get_ServiceID IUpdateSearcher_put_ServiceID
            IUpdateSearcher2_get_IgnoreDownloadPriority IUpdateSearcher2_put_IgnoreDownloadPriority
            IUpdateSearcher3_get_SearchScope IUpdateSearcher3_put_SearchScope
            IUpdateService_get_Name IUpdateService_get_ContentValidationCert IUpdateService_get_ExpirationDate IUpdateService_get_IsManaged IUpdateService_get_IsRegisteredWithAU IUpdateService_get_IssueDate IUpdateService_get_OffersWindowsUpdates IUpdateService_get_RedirectUrls IUpdateService_get_ServiceID IUpdateService_get_IsScanPackageService IUpdateService_get_CanRegisterWithAU IUpdateService_get_ServiceUrl IUpdateService_get_SetupPrefix
            IUpdateService2_get_IsDefaultAUService
            IUpdateServiceCollection_get_Item IUpdateServiceCollection_get__NewEnum IUpdateServiceCollection_get_Count
            IUpdateServiceManager_get_Services IUpdateServiceManager_AddService IUpdateServiceManager_RegisterServiceWithAU IUpdateServiceManager_RemoveService IUpdateServiceManager_UnregisterServiceWithAU IUpdateServiceManager_AddScanPackageService IUpdateServiceManager_SetOption
            IUpdateServiceManager2_get_ClientApplicationID IUpdateServiceManager2_put_ClientApplicationID IUpdateServiceManager2_QueryServiceRegistration IUpdateServiceManager2_AddService2
            IUpdateServiceRegistration_get_RegistrationState IUpdateServiceRegistration_get_ServiceID IUpdateServiceRegistration_get_IsPendingRegistrationWithAU IUpdateServiceRegistration_get_Service
            IUpdateSession_get_ClientApplicationID IUpdateSession_put_ClientApplicationID IUpdateSession_get_ReadOnly IUpdateSession_get_WebProxy IUpdateSession_put_WebProxy IUpdateSession_CreateUpdateSearcher IUpdateSession_CreateUpdateDownloader IUpdateSession_CreateUpdateInstaller
            IUpdateSession2_get_UserLocale IUpdateSession2_put_UserLocale
            IUpdateSession3_CreateUpdateServiceManager IUpdateSession3_QueryHistory
            IWebProxy_get_Address IWebProxy_put_Address IWebProxy_get_BypassList IWebProxy_put_BypassList IWebProxy_get_BypassProxyOnLocal IWebProxy_put_BypassProxyOnLocal IWebProxy_get_ReadOnly IWebProxy_get_UserName IWebProxy_put_UserName IWebProxy_SetPassword IWebProxy_PromptForCredentials IWebProxy_PromptForCredentialsFromHwnd IWebProxy_get_AutoDetect IWebProxy_put_AutoDetect
            IWindowsDriverUpdate_get_DriverClass IWindowsDriverUpdate_get_DriverHardwareID IWindowsDriverUpdate_get_DriverManufacturer IWindowsDriverUpdate_get_DriverModel IWindowsDriverUpdate_get_DriverProvider IWindowsDriverUpdate_get_DriverVerDate IWindowsDriverUpdate_get_DeviceProblemNumber IWindowsDriverUpdate_get_DeviceStatus
            IWindowsDriverUpdate2_get_RebootRequired IWindowsDriverUpdate2_get_IsPresent IWindowsDriverUpdate2_get_CveIDs IWindowsDriverUpdate2_CopyToCache
            IWindowsDriverUpdate3_get_BrowseOnly
            IWindowsDriverUpdate4_get_WindowsDriverUpdateEntries IWindowsDriverUpdate4_get_PerUser
            IWindowsDriverUpdate5_get_AutoSelection IWindowsDriverUpdate5_get_AutoDownload
            IWindowsDriverUpdateEntry_get_DriverClass IWindowsDriverUpdateEntry_get_DriverHardwareID IWindowsDriverUpdateEntry_get_DriverManufacturer IWindowsDriverUpdateEntry_get_DriverModel IWindowsDriverUpdateEntry_get_DriverProvider IWindowsDriverUpdateEntry_get_DriverVerDate IWindowsDriverUpdateEntry_get_DeviceProblemNumber IWindowsDriverUpdateEntry_get_DeviceStatus
            IWindowsDriverUpdateEntryCollection_get_Item IWindowsDriverUpdateEntryCollection_get__NewEnum IWindowsDriverUpdateEntryCollection_get_Count
            IWindowsUpdateAgentInfo_GetInfo
        """,
    },
    "tests/windows_system_appinstall_com_contracts_api.rs": {
        "appinstall_com_contract_vtables_dispatch_all_methods": """
            IAssemblyCache_UninstallAssembly IAssemblyCache_QueryAssemblyInfo IAssemblyCache_CreateAssemblyCacheItem IAssemblyCache_Reserved IAssemblyCache_InstallAssembly
            IAssemblyCacheItem_CreateStream IAssemblyCacheItem_Commit IAssemblyCacheItem_AbortItem
            IAssemblyName_SetProperty IAssemblyName_GetProperty IAssemblyName_Finalize IAssemblyName_GetDisplayName IAssemblyName_Reserved IAssemblyName_GetName IAssemblyName_GetVersion IAssemblyName_IsEqual IAssemblyName_Clone
            IEnumMsmDependency_Next IEnumMsmDependency_Skip IEnumMsmDependency_Reset IEnumMsmDependency_Clone
            IEnumMsmError_Next IEnumMsmError_Skip IEnumMsmError_Reset IEnumMsmError_Clone
            IEnumMsmString_Next IEnumMsmString_Skip IEnumMsmString_Reset IEnumMsmString_Clone
            IMsmDependencies_get_Item IMsmDependencies_get_Count IMsmDependencies_get__NewEnum
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IMsmDependency_get_Module IMsmDependency_get_Language IMsmDependency_get_Version
            IMsmError_get_Type IMsmError_get_Path IMsmError_get_Language IMsmError_get_DatabaseTable IMsmError_get_DatabaseKeys IMsmError_get_ModuleTable IMsmError_get_ModuleKeys
            IMsmErrors_get_Item IMsmErrors_get_Count IMsmErrors_get__NewEnum
            IMsmGetFiles_get_ModuleFiles
            IMsmMerge_OpenDatabase IMsmMerge_OpenModule IMsmMerge_CloseDatabase IMsmMerge_CloseModule IMsmMerge_OpenLog IMsmMerge_CloseLog IMsmMerge_Log IMsmMerge_get_Errors IMsmMerge_get_Dependencies IMsmMerge_Merge IMsmMerge_Connect IMsmMerge_ExtractCAB IMsmMerge_ExtractFiles
            IMsmStrings_get_Item IMsmStrings_get_Count IMsmStrings_get__NewEnum
            IPMApplicationInfo_get_ProductID IPMApplicationInfo_get_InstanceID IPMApplicationInfo_get_OfferID IPMApplicationInfo_get_DefaultTask IPMApplicationInfo_get_AppTitle IPMApplicationInfo_get_IconPath IPMApplicationInfo_get_NotificationState IPMApplicationInfo_get_AppInstallType IPMApplicationInfo_get_State IPMApplicationInfo_get_IsRevoked IPMApplicationInfo_get_UpdateAvailable IPMApplicationInfo_get_InstallDate IPMApplicationInfo_get_IsUninstallable IPMApplicationInfo_get_IsThemable IPMApplicationInfo_get_IsTrial IPMApplicationInfo_get_InstallPath IPMApplicationInfo_get_DataRoot IPMApplicationInfo_get_Genre IPMApplicationInfo_get_Publisher IPMApplicationInfo_get_Author IPMApplicationInfo_get_Description IPMApplicationInfo_get_Version IPMApplicationInfo_get_InvocationInfo IPMApplicationInfo_get_AppPlatMajorVersion IPMApplicationInfo_get_AppPlatMinorVersion IPMApplicationInfo_get_PublisherID IPMApplicationInfo_get_IsMultiCore IPMApplicationInfo_get_SID IPMApplicationInfo_get_AppPlatMajorVersionLightUp IPMApplicationInfo_get_AppPlatMinorVersionLightUp IPMApplicationInfo_set_UpdateAvailable IPMApplicationInfo_set_NotificationState IPMApplicationInfo_set_IconPath IPMApplicationInfo_set_UninstallableState IPMApplicationInfo_get_IsPinableOnKidZone IPMApplicationInfo_get_IsOriginallyPreInstalled IPMApplicationInfo_get_IsInstallOnSD IPMApplicationInfo_get_IsOptoutOnSD IPMApplicationInfo_get_IsOptoutBackupRestore IPMApplicationInfo_set_EnterpriseDisabled IPMApplicationInfo_set_EnterpriseUninstallable IPMApplicationInfo_get_EnterpriseDisabled IPMApplicationInfo_get_EnterpriseUninstallable IPMApplicationInfo_get_IsVisibleOnAppList IPMApplicationInfo_get_IsInboxApp IPMApplicationInfo_get_StorageID IPMApplicationInfo_get_StartAppBlob IPMApplicationInfo_get_IsMovable IPMApplicationInfo_get_DeploymentAppEnumerationHubFilter IPMApplicationInfo_get_ModifiedDate IPMApplicationInfo_get_IsOriginallyRestored IPMApplicationInfo_get_ShouldDeferMdilBind IPMApplicationInfo_get_IsFullyPreInstall IPMApplicationInfo_set_IsMdilMaintenanceNeeded IPMApplicationInfo_set_Title
            IPMApplicationInfoEnumerator_get_Next
            IPMBackgroundServiceAgentInfo_get_ProductID IPMBackgroundServiceAgentInfo_get_TaskID IPMBackgroundServiceAgentInfo_get_BSAID IPMBackgroundServiceAgentInfo_get_BGSpecifier IPMBackgroundServiceAgentInfo_get_BGName IPMBackgroundServiceAgentInfo_get_BGSource IPMBackgroundServiceAgentInfo_get_BGType IPMBackgroundServiceAgentInfo_get_IsPeriodic IPMBackgroundServiceAgentInfo_get_IsScheduled IPMBackgroundServiceAgentInfo_get_IsScheduleAllowed IPMBackgroundServiceAgentInfo_get_Description IPMBackgroundServiceAgentInfo_get_IsLaunchOnBoot IPMBackgroundServiceAgentInfo_set_IsScheduled IPMBackgroundServiceAgentInfo_set_IsScheduleAllowed
            IPMBackgroundServiceAgentInfoEnumerator_get_Next
            IPMBackgroundWorkerInfo_get_ProductID IPMBackgroundWorkerInfo_get_TaskID IPMBackgroundWorkerInfo_get_BGName IPMBackgroundWorkerInfo_get_MaxStartupLatency IPMBackgroundWorkerInfo_get_ExpectedRuntime IPMBackgroundWorkerInfo_get_IsBootWorker
            IPMBackgroundWorkerInfoEnumerator_get_Next
            IPMDeploymentManager_ReportDownloadBegin IPMDeploymentManager_ReportDownloadProgress IPMDeploymentManager_ReportDownloadComplete IPMDeploymentManager_BeginInstall IPMDeploymentManager_BeginUpdate IPMDeploymentManager_BeginDeployPackage IPMDeploymentManager_BeginUpdateDeployedPackageLegacy IPMDeploymentManager_BeginUninstall IPMDeploymentManager_BeginEnterpriseAppInstall IPMDeploymentManager_BeginEnterpriseAppUpdate IPMDeploymentManager_BeginUpdateLicense IPMDeploymentManager_GetLicenseChallenge IPMDeploymentManager_GetLicenseChallengeByProductID IPMDeploymentManager_GetLicenseChallengeByProductID2 IPMDeploymentManager_RevokeLicense IPMDeploymentManager_RebindMdilBinaries IPMDeploymentManager_RebindAllMdilBinaries IPMDeploymentManager_RegenerateXbf IPMDeploymentManager_GenerateXbfForCurrentLocale IPMDeploymentManager_BeginProvision IPMDeploymentManager_BeginDeprovision IPMDeploymentManager_ReindexSQLCEDatabases IPMDeploymentManager_SetApplicationsNeedMaintenance IPMDeploymentManager_UpdateChamberProfile IPMDeploymentManager_EnterprisePolicyIsApplicationAllowed IPMDeploymentManager_BeginUpdateDeployedPackage IPMDeploymentManager_ReportRestoreCancelled IPMDeploymentManager_ResolveResourceString IPMDeploymentManager_UpdateCapabilitiesForModernApps IPMDeploymentManager_ReportDownloadStatusUpdate IPMDeploymentManager_BeginUninstallWithOptions IPMDeploymentManager_BindDeferredMdilBinaries IPMDeploymentManager_GenerateXamlLightupXbfForCurrentLocale IPMDeploymentManager_AddLicenseForAppx IPMDeploymentManager_FixJunctionsForAppsOnSDCard
            IPMEnumerationManager_get_AllApplications IPMEnumerationManager_get_AllTiles IPMEnumerationManager_get_AllTasks IPMEnumerationManager_get_AllExtensions IPMEnumerationManager_get_AllBackgroundServiceAgents IPMEnumerationManager_get_AllBackgroundWorkers IPMEnumerationManager_get_ApplicationInfo IPMEnumerationManager_get_TileInfo IPMEnumerationManager_get_TaskInfo IPMEnumerationManager_get_TaskInfoEx IPMEnumerationManager_get_BackgroundServiceAgentInfo IPMEnumerationManager_get_AllLiveTileJobs IPMEnumerationManager_get_LiveTileJob IPMEnumerationManager_get_ApplicationInfoExternal IPMEnumerationManager_get_FileHandlerGenericLogo IPMEnumerationManager_get_ApplicationInfoFromAccessClaims IPMEnumerationManager_get_StartTileEnumeratorBlob IPMEnumerationManager_get_StartAppEnumeratorBlob
            IPMExtensionCachedFileUpdaterInfo_get_SupportsUpdates
            IPMExtensionContractInfo_get_InvocationInfo
            IPMExtensionFileExtensionInfo_get_Name IPMExtensionFileExtensionInfo_get_DisplayName IPMExtensionFileExtensionInfo_get_Logo IPMExtensionFileExtensionInfo_get_ContentType IPMExtensionFileExtensionInfo_get_FileType IPMExtensionFileExtensionInfo_get_InvocationInfo IPMExtensionFileExtensionInfo_get_AllFileTypes
            IPMExtensionFileOpenPickerInfo_get_AllFileTypes IPMExtensionFileOpenPickerInfo_get_SupportsAllFileTypes
            IPMExtensionFileSavePickerInfo_get_AllFileTypes IPMExtensionFileSavePickerInfo_get_SupportsAllFileTypes
            IPMExtensionInfo_get_SupplierPID IPMExtensionInfo_get_SupplierTaskID IPMExtensionInfo_get_Title IPMExtensionInfo_get_IconPath IPMExtensionInfo_get_ExtraFile IPMExtensionInfo_get_InvocationInfo
            IPMExtensionInfoEnumerator_get_Next
            IPMExtensionProtocolInfo_get_Protocol IPMExtensionProtocolInfo_get_InvocationInfo
            IPMExtensionShareTargetInfo_get_AllFileTypes IPMExtensionShareTargetInfo_get_AllDataFormats IPMExtensionShareTargetInfo_get_SupportsAllFileTypes
            IPMLiveTileJobInfo_get_ProductID IPMLiveTileJobInfo_get_TileID IPMLiveTileJobInfo_get_NextSchedule IPMLiveTileJobInfo_set_NextSchedule IPMLiveTileJobInfo_get_StartSchedule IPMLiveTileJobInfo_set_StartSchedule IPMLiveTileJobInfo_get_IntervalDuration IPMLiveTileJobInfo_set_IntervalDuration IPMLiveTileJobInfo_get_RunForever IPMLiveTileJobInfo_set_RunForever IPMLiveTileJobInfo_get_MaxRunCount IPMLiveTileJobInfo_set_MaxRunCount IPMLiveTileJobInfo_get_RunCount IPMLiveTileJobInfo_set_RunCount IPMLiveTileJobInfo_get_RecurrenceType IPMLiveTileJobInfo_set_RecurrenceType IPMLiveTileJobInfo_get_TileXML IPMLiveTileJobInfo_set_TileXML IPMLiveTileJobInfo_get_UrlXML IPMLiveTileJobInfo_set_UrlXML IPMLiveTileJobInfo_get_AttemptCount IPMLiveTileJobInfo_set_AttemptCount IPMLiveTileJobInfo_get_DownloadState IPMLiveTileJobInfo_set_DownloadState
            IPMLiveTileJobInfoEnumerator_get_Next
            IPMTaskInfo_get_ProductID IPMTaskInfo_get_TaskID IPMTaskInfo_get_NavigationPage IPMTaskInfo_get_TaskTransition IPMTaskInfo_get_RuntimeType IPMTaskInfo_get_ActivationPolicy IPMTaskInfo_get_TaskType IPMTaskInfo_get_InvocationInfo IPMTaskInfo_get_ImagePath IPMTaskInfo_get_ImageParams IPMTaskInfo_get_InstallRootFolder IPMTaskInfo_get_DataRootFolder IPMTaskInfo_get_IsSingleInstanceHost IPMTaskInfo_get_IsInteropEnabled IPMTaskInfo_get_ApplicationState IPMTaskInfo_get_InstallType IPMTaskInfo_get_Version IPMTaskInfo_get_BitsPerPixel IPMTaskInfo_get_SuppressesDehydration IPMTaskInfo_get_BackgroundExecutionAbilities IPMTaskInfo_get_IsOptedForExtendedMem
            IPMTaskInfoEnumerator_get_Next
            IPMTileInfo_get_ProductID IPMTileInfo_get_TileID IPMTileInfo_get_TemplateType IPMTileInfo_get_HubPinnedState IPMTileInfo_get_HubPosition IPMTileInfo_get_IsNotified IPMTileInfo_get_IsDefault IPMTileInfo_get_TaskID IPMTileInfo_get_TileType IPMTileInfo_get_IsThemable IPMTileInfo_get_PropertyById IPMTileInfo_get_InvocationInfo IPMTileInfo_get_PropertyEnum IPMTileInfo_get_HubTileSize IPMTileInfo_set_HubPosition IPMTileInfo_set_NotifiedState IPMTileInfo_set_HubPinnedState IPMTileInfo_set_HubTileSize IPMTileInfo_set_InvocationInfo IPMTileInfo_get_StartTileBlob IPMTileInfo_get_IsRestoring IPMTileInfo_get_IsAutoRestoreDisabled IPMTileInfo_set_IsRestoring IPMTileInfo_set_IsAutoRestoreDisabled
            IPMTileInfoEnumerator_get_Next
            IPMTilePropertyEnumerator_get_Next
            IPMTilePropertyInfo_get_PropertyID IPMTilePropertyInfo_get_PropertyValue IPMTilePropertyInfo_set_Property
            IValidate_OpenDatabase IValidate_OpenCUB IValidate_CloseDatabase IValidate_CloseCUB IValidate_SetDisplay IValidate_SetStatus IValidate_Validate
        """,
    },
    "tests/windows_system_transaction_server_com_contracts_api.rs": {
        "transaction_server_com_contract_vtables_dispatch_all_methods": """
            ICatalog_GetCollection ICatalog_Connect ICatalog_get_MajorVersion ICatalog_get_MinorVersion
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IComponentUtil_InstallComponent IComponentUtil_ImportComponent IComponentUtil_ImportComponentByName IComponentUtil_GetCLSIDs
            IPackageUtil_InstallPackage IPackageUtil_ExportPackage IPackageUtil_ShutdownPackage
            IRemoteComponentUtil_InstallRemoteComponent IRemoteComponentUtil_InstallRemoteComponentByName
            IRoleAssociationUtil_AssociateRole IRoleAssociationUtil_AssociateRoleByName
        """,
    },
    "tests/windows_system_component_services_com_contracts_api.rs": {
        "component_services_com_contract_vtables_dispatch_all_methods": """
            ContextInfo_IsInTransaction ContextInfo_GetTransaction ContextInfo_GetTransactionId ContextInfo_GetActivityId ContextInfo_GetContextId
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            ContextInfo2_GetPartitionId ContextInfo2_GetApplicationId ContextInfo2_GetApplicationInstanceId
            IAppDomainHelper_Initialize IAppDomainHelper_DoCallback
            IAssemblyLocator_GetModules
            IAsyncErrorNotify_OnError
            ICOMAdminCatalog_GetCollection ICOMAdminCatalog_Connect ICOMAdminCatalog_get_MajorVersion ICOMAdminCatalog_get_MinorVersion ICOMAdminCatalog_GetCollectionByQuery ICOMAdminCatalog_ImportComponent ICOMAdminCatalog_InstallComponent ICOMAdminCatalog_ShutdownApplication ICOMAdminCatalog_ExportApplication ICOMAdminCatalog_InstallApplication ICOMAdminCatalog_StopRouter ICOMAdminCatalog_RefreshRouter ICOMAdminCatalog_StartRouter ICOMAdminCatalog_Reserved1 ICOMAdminCatalog_Reserved2 ICOMAdminCatalog_InstallMultipleComponents ICOMAdminCatalog_GetMultipleComponentsInfo ICOMAdminCatalog_RefreshComponents ICOMAdminCatalog_BackupREGDB ICOMAdminCatalog_RestoreREGDB ICOMAdminCatalog_QueryApplicationFile ICOMAdminCatalog_StartApplication ICOMAdminCatalog_ServiceCheck ICOMAdminCatalog_InstallMultipleEventClasses ICOMAdminCatalog_InstallEventClass ICOMAdminCatalog_GetEventClassesForIID
            ICOMAdminCatalog2_GetCollectionByQuery2 ICOMAdminCatalog2_GetApplicationInstanceIDFromProcessID ICOMAdminCatalog2_ShutdownApplicationInstances ICOMAdminCatalog2_PauseApplicationInstances ICOMAdminCatalog2_ResumeApplicationInstances ICOMAdminCatalog2_RecycleApplicationInstances ICOMAdminCatalog2_AreApplicationInstancesPaused ICOMAdminCatalog2_DumpApplicationInstance ICOMAdminCatalog2_get_IsApplicationInstanceDumpSupported ICOMAdminCatalog2_CreateServiceForApplication ICOMAdminCatalog2_DeleteServiceForApplication ICOMAdminCatalog2_GetPartitionID ICOMAdminCatalog2_GetPartitionName ICOMAdminCatalog2_put_CurrentPartition ICOMAdminCatalog2_get_CurrentPartitionID ICOMAdminCatalog2_get_CurrentPartitionName ICOMAdminCatalog2_get_GlobalPartitionID ICOMAdminCatalog2_FlushPartitionCache ICOMAdminCatalog2_CopyApplications ICOMAdminCatalog2_CopyComponents ICOMAdminCatalog2_MoveComponents ICOMAdminCatalog2_AliasComponent ICOMAdminCatalog2_IsSafeToDelete ICOMAdminCatalog2_ImportUnconfiguredComponents ICOMAdminCatalog2_PromoteUnconfiguredComponents ICOMAdminCatalog2_ImportComponents ICOMAdminCatalog2_get_Is64BitCatalogServer ICOMAdminCatalog2_ExportPartition ICOMAdminCatalog2_InstallPartition ICOMAdminCatalog2_QueryApplicationFile2 ICOMAdminCatalog2_GetComponentVersionCount
            ICOMLBArguments_GetCLSID ICOMLBArguments_SetCLSID ICOMLBArguments_GetMachineName ICOMLBArguments_SetMachineName
            ICatalogCollection_get__NewEnum ICatalogCollection_get_Item ICatalogCollection_get_Count ICatalogCollection_Remove ICatalogCollection_Add ICatalogCollection_Populate ICatalogCollection_SaveChanges ICatalogCollection_GetCollection ICatalogCollection_get_Name ICatalogCollection_get_AddEnabled ICatalogCollection_get_RemoveEnabled ICatalogCollection_GetUtilInterface ICatalogCollection_get_DataStoreMajorVersion ICatalogCollection_get_DataStoreMinorVersion ICatalogCollection_PopulateByKey ICatalogCollection_PopulateByQuery
            ICatalogObject_get_Value ICatalogObject_put_Value ICatalogObject_get_Key ICatalogObject_get_Name ICatalogObject_IsPropertyReadOnly ICatalogObject_get_Valid ICatalogObject_IsPropertyWriteOnly
            ICheckSxsConfig_IsSameSxsConfig
            IComActivityEvents_OnActivityCreate IComActivityEvents_OnActivityDestroy IComActivityEvents_OnActivityEnter IComActivityEvents_OnActivityTimeout IComActivityEvents_OnActivityReenter IComActivityEvents_OnActivityLeave IComActivityEvents_OnActivityLeaveSame
            IComApp2Events_OnAppActivation2 IComApp2Events_OnAppShutdown2 IComApp2Events_OnAppForceShutdown2 IComApp2Events_OnAppPaused2 IComApp2Events_OnAppRecycle2
            IComAppEvents_OnAppActivation IComAppEvents_OnAppShutdown IComAppEvents_OnAppForceShutdown
            IComCRMEvents_OnCRMRecoveryStart IComCRMEvents_OnCRMRecoveryDone IComCRMEvents_OnCRMCheckpoint IComCRMEvents_OnCRMBegin IComCRMEvents_OnCRMPrepare IComCRMEvents_OnCRMCommit IComCRMEvents_OnCRMAbort IComCRMEvents_OnCRMIndoubt IComCRMEvents_OnCRMDone IComCRMEvents_OnCRMRelease IComCRMEvents_OnCRMAnalyze IComCRMEvents_OnCRMWrite IComCRMEvents_OnCRMForget IComCRMEvents_OnCRMForce IComCRMEvents_OnCRMDeliver
            IComExceptionEvents_OnExceptionUser
            IComIdentityEvents_OnIISRequestInfo
            IComInstance2Events_OnObjectCreate2 IComInstance2Events_OnObjectDestroy2
            IComInstanceEvents_OnObjectCreate IComInstanceEvents_OnObjectDestroy
            IComLTxEvents_OnLtxTransactionStart IComLTxEvents_OnLtxTransactionPrepare IComLTxEvents_OnLtxTransactionAbort IComLTxEvents_OnLtxTransactionCommit IComLTxEvents_OnLtxTransactionPromote
            IComMethod2Events_OnMethodCall2 IComMethod2Events_OnMethodReturn2 IComMethod2Events_OnMethodException2
            IComMethodEvents_OnMethodCall IComMethodEvents_OnMethodReturn IComMethodEvents_OnMethodException
            IComMtaThreadPoolKnobs_MTASetMaxThreadCount IComMtaThreadPoolKnobs_MTAGetMaxThreadCount IComMtaThreadPoolKnobs_MTASetThrottleValue IComMtaThreadPoolKnobs_MTAGetThrottleValue
            IComObjectConstruction2Events_OnObjectConstruct2
            IComObjectConstructionEvents_OnObjectConstruct
            IComObjectEvents_OnObjectActivate IComObjectEvents_OnObjectDeactivate IComObjectEvents_OnDisableCommit IComObjectEvents_OnEnableCommit IComObjectEvents_OnSetComplete IComObjectEvents_OnSetAbort
            IComObjectPool2Events_OnObjPoolPutObject2 IComObjectPool2Events_OnObjPoolGetObject2 IComObjectPool2Events_OnObjPoolRecycleToTx2 IComObjectPool2Events_OnObjPoolGetFromTx2
            IComObjectPoolEvents_OnObjPoolPutObject IComObjectPoolEvents_OnObjPoolGetObject IComObjectPoolEvents_OnObjPoolRecycleToTx IComObjectPoolEvents_OnObjPoolGetFromTx
            IComObjectPoolEvents2_OnObjPoolCreateObject IComObjectPoolEvents2_OnObjPoolDestroyObject IComObjectPoolEvents2_OnObjPoolCreateDecision IComObjectPoolEvents2_OnObjPoolTimeout IComObjectPoolEvents2_OnObjPoolCreatePool
            IComQCEvents_OnQCRecord IComQCEvents_OnQCQueueOpen IComQCEvents_OnQCReceive IComQCEvents_OnQCReceiveFail IComQCEvents_OnQCMoveToReTryQueue IComQCEvents_OnQCMoveToDeadQueue IComQCEvents_OnQCPlayback
            IComResourceEvents_OnResourceCreate IComResourceEvents_OnResourceAllocate IComResourceEvents_OnResourceRecycle IComResourceEvents_OnResourceDestroy IComResourceEvents_OnResourceTrack
            IComSecurityEvents_OnAuthenticate IComSecurityEvents_OnAuthenticateFail
            IComStaThreadPoolKnobs_SetMinThreadCount IComStaThreadPoolKnobs_GetMinThreadCount IComStaThreadPoolKnobs_SetMaxThreadCount IComStaThreadPoolKnobs_GetMaxThreadCount IComStaThreadPoolKnobs_SetActivityPerThread IComStaThreadPoolKnobs_GetActivityPerThread IComStaThreadPoolKnobs_SetActivityRatio IComStaThreadPoolKnobs_GetActivityRatio IComStaThreadPoolKnobs_GetThreadCount IComStaThreadPoolKnobs_GetQueueDepth IComStaThreadPoolKnobs_SetQueueDepth
            IComStaThreadPoolKnobs2_GetMaxCPULoad IComStaThreadPoolKnobs2_SetMaxCPULoad IComStaThreadPoolKnobs2_GetCPUMetricEnabled IComStaThreadPoolKnobs2_SetCPUMetricEnabled IComStaThreadPoolKnobs2_GetCreateThreadsAggressively IComStaThreadPoolKnobs2_SetCreateThreadsAggressively IComStaThreadPoolKnobs2_GetMaxCSR IComStaThreadPoolKnobs2_SetMaxCSR IComStaThreadPoolKnobs2_GetWaitTimeForThreadCleanup IComStaThreadPoolKnobs2_SetWaitTimeForThreadCleanup
            IComThreadEvents_OnThreadStart IComThreadEvents_OnThreadTerminate IComThreadEvents_OnThreadBindToApartment IComThreadEvents_OnThreadUnBind IComThreadEvents_OnThreadWorkEnque IComThreadEvents_OnThreadWorkPrivate IComThreadEvents_OnThreadWorkPublic IComThreadEvents_OnThreadWorkRedirect IComThreadEvents_OnThreadWorkReject IComThreadEvents_OnThreadAssignApartment IComThreadEvents_OnThreadUnassignApartment
            IComTrackingInfoCollection_Type IComTrackingInfoCollection_Count IComTrackingInfoCollection_Item
            IComTrackingInfoEvents_OnNewTrackingInfo
            IComTrackingInfoObject_GetValue
            IComTrackingInfoProperties_PropCount IComTrackingInfoProperties_GetPropName
            IComTransaction2Events_OnTransactionStart2 IComTransaction2Events_OnTransactionPrepare2 IComTransaction2Events_OnTransactionAbort2 IComTransaction2Events_OnTransactionCommit2
            IComTransactionEvents_OnTransactionStart IComTransactionEvents_OnTransactionPrepare IComTransactionEvents_OnTransactionAbort IComTransactionEvents_OnTransactionCommit
            IComUserEvent_OnUserEvent
            IContextProperties_Count IContextProperties_GetProperty IContextProperties_EnumNames IContextProperties_SetProperty IContextProperties_RemoveProperty
            IContextSecurityPerimeter_GetPerimeterFlag IContextSecurityPerimeter_SetPerimeterFlag
            IContextState_SetDeactivateOnReturn IContextState_GetDeactivateOnReturn IContextState_SetMyTransactionVote IContextState_GetMyTransactionVote
            ICreateWithLocalTransaction_CreateInstanceWithSysTx
            ICreateWithTipTransactionEx_CreateInstance
            ICreateWithTransactionEx_CreateInstance
            ICrmCompensator_SetLogControl ICrmCompensator_BeginPrepare ICrmCompensator_PrepareRecord ICrmCompensator_EndPrepare ICrmCompensator_BeginCommit ICrmCompensator_CommitRecord ICrmCompensator_EndCommit ICrmCompensator_BeginAbort ICrmCompensator_AbortRecord ICrmCompensator_EndAbort
            ICrmCompensatorVariants_SetLogControlVariants ICrmCompensatorVariants_BeginPrepareVariants ICrmCompensatorVariants_PrepareRecordVariants ICrmCompensatorVariants_EndPrepareVariants ICrmCompensatorVariants_BeginCommitVariants ICrmCompensatorVariants_CommitRecordVariants ICrmCompensatorVariants_EndCommitVariants ICrmCompensatorVariants_BeginAbortVariants ICrmCompensatorVariants_AbortRecordVariants ICrmCompensatorVariants_EndAbortVariants
            ICrmFormatLogRecords_GetColumnCount ICrmFormatLogRecords_GetColumnHeaders ICrmFormatLogRecords_GetColumn ICrmFormatLogRecords_GetColumnVariants
            ICrmLogControl_get_TransactionUOW ICrmLogControl_RegisterCompensator ICrmLogControl_WriteLogRecordVariants ICrmLogControl_ForceLog ICrmLogControl_ForgetLogRecord ICrmLogControl_ForceTransactionToAbort ICrmLogControl_WriteLogRecord
            ICrmMonitor_GetClerks ICrmMonitor_HoldClerk
            ICrmMonitorClerks_Item ICrmMonitorClerks_get__NewEnum ICrmMonitorClerks_get_Count ICrmMonitorClerks_ProgIdCompensator ICrmMonitorClerks_Description ICrmMonitorClerks_TransactionUOW ICrmMonitorClerks_ActivityId
            ICrmMonitorLogRecords_get_Count ICrmMonitorLogRecords_get_TransactionState ICrmMonitorLogRecords_get_StructuredRecords ICrmMonitorLogRecords_GetLogRecord ICrmMonitorLogRecords_GetLogRecordVariants
            IDispenserDriver_CreateResource IDispenserDriver_RateResource IDispenserDriver_EnlistResource IDispenserDriver_ResetResource IDispenserDriver_DestroyResource IDispenserDriver_DestroyResourceS
            IDispenserManager_RegisterDispenser IDispenserManager_GetContext
            IEnumNames_Next IEnumNames_Skip IEnumNames_Reset IEnumNames_Clone
            IEventServerTrace_StartTraceGuid IEventServerTrace_StopTraceGuid IEventServerTrace_EnumTraceGuid
            IGetAppTrackerData_GetApplicationProcesses IGetAppTrackerData_GetApplicationProcessDetails IGetAppTrackerData_GetApplicationsInProcess IGetAppTrackerData_GetComponentsInProcess IGetAppTrackerData_GetComponentDetails IGetAppTrackerData_GetTrackerDataAsCollectionObject IGetAppTrackerData_GetSuggestedPollingInterval
            IGetContextProperties_Count IGetContextProperties_GetProperty IGetContextProperties_EnumNames
            IGetSecurityCallContext_GetSecurityCallContext
            IHolder_AllocResource IHolder_FreeResource IHolder_TrackResource IHolder_TrackResourceS IHolder_UntrackResource IHolder_UntrackResourceS IHolder_Close IHolder_RequestDestroyResource
            ILBEvents_TargetUp ILBEvents_TargetDown ILBEvents_EngineDefined
            IMTSActivity_SynchronousCall IMTSActivity_AsyncCall IMTSActivity_Reserved1 IMTSActivity_BindToCurrentThread IMTSActivity_UnbindFromThread
            IMTSCall_OnCall
            IMTSLocator_GetEventDispatcher
            IManagedActivationEvents_CreateManagedStub IManagedActivationEvents_DestroyManagedStub
            IManagedObjectInfo_GetIUnknown IManagedObjectInfo_GetIObjectControl IManagedObjectInfo_SetInPool IManagedObjectInfo_SetWrapperStrength
            IManagedPoolAction_LastRelease
            IManagedPooledObj_SetHeld
            IMessageMover_get_SourcePath IMessageMover_put_SourcePath IMessageMover_get_DestPath IMessageMover_put_DestPath IMessageMover_get_CommitBatchSize IMessageMover_put_CommitBatchSize IMessageMover_MoveMessages
            IMtsEventInfo_get_Names IMtsEventInfo_get_DisplayName IMtsEventInfo_get_EventID IMtsEventInfo_get_Count IMtsEventInfo_get_Value
            IMtsEvents_get_PackageName IMtsEvents_get_PackageGuid IMtsEvents_PostEvent IMtsEvents_get_FireEvents IMtsEvents_GetProcessID
            IMtsGrp_get_Count IMtsGrp_Item IMtsGrp_Refresh
            IObjPool_Reserved1 IObjPool_Reserved2 IObjPool_Reserved3 IObjPool_Reserved4 IObjPool_PutEndTx IObjPool_Reserved5 IObjPool_Reserved6
            IObjectConstruct_Construct
            IObjectConstructString_get_ConstructString
            IObjectContext_CreateInstance IObjectContext_SetComplete IObjectContext_SetAbort IObjectContext_EnableCommit IObjectContext_DisableCommit IObjectContext_IsInTransaction IObjectContext_IsSecurityEnabled IObjectContext_IsCallerInRole
            IObjectContextActivity_GetActivityId
            IObjectContextInfo_IsInTransaction IObjectContextInfo_GetTransaction IObjectContextInfo_GetTransactionId IObjectContextInfo_GetActivityId IObjectContextInfo_GetContextId
            IObjectContextInfo2_GetPartitionId IObjectContextInfo2_GetApplicationId IObjectContextInfo2_GetApplicationInstanceId
            IObjectContextTip_GetTipUrl
            IObjectControl_Activate IObjectControl_Deactivate IObjectControl_CanBePooled
            IPlaybackControl_FinalClientRetry IPlaybackControl_FinalServerRetry
            IPoolManager_ShutdownPool
            IProcessInitializer_Startup IProcessInitializer_Shutdown
            ISecurityCallContext_get_Count ISecurityCallContext_get_Item ISecurityCallContext_get__NewEnum ISecurityCallContext_IsCallerInRole ISecurityCallContext_IsSecurityEnabled ISecurityCallContext_IsUserInRole
            ISecurityCallersColl_get_Count ISecurityCallersColl_get_Item ISecurityCallersColl_get__NewEnum
            ISecurityIdentityColl_get_Count ISecurityIdentityColl_get_Item ISecurityIdentityColl_get__NewEnum
            ISecurityProperty_GetDirectCreatorSID ISecurityProperty_GetOriginalCreatorSID ISecurityProperty_GetDirectCallerSID ISecurityProperty_GetOriginalCallerSID ISecurityProperty_ReleaseSID
            ISelectCOMLBServer_Init ISelectCOMLBServer_GetLBServer
            ISendMethodEvents_SendMethodCall ISendMethodEvents_SendMethodReturn
            IServiceActivity_SynchronousCall IServiceActivity_AsynchronousCall IServiceActivity_BindToCurrentThread IServiceActivity_UnbindFromThread
            IServiceCall_OnCall
            IServiceComTIIntrinsicsConfig_ComTIIntrinsicsConfig
            IServiceIISIntrinsicsConfig_IISIntrinsicsConfig
            IServiceInheritanceConfig_ContainingContextTreatment
            IServicePartitionConfig_PartitionConfig IServicePartitionConfig_PartitionID
            IServicePool_Initialize IServicePool_GetObject IServicePool_Shutdown
            IServicePoolConfig_put_MaxPoolSize IServicePoolConfig_get_MaxPoolSize IServicePoolConfig_put_MinPoolSize IServicePoolConfig_get_MinPoolSize IServicePoolConfig_put_CreationTimeout IServicePoolConfig_get_CreationTimeout IServicePoolConfig_put_TransactionAffinity IServicePoolConfig_get_TransactionAffinity IServicePoolConfig_put_ClassFactory IServicePoolConfig_get_ClassFactory
            IServiceSxsConfig_SxsConfig IServiceSxsConfig_SxsName IServiceSxsConfig_SxsDirectory
            IServiceSynchronizationConfig_ConfigureSynchronization
            IServiceSysTxnConfig_ConfigureBYOTSysTxn
            IServiceTransactionConfig_ConfigureBYOT
            IServiceTransactionConfigBase_ConfigureTransaction IServiceTransactionConfigBase_IsolationLevel IServiceTransactionConfigBase_TransactionTimeout IServiceTransactionConfigBase_BringYourOwnTransaction IServiceTransactionConfigBase_NewTransactionDescription
            IServiceThreadPoolConfig_SelectThreadPool IServiceThreadPoolConfig_SetBindingInfo
            IServiceTrackerConfig_TrackerConfig
            ISharedProperty_get_Value ISharedProperty_put_Value
            ISharedPropertyGroup_CreatePropertyByPosition ISharedPropertyGroup_get_PropertyByPosition ISharedPropertyGroup_CreateProperty ISharedPropertyGroup_get_Property
            ISharedPropertyGroupManager_CreatePropertyGroup ISharedPropertyGroupManager_get_Group ISharedPropertyGroupManager_get__NewEnum
            ISystemAppEventData_Startup ISystemAppEventData_OnDataChanged
            IThreadPoolKnobs_GetMaxThreads IThreadPoolKnobs_GetCurrentThreads IThreadPoolKnobs_SetMaxThreads IThreadPoolKnobs_GetDeleteDelay IThreadPoolKnobs_SetDeleteDelay IThreadPoolKnobs_GetMaxQueuedRequests IThreadPoolKnobs_GetCurrentQueuedRequests IThreadPoolKnobs_SetMaxQueuedRequests IThreadPoolKnobs_SetMinThreads IThreadPoolKnobs_SetQueueDepth
            ITransactionContext_CreateInstance ITransactionContext_Commit ITransactionContext_Abort
            ITransactionContextEx_CreateInstance ITransactionContextEx_Commit ITransactionContextEx_Abort
            ITransactionProperty_Reserved1 ITransactionProperty_Reserved2 ITransactionProperty_Reserved3 ITransactionProperty_Reserved4 ITransactionProperty_Reserved5 ITransactionProperty_Reserved6 ITransactionProperty_Reserved7 ITransactionProperty_Reserved8 ITransactionProperty_Reserved9 ITransactionProperty_GetTransactionResourcePool ITransactionProperty_Reserved10 ITransactionProperty_Reserved11 ITransactionProperty_Reserved12 ITransactionProperty_Reserved13 ITransactionProperty_Reserved14 ITransactionProperty_Reserved15 ITransactionProperty_Reserved16 ITransactionProperty_Reserved17
            ITransactionProxy_Commit ITransactionProxy_Abort ITransactionProxy_Promote ITransactionProxy_CreateVoter ITransactionProxy_GetIsolationLevel ITransactionProxy_GetIdentifier ITransactionProxy_IsReusable
            ITransactionResourcePool_PutResource ITransactionResourcePool_GetResource
            ITransactionStatus_SetTransactionStatus ITransactionStatus_GetTransactionStatus
            ITxProxyHolder_GetIdentifier
            ObjectContext_CreateInstance ObjectContext_SetComplete ObjectContext_SetAbort ObjectContext_EnableCommit ObjectContext_DisableCommit ObjectContext_IsInTransaction ObjectContext_IsSecurityEnabled ObjectContext_IsCallerInRole ObjectContext_get_Count ObjectContext_get_Item ObjectContext_get__NewEnum ObjectContext_get_Security ObjectContext_get_ContextInfo
            ObjectControl_Activate ObjectControl_Deactivate ObjectControl_CanBePooled
            SecurityProperty_GetDirectCallerName SecurityProperty_GetDirectCreatorName SecurityProperty_GetOriginalCallerName SecurityProperty_GetOriginalCreatorName
        """,
    },
    "tests/windows_system_message_queuing_com_contracts_api.rs": {
        "message_queuing_com_contract_vtables_dispatch_all_methods": """
            IMSMQApplication_MachineIdOfMachineName
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IMSMQApplication2_RegisterCertificate IMSMQApplication2_MachineNameOfMachineId IMSMQApplication2_get_MSMQVersionMajor IMSMQApplication2_get_MSMQVersionMinor IMSMQApplication2_get_MSMQVersionBuild IMSMQApplication2_get_IsDsEnabled IMSMQApplication2_get_Properties
            IMSMQApplication3_get_ActiveQueues IMSMQApplication3_get_PrivateQueues IMSMQApplication3_get_DirectoryServiceServer IMSMQApplication3_get_IsConnected IMSMQApplication3_get_BytesInAllQueues IMSMQApplication3_put_Machine IMSMQApplication3_get_Machine IMSMQApplication3_Connect IMSMQApplication3_Disconnect IMSMQApplication3_Tidy
            IMSMQCollection_Item IMSMQCollection_get_Count IMSMQCollection__NewEnum
            IMSMQCoordinatedTransactionDispenser_BeginTransaction
            IMSMQCoordinatedTransactionDispenser2_BeginTransaction IMSMQCoordinatedTransactionDispenser2_get_Properties
            IMSMQCoordinatedTransactionDispenser3_BeginTransaction IMSMQCoordinatedTransactionDispenser3_get_Properties
            IMSMQDestination_Open IMSMQDestination_Close IMSMQDestination_get_IsOpen IMSMQDestination_get_IADs IMSMQDestination_putref_IADs IMSMQDestination_get_ADsPath IMSMQDestination_put_ADsPath IMSMQDestination_get_PathName IMSMQDestination_put_PathName IMSMQDestination_get_FormatName IMSMQDestination_put_FormatName IMSMQDestination_get_Destinations IMSMQDestination_putref_Destinations IMSMQDestination_get_Properties
            IMSMQEvent2_get_Properties
            IMSMQManagement_Init IMSMQManagement_get_FormatName IMSMQManagement_get_Machine IMSMQManagement_get_MessageCount IMSMQManagement_get_ForeignStatus IMSMQManagement_get_QueueType IMSMQManagement_get_IsLocal IMSMQManagement_get_TransactionalStatus IMSMQManagement_get_BytesInQueue
            IMSMQMessage_get_Class IMSMQMessage_get_PrivLevel IMSMQMessage_put_PrivLevel IMSMQMessage_get_AuthLevel IMSMQMessage_put_AuthLevel IMSMQMessage_get_IsAuthenticated IMSMQMessage_get_Delivery IMSMQMessage_put_Delivery IMSMQMessage_get_Trace IMSMQMessage_put_Trace IMSMQMessage_get_Priority IMSMQMessage_put_Priority IMSMQMessage_get_Journal IMSMQMessage_put_Journal IMSMQMessage_get_ResponseQueueInfo IMSMQMessage_putref_ResponseQueueInfo IMSMQMessage_get_AppSpecific IMSMQMessage_put_AppSpecific IMSMQMessage_get_SourceMachineGuid IMSMQMessage_get_BodyLength IMSMQMessage_get_Body IMSMQMessage_put_Body IMSMQMessage_get_AdminQueueInfo IMSMQMessage_putref_AdminQueueInfo IMSMQMessage_get_Id IMSMQMessage_get_CorrelationId IMSMQMessage_put_CorrelationId IMSMQMessage_get_Ack IMSMQMessage_put_Ack IMSMQMessage_get_Label IMSMQMessage_put_Label IMSMQMessage_get_MaxTimeToReachQueue IMSMQMessage_put_MaxTimeToReachQueue IMSMQMessage_get_MaxTimeToReceive IMSMQMessage_put_MaxTimeToReceive IMSMQMessage_get_HashAlgorithm IMSMQMessage_put_HashAlgorithm IMSMQMessage_get_EncryptAlgorithm IMSMQMessage_put_EncryptAlgorithm IMSMQMessage_get_SentTime IMSMQMessage_get_ArrivedTime IMSMQMessage_get_DestinationQueueInfo IMSMQMessage_get_SenderCertificate IMSMQMessage_put_SenderCertificate IMSMQMessage_get_SenderId IMSMQMessage_get_SenderIdType IMSMQMessage_put_SenderIdType IMSMQMessage_Send IMSMQMessage_AttachCurrentSecurityContext
            IMSMQMessage2_get_Class IMSMQMessage2_get_PrivLevel IMSMQMessage2_put_PrivLevel IMSMQMessage2_get_AuthLevel IMSMQMessage2_put_AuthLevel IMSMQMessage2_get_IsAuthenticated IMSMQMessage2_get_Delivery IMSMQMessage2_put_Delivery IMSMQMessage2_get_Trace IMSMQMessage2_put_Trace IMSMQMessage2_get_Priority IMSMQMessage2_put_Priority IMSMQMessage2_get_Journal IMSMQMessage2_put_Journal IMSMQMessage2_get_ResponseQueueInfo_v1 IMSMQMessage2_putref_ResponseQueueInfo_v1 IMSMQMessage2_get_AppSpecific IMSMQMessage2_put_AppSpecific IMSMQMessage2_get_SourceMachineGuid IMSMQMessage2_get_BodyLength IMSMQMessage2_get_Body IMSMQMessage2_put_Body IMSMQMessage2_get_AdminQueueInfo_v1 IMSMQMessage2_putref_AdminQueueInfo_v1 IMSMQMessage2_get_Id IMSMQMessage2_get_CorrelationId IMSMQMessage2_put_CorrelationId IMSMQMessage2_get_Ack IMSMQMessage2_put_Ack IMSMQMessage2_get_Label IMSMQMessage2_put_Label IMSMQMessage2_get_MaxTimeToReachQueue IMSMQMessage2_put_MaxTimeToReachQueue IMSMQMessage2_get_MaxTimeToReceive IMSMQMessage2_put_MaxTimeToReceive IMSMQMessage2_get_HashAlgorithm IMSMQMessage2_put_HashAlgorithm IMSMQMessage2_get_EncryptAlgorithm IMSMQMessage2_put_EncryptAlgorithm IMSMQMessage2_get_SentTime IMSMQMessage2_get_ArrivedTime IMSMQMessage2_get_DestinationQueueInfo IMSMQMessage2_get_SenderCertificate IMSMQMessage2_put_SenderCertificate IMSMQMessage2_get_SenderId IMSMQMessage2_get_SenderIdType IMSMQMessage2_put_SenderIdType IMSMQMessage2_Send IMSMQMessage2_AttachCurrentSecurityContext IMSMQMessage2_get_SenderVersion IMSMQMessage2_get_Extension IMSMQMessage2_put_Extension IMSMQMessage2_get_ConnectorTypeGuid IMSMQMessage2_put_ConnectorTypeGuid IMSMQMessage2_get_TransactionStatusQueueInfo IMSMQMessage2_get_DestinationSymmetricKey IMSMQMessage2_put_DestinationSymmetricKey IMSMQMessage2_get_Signature IMSMQMessage2_put_Signature IMSMQMessage2_get_AuthenticationProviderType IMSMQMessage2_put_AuthenticationProviderType IMSMQMessage2_get_AuthenticationProviderName IMSMQMessage2_put_AuthenticationProviderName IMSMQMessage2_put_SenderId IMSMQMessage2_get_MsgClass IMSMQMessage2_put_MsgClass IMSMQMessage2_get_Properties IMSMQMessage2_get_TransactionId IMSMQMessage2_get_IsFirstInTransaction IMSMQMessage2_get_IsLastInTransaction IMSMQMessage2_get_ResponseQueueInfo IMSMQMessage2_putref_ResponseQueueInfo IMSMQMessage2_get_AdminQueueInfo IMSMQMessage2_putref_AdminQueueInfo IMSMQMessage2_get_ReceivedAuthenticationLevel
            IMSMQMessage3_get_Class IMSMQMessage3_get_PrivLevel IMSMQMessage3_put_PrivLevel IMSMQMessage3_get_AuthLevel IMSMQMessage3_put_AuthLevel IMSMQMessage3_get_IsAuthenticated IMSMQMessage3_get_Delivery IMSMQMessage3_put_Delivery IMSMQMessage3_get_Trace IMSMQMessage3_put_Trace IMSMQMessage3_get_Priority IMSMQMessage3_put_Priority IMSMQMessage3_get_Journal IMSMQMessage3_put_Journal IMSMQMessage3_get_ResponseQueueInfo_v1 IMSMQMessage3_putref_ResponseQueueInfo_v1 IMSMQMessage3_get_AppSpecific IMSMQMessage3_put_AppSpecific IMSMQMessage3_get_SourceMachineGuid IMSMQMessage3_get_BodyLength IMSMQMessage3_get_Body IMSMQMessage3_put_Body IMSMQMessage3_get_AdminQueueInfo_v1 IMSMQMessage3_putref_AdminQueueInfo_v1 IMSMQMessage3_get_Id IMSMQMessage3_get_CorrelationId IMSMQMessage3_put_CorrelationId IMSMQMessage3_get_Ack IMSMQMessage3_put_Ack IMSMQMessage3_get_Label IMSMQMessage3_put_Label IMSMQMessage3_get_MaxTimeToReachQueue IMSMQMessage3_put_MaxTimeToReachQueue IMSMQMessage3_get_MaxTimeToReceive IMSMQMessage3_put_MaxTimeToReceive IMSMQMessage3_get_HashAlgorithm IMSMQMessage3_put_HashAlgorithm IMSMQMessage3_get_EncryptAlgorithm IMSMQMessage3_put_EncryptAlgorithm IMSMQMessage3_get_SentTime IMSMQMessage3_get_ArrivedTime IMSMQMessage3_get_DestinationQueueInfo IMSMQMessage3_get_SenderCertificate IMSMQMessage3_put_SenderCertificate IMSMQMessage3_get_SenderId IMSMQMessage3_get_SenderIdType IMSMQMessage3_put_SenderIdType IMSMQMessage3_Send IMSMQMessage3_AttachCurrentSecurityContext IMSMQMessage3_get_SenderVersion IMSMQMessage3_get_Extension IMSMQMessage3_put_Extension IMSMQMessage3_get_ConnectorTypeGuid IMSMQMessage3_put_ConnectorTypeGuid IMSMQMessage3_get_TransactionStatusQueueInfo IMSMQMessage3_get_DestinationSymmetricKey IMSMQMessage3_put_DestinationSymmetricKey IMSMQMessage3_get_Signature IMSMQMessage3_put_Signature IMSMQMessage3_get_AuthenticationProviderType IMSMQMessage3_put_AuthenticationProviderType IMSMQMessage3_get_AuthenticationProviderName IMSMQMessage3_put_AuthenticationProviderName IMSMQMessage3_put_SenderId IMSMQMessage3_get_MsgClass IMSMQMessage3_put_MsgClass IMSMQMessage3_get_Properties IMSMQMessage3_get_TransactionId IMSMQMessage3_get_IsFirstInTransaction IMSMQMessage3_get_IsLastInTransaction IMSMQMessage3_get_ResponseQueueInfo_v2 IMSMQMessage3_putref_ResponseQueueInfo_v2 IMSMQMessage3_get_AdminQueueInfo_v2 IMSMQMessage3_putref_AdminQueueInfo_v2 IMSMQMessage3_get_ReceivedAuthenticationLevel IMSMQMessage3_get_ResponseQueueInfo IMSMQMessage3_putref_ResponseQueueInfo IMSMQMessage3_get_AdminQueueInfo IMSMQMessage3_putref_AdminQueueInfo IMSMQMessage3_get_ResponseDestination IMSMQMessage3_putref_ResponseDestination IMSMQMessage3_get_Destination IMSMQMessage3_get_LookupId IMSMQMessage3_get_IsAuthenticated2 IMSMQMessage3_get_IsFirstInTransaction2 IMSMQMessage3_get_IsLastInTransaction2 IMSMQMessage3_AttachCurrentSecurityContext2 IMSMQMessage3_get_SoapEnvelope IMSMQMessage3_get_CompoundMessage IMSMQMessage3_put_SoapHeader IMSMQMessage3_put_SoapBody
            IMSMQMessage4_get_Class IMSMQMessage4_get_PrivLevel IMSMQMessage4_put_PrivLevel IMSMQMessage4_get_AuthLevel IMSMQMessage4_put_AuthLevel IMSMQMessage4_get_IsAuthenticated IMSMQMessage4_get_Delivery IMSMQMessage4_put_Delivery IMSMQMessage4_get_Trace IMSMQMessage4_put_Trace IMSMQMessage4_get_Priority IMSMQMessage4_put_Priority IMSMQMessage4_get_Journal IMSMQMessage4_put_Journal IMSMQMessage4_get_ResponseQueueInfo_v1 IMSMQMessage4_putref_ResponseQueueInfo_v1 IMSMQMessage4_get_AppSpecific IMSMQMessage4_put_AppSpecific IMSMQMessage4_get_SourceMachineGuid IMSMQMessage4_get_BodyLength IMSMQMessage4_get_Body IMSMQMessage4_put_Body IMSMQMessage4_get_AdminQueueInfo_v1 IMSMQMessage4_putref_AdminQueueInfo_v1 IMSMQMessage4_get_Id IMSMQMessage4_get_CorrelationId IMSMQMessage4_put_CorrelationId IMSMQMessage4_get_Ack IMSMQMessage4_put_Ack IMSMQMessage4_get_Label IMSMQMessage4_put_Label IMSMQMessage4_get_MaxTimeToReachQueue IMSMQMessage4_put_MaxTimeToReachQueue IMSMQMessage4_get_MaxTimeToReceive IMSMQMessage4_put_MaxTimeToReceive IMSMQMessage4_get_HashAlgorithm IMSMQMessage4_put_HashAlgorithm IMSMQMessage4_get_EncryptAlgorithm IMSMQMessage4_put_EncryptAlgorithm IMSMQMessage4_get_SentTime IMSMQMessage4_get_ArrivedTime IMSMQMessage4_get_DestinationQueueInfo IMSMQMessage4_get_SenderCertificate IMSMQMessage4_put_SenderCertificate IMSMQMessage4_get_SenderId IMSMQMessage4_get_SenderIdType IMSMQMessage4_put_SenderIdType IMSMQMessage4_Send IMSMQMessage4_AttachCurrentSecurityContext IMSMQMessage4_get_SenderVersion IMSMQMessage4_get_Extension IMSMQMessage4_put_Extension IMSMQMessage4_get_ConnectorTypeGuid IMSMQMessage4_put_ConnectorTypeGuid IMSMQMessage4_get_TransactionStatusQueueInfo IMSMQMessage4_get_DestinationSymmetricKey IMSMQMessage4_put_DestinationSymmetricKey IMSMQMessage4_get_Signature IMSMQMessage4_put_Signature IMSMQMessage4_get_AuthenticationProviderType IMSMQMessage4_put_AuthenticationProviderType IMSMQMessage4_get_AuthenticationProviderName IMSMQMessage4_put_AuthenticationProviderName IMSMQMessage4_put_SenderId IMSMQMessage4_get_MsgClass IMSMQMessage4_put_MsgClass IMSMQMessage4_get_Properties IMSMQMessage4_get_TransactionId IMSMQMessage4_get_IsFirstInTransaction IMSMQMessage4_get_IsLastInTransaction IMSMQMessage4_get_ResponseQueueInfo_v2 IMSMQMessage4_putref_ResponseQueueInfo_v2 IMSMQMessage4_get_AdminQueueInfo_v2 IMSMQMessage4_putref_AdminQueueInfo_v2 IMSMQMessage4_get_ReceivedAuthenticationLevel IMSMQMessage4_get_ResponseQueueInfo IMSMQMessage4_putref_ResponseQueueInfo IMSMQMessage4_get_AdminQueueInfo IMSMQMessage4_putref_AdminQueueInfo IMSMQMessage4_get_ResponseDestination IMSMQMessage4_putref_ResponseDestination IMSMQMessage4_get_Destination IMSMQMessage4_get_LookupId IMSMQMessage4_get_IsAuthenticated2 IMSMQMessage4_get_IsFirstInTransaction2 IMSMQMessage4_get_IsLastInTransaction2 IMSMQMessage4_AttachCurrentSecurityContext2 IMSMQMessage4_get_SoapEnvelope IMSMQMessage4_get_CompoundMessage IMSMQMessage4_put_SoapHeader IMSMQMessage4_put_SoapBody
            IMSMQOutgoingQueueManagement_get_State IMSMQOutgoingQueueManagement_get_NextHops IMSMQOutgoingQueueManagement_EodGetSendInfo IMSMQOutgoingQueueManagement_Resume IMSMQOutgoingQueueManagement_Pause IMSMQOutgoingQueueManagement_EodResend
            IMSMQPrivateDestination_get_Handle IMSMQPrivateDestination_put_Handle
            IMSMQPrivateEvent_get_Hwnd IMSMQPrivateEvent_FireArrivedEvent IMSMQPrivateEvent_FireArrivedErrorEvent
            IMSMQQuery_LookupQueue
            IMSMQQuery2_LookupQueue IMSMQQuery2_get_Properties
            IMSMQQuery3_LookupQueue_v2 IMSMQQuery3_get_Properties IMSMQQuery3_LookupQueue
            IMSMQQuery4_LookupQueue_v2 IMSMQQuery4_get_Properties IMSMQQuery4_LookupQueue
            IMSMQQueue_get_Access IMSMQQueue_get_ShareMode IMSMQQueue_get_QueueInfo IMSMQQueue_get_Handle IMSMQQueue_get_IsOpen IMSMQQueue_Close IMSMQQueue_Receive IMSMQQueue_Peek IMSMQQueue_EnableNotification IMSMQQueue_Reset IMSMQQueue_ReceiveCurrent IMSMQQueue_PeekNext IMSMQQueue_PeekCurrent
            IMSMQQueue2_get_Access IMSMQQueue2_get_ShareMode IMSMQQueue2_get_QueueInfo IMSMQQueue2_get_Handle IMSMQQueue2_get_IsOpen IMSMQQueue2_Close IMSMQQueue2_Receive_v1 IMSMQQueue2_Peek_v1 IMSMQQueue2_EnableNotification IMSMQQueue2_Reset IMSMQQueue2_ReceiveCurrent_v1 IMSMQQueue2_PeekNext_v1 IMSMQQueue2_PeekCurrent_v1 IMSMQQueue2_Receive IMSMQQueue2_Peek IMSMQQueue2_ReceiveCurrent IMSMQQueue2_PeekNext IMSMQQueue2_PeekCurrent IMSMQQueue2_get_Properties
            IMSMQQueue3_get_Access IMSMQQueue3_get_ShareMode IMSMQQueue3_get_QueueInfo IMSMQQueue3_get_Handle IMSMQQueue3_get_IsOpen IMSMQQueue3_Close IMSMQQueue3_Receive_v1 IMSMQQueue3_Peek_v1 IMSMQQueue3_EnableNotification IMSMQQueue3_Reset IMSMQQueue3_ReceiveCurrent_v1 IMSMQQueue3_PeekNext_v1 IMSMQQueue3_PeekCurrent_v1 IMSMQQueue3_Receive IMSMQQueue3_Peek IMSMQQueue3_ReceiveCurrent IMSMQQueue3_PeekNext IMSMQQueue3_PeekCurrent IMSMQQueue3_get_Properties IMSMQQueue3_get_Handle2 IMSMQQueue3_ReceiveByLookupId IMSMQQueue3_ReceiveNextByLookupId IMSMQQueue3_ReceivePreviousByLookupId IMSMQQueue3_ReceiveFirstByLookupId IMSMQQueue3_ReceiveLastByLookupId IMSMQQueue3_PeekByLookupId IMSMQQueue3_PeekNextByLookupId IMSMQQueue3_PeekPreviousByLookupId IMSMQQueue3_PeekFirstByLookupId IMSMQQueue3_PeekLastByLookupId IMSMQQueue3_Purge IMSMQQueue3_get_IsOpen2
            IMSMQQueue4_get_Access IMSMQQueue4_get_ShareMode IMSMQQueue4_get_QueueInfo IMSMQQueue4_get_Handle IMSMQQueue4_get_IsOpen IMSMQQueue4_Close IMSMQQueue4_Receive_v1 IMSMQQueue4_Peek_v1 IMSMQQueue4_EnableNotification IMSMQQueue4_Reset IMSMQQueue4_ReceiveCurrent_v1 IMSMQQueue4_PeekNext_v1 IMSMQQueue4_PeekCurrent_v1 IMSMQQueue4_Receive IMSMQQueue4_Peek IMSMQQueue4_ReceiveCurrent IMSMQQueue4_PeekNext IMSMQQueue4_PeekCurrent IMSMQQueue4_get_Properties IMSMQQueue4_get_Handle2 IMSMQQueue4_ReceiveByLookupId IMSMQQueue4_ReceiveNextByLookupId IMSMQQueue4_ReceivePreviousByLookupId IMSMQQueue4_ReceiveFirstByLookupId IMSMQQueue4_ReceiveLastByLookupId IMSMQQueue4_PeekByLookupId IMSMQQueue4_PeekNextByLookupId IMSMQQueue4_PeekPreviousByLookupId IMSMQQueue4_PeekFirstByLookupId IMSMQQueue4_PeekLastByLookupId IMSMQQueue4_Purge IMSMQQueue4_get_IsOpen2 IMSMQQueue4_ReceiveByLookupIdAllowPeek
            IMSMQQueueInfo_get_QueueGuid IMSMQQueueInfo_get_ServiceTypeGuid IMSMQQueueInfo_put_ServiceTypeGuid IMSMQQueueInfo_get_Label IMSMQQueueInfo_put_Label IMSMQQueueInfo_get_PathName IMSMQQueueInfo_put_PathName IMSMQQueueInfo_get_FormatName IMSMQQueueInfo_put_FormatName IMSMQQueueInfo_get_IsTransactional IMSMQQueueInfo_get_PrivLevel IMSMQQueueInfo_put_PrivLevel IMSMQQueueInfo_get_Journal IMSMQQueueInfo_put_Journal IMSMQQueueInfo_get_Quota IMSMQQueueInfo_put_Quota IMSMQQueueInfo_get_BasePriority IMSMQQueueInfo_put_BasePriority IMSMQQueueInfo_get_CreateTime IMSMQQueueInfo_get_ModifyTime IMSMQQueueInfo_get_Authenticate IMSMQQueueInfo_put_Authenticate IMSMQQueueInfo_get_JournalQuota IMSMQQueueInfo_put_JournalQuota IMSMQQueueInfo_get_IsWorldReadable IMSMQQueueInfo_Create IMSMQQueueInfo_Delete IMSMQQueueInfo_Open IMSMQQueueInfo_Refresh IMSMQQueueInfo_Update
            IMSMQQueueInfo2_get_QueueGuid IMSMQQueueInfo2_get_ServiceTypeGuid IMSMQQueueInfo2_put_ServiceTypeGuid IMSMQQueueInfo2_get_Label IMSMQQueueInfo2_put_Label IMSMQQueueInfo2_get_PathName IMSMQQueueInfo2_put_PathName IMSMQQueueInfo2_get_FormatName IMSMQQueueInfo2_put_FormatName IMSMQQueueInfo2_get_IsTransactional IMSMQQueueInfo2_get_PrivLevel IMSMQQueueInfo2_put_PrivLevel IMSMQQueueInfo2_get_Journal IMSMQQueueInfo2_put_Journal IMSMQQueueInfo2_get_Quota IMSMQQueueInfo2_put_Quota IMSMQQueueInfo2_get_BasePriority IMSMQQueueInfo2_put_BasePriority IMSMQQueueInfo2_get_CreateTime IMSMQQueueInfo2_get_ModifyTime IMSMQQueueInfo2_get_Authenticate IMSMQQueueInfo2_put_Authenticate IMSMQQueueInfo2_get_JournalQuota IMSMQQueueInfo2_put_JournalQuota IMSMQQueueInfo2_get_IsWorldReadable IMSMQQueueInfo2_Create IMSMQQueueInfo2_Delete IMSMQQueueInfo2_Open IMSMQQueueInfo2_Refresh IMSMQQueueInfo2_Update IMSMQQueueInfo2_get_PathNameDNS IMSMQQueueInfo2_get_Properties IMSMQQueueInfo2_get_Security IMSMQQueueInfo2_put_Security
            IMSMQQueueInfo3_get_QueueGuid IMSMQQueueInfo3_get_ServiceTypeGuid IMSMQQueueInfo3_put_ServiceTypeGuid IMSMQQueueInfo3_get_Label IMSMQQueueInfo3_put_Label IMSMQQueueInfo3_get_PathName IMSMQQueueInfo3_put_PathName IMSMQQueueInfo3_get_FormatName IMSMQQueueInfo3_put_FormatName IMSMQQueueInfo3_get_IsTransactional IMSMQQueueInfo3_get_PrivLevel IMSMQQueueInfo3_put_PrivLevel IMSMQQueueInfo3_get_Journal IMSMQQueueInfo3_put_Journal IMSMQQueueInfo3_get_Quota IMSMQQueueInfo3_put_Quota IMSMQQueueInfo3_get_BasePriority IMSMQQueueInfo3_put_BasePriority IMSMQQueueInfo3_get_CreateTime IMSMQQueueInfo3_get_ModifyTime IMSMQQueueInfo3_get_Authenticate IMSMQQueueInfo3_put_Authenticate IMSMQQueueInfo3_get_JournalQuota IMSMQQueueInfo3_put_JournalQuota IMSMQQueueInfo3_get_IsWorldReadable IMSMQQueueInfo3_Create IMSMQQueueInfo3_Delete IMSMQQueueInfo3_Open IMSMQQueueInfo3_Refresh IMSMQQueueInfo3_Update IMSMQQueueInfo3_get_PathNameDNS IMSMQQueueInfo3_get_Properties IMSMQQueueInfo3_get_Security IMSMQQueueInfo3_put_Security IMSMQQueueInfo3_get_IsTransactional2 IMSMQQueueInfo3_get_IsWorldReadable2 IMSMQQueueInfo3_get_MulticastAddress IMSMQQueueInfo3_put_MulticastAddress IMSMQQueueInfo3_get_ADsPath
            IMSMQQueueInfo4_get_QueueGuid IMSMQQueueInfo4_get_ServiceTypeGuid IMSMQQueueInfo4_put_ServiceTypeGuid IMSMQQueueInfo4_get_Label IMSMQQueueInfo4_put_Label IMSMQQueueInfo4_get_PathName IMSMQQueueInfo4_put_PathName IMSMQQueueInfo4_get_FormatName IMSMQQueueInfo4_put_FormatName IMSMQQueueInfo4_get_IsTransactional IMSMQQueueInfo4_get_PrivLevel IMSMQQueueInfo4_put_PrivLevel IMSMQQueueInfo4_get_Journal IMSMQQueueInfo4_put_Journal IMSMQQueueInfo4_get_Quota IMSMQQueueInfo4_put_Quota IMSMQQueueInfo4_get_BasePriority IMSMQQueueInfo4_put_BasePriority IMSMQQueueInfo4_get_CreateTime IMSMQQueueInfo4_get_ModifyTime IMSMQQueueInfo4_get_Authenticate IMSMQQueueInfo4_put_Authenticate IMSMQQueueInfo4_get_JournalQuota IMSMQQueueInfo4_put_JournalQuota IMSMQQueueInfo4_get_IsWorldReadable IMSMQQueueInfo4_Create IMSMQQueueInfo4_Delete IMSMQQueueInfo4_Open IMSMQQueueInfo4_Refresh IMSMQQueueInfo4_Update IMSMQQueueInfo4_get_PathNameDNS IMSMQQueueInfo4_get_Properties IMSMQQueueInfo4_get_Security IMSMQQueueInfo4_put_Security IMSMQQueueInfo4_get_IsTransactional2 IMSMQQueueInfo4_get_IsWorldReadable2 IMSMQQueueInfo4_get_MulticastAddress IMSMQQueueInfo4_put_MulticastAddress IMSMQQueueInfo4_get_ADsPath
            IMSMQQueueInfos_Reset IMSMQQueueInfos_Next
            IMSMQQueueInfos2_Reset IMSMQQueueInfos2_Next IMSMQQueueInfos2_get_Properties
            IMSMQQueueInfos3_Reset IMSMQQueueInfos3_Next IMSMQQueueInfos3_get_Properties
            IMSMQQueueInfos4_Reset IMSMQQueueInfos4_Next IMSMQQueueInfos4_get_Properties
            IMSMQQueueManagement_get_JournalMessageCount IMSMQQueueManagement_get_BytesInJournal IMSMQQueueManagement_EodGetReceiveInfo
            IMSMQTransaction_get_Transaction IMSMQTransaction_Commit IMSMQTransaction_Abort
            IMSMQTransaction2_InitNew IMSMQTransaction2_get_Properties
            IMSMQTransaction3_get_ITransaction
            IMSMQTransactionDispenser_BeginTransaction
            IMSMQTransactionDispenser2_BeginTransaction IMSMQTransactionDispenser2_get_Properties
            IMSMQTransactionDispenser3_BeginTransaction IMSMQTransactionDispenser3_get_Properties
        """,
    },
    "tests/windows_networking_active_directory_com_contracts_api.rs": {
        "active_directory_com_contract_vtables_dispatch_all_methods": """
            IADs_get_Name IADs_get_Class IADs_get_GUID IADs_get_ADsPath IADs_get_Parent IADs_get_Schema IADs_GetInfo IADs_SetInfo IADs_Get IADs_Put IADs_GetEx IADs_PutEx IADs_GetInfoEx
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IADsADSystemInfo_get_UserName IADsADSystemInfo_get_ComputerName IADsADSystemInfo_get_SiteName IADsADSystemInfo_get_DomainShortName IADsADSystemInfo_get_DomainDNSName IADsADSystemInfo_get_ForestDNSName IADsADSystemInfo_get_PDCRoleOwner IADsADSystemInfo_get_SchemaRoleOwner IADsADSystemInfo_get_IsNativeMode IADsADSystemInfo_GetAnyDCName IADsADSystemInfo_GetDCSiteName IADsADSystemInfo_RefreshSchemaCache IADsADSystemInfo_GetTrees
            IADsAccessControlEntry_get_AccessMask IADsAccessControlEntry_put_AccessMask IADsAccessControlEntry_get_AceType IADsAccessControlEntry_put_AceType IADsAccessControlEntry_get_AceFlags IADsAccessControlEntry_put_AceFlags IADsAccessControlEntry_get_Flags IADsAccessControlEntry_put_Flags IADsAccessControlEntry_get_ObjectType IADsAccessControlEntry_put_ObjectType IADsAccessControlEntry_get_InheritedObjectType IADsAccessControlEntry_put_InheritedObjectType IADsAccessControlEntry_get_Trustee IADsAccessControlEntry_put_Trustee
            IADsAccessControlList_get_AclRevision IADsAccessControlList_put_AclRevision IADsAccessControlList_get_AceCount IADsAccessControlList_put_AceCount IADsAccessControlList_AddAce IADsAccessControlList_RemoveAce IADsAccessControlList_CopyAccessList IADsAccessControlList_get__NewEnum
            IADsAcl_get_ProtectedAttrName IADsAcl_put_ProtectedAttrName IADsAcl_get_SubjectName IADsAcl_put_SubjectName IADsAcl_get_Privileges IADsAcl_put_Privileges IADsAcl_CopyAcl
            IADsAggregatee_ConnectAsAggregatee IADsAggregatee_DisconnectAsAggregatee IADsAggregatee_RelinquishInterface IADsAggregatee_RestoreInterface
            IADsAggregator_ConnectAsAggregator IADsAggregator_DisconnectAsAggregator
            IADsBackLink_get_RemoteID IADsBackLink_put_RemoteID IADsBackLink_get_ObjectName IADsBackLink_put_ObjectName
            IADsCaseIgnoreList_get_CaseIgnoreList IADsCaseIgnoreList_put_CaseIgnoreList
            IADsClass_get_PrimaryInterface IADsClass_get_CLSID IADsClass_put_CLSID IADsClass_get_OID IADsClass_put_OID IADsClass_get_Abstract IADsClass_put_Abstract IADsClass_get_Auxiliary IADsClass_put_Auxiliary IADsClass_get_MandatoryProperties IADsClass_put_MandatoryProperties IADsClass_get_OptionalProperties IADsClass_put_OptionalProperties IADsClass_get_NamingProperties IADsClass_put_NamingProperties IADsClass_get_DerivedFrom IADsClass_put_DerivedFrom IADsClass_get_AuxDerivedFrom IADsClass_put_AuxDerivedFrom IADsClass_get_PossibleSuperiors IADsClass_put_PossibleSuperiors IADsClass_get_Containment IADsClass_put_Containment IADsClass_get_Container IADsClass_put_Container IADsClass_get_HelpFileName IADsClass_put_HelpFileName IADsClass_get_HelpFileContext IADsClass_put_HelpFileContext IADsClass_Qualifiers
            IADsCollection_get__NewEnum IADsCollection_Add IADsCollection_Remove IADsCollection_GetObject
            IADsComputer_get_ComputerID IADsComputer_get_Site IADsComputer_get_Description IADsComputer_put_Description IADsComputer_get_Location IADsComputer_put_Location IADsComputer_get_PrimaryUser IADsComputer_put_PrimaryUser IADsComputer_get_Owner IADsComputer_put_Owner IADsComputer_get_Division IADsComputer_put_Division IADsComputer_get_Department IADsComputer_put_Department IADsComputer_get_Role IADsComputer_put_Role IADsComputer_get_OperatingSystem IADsComputer_put_OperatingSystem IADsComputer_get_OperatingSystemVersion IADsComputer_put_OperatingSystemVersion IADsComputer_get_Model IADsComputer_put_Model IADsComputer_get_Processor IADsComputer_put_Processor IADsComputer_get_ProcessorCount IADsComputer_put_ProcessorCount IADsComputer_get_MemorySize IADsComputer_put_MemorySize IADsComputer_get_StorageCapacity IADsComputer_put_StorageCapacity IADsComputer_get_NetAddresses IADsComputer_put_NetAddresses
            IADsComputerOperations_Status IADsComputerOperations_Shutdown
            IADsContainer_get_Count IADsContainer_get__NewEnum IADsContainer_get_Filter IADsContainer_put_Filter IADsContainer_get_Hints IADsContainer_put_Hints IADsContainer_GetObject IADsContainer_Create IADsContainer_Delete IADsContainer_CopyHere IADsContainer_MoveHere
            IADsDNWithBinary_get_BinaryValue IADsDNWithBinary_put_BinaryValue IADsDNWithBinary_get_DNString IADsDNWithBinary_put_DNString
            IADsDNWithString_get_StringValue IADsDNWithString_put_StringValue IADsDNWithString_get_DNString IADsDNWithString_put_DNString
            IADsDeleteOps_DeleteObject
            IADsDomain_get_IsWorkgroup IADsDomain_get_MinPasswordLength IADsDomain_put_MinPasswordLength IADsDomain_get_MinPasswordAge IADsDomain_put_MinPasswordAge IADsDomain_get_MaxPasswordAge IADsDomain_put_MaxPasswordAge IADsDomain_get_MaxBadPasswordsAllowed IADsDomain_put_MaxBadPasswordsAllowed IADsDomain_get_PasswordHistoryLength IADsDomain_put_PasswordHistoryLength IADsDomain_get_PasswordAttributes IADsDomain_put_PasswordAttributes IADsDomain_get_AutoUnlockInterval IADsDomain_put_AutoUnlockInterval IADsDomain_get_LockoutObservationInterval IADsDomain_put_LockoutObservationInterval
            IADsEmail_get_Type IADsEmail_put_Type IADsEmail_get_Address IADsEmail_put_Address
            IADsExtension_Operate IADsExtension_PrivateGetIDsOfNames IADsExtension_PrivateInvoke
            IADsFaxNumber_get_TelephoneNumber IADsFaxNumber_put_TelephoneNumber IADsFaxNumber_get_Parameters IADsFaxNumber_put_Parameters
            IADsFileService_get_Description IADsFileService_put_Description IADsFileService_get_MaxUserCount IADsFileService_put_MaxUserCount
            IADsService_get_HostComputer IADsService_put_HostComputer IADsService_get_DisplayName IADsService_put_DisplayName IADsService_get_Version IADsService_put_Version IADsService_get_ServiceType IADsService_put_ServiceType IADsService_get_StartType IADsService_put_StartType IADsService_get_Path IADsService_put_Path IADsService_get_StartupParameters IADsService_put_StartupParameters IADsService_get_ErrorControl IADsService_put_ErrorControl IADsService_get_LoadOrderGroup IADsService_put_LoadOrderGroup IADsService_get_ServiceAccountName IADsService_put_ServiceAccountName IADsService_get_ServiceAccountPath IADsService_put_ServiceAccountPath IADsService_get_Dependencies IADsService_put_Dependencies
            IADsFileServiceOperations_Sessions IADsFileServiceOperations_Resources
            IADsServiceOperations_get_Status IADsServiceOperations_Start IADsServiceOperations_Stop IADsServiceOperations_Pause IADsServiceOperations_Continue IADsServiceOperations_SetPassword
            IADsFileShare_get_CurrentUserCount IADsFileShare_get_Description IADsFileShare_put_Description IADsFileShare_get_HostComputer IADsFileShare_put_HostComputer IADsFileShare_get_Path IADsFileShare_put_Path IADsFileShare_get_MaxUserCount IADsFileShare_put_MaxUserCount
            IADsGroup_get_Description IADsGroup_put_Description IADsGroup_Members IADsGroup_IsMember IADsGroup_Add IADsGroup_Remove
            IADsHold_get_ObjectName IADsHold_put_ObjectName IADsHold_get_Amount IADsHold_put_Amount
            IADsLargeInteger_get_HighPart IADsLargeInteger_put_HighPart IADsLargeInteger_get_LowPart IADsLargeInteger_put_LowPart
            IADsLocality_get_Description IADsLocality_put_Description IADsLocality_get_LocalityName IADsLocality_put_LocalityName IADsLocality_get_PostalAddress IADsLocality_put_PostalAddress IADsLocality_get_SeeAlso IADsLocality_put_SeeAlso
            IADsMembers_get_Count IADsMembers_get__NewEnum IADsMembers_get_Filter IADsMembers_put_Filter
            IADsNameTranslate_put_ChaseReferral IADsNameTranslate_Init IADsNameTranslate_InitEx IADsNameTranslate_Set IADsNameTranslate_Get IADsNameTranslate_SetEx IADsNameTranslate_GetEx
            IADsNamespaces_get_DefaultContainer IADsNamespaces_put_DefaultContainer
            IADsNetAddress_get_AddressType IADsNetAddress_put_AddressType IADsNetAddress_get_Address IADsNetAddress_put_Address
            IADsO_get_Description IADsO_put_Description IADsO_get_LocalityName IADsO_put_LocalityName IADsO_get_PostalAddress IADsO_put_PostalAddress IADsO_get_TelephoneNumber IADsO_put_TelephoneNumber IADsO_get_FaxNumber IADsO_put_FaxNumber IADsO_get_SeeAlso IADsO_put_SeeAlso
            IADsOU_get_Description IADsOU_put_Description IADsOU_get_LocalityName IADsOU_put_LocalityName IADsOU_get_PostalAddress IADsOU_put_PostalAddress IADsOU_get_TelephoneNumber IADsOU_put_TelephoneNumber IADsOU_get_FaxNumber IADsOU_put_FaxNumber IADsOU_get_SeeAlso IADsOU_put_SeeAlso IADsOU_get_BusinessCategory IADsOU_put_BusinessCategory
            IADsObjectOptions_GetOption IADsObjectOptions_SetOption
            IADsOctetList_get_OctetList IADsOctetList_put_OctetList
            IADsOpenDSObject_OpenDSObject
            IADsPath_get_Type IADsPath_put_Type IADsPath_get_VolumeName IADsPath_put_VolumeName IADsPath_get_Path IADsPath_put_Path
            IADsPathname_Set IADsPathname_SetDisplayType IADsPathname_Retrieve IADsPathname_GetNumElements IADsPathname_GetElement IADsPathname_AddLeafElement IADsPathname_RemoveLeafElement IADsPathname_CopyPath IADsPathname_GetEscapedElement IADsPathname_get_EscapedMode IADsPathname_put_EscapedMode
            IADsPostalAddress_get_PostalAddress IADsPostalAddress_put_PostalAddress
            IADsPrintJob_get_HostPrintQueue IADsPrintJob_get_User IADsPrintJob_get_UserPath IADsPrintJob_get_TimeSubmitted IADsPrintJob_get_TotalPages IADsPrintJob_get_Size IADsPrintJob_get_Description IADsPrintJob_put_Description IADsPrintJob_get_Priority IADsPrintJob_put_Priority IADsPrintJob_get_StartTime IADsPrintJob_put_StartTime IADsPrintJob_get_UntilTime IADsPrintJob_put_UntilTime IADsPrintJob_get_Notify IADsPrintJob_put_Notify IADsPrintJob_get_NotifyPath IADsPrintJob_put_NotifyPath
            IADsPrintJobOperations_get_Status IADsPrintJobOperations_get_TimeElapsed IADsPrintJobOperations_get_PagesPrinted IADsPrintJobOperations_get_Position IADsPrintJobOperations_put_Position IADsPrintJobOperations_Pause IADsPrintJobOperations_Resume
            IADsPrintQueue_get_PrinterPath IADsPrintQueue_put_PrinterPath IADsPrintQueue_get_Model IADsPrintQueue_put_Model IADsPrintQueue_get_Datatype IADsPrintQueue_put_Datatype IADsPrintQueue_get_PrintProcessor IADsPrintQueue_put_PrintProcessor IADsPrintQueue_get_Description IADsPrintQueue_put_Description IADsPrintQueue_get_Location IADsPrintQueue_put_Location IADsPrintQueue_get_StartTime IADsPrintQueue_put_StartTime IADsPrintQueue_get_UntilTime IADsPrintQueue_put_UntilTime IADsPrintQueue_get_DefaultJobPriority IADsPrintQueue_put_DefaultJobPriority IADsPrintQueue_get_Priority IADsPrintQueue_put_Priority IADsPrintQueue_get_BannerPage IADsPrintQueue_put_BannerPage IADsPrintQueue_get_PrintDevices IADsPrintQueue_put_PrintDevices IADsPrintQueue_get_NetAddresses IADsPrintQueue_put_NetAddresses
            IADsPrintQueueOperations_get_Status IADsPrintQueueOperations_PrintJobs IADsPrintQueueOperations_Pause IADsPrintQueueOperations_Resume IADsPrintQueueOperations_Purge
            IADsProperty_get_OID IADsProperty_put_OID IADsProperty_get_Syntax IADsProperty_put_Syntax IADsProperty_get_MaxRange IADsProperty_put_MaxRange IADsProperty_get_MinRange IADsProperty_put_MinRange IADsProperty_get_MultiValued IADsProperty_put_MultiValued IADsProperty_Qualifiers
            IADsPropertyEntry_Clear IADsPropertyEntry_get_Name IADsPropertyEntry_put_Name IADsPropertyEntry_get_ADsType IADsPropertyEntry_put_ADsType IADsPropertyEntry_get_ControlCode IADsPropertyEntry_put_ControlCode IADsPropertyEntry_get_Values IADsPropertyEntry_put_Values
            IADsPropertyList_get_PropertyCount IADsPropertyList_Next IADsPropertyList_Skip IADsPropertyList_Reset IADsPropertyList_Item IADsPropertyList_GetPropertyItem IADsPropertyList_PutPropertyItem IADsPropertyList_ResetPropertyItem IADsPropertyList_PurgePropertyList
            IADsPropertyValue_Clear IADsPropertyValue_get_ADsType IADsPropertyValue_put_ADsType IADsPropertyValue_get_DNString IADsPropertyValue_put_DNString IADsPropertyValue_get_CaseExactString IADsPropertyValue_put_CaseExactString IADsPropertyValue_get_CaseIgnoreString IADsPropertyValue_put_CaseIgnoreString IADsPropertyValue_get_PrintableString IADsPropertyValue_put_PrintableString IADsPropertyValue_get_NumericString IADsPropertyValue_put_NumericString IADsPropertyValue_get_Boolean IADsPropertyValue_put_Boolean IADsPropertyValue_get_Integer IADsPropertyValue_put_Integer IADsPropertyValue_get_OctetString IADsPropertyValue_put_OctetString IADsPropertyValue_get_SecurityDescriptor IADsPropertyValue_put_SecurityDescriptor IADsPropertyValue_get_LargeInteger IADsPropertyValue_put_LargeInteger IADsPropertyValue_get_UTCTime IADsPropertyValue_put_UTCTime
            IADsPropertyValue2_GetObjectProperty IADsPropertyValue2_PutObjectProperty
            IADsReplicaPointer_get_ServerName IADsReplicaPointer_put_ServerName IADsReplicaPointer_get_ReplicaType IADsReplicaPointer_put_ReplicaType IADsReplicaPointer_get_ReplicaNumber IADsReplicaPointer_put_ReplicaNumber IADsReplicaPointer_get_Count IADsReplicaPointer_put_Count IADsReplicaPointer_get_ReplicaAddressHints IADsReplicaPointer_put_ReplicaAddressHints
            IADsResource_get_User IADsResource_get_UserPath IADsResource_get_Path IADsResource_get_LockCount
            IADsSecurityDescriptor_get_Revision IADsSecurityDescriptor_put_Revision IADsSecurityDescriptor_get_Control IADsSecurityDescriptor_put_Control IADsSecurityDescriptor_get_Owner IADsSecurityDescriptor_put_Owner IADsSecurityDescriptor_get_OwnerDefaulted IADsSecurityDescriptor_put_OwnerDefaulted IADsSecurityDescriptor_get_Group IADsSecurityDescriptor_put_Group IADsSecurityDescriptor_get_GroupDefaulted IADsSecurityDescriptor_put_GroupDefaulted IADsSecurityDescriptor_get_DiscretionaryAcl IADsSecurityDescriptor_put_DiscretionaryAcl IADsSecurityDescriptor_get_DaclDefaulted IADsSecurityDescriptor_put_DaclDefaulted IADsSecurityDescriptor_get_SystemAcl IADsSecurityDescriptor_put_SystemAcl IADsSecurityDescriptor_get_SaclDefaulted IADsSecurityDescriptor_put_SaclDefaulted IADsSecurityDescriptor_CopySecurityDescriptor
            IADsSecurityUtility_GetSecurityDescriptor IADsSecurityUtility_SetSecurityDescriptor IADsSecurityUtility_ConvertSecurityDescriptor IADsSecurityUtility_get_SecurityMask IADsSecurityUtility_put_SecurityMask
            IADsSession_get_User IADsSession_get_UserPath IADsSession_get_Computer IADsSession_get_ComputerPath IADsSession_get_ConnectTime IADsSession_get_IdleTime
            IADsSyntax_get_OleAutoDataType IADsSyntax_put_OleAutoDataType
            IADsTimestamp_get_WholeSeconds IADsTimestamp_put_WholeSeconds IADsTimestamp_get_EventID IADsTimestamp_put_EventID
            IADsTypedName_get_ObjectName IADsTypedName_put_ObjectName IADsTypedName_get_Level IADsTypedName_put_Level IADsTypedName_get_Interval IADsTypedName_put_Interval
            IADsUser_get_BadLoginAddress IADsUser_get_BadLoginCount IADsUser_get_LastLogin IADsUser_get_LastLogoff IADsUser_get_LastFailedLogin IADsUser_get_PasswordLastChanged IADsUser_get_Description IADsUser_put_Description IADsUser_get_Division IADsUser_put_Division IADsUser_get_Department IADsUser_put_Department IADsUser_get_EmployeeID IADsUser_put_EmployeeID IADsUser_get_FullName IADsUser_put_FullName IADsUser_get_FirstName IADsUser_put_FirstName IADsUser_get_LastName IADsUser_put_LastName IADsUser_get_OtherName IADsUser_put_OtherName IADsUser_get_NamePrefix IADsUser_put_NamePrefix IADsUser_get_NameSuffix IADsUser_put_NameSuffix IADsUser_get_Title IADsUser_put_Title IADsUser_get_Manager IADsUser_put_Manager IADsUser_get_TelephoneHome IADsUser_put_TelephoneHome IADsUser_get_TelephoneMobile IADsUser_put_TelephoneMobile IADsUser_get_TelephoneNumber IADsUser_put_TelephoneNumber IADsUser_get_TelephonePager IADsUser_put_TelephonePager IADsUser_get_FaxNumber IADsUser_put_FaxNumber IADsUser_get_OfficeLocations IADsUser_put_OfficeLocations IADsUser_get_PostalAddresses IADsUser_put_PostalAddresses IADsUser_get_PostalCodes IADsUser_put_PostalCodes IADsUser_get_SeeAlso IADsUser_put_SeeAlso IADsUser_get_AccountDisabled IADsUser_put_AccountDisabled IADsUser_get_AccountExpirationDate IADsUser_put_AccountExpirationDate IADsUser_get_GraceLoginsAllowed IADsUser_put_GraceLoginsAllowed IADsUser_get_GraceLoginsRemaining IADsUser_put_GraceLoginsRemaining IADsUser_get_IsAccountLocked IADsUser_put_IsAccountLocked IADsUser_get_LoginHours IADsUser_put_LoginHours IADsUser_get_LoginWorkstations IADsUser_put_LoginWorkstations IADsUser_get_MaxLogins IADsUser_put_MaxLogins IADsUser_get_MaxStorage IADsUser_put_MaxStorage IADsUser_get_PasswordExpirationDate IADsUser_put_PasswordExpirationDate IADsUser_get_PasswordMinimumLength IADsUser_put_PasswordMinimumLength IADsUser_get_PasswordRequired IADsUser_put_PasswordRequired IADsUser_get_RequireUniquePassword IADsUser_put_RequireUniquePassword IADsUser_get_EmailAddress IADsUser_put_EmailAddress IADsUser_get_HomeDirectory IADsUser_put_HomeDirectory IADsUser_get_Languages IADsUser_put_Languages IADsUser_get_Profile IADsUser_put_Profile IADsUser_get_LoginScript IADsUser_put_LoginScript IADsUser_get_Picture IADsUser_put_Picture IADsUser_get_HomePage IADsUser_put_HomePage IADsUser_Groups IADsUser_SetPassword IADsUser_ChangePassword
            IADsWinNTSystemInfo_get_UserName IADsWinNTSystemInfo_get_ComputerName IADsWinNTSystemInfo_get_DomainName IADsWinNTSystemInfo_get_PDC
            ICommonQuery_OpenQueryWindow
            IDirectoryObject_GetObjectInformation IDirectoryObject_GetObjectAttributes IDirectoryObject_SetObjectAttributes IDirectoryObject_CreateDSObject IDirectoryObject_DeleteDSObject
            IDirectorySchemaMgmt_EnumAttributes IDirectorySchemaMgmt_CreateAttributeDefinition IDirectorySchemaMgmt_WriteAttributeDefinition IDirectorySchemaMgmt_DeleteAttributeDefinition IDirectorySchemaMgmt_EnumClasses IDirectorySchemaMgmt_WriteClassDefinition IDirectorySchemaMgmt_CreateClassDefinition IDirectorySchemaMgmt_DeleteClassDefinition
            IDirectorySearch_SetSearchPreference IDirectorySearch_ExecuteSearch IDirectorySearch_AbandonSearch IDirectorySearch_GetFirstRow IDirectorySearch_GetNextRow IDirectorySearch_GetPreviousRow IDirectorySearch_GetNextColumnName IDirectorySearch_GetColumn IDirectorySearch_FreeColumn IDirectorySearch_CloseSearchHandle
            IDsAdminCreateObj_Initialize IDsAdminCreateObj_CreateModal
            IDsAdminNewObj_SetButtons IDsAdminNewObj_GetPageCounts
            IDsAdminNewObjExt_Initialize IDsAdminNewObjExt_AddPages IDsAdminNewObjExt_SetObject IDsAdminNewObjExt_WriteData IDsAdminNewObjExt_OnError IDsAdminNewObjExt_GetSummaryInfo
            IDsAdminNewObjPrimarySite_CreateNew IDsAdminNewObjPrimarySite_Commit
            IDsAdminNotifyHandler_Initialize IDsAdminNotifyHandler_Begin IDsAdminNotifyHandler_Notify IDsAdminNotifyHandler_End
            IDsBrowseDomainTree_BrowseTo IDsBrowseDomainTree_GetDomains IDsBrowseDomainTree_FreeDomains IDsBrowseDomainTree_FlushCachedDomains IDsBrowseDomainTree_SetComputer
            IDsDisplaySpecifier_SetServer IDsDisplaySpecifier_SetLanguageID IDsDisplaySpecifier_GetDisplaySpecifier IDsDisplaySpecifier_GetIconLocation IDsDisplaySpecifier_GetIcon IDsDisplaySpecifier_GetFriendlyClassName IDsDisplaySpecifier_GetFriendlyAttributeName IDsDisplaySpecifier_IsClassContainer IDsDisplaySpecifier_GetClassCreationInfo IDsDisplaySpecifier_EnumClassAttributes IDsDisplaySpecifier_GetAttributeADsType
            IDsObjectPicker_Initialize IDsObjectPicker_InvokeDialog
            IDsObjectPickerCredentials_SetCredentials
            IPersistQuery_WriteString IPersistQuery_ReadString IPersistQuery_WriteInt IPersistQuery_ReadInt IPersistQuery_WriteStruct IPersistQuery_ReadStruct IPersistQuery_Clear
            IPersist_GetClassID
            IPrivateDispatch_ADSIInitializeDispatchManager IPrivateDispatch_ADSIGetTypeInfoCount IPrivateDispatch_ADSIGetTypeInfo IPrivateDispatch_ADSIGetIDsOfNames IPrivateDispatch_ADSIInvoke
            IPrivateUnknown_ADSIInitializeObject IPrivateUnknown_ADSIReleaseObject
            IQueryForm_Initialize IQueryForm_AddForms IQueryForm_AddPages
        """,
    },
    "tests/windows_devices_fax_com_contracts_api.rs": {
        "fax_com_contract_vtables_dispatch_all_methods": """
            IFaxAccount_get_AccountName IFaxAccount_get_Folders IFaxAccount_ListenToAccountEvents IFaxAccount_get_RegisteredEvents
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IFaxAccountFolders_get_OutgoingQueue IFaxAccountFolders_get_IncomingQueue IFaxAccountFolders_get_IncomingArchive IFaxAccountFolders_get_OutgoingArchive
            IFaxAccountIncomingArchive_get_SizeLow IFaxAccountIncomingArchive_get_SizeHigh IFaxAccountIncomingArchive_Refresh IFaxAccountIncomingArchive_GetMessages IFaxAccountIncomingArchive_GetMessage
            IFaxAccountIncomingQueue_GetJobs IFaxAccountIncomingQueue_GetJob
            IFaxAccountNotify_OnIncomingJobAdded IFaxAccountNotify_OnIncomingJobRemoved IFaxAccountNotify_OnIncomingJobChanged IFaxAccountNotify_OnOutgoingJobAdded IFaxAccountNotify_OnOutgoingJobRemoved IFaxAccountNotify_OnOutgoingJobChanged IFaxAccountNotify_OnIncomingMessageAdded IFaxAccountNotify_OnIncomingMessageRemoved IFaxAccountNotify_OnOutgoingMessageAdded IFaxAccountNotify_OnOutgoingMessageRemoved IFaxAccountNotify_OnServerShutDown
            IFaxAccountOutgoingArchive_get_SizeLow IFaxAccountOutgoingArchive_get_SizeHigh IFaxAccountOutgoingArchive_Refresh IFaxAccountOutgoingArchive_GetMessages IFaxAccountOutgoingArchive_GetMessage
            IFaxAccountOutgoingQueue_GetJobs IFaxAccountOutgoingQueue_GetJob
            IFaxAccountSet_GetAccounts IFaxAccountSet_GetAccount IFaxAccountSet_AddAccount IFaxAccountSet_RemoveAccount
            IFaxAccounts_get__NewEnum IFaxAccounts_get_Item IFaxAccounts_get_Count
            IFaxActivity_get_IncomingMessages IFaxActivity_get_RoutingMessages IFaxActivity_get_OutgoingMessages IFaxActivity_get_QueuedMessages IFaxActivity_Refresh
            IFaxActivityLogging_get_LogIncoming IFaxActivityLogging_put_LogIncoming IFaxActivityLogging_get_LogOutgoing IFaxActivityLogging_put_LogOutgoing IFaxActivityLogging_get_DatabasePath IFaxActivityLogging_put_DatabasePath IFaxActivityLogging_Refresh IFaxActivityLogging_Save
            IFaxConfiguration_get_UseArchive IFaxConfiguration_put_UseArchive IFaxConfiguration_get_ArchiveLocation IFaxConfiguration_put_ArchiveLocation IFaxConfiguration_get_SizeQuotaWarning IFaxConfiguration_put_SizeQuotaWarning IFaxConfiguration_get_HighQuotaWaterMark IFaxConfiguration_put_HighQuotaWaterMark IFaxConfiguration_get_LowQuotaWaterMark IFaxConfiguration_put_LowQuotaWaterMark IFaxConfiguration_get_ArchiveAgeLimit IFaxConfiguration_put_ArchiveAgeLimit IFaxConfiguration_get_ArchiveSizeLow IFaxConfiguration_get_ArchiveSizeHigh IFaxConfiguration_get_OutgoingQueueBlocked IFaxConfiguration_put_OutgoingQueueBlocked IFaxConfiguration_get_OutgoingQueuePaused IFaxConfiguration_put_OutgoingQueuePaused IFaxConfiguration_get_AllowPersonalCoverPages IFaxConfiguration_put_AllowPersonalCoverPages IFaxConfiguration_get_UseDeviceTSID IFaxConfiguration_put_UseDeviceTSID IFaxConfiguration_get_Retries IFaxConfiguration_put_Retries IFaxConfiguration_get_RetryDelay IFaxConfiguration_put_RetryDelay IFaxConfiguration_get_DiscountRateStart IFaxConfiguration_put_DiscountRateStart IFaxConfiguration_get_DiscountRateEnd IFaxConfiguration_put_DiscountRateEnd IFaxConfiguration_get_OutgoingQueueAgeLimit IFaxConfiguration_put_OutgoingQueueAgeLimit IFaxConfiguration_get_Branding IFaxConfiguration_put_Branding IFaxConfiguration_get_IncomingQueueBlocked IFaxConfiguration_put_IncomingQueueBlocked IFaxConfiguration_get_AutoCreateAccountOnConnect IFaxConfiguration_put_AutoCreateAccountOnConnect IFaxConfiguration_get_IncomingFaxesArePublic IFaxConfiguration_put_IncomingFaxesArePublic IFaxConfiguration_Refresh IFaxConfiguration_Save
            IFaxDevice_get_Id IFaxDevice_get_DeviceName IFaxDevice_get_ProviderUniqueName IFaxDevice_get_PoweredOff IFaxDevice_get_ReceivingNow IFaxDevice_get_SendingNow IFaxDevice_get_UsedRoutingMethods IFaxDevice_get_Description IFaxDevice_put_Description IFaxDevice_get_SendEnabled IFaxDevice_put_SendEnabled IFaxDevice_get_ReceiveMode IFaxDevice_put_ReceiveMode IFaxDevice_get_RingsBeforeAnswer IFaxDevice_put_RingsBeforeAnswer IFaxDevice_get_CSID IFaxDevice_put_CSID IFaxDevice_get_TSID IFaxDevice_put_TSID IFaxDevice_Refresh IFaxDevice_Save IFaxDevice_GetExtensionProperty IFaxDevice_SetExtensionProperty IFaxDevice_UseRoutingMethod IFaxDevice_get_RingingNow IFaxDevice_AnswerCall
            IFaxDeviceIds_get__NewEnum IFaxDeviceIds_get_Item IFaxDeviceIds_get_Count IFaxDeviceIds_Add IFaxDeviceIds_Remove IFaxDeviceIds_SetOrder
            IFaxDeviceProvider_get_FriendlyName IFaxDeviceProvider_get_ImageName IFaxDeviceProvider_get_UniqueName IFaxDeviceProvider_get_TapiProviderName IFaxDeviceProvider_get_MajorVersion IFaxDeviceProvider_get_MinorVersion IFaxDeviceProvider_get_MajorBuild IFaxDeviceProvider_get_MinorBuild IFaxDeviceProvider_get_Debug IFaxDeviceProvider_get_Status IFaxDeviceProvider_get_InitErrorCode IFaxDeviceProvider_get_DeviceIds
            IFaxDeviceProviders_get__NewEnum IFaxDeviceProviders_get_Item IFaxDeviceProviders_get_Count
            IFaxDevices_get__NewEnum IFaxDevices_get_Item IFaxDevices_get_Count IFaxDevices_get_ItemById
            IFaxDocument_get_Body IFaxDocument_put_Body IFaxDocument_get_Sender IFaxDocument_get_Recipients IFaxDocument_get_CoverPage IFaxDocument_put_CoverPage IFaxDocument_get_Subject IFaxDocument_put_Subject IFaxDocument_get_Note IFaxDocument_put_Note IFaxDocument_get_ScheduleTime IFaxDocument_put_ScheduleTime IFaxDocument_get_ReceiptAddress IFaxDocument_put_ReceiptAddress IFaxDocument_get_DocumentName IFaxDocument_put_DocumentName IFaxDocument_get_CallHandle IFaxDocument_put_CallHandle IFaxDocument_get_CoverPageType IFaxDocument_put_CoverPageType IFaxDocument_get_ScheduleType IFaxDocument_put_ScheduleType IFaxDocument_get_ReceiptType IFaxDocument_put_ReceiptType IFaxDocument_get_GroupBroadcastReceipts IFaxDocument_put_GroupBroadcastReceipts IFaxDocument_get_Priority IFaxDocument_put_Priority IFaxDocument_get_TapiConnection IFaxDocument_putref_TapiConnection IFaxDocument_Submit IFaxDocument_ConnectedSubmit IFaxDocument_get_AttachFaxToReceipt IFaxDocument_put_AttachFaxToReceipt
            IFaxDocument2_get_SubmissionId IFaxDocument2_get_Bodies IFaxDocument2_put_Bodies IFaxDocument2_Submit2 IFaxDocument2_ConnectedSubmit2
            IFaxEventLogging_get_InitEventsLevel IFaxEventLogging_put_InitEventsLevel IFaxEventLogging_get_InboundEventsLevel IFaxEventLogging_put_InboundEventsLevel IFaxEventLogging_get_OutboundEventsLevel IFaxEventLogging_put_OutboundEventsLevel IFaxEventLogging_get_GeneralEventsLevel IFaxEventLogging_put_GeneralEventsLevel IFaxEventLogging_Refresh IFaxEventLogging_Save
            IFaxFolders_get_OutgoingQueue IFaxFolders_get_IncomingQueue IFaxFolders_get_IncomingArchive IFaxFolders_get_OutgoingArchive
            IFaxInboundRouting_GetExtensions IFaxInboundRouting_GetMethods
            IFaxInboundRoutingExtension_get_FriendlyName IFaxInboundRoutingExtension_get_ImageName IFaxInboundRoutingExtension_get_UniqueName IFaxInboundRoutingExtension_get_MajorVersion IFaxInboundRoutingExtension_get_MinorVersion IFaxInboundRoutingExtension_get_MajorBuild IFaxInboundRoutingExtension_get_MinorBuild IFaxInboundRoutingExtension_get_Debug IFaxInboundRoutingExtension_get_Status IFaxInboundRoutingExtension_get_InitErrorCode IFaxInboundRoutingExtension_get_Methods
            IFaxInboundRoutingExtensions_get__NewEnum IFaxInboundRoutingExtensions_get_Item IFaxInboundRoutingExtensions_get_Count
            IFaxInboundRoutingMethod_get_Name IFaxInboundRoutingMethod_get_GUID IFaxInboundRoutingMethod_get_FunctionName IFaxInboundRoutingMethod_get_ExtensionFriendlyName IFaxInboundRoutingMethod_get_ExtensionImageName IFaxInboundRoutingMethod_get_Priority IFaxInboundRoutingMethod_put_Priority IFaxInboundRoutingMethod_Refresh IFaxInboundRoutingMethod_Save
            IFaxInboundRoutingMethods_get__NewEnum IFaxInboundRoutingMethods_get_Item IFaxInboundRoutingMethods_get_Count
            IFaxIncomingArchive_get_UseArchive IFaxIncomingArchive_put_UseArchive IFaxIncomingArchive_get_ArchiveFolder IFaxIncomingArchive_put_ArchiveFolder IFaxIncomingArchive_get_SizeQuotaWarning IFaxIncomingArchive_put_SizeQuotaWarning IFaxIncomingArchive_get_HighQuotaWaterMark IFaxIncomingArchive_put_HighQuotaWaterMark IFaxIncomingArchive_get_LowQuotaWaterMark IFaxIncomingArchive_put_LowQuotaWaterMark IFaxIncomingArchive_get_AgeLimit IFaxIncomingArchive_put_AgeLimit IFaxIncomingArchive_get_SizeLow IFaxIncomingArchive_get_SizeHigh IFaxIncomingArchive_Refresh IFaxIncomingArchive_Save IFaxIncomingArchive_GetMessages IFaxIncomingArchive_GetMessage
            IFaxIncomingJob_get_Size IFaxIncomingJob_get_Id IFaxIncomingJob_get_CurrentPage IFaxIncomingJob_get_DeviceId IFaxIncomingJob_get_Status IFaxIncomingJob_get_ExtendedStatusCode IFaxIncomingJob_get_ExtendedStatus IFaxIncomingJob_get_AvailableOperations IFaxIncomingJob_get_Retries IFaxIncomingJob_get_TransmissionStart IFaxIncomingJob_get_TransmissionEnd IFaxIncomingJob_get_CSID IFaxIncomingJob_get_TSID IFaxIncomingJob_get_CallerId IFaxIncomingJob_get_RoutingInformation IFaxIncomingJob_get_JobType IFaxIncomingJob_Cancel IFaxIncomingJob_Refresh IFaxIncomingJob_CopyTiff
            IFaxIncomingJobs_get__NewEnum IFaxIncomingJobs_get_Item IFaxIncomingJobs_get_Count
            IFaxIncomingMessage_get_Id IFaxIncomingMessage_get_Pages IFaxIncomingMessage_get_Size IFaxIncomingMessage_get_DeviceName IFaxIncomingMessage_get_Retries IFaxIncomingMessage_get_TransmissionStart IFaxIncomingMessage_get_TransmissionEnd IFaxIncomingMessage_get_CSID IFaxIncomingMessage_get_TSID IFaxIncomingMessage_get_CallerId IFaxIncomingMessage_get_RoutingInformation IFaxIncomingMessage_CopyTiff IFaxIncomingMessage_Delete
            IFaxIncomingMessage2_get_Subject IFaxIncomingMessage2_put_Subject IFaxIncomingMessage2_get_SenderName IFaxIncomingMessage2_put_SenderName IFaxIncomingMessage2_get_SenderFaxNumber IFaxIncomingMessage2_put_SenderFaxNumber IFaxIncomingMessage2_get_HasCoverPage IFaxIncomingMessage2_put_HasCoverPage IFaxIncomingMessage2_get_Recipients IFaxIncomingMessage2_put_Recipients IFaxIncomingMessage2_get_WasReAssigned IFaxIncomingMessage2_get_Read IFaxIncomingMessage2_put_Read IFaxIncomingMessage2_ReAssign IFaxIncomingMessage2_Save IFaxIncomingMessage2_Refresh
            IFaxIncomingMessageIterator_get_Message IFaxIncomingMessageIterator_get_PrefetchSize IFaxIncomingMessageIterator_put_PrefetchSize IFaxIncomingMessageIterator_get_AtEOF IFaxIncomingMessageIterator_MoveFirst IFaxIncomingMessageIterator_MoveNext
            IFaxIncomingQueue_get_Blocked IFaxIncomingQueue_put_Blocked IFaxIncomingQueue_Refresh IFaxIncomingQueue_Save IFaxIncomingQueue_GetJobs IFaxIncomingQueue_GetJob
            IFaxJobStatus_get_Status IFaxJobStatus_get_Pages IFaxJobStatus_get_Size IFaxJobStatus_get_CurrentPage IFaxJobStatus_get_DeviceId IFaxJobStatus_get_CSID IFaxJobStatus_get_TSID IFaxJobStatus_get_ExtendedStatusCode IFaxJobStatus_get_ExtendedStatus IFaxJobStatus_get_AvailableOperations IFaxJobStatus_get_Retries IFaxJobStatus_get_JobType IFaxJobStatus_get_ScheduledTime IFaxJobStatus_get_TransmissionStart IFaxJobStatus_get_TransmissionEnd IFaxJobStatus_get_CallerId IFaxJobStatus_get_RoutingInformation
            IFaxLoggingOptions_get_EventLogging IFaxLoggingOptions_get_ActivityLogging
            IFaxOutboundRouting_GetGroups IFaxOutboundRouting_GetRules
            IFaxOutboundRoutingGroup_get_Name IFaxOutboundRoutingGroup_get_Status IFaxOutboundRoutingGroup_get_DeviceIds
            IFaxOutboundRoutingGroups_get__NewEnum IFaxOutboundRoutingGroups_get_Item IFaxOutboundRoutingGroups_get_Count IFaxOutboundRoutingGroups_Add IFaxOutboundRoutingGroups_Remove
            IFaxOutboundRoutingRule_get_CountryCode IFaxOutboundRoutingRule_get_AreaCode IFaxOutboundRoutingRule_get_Status IFaxOutboundRoutingRule_get_UseDevice IFaxOutboundRoutingRule_put_UseDevice IFaxOutboundRoutingRule_get_DeviceId IFaxOutboundRoutingRule_put_DeviceId IFaxOutboundRoutingRule_get_GroupName IFaxOutboundRoutingRule_put_GroupName IFaxOutboundRoutingRule_Refresh IFaxOutboundRoutingRule_Save
            IFaxOutboundRoutingRules_get__NewEnum IFaxOutboundRoutingRules_get_Item IFaxOutboundRoutingRules_get_Count IFaxOutboundRoutingRules_ItemByCountryAndArea IFaxOutboundRoutingRules_RemoveByCountryAndArea IFaxOutboundRoutingRules_Remove IFaxOutboundRoutingRules_Add
            IFaxOutgoingArchive_get_UseArchive IFaxOutgoingArchive_put_UseArchive IFaxOutgoingArchive_get_ArchiveFolder IFaxOutgoingArchive_put_ArchiveFolder IFaxOutgoingArchive_get_SizeQuotaWarning IFaxOutgoingArchive_put_SizeQuotaWarning IFaxOutgoingArchive_get_HighQuotaWaterMark IFaxOutgoingArchive_put_HighQuotaWaterMark IFaxOutgoingArchive_get_LowQuotaWaterMark IFaxOutgoingArchive_put_LowQuotaWaterMark IFaxOutgoingArchive_get_AgeLimit IFaxOutgoingArchive_put_AgeLimit IFaxOutgoingArchive_get_SizeLow IFaxOutgoingArchive_get_SizeHigh IFaxOutgoingArchive_Refresh IFaxOutgoingArchive_Save IFaxOutgoingArchive_GetMessages IFaxOutgoingArchive_GetMessage
            IFaxOutgoingJob_get_Subject IFaxOutgoingJob_get_DocumentName IFaxOutgoingJob_get_Pages IFaxOutgoingJob_get_Size IFaxOutgoingJob_get_SubmissionId IFaxOutgoingJob_get_Id IFaxOutgoingJob_get_OriginalScheduledTime IFaxOutgoingJob_get_SubmissionTime IFaxOutgoingJob_get_ReceiptType IFaxOutgoingJob_get_Priority IFaxOutgoingJob_get_Sender IFaxOutgoingJob_get_Recipient IFaxOutgoingJob_get_CurrentPage IFaxOutgoingJob_get_DeviceId IFaxOutgoingJob_get_Status IFaxOutgoingJob_get_ExtendedStatusCode IFaxOutgoingJob_get_ExtendedStatus IFaxOutgoingJob_get_AvailableOperations IFaxOutgoingJob_get_Retries IFaxOutgoingJob_get_ScheduledTime IFaxOutgoingJob_get_TransmissionStart IFaxOutgoingJob_get_TransmissionEnd IFaxOutgoingJob_get_CSID IFaxOutgoingJob_get_TSID IFaxOutgoingJob_get_GroupBroadcastReceipts IFaxOutgoingJob_Pause IFaxOutgoingJob_Resume IFaxOutgoingJob_Restart IFaxOutgoingJob_CopyTiff IFaxOutgoingJob_Refresh IFaxOutgoingJob_Cancel
            IFaxOutgoingJob2_get_HasCoverPage IFaxOutgoingJob2_get_ReceiptAddress IFaxOutgoingJob2_get_ScheduleType
            IFaxOutgoingJobs_get__NewEnum IFaxOutgoingJobs_get_Item IFaxOutgoingJobs_get_Count
            IFaxOutgoingMessage_get_SubmissionId IFaxOutgoingMessage_get_Id IFaxOutgoingMessage_get_Subject IFaxOutgoingMessage_get_DocumentName IFaxOutgoingMessage_get_Retries IFaxOutgoingMessage_get_Pages IFaxOutgoingMessage_get_Size IFaxOutgoingMessage_get_OriginalScheduledTime IFaxOutgoingMessage_get_SubmissionTime IFaxOutgoingMessage_get_Priority IFaxOutgoingMessage_get_Sender IFaxOutgoingMessage_get_Recipient IFaxOutgoingMessage_get_DeviceName IFaxOutgoingMessage_get_TransmissionStart IFaxOutgoingMessage_get_TransmissionEnd IFaxOutgoingMessage_get_CSID IFaxOutgoingMessage_get_TSID IFaxOutgoingMessage_CopyTiff IFaxOutgoingMessage_Delete
            IFaxOutgoingMessage2_get_HasCoverPage IFaxOutgoingMessage2_get_ReceiptType IFaxOutgoingMessage2_get_ReceiptAddress IFaxOutgoingMessage2_get_Read IFaxOutgoingMessage2_put_Read IFaxOutgoingMessage2_Save IFaxOutgoingMessage2_Refresh
            IFaxOutgoingMessageIterator_get_Message IFaxOutgoingMessageIterator_get_AtEOF IFaxOutgoingMessageIterator_get_PrefetchSize IFaxOutgoingMessageIterator_put_PrefetchSize IFaxOutgoingMessageIterator_MoveFirst IFaxOutgoingMessageIterator_MoveNext
            IFaxOutgoingQueue_get_Blocked IFaxOutgoingQueue_put_Blocked IFaxOutgoingQueue_get_Paused IFaxOutgoingQueue_put_Paused IFaxOutgoingQueue_get_AllowPersonalCoverPages IFaxOutgoingQueue_put_AllowPersonalCoverPages IFaxOutgoingQueue_get_UseDeviceTSID IFaxOutgoingQueue_put_UseDeviceTSID IFaxOutgoingQueue_get_Retries IFaxOutgoingQueue_put_Retries IFaxOutgoingQueue_get_RetryDelay IFaxOutgoingQueue_put_RetryDelay IFaxOutgoingQueue_get_DiscountRateStart IFaxOutgoingQueue_put_DiscountRateStart IFaxOutgoingQueue_get_DiscountRateEnd IFaxOutgoingQueue_put_DiscountRateEnd IFaxOutgoingQueue_get_AgeLimit IFaxOutgoingQueue_put_AgeLimit IFaxOutgoingQueue_get_Branding IFaxOutgoingQueue_put_Branding IFaxOutgoingQueue_Refresh IFaxOutgoingQueue_Save IFaxOutgoingQueue_GetJobs IFaxOutgoingQueue_GetJob
            IFaxReceiptOptions_get_AuthenticationType IFaxReceiptOptions_put_AuthenticationType IFaxReceiptOptions_get_SMTPServer IFaxReceiptOptions_put_SMTPServer IFaxReceiptOptions_get_SMTPPort IFaxReceiptOptions_put_SMTPPort IFaxReceiptOptions_get_SMTPSender IFaxReceiptOptions_put_SMTPSender IFaxReceiptOptions_get_SMTPUser IFaxReceiptOptions_put_SMTPUser IFaxReceiptOptions_get_AllowedReceipts IFaxReceiptOptions_put_AllowedReceipts IFaxReceiptOptions_get_SMTPPassword IFaxReceiptOptions_put_SMTPPassword IFaxReceiptOptions_Refresh IFaxReceiptOptions_Save IFaxReceiptOptions_get_UseForInboundRouting IFaxReceiptOptions_put_UseForInboundRouting
            IFaxRecipient_get_FaxNumber IFaxRecipient_put_FaxNumber IFaxRecipient_get_Name IFaxRecipient_put_Name
            IFaxRecipients_get__NewEnum IFaxRecipients_get_Item IFaxRecipients_get_Count IFaxRecipients_Add IFaxRecipients_Remove
            IFaxSecurity_get_Descriptor IFaxSecurity_put_Descriptor IFaxSecurity_get_GrantedRights IFaxSecurity_Refresh IFaxSecurity_Save IFaxSecurity_get_InformationType IFaxSecurity_put_InformationType
            IFaxSecurity2_get_Descriptor IFaxSecurity2_put_Descriptor IFaxSecurity2_get_GrantedRights IFaxSecurity2_Refresh IFaxSecurity2_Save IFaxSecurity2_get_InformationType IFaxSecurity2_put_InformationType
            IFaxSender_get_BillingCode IFaxSender_put_BillingCode IFaxSender_get_City IFaxSender_put_City IFaxSender_get_Company IFaxSender_put_Company IFaxSender_get_Country IFaxSender_put_Country IFaxSender_get_Department IFaxSender_put_Department IFaxSender_get_Email IFaxSender_put_Email IFaxSender_get_FaxNumber IFaxSender_put_FaxNumber IFaxSender_get_HomePhone IFaxSender_put_HomePhone IFaxSender_get_Name IFaxSender_put_Name IFaxSender_get_TSID IFaxSender_put_TSID IFaxSender_get_OfficePhone IFaxSender_put_OfficePhone IFaxSender_get_OfficeLocation IFaxSender_put_OfficeLocation IFaxSender_get_State IFaxSender_put_State IFaxSender_get_StreetAddress IFaxSender_put_StreetAddress IFaxSender_get_Title IFaxSender_put_Title IFaxSender_get_ZipCode IFaxSender_put_ZipCode IFaxSender_LoadDefaultSender IFaxSender_SaveDefaultSender
            IFaxServer_Connect IFaxServer_get_ServerName IFaxServer_GetDeviceProviders IFaxServer_GetDevices IFaxServer_get_InboundRouting IFaxServer_get_Folders IFaxServer_get_LoggingOptions IFaxServer_get_MajorVersion IFaxServer_get_MinorVersion IFaxServer_get_MajorBuild IFaxServer_get_MinorBuild IFaxServer_get_Debug IFaxServer_get_Activity IFaxServer_get_OutboundRouting IFaxServer_get_ReceiptOptions IFaxServer_get_Security IFaxServer_Disconnect IFaxServer_GetExtensionProperty IFaxServer_SetExtensionProperty IFaxServer_ListenToServerEvents IFaxServer_RegisterDeviceProvider IFaxServer_UnregisterDeviceProvider IFaxServer_RegisterInboundRoutingExtension IFaxServer_UnregisterInboundRoutingExtension IFaxServer_get_RegisteredEvents IFaxServer_get_APIVersion
            IFaxServer2_get_Configuration IFaxServer2_get_CurrentAccount IFaxServer2_get_FaxAccountSet IFaxServer2_get_Security2
            IFaxServerNotify2_OnIncomingJobAdded IFaxServerNotify2_OnIncomingJobRemoved IFaxServerNotify2_OnIncomingJobChanged IFaxServerNotify2_OnOutgoingJobAdded IFaxServerNotify2_OnOutgoingJobRemoved IFaxServerNotify2_OnOutgoingJobChanged IFaxServerNotify2_OnIncomingMessageAdded IFaxServerNotify2_OnIncomingMessageRemoved IFaxServerNotify2_OnOutgoingMessageAdded IFaxServerNotify2_OnOutgoingMessageRemoved IFaxServerNotify2_OnReceiptOptionsChange IFaxServerNotify2_OnActivityLoggingConfigChange IFaxServerNotify2_OnSecurityConfigChange IFaxServerNotify2_OnEventLoggingConfigChange IFaxServerNotify2_OnOutgoingQueueConfigChange IFaxServerNotify2_OnOutgoingArchiveConfigChange IFaxServerNotify2_OnIncomingArchiveConfigChange IFaxServerNotify2_OnDevicesConfigChange IFaxServerNotify2_OnOutboundRoutingGroupsConfigChange IFaxServerNotify2_OnOutboundRoutingRulesConfigChange IFaxServerNotify2_OnServerActivityChange IFaxServerNotify2_OnQueuesStatusChange IFaxServerNotify2_OnNewCall IFaxServerNotify2_OnServerShutDown IFaxServerNotify2_OnDeviceStatusChange IFaxServerNotify2_OnGeneralServerConfigChanged
            IStiDevice_Initialize IStiDevice_GetCapabilities IStiDevice_GetStatus IStiDevice_DeviceReset IStiDevice_Diagnostic IStiDevice_Escape IStiDevice_GetLastError IStiDevice_LockDevice IStiDevice_UnLockDevice IStiDevice_RawReadData IStiDevice_RawWriteData IStiDevice_RawReadCommand IStiDevice_RawWriteCommand IStiDevice_Subscribe IStiDevice_GetLastNotificationData IStiDevice_UnSubscribe IStiDevice_GetLastErrorInfo
            IStiDeviceControl_Initialize IStiDeviceControl_RawReadData IStiDeviceControl_RawWriteData IStiDeviceControl_RawReadCommand IStiDeviceControl_RawWriteCommand IStiDeviceControl_RawDeviceControl IStiDeviceControl_GetLastError IStiDeviceControl_GetMyDevicePortName IStiDeviceControl_GetMyDeviceHandle IStiDeviceControl_GetMyDeviceOpenMode IStiDeviceControl_WriteToErrorLog
            IStiUSD_Initialize IStiUSD_GetCapabilities IStiUSD_GetStatus IStiUSD_DeviceReset IStiUSD_Diagnostic IStiUSD_Escape IStiUSD_GetLastError IStiUSD_LockDevice IStiUSD_UnLockDevice IStiUSD_RawReadData IStiUSD_RawWriteData IStiUSD_RawReadCommand IStiUSD_RawWriteCommand IStiUSD_SetNotificationHandle IStiUSD_GetNotificationData IStiUSD_GetLastErrorInfo
            IStillImageW_Initialize IStillImageW_GetDeviceList IStillImageW_GetDeviceInfo IStillImageW_CreateDevice IStillImageW_GetDeviceValue IStillImageW_SetDeviceValue IStillImageW_GetSTILaunchInformation IStillImageW_RegisterLaunchApplication IStillImageW_UnregisterLaunchApplication IStillImageW_EnableHwNotifications IStillImageW_GetHwNotificationState IStillImageW_RefreshDeviceBus IStillImageW_LaunchApplicationForDevice IStillImageW_SetupDeviceParameters IStillImageW_WriteToErrorLog
        """,
    },
    "tests/windows_system_group_policy_com_contracts_api.rs": {
        "group_policy_com_contract_vtables_dispatch_all_methods": """
            IGPEInformation_GetName IGPEInformation_GetDisplayName IGPEInformation_GetRegistryKey IGPEInformation_GetDSPath IGPEInformation_GetFileSysPath IGPEInformation_GetOptions IGPEInformation_GetType IGPEInformation_GetHint IGPEInformation_PolicyChanged
            IGPM_GetDomain IGPM_GetBackupDir IGPM_GetSitesContainer IGPM_GetRSOP IGPM_CreatePermission IGPM_CreateSearchCriteria IGPM_CreateTrustee IGPM_GetClientSideExtensions IGPM_GetConstants IGPM_GetMigrationTable IGPM_CreateMigrationTable IGPM_InitializeReporting
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IGPM2_GetBackupDirEx IGPM2_InitializeReportingEx
            IGPMAsyncCancel_Cancel
            IGPMAsyncProgress_Status
            IGPMBackup_get_ID IGPMBackup_get_GPOID IGPMBackup_get_GPODomain IGPMBackup_get_GPODisplayName IGPMBackup_get_Timestamp IGPMBackup_get_Comment IGPMBackup_get_BackupDir IGPMBackup_Delete IGPMBackup_GenerateReport IGPMBackup_GenerateReportToFile
            IGPMBackupCollection_get_Count IGPMBackupCollection_get_Item IGPMBackupCollection_get__NewEnum
            IGPMBackupDir_get_BackupDirectory IGPMBackupDir_GetBackup IGPMBackupDir_SearchBackups
            IGPMBackupDirEx_get_BackupDir IGPMBackupDirEx_get_BackupType IGPMBackupDirEx_GetBackup IGPMBackupDirEx_SearchBackups
            IGPMCSECollection_get_Count IGPMCSECollection_get_Item IGPMCSECollection_get__NewEnum
            IGPMClientSideExtension_get_ID IGPMClientSideExtension_get_DisplayName IGPMClientSideExtension_IsUserEnabled IGPMClientSideExtension_IsComputerEnabled
            IGPMConstants_get_PermGPOApply IGPMConstants_get_PermGPORead IGPMConstants_get_PermGPOEdit IGPMConstants_get_PermGPOEditSecurityAndDelete IGPMConstants_get_PermGPOCustom IGPMConstants_get_PermWMIFilterEdit IGPMConstants_get_PermWMIFilterFullControl IGPMConstants_get_PermWMIFilterCustom IGPMConstants_get_PermSOMLink IGPMConstants_get_PermSOMLogging IGPMConstants_get_PermSOMPlanning IGPMConstants_get_PermSOMGPOCreate IGPMConstants_get_PermSOMWMICreate IGPMConstants_get_PermSOMWMIFullControl IGPMConstants_get_SearchPropertyGPOPermissions IGPMConstants_get_SearchPropertyGPOEffectivePermissions IGPMConstants_get_SearchPropertyGPODisplayName IGPMConstants_get_SearchPropertyGPOWMIFilter IGPMConstants_get_SearchPropertyGPOID IGPMConstants_get_SearchPropertyGPOComputerExtensions IGPMConstants_get_SearchPropertyGPOUserExtensions IGPMConstants_get_SearchPropertySOMLinks IGPMConstants_get_SearchPropertyGPODomain IGPMConstants_get_SearchPropertyBackupMostRecent IGPMConstants_get_SearchOpEquals IGPMConstants_get_SearchOpContains IGPMConstants_get_SearchOpNotContains IGPMConstants_get_SearchOpNotEquals IGPMConstants_get_UsePDC IGPMConstants_get_UseAnyDC IGPMConstants_get_DoNotUseW2KDC IGPMConstants_get_SOMSite IGPMConstants_get_SOMDomain IGPMConstants_get_SOMOU IGPMConstants_get_SecurityFlags IGPMConstants_get_DoNotValidateDC IGPMConstants_get_ReportHTML IGPMConstants_get_ReportXML IGPMConstants_get_RSOPModeUnknown IGPMConstants_get_RSOPModePlanning IGPMConstants_get_RSOPModeLogging IGPMConstants_get_EntryTypeUser IGPMConstants_get_EntryTypeComputer IGPMConstants_get_EntryTypeLocalGroup IGPMConstants_get_EntryTypeGlobalGroup IGPMConstants_get_EntryTypeUniversalGroup IGPMConstants_get_EntryTypeUNCPath IGPMConstants_get_EntryTypeUnknown IGPMConstants_get_DestinationOptionSameAsSource IGPMConstants_get_DestinationOptionNone IGPMConstants_get_DestinationOptionByRelativeName IGPMConstants_get_DestinationOptionSet IGPMConstants_get_MigrationTableOnly IGPMConstants_get_ProcessSecurity IGPMConstants_get_RsopLoggingNoComputer IGPMConstants_get_RsopLoggingNoUser IGPMConstants_get_RsopPlanningAssumeSlowLink IGPMConstants_get_RsopPlanningLoopbackOption IGPMConstants_get_RsopPlanningAssumeUserWQLFilterTrue IGPMConstants_get_RsopPlanningAssumeCompWQLFilterTrue
            IGPMConstants2_get_BackupTypeGPO IGPMConstants2_get_BackupTypeStarterGPO IGPMConstants2_get_StarterGPOTypeSystem IGPMConstants2_get_StarterGPOTypeCustom IGPMConstants2_get_SearchPropertyStarterGPOPermissions IGPMConstants2_get_SearchPropertyStarterGPOEffectivePermissions IGPMConstants2_get_SearchPropertyStarterGPODisplayName IGPMConstants2_get_SearchPropertyStarterGPOID IGPMConstants2_get_SearchPropertyStarterGPODomain IGPMConstants2_get_PermStarterGPORead IGPMConstants2_get_PermStarterGPOEdit IGPMConstants2_get_PermStarterGPOFullControl IGPMConstants2_get_PermStarterGPOCustom IGPMConstants2_get_ReportLegacy IGPMConstants2_get_ReportComments
            IGPMDomain_get_DomainController IGPMDomain_get_Domain IGPMDomain_CreateGPO IGPMDomain_GetGPO IGPMDomain_SearchGPOs IGPMDomain_RestoreGPO IGPMDomain_GetSOM IGPMDomain_SearchSOMs IGPMDomain_GetWMIFilter IGPMDomain_SearchWMIFilters
            IGPMDomain2_CreateStarterGPO IGPMDomain2_CreateGPOFromStarterGPO IGPMDomain2_GetStarterGPO IGPMDomain2_SearchStarterGPOs IGPMDomain2_LoadStarterGPO IGPMDomain2_RestoreStarterGPO
            IGPMDomain3_GenerateReport IGPMDomain3_get_InfrastructureDC IGPMDomain3_put_InfrastructureDC IGPMDomain3_put_InfrastructureFlags
            IGPMGPO_get_DisplayName IGPMGPO_put_DisplayName IGPMGPO_get_Path IGPMGPO_get_ID IGPMGPO_get_DomainName IGPMGPO_get_CreationTime IGPMGPO_get_ModificationTime IGPMGPO_get_UserDSVersionNumber IGPMGPO_get_ComputerDSVersionNumber IGPMGPO_get_UserSysvolVersionNumber IGPMGPO_get_ComputerSysvolVersionNumber IGPMGPO_GetWMIFilter IGPMGPO_SetWMIFilter IGPMGPO_SetUserEnabled IGPMGPO_SetComputerEnabled IGPMGPO_IsUserEnabled IGPMGPO_IsComputerEnabled IGPMGPO_GetSecurityInfo IGPMGPO_SetSecurityInfo IGPMGPO_Delete IGPMGPO_Backup IGPMGPO_Import IGPMGPO_GenerateReport IGPMGPO_GenerateReportToFile IGPMGPO_CopyTo IGPMGPO_SetSecurityDescriptor IGPMGPO_GetSecurityDescriptor IGPMGPO_IsACLConsistent IGPMGPO_MakeACLConsistent
            IGPMGPO2_get_Description IGPMGPO2_put_Description
            IGPMGPO3_get_InfrastructureDC IGPMGPO3_put_InfrastructureDC IGPMGPO3_put_InfrastructureFlags
            IGPMGPOCollection_get_Count IGPMGPOCollection_get_Item IGPMGPOCollection_get__NewEnum
            IGPMGPOLink_get_GPOID IGPMGPOLink_get_GPODomain IGPMGPOLink_get_Enabled IGPMGPOLink_put_Enabled IGPMGPOLink_get_Enforced IGPMGPOLink_put_Enforced IGPMGPOLink_get_SOMLinkOrder IGPMGPOLink_get_SOM IGPMGPOLink_Delete
            IGPMGPOLinksCollection_get_Count IGPMGPOLinksCollection_get_Item IGPMGPOLinksCollection_get__NewEnum
            IGPMMapEntry_get_Source IGPMMapEntry_get_Destination IGPMMapEntry_get_DestinationOption IGPMMapEntry_get_EntryType
            IGPMMapEntryCollection_get_Count IGPMMapEntryCollection_get_Item IGPMMapEntryCollection_get__NewEnum
            IGPMMigrationTable_Save IGPMMigrationTable_Add IGPMMigrationTable_AddEntry IGPMMigrationTable_GetEntry IGPMMigrationTable_DeleteEntry IGPMMigrationTable_UpdateDestination IGPMMigrationTable_Validate IGPMMigrationTable_GetEntries
            IGPMPermission_get_Inherited IGPMPermission_get_Inheritable IGPMPermission_get_Denied IGPMPermission_get_Permission IGPMPermission_get_Trustee
            IGPMRSOP_get_Mode IGPMRSOP_get_Namespace IGPMRSOP_put_LoggingComputer IGPMRSOP_get_LoggingComputer IGPMRSOP_put_LoggingUser IGPMRSOP_get_LoggingUser IGPMRSOP_put_LoggingFlags IGPMRSOP_get_LoggingFlags IGPMRSOP_put_PlanningFlags IGPMRSOP_get_PlanningFlags IGPMRSOP_put_PlanningDomainController IGPMRSOP_get_PlanningDomainController IGPMRSOP_put_PlanningSiteName IGPMRSOP_get_PlanningSiteName IGPMRSOP_put_PlanningUser IGPMRSOP_get_PlanningUser IGPMRSOP_put_PlanningUserSOM IGPMRSOP_get_PlanningUserSOM IGPMRSOP_put_PlanningUserWMIFilters IGPMRSOP_get_PlanningUserWMIFilters IGPMRSOP_put_PlanningUserSecurityGroups IGPMRSOP_get_PlanningUserSecurityGroups IGPMRSOP_put_PlanningComputer IGPMRSOP_get_PlanningComputer IGPMRSOP_put_PlanningComputerSOM IGPMRSOP_get_PlanningComputerSOM IGPMRSOP_put_PlanningComputerWMIFilters IGPMRSOP_get_PlanningComputerWMIFilters IGPMRSOP_put_PlanningComputerSecurityGroups IGPMRSOP_get_PlanningComputerSecurityGroups IGPMRSOP_LoggingEnumerateUsers IGPMRSOP_CreateQueryResults IGPMRSOP_ReleaseQueryResults IGPMRSOP_GenerateReport IGPMRSOP_GenerateReportToFile
            IGPMResult_get_Status IGPMResult_get_Result IGPMResult_OverallStatus
            IGPMSOM_get_GPOInheritanceBlocked IGPMSOM_put_GPOInheritanceBlocked IGPMSOM_get_Name IGPMSOM_get_Path IGPMSOM_CreateGPOLink IGPMSOM_get_Type IGPMSOM_GetGPOLinks IGPMSOM_GetInheritedGPOLinks IGPMSOM_GetSecurityInfo IGPMSOM_SetSecurityInfo
            IGPMSOMCollection_get_Count IGPMSOMCollection_get_Item IGPMSOMCollection_get__NewEnum
            IGPMSearchCriteria_Add
            IGPMSecurityInfo_get_Count IGPMSecurityInfo_get_Item IGPMSecurityInfo_get__NewEnum IGPMSecurityInfo_Add IGPMSecurityInfo_Remove IGPMSecurityInfo_RemoveTrustee
            IGPMSitesContainer_get_DomainController IGPMSitesContainer_get_Domain IGPMSitesContainer_get_Forest IGPMSitesContainer_GetSite IGPMSitesContainer_SearchSites
            IGPMStarterGPO_get_DisplayName IGPMStarterGPO_put_DisplayName IGPMStarterGPO_get_Description IGPMStarterGPO_put_Description IGPMStarterGPO_get_Author IGPMStarterGPO_get_Product IGPMStarterGPO_get_CreationTime IGPMStarterGPO_get_ID IGPMStarterGPO_get_ModifiedTime IGPMStarterGPO_get_Type IGPMStarterGPO_get_ComputerVersion IGPMStarterGPO_get_UserVersion IGPMStarterGPO_get_StarterGPOVersion IGPMStarterGPO_Delete IGPMStarterGPO_Save IGPMStarterGPO_Backup IGPMStarterGPO_CopyTo IGPMStarterGPO_GenerateReport IGPMStarterGPO_GenerateReportToFile IGPMStarterGPO_GetSecurityInfo IGPMStarterGPO_SetSecurityInfo
            IGPMStarterGPOBackup_get_BackupDir IGPMStarterGPOBackup_get_Comment IGPMStarterGPOBackup_get_DisplayName IGPMStarterGPOBackup_get_Domain IGPMStarterGPOBackup_get_StarterGPOID IGPMStarterGPOBackup_get_ID IGPMStarterGPOBackup_get_Timestamp IGPMStarterGPOBackup_get_Type IGPMStarterGPOBackup_Delete IGPMStarterGPOBackup_GenerateReport IGPMStarterGPOBackup_GenerateReportToFile
            IGPMStarterGPOBackupCollection_get_Count IGPMStarterGPOBackupCollection_get_Item IGPMStarterGPOBackupCollection_get__NewEnum
            IGPMStarterGPOCollection_get_Count IGPMStarterGPOCollection_get_Item IGPMStarterGPOCollection_get__NewEnum
            IGPMStatusMessage_get_ObjectPath IGPMStatusMessage_ErrorCode IGPMStatusMessage_get_ExtensionName IGPMStatusMessage_get_SettingsName IGPMStatusMessage_OperationCode IGPMStatusMessage_get_Message
            IGPMStatusMsgCollection_get_Count IGPMStatusMsgCollection_get_Item IGPMStatusMsgCollection_get__NewEnum
            IGPMTrustee_get_TrusteeSid IGPMTrustee_get_TrusteeName IGPMTrustee_get_TrusteeDomain IGPMTrustee_get_TrusteeDSPath IGPMTrustee_get_TrusteeType
            IGPMWMIFilter_get_Path IGPMWMIFilter_put_Name IGPMWMIFilter_get_Name IGPMWMIFilter_put_Description IGPMWMIFilter_get_Description IGPMWMIFilter_GetQueryList IGPMWMIFilter_GetSecurityInfo IGPMWMIFilter_SetSecurityInfo
            IGPMWMIFilterCollection_get_Count IGPMWMIFilterCollection_get_Item IGPMWMIFilterCollection_get__NewEnum
            IGroupPolicyObject_New IGroupPolicyObject_OpenDSGPO IGroupPolicyObject_OpenLocalMachineGPO IGroupPolicyObject_OpenRemoteMachineGPO IGroupPolicyObject_Save IGroupPolicyObject_Delete IGroupPolicyObject_GetName IGroupPolicyObject_GetDisplayName IGroupPolicyObject_SetDisplayName IGroupPolicyObject_GetPath IGroupPolicyObject_GetDSPath IGroupPolicyObject_GetFileSysPath IGroupPolicyObject_GetRegistryKey IGroupPolicyObject_GetOptions IGroupPolicyObject_SetOptions IGroupPolicyObject_GetType IGroupPolicyObject_GetMachineName IGroupPolicyObject_GetPropertySheetPages
            IRSOPInformation_GetNamespace IRSOPInformation_GetFlags IRSOPInformation_GetEventLogEntryText
        """,
    },
    "tests/windows_system_performance_com_contracts_api.rs": {
        "performance_com_contract_vtables_dispatch_all_methods": """
            IAlertDataCollector_get_AlertThresholds IAlertDataCollector_put_AlertThresholds IAlertDataCollector_get_EventLog IAlertDataCollector_put_EventLog IAlertDataCollector_get_SampleInterval IAlertDataCollector_put_SampleInterval IAlertDataCollector_get_Task IAlertDataCollector_put_Task IAlertDataCollector_get_TaskRunAsSelf IAlertDataCollector_put_TaskRunAsSelf IAlertDataCollector_get_TaskArguments IAlertDataCollector_put_TaskArguments IAlertDataCollector_get_TaskUserTextArguments IAlertDataCollector_put_TaskUserTextArguments IAlertDataCollector_get_TriggerDataCollectorSet IAlertDataCollector_put_TriggerDataCollectorSet
            IDataCollector_get_DataCollectorSet IDataCollector_put_DataCollectorSet IDataCollector_get_DataCollectorType IDataCollector_get_FileName IDataCollector_put_FileName IDataCollector_get_FileNameFormat IDataCollector_put_FileNameFormat IDataCollector_get_FileNameFormatPattern IDataCollector_put_FileNameFormatPattern IDataCollector_get_LatestOutputLocation IDataCollector_put_LatestOutputLocation IDataCollector_get_LogAppend IDataCollector_put_LogAppend IDataCollector_get_LogCircular IDataCollector_put_LogCircular IDataCollector_get_LogOverwrite IDataCollector_put_LogOverwrite IDataCollector_get_Name IDataCollector_put_Name IDataCollector_get_OutputLocation IDataCollector_get_Index IDataCollector_put_Index IDataCollector_get_Xml IDataCollector_SetXml IDataCollector_CreateOutputLocation
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IApiTracingDataCollector_get_LogApiNamesOnly IApiTracingDataCollector_put_LogApiNamesOnly IApiTracingDataCollector_get_LogApisRecursively IApiTracingDataCollector_put_LogApisRecursively IApiTracingDataCollector_get_ExePath IApiTracingDataCollector_put_ExePath IApiTracingDataCollector_get_LogFilePath IApiTracingDataCollector_put_LogFilePath IApiTracingDataCollector_get_IncludeModules IApiTracingDataCollector_put_IncludeModules IApiTracingDataCollector_get_IncludeApis IApiTracingDataCollector_put_IncludeApis IApiTracingDataCollector_get_ExcludeApis IApiTracingDataCollector_put_ExcludeApis
            IConfigurationDataCollector_get_FileMaxCount IConfigurationDataCollector_put_FileMaxCount IConfigurationDataCollector_get_FileMaxRecursiveDepth IConfigurationDataCollector_put_FileMaxRecursiveDepth IConfigurationDataCollector_get_FileMaxTotalSize IConfigurationDataCollector_put_FileMaxTotalSize IConfigurationDataCollector_get_Files IConfigurationDataCollector_put_Files IConfigurationDataCollector_get_ManagementQueries IConfigurationDataCollector_put_ManagementQueries IConfigurationDataCollector_get_QueryNetworkAdapters IConfigurationDataCollector_put_QueryNetworkAdapters IConfigurationDataCollector_get_RegistryKeys IConfigurationDataCollector_put_RegistryKeys IConfigurationDataCollector_get_RegistryMaxRecursiveDepth IConfigurationDataCollector_put_RegistryMaxRecursiveDepth IConfigurationDataCollector_get_SystemStateFile IConfigurationDataCollector_put_SystemStateFile
            ICounterItem_get_Value ICounterItem_put_Color ICounterItem_get_Color ICounterItem_put_Width ICounterItem_get_Width ICounterItem_put_LineStyle ICounterItem_get_LineStyle ICounterItem_put_ScaleFactor ICounterItem_get_ScaleFactor ICounterItem_get_Path ICounterItem_GetValue ICounterItem_GetStatistics
            ICounterItem2_put_Selected ICounterItem2_get_Selected ICounterItem2_put_Visible ICounterItem2_get_Visible ICounterItem2_GetDataAt
            ICounters_get_Count ICounters_get__NewEnum ICounters_get_Item ICounters_Add ICounters_Remove
            IDataCollectorCollection_get_Count IDataCollectorCollection_get_Item IDataCollectorCollection_get__NewEnum IDataCollectorCollection_Add IDataCollectorCollection_Remove IDataCollectorCollection_Clear IDataCollectorCollection_AddRange IDataCollectorCollection_CreateDataCollectorFromXml IDataCollectorCollection_CreateDataCollector
            IDataCollectorSet_get_DataCollectors IDataCollectorSet_get_Duration IDataCollectorSet_put_Duration IDataCollectorSet_get_Description IDataCollectorSet_put_Description IDataCollectorSet_get_DescriptionUnresolved IDataCollectorSet_get_DisplayName IDataCollectorSet_put_DisplayName IDataCollectorSet_get_DisplayNameUnresolved IDataCollectorSet_get_Keywords IDataCollectorSet_put_Keywords IDataCollectorSet_get_LatestOutputLocation IDataCollectorSet_put_LatestOutputLocation IDataCollectorSet_get_Name IDataCollectorSet_get_OutputLocation IDataCollectorSet_get_RootPath IDataCollectorSet_put_RootPath IDataCollectorSet_get_Segment IDataCollectorSet_put_Segment IDataCollectorSet_get_SegmentMaxDuration IDataCollectorSet_put_SegmentMaxDuration IDataCollectorSet_get_SegmentMaxSize IDataCollectorSet_put_SegmentMaxSize IDataCollectorSet_get_SerialNumber IDataCollectorSet_put_SerialNumber IDataCollectorSet_get_Server IDataCollectorSet_get_Status IDataCollectorSet_get_Subdirectory IDataCollectorSet_put_Subdirectory IDataCollectorSet_get_SubdirectoryFormat IDataCollectorSet_put_SubdirectoryFormat IDataCollectorSet_get_SubdirectoryFormatPattern IDataCollectorSet_put_SubdirectoryFormatPattern IDataCollectorSet_get_Task IDataCollectorSet_put_Task IDataCollectorSet_get_TaskRunAsSelf IDataCollectorSet_put_TaskRunAsSelf IDataCollectorSet_get_TaskArguments IDataCollectorSet_put_TaskArguments IDataCollectorSet_get_TaskUserTextArguments IDataCollectorSet_put_TaskUserTextArguments IDataCollectorSet_get_Schedules IDataCollectorSet_get_SchedulesEnabled IDataCollectorSet_put_SchedulesEnabled IDataCollectorSet_get_UserAccount IDataCollectorSet_get_Xml IDataCollectorSet_get_Security IDataCollectorSet_put_Security IDataCollectorSet_get_StopOnCompletion IDataCollectorSet_put_StopOnCompletion IDataCollectorSet_get_DataManager IDataCollectorSet_SetCredentials IDataCollectorSet_Query IDataCollectorSet_Commit IDataCollectorSet_Delete IDataCollectorSet_Start IDataCollectorSet_Stop IDataCollectorSet_SetXml IDataCollectorSet_SetValue IDataCollectorSet_GetValue
            IDataCollectorSetCollection_get_Count IDataCollectorSetCollection_get_Item IDataCollectorSetCollection_get__NewEnum IDataCollectorSetCollection_Add IDataCollectorSetCollection_Remove IDataCollectorSetCollection_Clear IDataCollectorSetCollection_AddRange IDataCollectorSetCollection_GetDataCollectorSets
            IDataManager_get_Enabled IDataManager_put_Enabled IDataManager_get_CheckBeforeRunning IDataManager_put_CheckBeforeRunning IDataManager_get_MinFreeDisk IDataManager_put_MinFreeDisk IDataManager_get_MaxSize IDataManager_put_MaxSize IDataManager_get_MaxFolderCount IDataManager_put_MaxFolderCount IDataManager_get_ResourcePolicy IDataManager_put_ResourcePolicy IDataManager_get_FolderActions IDataManager_get_ReportSchema IDataManager_put_ReportSchema IDataManager_get_ReportFileName IDataManager_put_ReportFileName IDataManager_get_RuleTargetFileName IDataManager_put_RuleTargetFileName IDataManager_get_EventsFileName IDataManager_put_EventsFileName IDataManager_get_Rules IDataManager_put_Rules IDataManager_Run IDataManager_Extract
            IFolderAction_get_Age IFolderAction_put_Age IFolderAction_get_Size IFolderAction_put_Size IFolderAction_get_Actions IFolderAction_put_Actions IFolderAction_get_SendCabTo IFolderAction_put_SendCabTo
            IFolderActionCollection_get_Count IFolderActionCollection_get_Item IFolderActionCollection_get__NewEnum IFolderActionCollection_Add IFolderActionCollection_Remove IFolderActionCollection_Clear IFolderActionCollection_AddRange IFolderActionCollection_CreateFolderAction
            ILogFileItem_get_Path
            ILogFiles_get_Count ILogFiles_get__NewEnum ILogFiles_get_Item ILogFiles_Add ILogFiles_Remove
            IPerformanceCounterDataCollector_get_DataSourceName IPerformanceCounterDataCollector_put_DataSourceName IPerformanceCounterDataCollector_get_PerformanceCounters IPerformanceCounterDataCollector_put_PerformanceCounters IPerformanceCounterDataCollector_get_LogFileFormat IPerformanceCounterDataCollector_put_LogFileFormat IPerformanceCounterDataCollector_get_SampleInterval IPerformanceCounterDataCollector_put_SampleInterval IPerformanceCounterDataCollector_get_SegmentMaxRecords IPerformanceCounterDataCollector_put_SegmentMaxRecords
            ISchedule_get_StartDate ISchedule_put_StartDate ISchedule_get_EndDate ISchedule_put_EndDate ISchedule_get_StartTime ISchedule_put_StartTime ISchedule_get_Days ISchedule_put_Days
            IScheduleCollection_get_Count IScheduleCollection_get_Item IScheduleCollection_get__NewEnum IScheduleCollection_Add IScheduleCollection_Remove IScheduleCollection_Clear IScheduleCollection_AddRange IScheduleCollection_CreateSchedule
            ISystemMonitor_get_Appearance ISystemMonitor_put_Appearance ISystemMonitor_get_BackColor ISystemMonitor_put_BackColor ISystemMonitor_get_BorderStyle ISystemMonitor_put_BorderStyle ISystemMonitor_get_ForeColor ISystemMonitor_put_ForeColor ISystemMonitor_get_Font ISystemMonitor_putref_Font ISystemMonitor_get_Counters ISystemMonitor_put_ShowVerticalGrid ISystemMonitor_get_ShowVerticalGrid ISystemMonitor_put_ShowHorizontalGrid ISystemMonitor_get_ShowHorizontalGrid ISystemMonitor_put_ShowLegend ISystemMonitor_get_ShowLegend ISystemMonitor_put_ShowScaleLabels ISystemMonitor_get_ShowScaleLabels ISystemMonitor_put_ShowValueBar ISystemMonitor_get_ShowValueBar ISystemMonitor_put_MaximumScale ISystemMonitor_get_MaximumScale ISystemMonitor_put_MinimumScale ISystemMonitor_get_MinimumScale ISystemMonitor_put_UpdateInterval ISystemMonitor_get_UpdateInterval ISystemMonitor_put_DisplayType ISystemMonitor_get_DisplayType ISystemMonitor_put_ManualUpdate ISystemMonitor_get_ManualUpdate ISystemMonitor_put_GraphTitle ISystemMonitor_get_GraphTitle ISystemMonitor_put_YAxisLabel ISystemMonitor_get_YAxisLabel ISystemMonitor_CollectSample ISystemMonitor_UpdateGraph ISystemMonitor_BrowseCounters ISystemMonitor_DisplayProperties ISystemMonitor_Counter ISystemMonitor_AddCounter ISystemMonitor_DeleteCounter ISystemMonitor_get_BackColorCtl ISystemMonitor_put_BackColorCtl ISystemMonitor_put_LogFileName ISystemMonitor_get_LogFileName ISystemMonitor_put_LogViewStart ISystemMonitor_get_LogViewStart ISystemMonitor_put_LogViewStop ISystemMonitor_get_LogViewStop ISystemMonitor_get_GridColor ISystemMonitor_put_GridColor ISystemMonitor_get_TimeBarColor ISystemMonitor_put_TimeBarColor ISystemMonitor_get_Highlight ISystemMonitor_put_Highlight ISystemMonitor_get_ShowToolbar ISystemMonitor_put_ShowToolbar ISystemMonitor_Paste ISystemMonitor_Copy ISystemMonitor_Reset ISystemMonitor_put_ReadOnly ISystemMonitor_get_ReadOnly ISystemMonitor_put_ReportValueType ISystemMonitor_get_ReportValueType ISystemMonitor_put_MonitorDuplicateInstances ISystemMonitor_get_MonitorDuplicateInstances ISystemMonitor_put_DisplayFilter ISystemMonitor_get_DisplayFilter ISystemMonitor_get_LogFiles ISystemMonitor_put_DataSourceType ISystemMonitor_get_DataSourceType ISystemMonitor_put_SqlDsnName ISystemMonitor_get_SqlDsnName ISystemMonitor_put_SqlLogSetName ISystemMonitor_get_SqlLogSetName
            ISystemMonitor2_put_EnableDigitGrouping ISystemMonitor2_get_EnableDigitGrouping ISystemMonitor2_put_EnableToolTips ISystemMonitor2_get_EnableToolTips ISystemMonitor2_put_ShowTimeAxisLabels ISystemMonitor2_get_ShowTimeAxisLabels ISystemMonitor2_put_ChartScroll ISystemMonitor2_get_ChartScroll ISystemMonitor2_put_DataPointCount ISystemMonitor2_get_DataPointCount ISystemMonitor2_ScaleToFit ISystemMonitor2_SaveAs ISystemMonitor2_Relog ISystemMonitor2_ClearData ISystemMonitor2_get_LogSourceStartTime ISystemMonitor2_get_LogSourceStopTime ISystemMonitor2_SetLogViewRange ISystemMonitor2_GetLogViewRange ISystemMonitor2_BatchingLock ISystemMonitor2_LoadSettings
            ISystemMonitorEvents_OnCounterSelected ISystemMonitorEvents_OnCounterAdded ISystemMonitorEvents_OnCounterDeleted ISystemMonitorEvents_OnSampleCollected ISystemMonitorEvents_OnDblClick
            ITraceDataCollector_get_BufferSize ITraceDataCollector_put_BufferSize ITraceDataCollector_get_BuffersLost ITraceDataCollector_put_BuffersLost ITraceDataCollector_get_BuffersWritten ITraceDataCollector_put_BuffersWritten ITraceDataCollector_get_ClockType ITraceDataCollector_put_ClockType ITraceDataCollector_get_EventsLost ITraceDataCollector_put_EventsLost ITraceDataCollector_get_ExtendedModes ITraceDataCollector_put_ExtendedModes ITraceDataCollector_get_FlushTimer ITraceDataCollector_put_FlushTimer ITraceDataCollector_get_FreeBuffers ITraceDataCollector_put_FreeBuffers ITraceDataCollector_get_Guid ITraceDataCollector_put_Guid ITraceDataCollector_get_IsKernelTrace ITraceDataCollector_get_MaximumBuffers ITraceDataCollector_put_MaximumBuffers ITraceDataCollector_get_MinimumBuffers ITraceDataCollector_put_MinimumBuffers ITraceDataCollector_get_NumberOfBuffers ITraceDataCollector_put_NumberOfBuffers ITraceDataCollector_get_PreallocateFile ITraceDataCollector_put_PreallocateFile ITraceDataCollector_get_ProcessMode ITraceDataCollector_put_ProcessMode ITraceDataCollector_get_RealTimeBuffersLost ITraceDataCollector_put_RealTimeBuffersLost ITraceDataCollector_get_SessionId ITraceDataCollector_put_SessionId ITraceDataCollector_get_SessionName ITraceDataCollector_put_SessionName ITraceDataCollector_get_SessionThreadId ITraceDataCollector_put_SessionThreadId ITraceDataCollector_get_StreamMode ITraceDataCollector_put_StreamMode ITraceDataCollector_get_TraceDataProviders
            ITraceDataProvider_get_DisplayName ITraceDataProvider_put_DisplayName ITraceDataProvider_get_Guid ITraceDataProvider_put_Guid ITraceDataProvider_get_Level ITraceDataProvider_get_KeywordsAny ITraceDataProvider_get_KeywordsAll ITraceDataProvider_get_Properties ITraceDataProvider_get_FilterEnabled ITraceDataProvider_put_FilterEnabled ITraceDataProvider_get_FilterType ITraceDataProvider_put_FilterType ITraceDataProvider_get_FilterData ITraceDataProvider_put_FilterData ITraceDataProvider_Query ITraceDataProvider_Resolve ITraceDataProvider_SetSecurity ITraceDataProvider_GetSecurity ITraceDataProvider_GetRegisteredProcesses
            ITraceDataProviderCollection_get_Count ITraceDataProviderCollection_get_Item ITraceDataProviderCollection_get__NewEnum ITraceDataProviderCollection_Add ITraceDataProviderCollection_Remove ITraceDataProviderCollection_Clear ITraceDataProviderCollection_AddRange ITraceDataProviderCollection_CreateTraceDataProvider ITraceDataProviderCollection_GetTraceDataProviders ITraceDataProviderCollection_GetTraceDataProvidersByProcess
            IValueMap_get_Count IValueMap_get_Item IValueMap_get__NewEnum IValueMap_get_Description IValueMap_put_Description IValueMap_get_Value IValueMap_put_Value IValueMap_get_ValueMapType IValueMap_put_ValueMapType IValueMap_Add IValueMap_Remove IValueMap_Clear IValueMap_AddRange IValueMap_CreateValueMapItem
            IValueMapItem_get_Description IValueMapItem_put_Description IValueMapItem_get_Enabled IValueMapItem_put_Enabled IValueMapItem_get_Key IValueMapItem_put_Key IValueMapItem_get_Value IValueMapItem_put_Value IValueMapItem_get_ValueMapType IValueMapItem_put_ValueMapType
            Windows.Win32.System.Performance._ICounterItemUnion.get_Value Windows.Win32.System.Performance._ICounterItemUnion.put_Color Windows.Win32.System.Performance._ICounterItemUnion.get_Color Windows.Win32.System.Performance._ICounterItemUnion.put_Width Windows.Win32.System.Performance._ICounterItemUnion.get_Width Windows.Win32.System.Performance._ICounterItemUnion.put_LineStyle Windows.Win32.System.Performance._ICounterItemUnion.get_LineStyle Windows.Win32.System.Performance._ICounterItemUnion.put_ScaleFactor Windows.Win32.System.Performance._ICounterItemUnion.get_ScaleFactor Windows.Win32.System.Performance._ICounterItemUnion.get_Path Windows.Win32.System.Performance._ICounterItemUnion.GetValue Windows.Win32.System.Performance._ICounterItemUnion.GetStatistics Windows.Win32.System.Performance._ICounterItemUnion.put_Selected Windows.Win32.System.Performance._ICounterItemUnion.get_Selected Windows.Win32.System.Performance._ICounterItemUnion.put_Visible Windows.Win32.System.Performance._ICounterItemUnion.get_Visible Windows.Win32.System.Performance._ICounterItemUnion.GetDataAt
            Windows.Win32.System.Performance._ISystemMonitorUnion.get_Appearance Windows.Win32.System.Performance._ISystemMonitorUnion.put_Appearance Windows.Win32.System.Performance._ISystemMonitorUnion.get_BackColor Windows.Win32.System.Performance._ISystemMonitorUnion.put_BackColor Windows.Win32.System.Performance._ISystemMonitorUnion.get_BorderStyle Windows.Win32.System.Performance._ISystemMonitorUnion.put_BorderStyle Windows.Win32.System.Performance._ISystemMonitorUnion.get_ForeColor Windows.Win32.System.Performance._ISystemMonitorUnion.put_ForeColor Windows.Win32.System.Performance._ISystemMonitorUnion.get_Font Windows.Win32.System.Performance._ISystemMonitorUnion.putref_Font Windows.Win32.System.Performance._ISystemMonitorUnion.get_Counters Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowVerticalGrid Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowVerticalGrid Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowHorizontalGrid Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowHorizontalGrid Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowLegend Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowLegend Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowScaleLabels Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowScaleLabels Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowValueBar Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowValueBar Windows.Win32.System.Performance._ISystemMonitorUnion.put_MaximumScale Windows.Win32.System.Performance._ISystemMonitorUnion.get_MaximumScale Windows.Win32.System.Performance._ISystemMonitorUnion.put_MinimumScale Windows.Win32.System.Performance._ISystemMonitorUnion.get_MinimumScale Windows.Win32.System.Performance._ISystemMonitorUnion.put_UpdateInterval Windows.Win32.System.Performance._ISystemMonitorUnion.get_UpdateInterval Windows.Win32.System.Performance._ISystemMonitorUnion.put_DisplayType Windows.Win32.System.Performance._ISystemMonitorUnion.get_DisplayType Windows.Win32.System.Performance._ISystemMonitorUnion.put_ManualUpdate Windows.Win32.System.Performance._ISystemMonitorUnion.get_ManualUpdate Windows.Win32.System.Performance._ISystemMonitorUnion.put_GraphTitle Windows.Win32.System.Performance._ISystemMonitorUnion.get_GraphTitle Windows.Win32.System.Performance._ISystemMonitorUnion.put_YAxisLabel Windows.Win32.System.Performance._ISystemMonitorUnion.get_YAxisLabel Windows.Win32.System.Performance._ISystemMonitorUnion.CollectSample Windows.Win32.System.Performance._ISystemMonitorUnion.UpdateGraph Windows.Win32.System.Performance._ISystemMonitorUnion.BrowseCounters Windows.Win32.System.Performance._ISystemMonitorUnion.DisplayProperties Windows.Win32.System.Performance._ISystemMonitorUnion.Counter Windows.Win32.System.Performance._ISystemMonitorUnion.AddCounter Windows.Win32.System.Performance._ISystemMonitorUnion.DeleteCounter Windows.Win32.System.Performance._ISystemMonitorUnion.get_BackColorCtl Windows.Win32.System.Performance._ISystemMonitorUnion.put_BackColorCtl Windows.Win32.System.Performance._ISystemMonitorUnion.put_LogFileName Windows.Win32.System.Performance._ISystemMonitorUnion.get_LogFileName Windows.Win32.System.Performance._ISystemMonitorUnion.put_LogViewStart Windows.Win32.System.Performance._ISystemMonitorUnion.get_LogViewStart Windows.Win32.System.Performance._ISystemMonitorUnion.put_LogViewStop Windows.Win32.System.Performance._ISystemMonitorUnion.get_LogViewStop Windows.Win32.System.Performance._ISystemMonitorUnion.get_GridColor Windows.Win32.System.Performance._ISystemMonitorUnion.put_GridColor Windows.Win32.System.Performance._ISystemMonitorUnion.get_TimeBarColor Windows.Win32.System.Performance._ISystemMonitorUnion.put_TimeBarColor Windows.Win32.System.Performance._ISystemMonitorUnion.get_Highlight Windows.Win32.System.Performance._ISystemMonitorUnion.put_Highlight Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowToolbar Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowToolbar Windows.Win32.System.Performance._ISystemMonitorUnion.Paste Windows.Win32.System.Performance._ISystemMonitorUnion.Copy Windows.Win32.System.Performance._ISystemMonitorUnion.Reset Windows.Win32.System.Performance._ISystemMonitorUnion.put_ReadOnly Windows.Win32.System.Performance._ISystemMonitorUnion.get_ReadOnly Windows.Win32.System.Performance._ISystemMonitorUnion.put_ReportValueType Windows.Win32.System.Performance._ISystemMonitorUnion.get_ReportValueType Windows.Win32.System.Performance._ISystemMonitorUnion.put_MonitorDuplicateInstances Windows.Win32.System.Performance._ISystemMonitorUnion.get_MonitorDuplicateInstances Windows.Win32.System.Performance._ISystemMonitorUnion.put_DisplayFilter Windows.Win32.System.Performance._ISystemMonitorUnion.get_DisplayFilter Windows.Win32.System.Performance._ISystemMonitorUnion.get_LogFiles Windows.Win32.System.Performance._ISystemMonitorUnion.put_DataSourceType Windows.Win32.System.Performance._ISystemMonitorUnion.get_DataSourceType Windows.Win32.System.Performance._ISystemMonitorUnion.put_SqlDsnName Windows.Win32.System.Performance._ISystemMonitorUnion.get_SqlDsnName Windows.Win32.System.Performance._ISystemMonitorUnion.put_SqlLogSetName Windows.Win32.System.Performance._ISystemMonitorUnion.get_SqlLogSetName Windows.Win32.System.Performance._ISystemMonitorUnion.put_EnableDigitGrouping Windows.Win32.System.Performance._ISystemMonitorUnion.get_EnableDigitGrouping Windows.Win32.System.Performance._ISystemMonitorUnion.put_EnableToolTips Windows.Win32.System.Performance._ISystemMonitorUnion.get_EnableToolTips Windows.Win32.System.Performance._ISystemMonitorUnion.put_ShowTimeAxisLabels Windows.Win32.System.Performance._ISystemMonitorUnion.get_ShowTimeAxisLabels Windows.Win32.System.Performance._ISystemMonitorUnion.put_ChartScroll Windows.Win32.System.Performance._ISystemMonitorUnion.get_ChartScroll Windows.Win32.System.Performance._ISystemMonitorUnion.put_DataPointCount Windows.Win32.System.Performance._ISystemMonitorUnion.get_DataPointCount Windows.Win32.System.Performance._ISystemMonitorUnion.ScaleToFit Windows.Win32.System.Performance._ISystemMonitorUnion.SaveAs Windows.Win32.System.Performance._ISystemMonitorUnion.Relog Windows.Win32.System.Performance._ISystemMonitorUnion.ClearData Windows.Win32.System.Performance._ISystemMonitorUnion.get_LogSourceStartTime Windows.Win32.System.Performance._ISystemMonitorUnion.get_LogSourceStopTime Windows.Win32.System.Performance._ISystemMonitorUnion.SetLogViewRange Windows.Win32.System.Performance._ISystemMonitorUnion.GetLogViewRange Windows.Win32.System.Performance._ISystemMonitorUnion.BatchingLock Windows.Win32.System.Performance._ISystemMonitorUnion.LoadSettings
        """,
    },
    "tests/windows_security_certificates_com_contracts_api.rs": {
        "certificates_com_contract_vtables_dispatch_all_methods": """
            IAlternativeName_InitializeFromString IAlternativeName_InitializeFromRawData IAlternativeName_InitializeFromOtherName IAlternativeName_get_Type IAlternativeName_get_StrValue IAlternativeName_get_ObjectId IAlternativeName_get_RawData
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IAlternativeNames_get_ItemByIndex IAlternativeNames_get_Count IAlternativeNames_get__NewEnum IAlternativeNames_Add IAlternativeNames_Remove IAlternativeNames_Clear
            IBinaryConverter_StringToString IBinaryConverter_VariantByteArrayToString IBinaryConverter_StringToVariantByteArray
            IBinaryConverter2_StringArrayToVariantArray IBinaryConverter2_VariantArrayToStringArray
            ICEnroll_createFilePKCS10 ICEnroll_acceptFilePKCS7 ICEnroll_createPKCS10 ICEnroll_acceptPKCS7 ICEnroll_getCertFromPKCS7 ICEnroll_enumProviders ICEnroll_enumContainers ICEnroll_freeRequestInfo ICEnroll_get_MyStoreName ICEnroll_put_MyStoreName ICEnroll_get_MyStoreType ICEnroll_put_MyStoreType ICEnroll_get_MyStoreFlags ICEnroll_put_MyStoreFlags ICEnroll_get_CAStoreName ICEnroll_put_CAStoreName ICEnroll_get_CAStoreType ICEnroll_put_CAStoreType ICEnroll_get_CAStoreFlags ICEnroll_put_CAStoreFlags ICEnroll_get_RootStoreName ICEnroll_put_RootStoreName ICEnroll_get_RootStoreType ICEnroll_put_RootStoreType ICEnroll_get_RootStoreFlags ICEnroll_put_RootStoreFlags ICEnroll_get_RequestStoreName ICEnroll_put_RequestStoreName ICEnroll_get_RequestStoreType ICEnroll_put_RequestStoreType ICEnroll_get_RequestStoreFlags ICEnroll_put_RequestStoreFlags ICEnroll_get_ContainerName ICEnroll_put_ContainerName ICEnroll_get_ProviderName ICEnroll_put_ProviderName ICEnroll_get_ProviderType ICEnroll_put_ProviderType ICEnroll_get_KeySpec ICEnroll_put_KeySpec ICEnroll_get_ProviderFlags ICEnroll_put_ProviderFlags ICEnroll_get_UseExistingKeySet ICEnroll_put_UseExistingKeySet ICEnroll_get_GenKeyFlags ICEnroll_put_GenKeyFlags ICEnroll_get_DeleteRequestCert ICEnroll_put_DeleteRequestCert ICEnroll_get_WriteCertToCSP ICEnroll_put_WriteCertToCSP ICEnroll_get_SPCFileName ICEnroll_put_SPCFileName ICEnroll_get_PVKFileName ICEnroll_put_PVKFileName ICEnroll_get_HashAlgorithm ICEnroll_put_HashAlgorithm
            ICEnroll2_addCertTypeToRequest ICEnroll2_addNameValuePairToSignature ICEnroll2_get_WriteCertToUserDS ICEnroll2_put_WriteCertToUserDS ICEnroll2_get_EnableT61DNEncoding ICEnroll2_put_EnableT61DNEncoding
            ICEnroll3_InstallPKCS7 ICEnroll3_Reset ICEnroll3_GetSupportedKeySpec ICEnroll3_GetKeyLen ICEnroll3_EnumAlgs ICEnroll3_GetAlgName ICEnroll3_put_ReuseHardwareKeyIfUnableToGenNew ICEnroll3_get_ReuseHardwareKeyIfUnableToGenNew ICEnroll3_put_HashAlgID ICEnroll3_get_HashAlgID ICEnroll3_put_LimitExchangeKeyToEncipherment ICEnroll3_get_LimitExchangeKeyToEncipherment ICEnroll3_put_EnableSMIMECapabilities ICEnroll3_get_EnableSMIMECapabilities
            ICEnroll4_put_PrivateKeyArchiveCertificate ICEnroll4_get_PrivateKeyArchiveCertificate ICEnroll4_put_ThumbPrint ICEnroll4_get_ThumbPrint ICEnroll4_binaryToString ICEnroll4_stringToBinary ICEnroll4_addExtensionToRequest ICEnroll4_addAttributeToRequest ICEnroll4_addNameValuePairToRequest ICEnroll4_resetExtensions ICEnroll4_resetAttributes ICEnroll4_createRequest ICEnroll4_createFileRequest ICEnroll4_acceptResponse ICEnroll4_acceptFileResponse ICEnroll4_getCertFromResponse ICEnroll4_getCertFromFileResponse ICEnroll4_createPFX ICEnroll4_createFilePFX ICEnroll4_setPendingRequestInfo ICEnroll4_enumPendingRequest ICEnroll4_removePendingRequest ICEnroll4_GetKeyLenEx ICEnroll4_InstallPKCS7Ex ICEnroll4_addCertTypeToRequestEx ICEnroll4_getProviderType ICEnroll4_put_SignerCertificate ICEnroll4_put_ClientId ICEnroll4_get_ClientId ICEnroll4_addBlobPropertyToCertificate ICEnroll4_resetBlobProperties ICEnroll4_put_IncludeSubjectKeyID ICEnroll4_get_IncludeSubjectKeyID
            ICertAdmin_IsValidCertificate ICertAdmin_GetRevocationReason ICertAdmin_RevokeCertificate ICertAdmin_SetRequestAttributes ICertAdmin_SetCertificateExtension ICertAdmin_DenyRequest ICertAdmin_ResubmitRequest ICertAdmin_PublishCRL ICertAdmin_GetCRL ICertAdmin_ImportCertificate
            ICertAdmin2_PublishCRLs ICertAdmin2_GetCAProperty ICertAdmin2_SetCAProperty ICertAdmin2_GetCAPropertyFlags ICertAdmin2_GetCAPropertyDisplayName ICertAdmin2_GetArchivedKey ICertAdmin2_GetConfigEntry ICertAdmin2_SetConfigEntry ICertAdmin2_ImportKey ICertAdmin2_GetMyRoles ICertAdmin2_DeleteRow
            ICertConfig_Reset ICertConfig_Next ICertConfig_GetField ICertConfig_GetConfig
            ICertConfig2_SetSharedFolder
            ICertEncodeAltName_Decode ICertEncodeAltName_GetNameCount ICertEncodeAltName_GetNameChoice ICertEncodeAltName_GetName ICertEncodeAltName_Reset ICertEncodeAltName_SetNameEntry ICertEncodeAltName_Encode
            ICertEncodeAltName2_DecodeBlob ICertEncodeAltName2_EncodeBlob ICertEncodeAltName2_GetNameBlob ICertEncodeAltName2_SetNameEntryBlob
            ICertEncodeBitString_Decode ICertEncodeBitString_GetBitCount ICertEncodeBitString_GetBitString ICertEncodeBitString_Encode
            ICertEncodeBitString2_DecodeBlob ICertEncodeBitString2_EncodeBlob ICertEncodeBitString2_GetBitStringBlob
            ICertEncodeCRLDistInfo_Decode ICertEncodeCRLDistInfo_GetDistPointCount ICertEncodeCRLDistInfo_GetNameCount ICertEncodeCRLDistInfo_GetNameChoice ICertEncodeCRLDistInfo_GetName ICertEncodeCRLDistInfo_Reset ICertEncodeCRLDistInfo_SetNameCount ICertEncodeCRLDistInfo_SetNameEntry ICertEncodeCRLDistInfo_Encode
            ICertEncodeCRLDistInfo2_DecodeBlob ICertEncodeCRLDistInfo2_EncodeBlob
            ICertEncodeDateArray_Decode ICertEncodeDateArray_GetCount ICertEncodeDateArray_GetValue ICertEncodeDateArray_Reset ICertEncodeDateArray_SetValue ICertEncodeDateArray_Encode
            ICertEncodeDateArray2_DecodeBlob ICertEncodeDateArray2_EncodeBlob
            ICertEncodeLongArray_Decode ICertEncodeLongArray_GetCount ICertEncodeLongArray_GetValue ICertEncodeLongArray_Reset ICertEncodeLongArray_SetValue ICertEncodeLongArray_Encode
            ICertEncodeLongArray2_DecodeBlob ICertEncodeLongArray2_EncodeBlob
            ICertEncodeStringArray_Decode ICertEncodeStringArray_GetStringType ICertEncodeStringArray_GetCount ICertEncodeStringArray_GetValue ICertEncodeStringArray_Reset ICertEncodeStringArray_SetValue ICertEncodeStringArray_Encode
            ICertEncodeStringArray2_DecodeBlob ICertEncodeStringArray2_EncodeBlob
            ICertExit_Initialize ICertExit_Notify ICertExit_GetDescription
            ICertExit2_GetManageModule
            ICertGetConfig_GetConfig
            ICertManageModule_GetProperty ICertManageModule_SetProperty ICertManageModule_Configure
            ICertPolicy_Initialize ICertPolicy_VerifyRequest ICertPolicy_GetDescription ICertPolicy_ShutDown
            ICertPolicy2_GetManageModule
            ICertProperties_get_ItemByIndex ICertProperties_get_Count ICertProperties_get__NewEnum ICertProperties_Add ICertProperties_Remove ICertProperties_Clear ICertProperties_InitializeFromCertificate
            ICertProperty_InitializeFromCertificate ICertProperty_InitializeDecode ICertProperty_get_PropertyId ICertProperty_put_PropertyId ICertProperty_get_RawData ICertProperty_RemoveFromCertificate ICertProperty_SetValueOnCertificate
            ICertPropertyArchived_Initialize ICertPropertyArchived_get_Archived
            ICertPropertyArchivedKeyHash_Initialize ICertPropertyArchivedKeyHash_get_ArchivedKeyHash
            ICertPropertyAutoEnroll_Initialize ICertPropertyAutoEnroll_get_TemplateName
            ICertPropertyBackedUp_InitializeFromCurrentTime ICertPropertyBackedUp_Initialize ICertPropertyBackedUp_get_BackedUpValue ICertPropertyBackedUp_get_BackedUpTime
            ICertPropertyDescription_Initialize ICertPropertyDescription_get_Description
            ICertPropertyEnrollment_Initialize ICertPropertyEnrollment_get_RequestId ICertPropertyEnrollment_get_CADnsName ICertPropertyEnrollment_get_CAName ICertPropertyEnrollment_get_FriendlyName
            ICertPropertyEnrollmentPolicyServer_Initialize ICertPropertyEnrollmentPolicyServer_GetPolicyServerUrl ICertPropertyEnrollmentPolicyServer_GetPolicyServerId ICertPropertyEnrollmentPolicyServer_GetEnrollmentServerUrl ICertPropertyEnrollmentPolicyServer_GetRequestIdString ICertPropertyEnrollmentPolicyServer_GetPropertyFlags ICertPropertyEnrollmentPolicyServer_GetUrlFlags ICertPropertyEnrollmentPolicyServer_GetAuthentication ICertPropertyEnrollmentPolicyServer_GetEnrollmentServerAuthentication
            ICertPropertyFriendlyName_Initialize ICertPropertyFriendlyName_get_FriendlyName
            ICertPropertyKeyProvInfo_Initialize ICertPropertyKeyProvInfo_get_PrivateKey
            ICertPropertyRenewal_Initialize ICertPropertyRenewal_InitializeFromCertificateHash ICertPropertyRenewal_get_Renewal
            ICertPropertyRequestOriginator_Initialize ICertPropertyRequestOriginator_InitializeFromLocalRequestOriginator ICertPropertyRequestOriginator_get_RequestOriginator
            ICertPropertySHA1Hash_Initialize ICertPropertySHA1Hash_get_SHA1Hash
            ICertRequest_Submit ICertRequest_RetrievePending ICertRequest_GetLastStatus ICertRequest_GetRequestId ICertRequest_GetDispositionMessage ICertRequest_GetCACertificate ICertRequest_GetCertificate
            ICertRequest2_GetIssuedCertificate ICertRequest2_GetErrorMessageText ICertRequest2_GetCAProperty ICertRequest2_GetCAPropertyFlags ICertRequest2_GetCAPropertyDisplayName ICertRequest2_GetFullResponseProperty
            ICertRequest3_SetCredential ICertRequest3_GetRequestIdString ICertRequest3_GetIssuedCertificate2 ICertRequest3_GetRefreshPolicy
            ICertRequestD_Request ICertRequestD_GetCACert ICertRequestD_Ping
            ICertRequestD2_Request2 ICertRequestD2_GetCAProperty ICertRequestD2_GetCAPropertyInfo ICertRequestD2_Ping2
            ICertServerExit_SetContext ICertServerExit_GetRequestProperty ICertServerExit_GetRequestAttribute ICertServerExit_GetCertificateProperty ICertServerExit_GetCertificateExtension ICertServerExit_GetCertificateExtensionFlags ICertServerExit_EnumerateExtensionsSetup ICertServerExit_EnumerateExtensions ICertServerExit_EnumerateExtensionsClose ICertServerExit_EnumerateAttributesSetup ICertServerExit_EnumerateAttributes ICertServerExit_EnumerateAttributesClose
            ICertServerPolicy_SetContext ICertServerPolicy_GetRequestProperty ICertServerPolicy_GetRequestAttribute ICertServerPolicy_GetCertificateProperty ICertServerPolicy_SetCertificateProperty ICertServerPolicy_GetCertificateExtension ICertServerPolicy_GetCertificateExtensionFlags ICertServerPolicy_SetCertificateExtension ICertServerPolicy_EnumerateExtensionsSetup ICertServerPolicy_EnumerateExtensions ICertServerPolicy_EnumerateExtensionsClose ICertServerPolicy_EnumerateAttributesSetup ICertServerPolicy_EnumerateAttributes ICertServerPolicy_EnumerateAttributesClose
            ICertView_OpenConnection ICertView_EnumCertViewColumn ICertView_GetColumnCount ICertView_GetColumnIndex ICertView_SetResultColumnCount ICertView_SetResultColumn ICertView_SetRestriction ICertView_OpenView
            ICertView2_SetTable
            ICertificateAttestationChallenge_Initialize ICertificateAttestationChallenge_DecryptChallenge ICertificateAttestationChallenge_get_RequestID
            ICertificateAttestationChallenge2_put_KeyContainerName ICertificateAttestationChallenge2_put_KeyBlob
            ICertificatePolicies_get_ItemByIndex ICertificatePolicies_get_Count ICertificatePolicies_get__NewEnum ICertificatePolicies_Add ICertificatePolicies_Remove ICertificatePolicies_Clear
            ICertificatePolicy_Initialize ICertificatePolicy_get_ObjectId ICertificatePolicy_get_PolicyQualifiers
            ICertificationAuthorities_get_ItemByIndex ICertificationAuthorities_get_Count ICertificationAuthorities_get__NewEnum ICertificationAuthorities_Add ICertificationAuthorities_Remove ICertificationAuthorities_Clear ICertificationAuthorities_ComputeSiteCosts ICertificationAuthorities_get_ItemByName
            ICertificationAuthority_get_Property
            ICryptAttribute_InitializeFromObjectId ICryptAttribute_InitializeFromValues ICryptAttribute_get_ObjectId ICryptAttribute_get_Values
            ICryptAttributes_get_ItemByIndex ICryptAttributes_get_Count ICryptAttributes_get__NewEnum ICryptAttributes_Add ICryptAttributes_Remove ICryptAttributes_Clear ICryptAttributes_get_IndexByObjectId ICryptAttributes_AddRange
            ICspAlgorithm_GetAlgorithmOid ICspAlgorithm_get_DefaultLength ICspAlgorithm_get_IncrementLength ICspAlgorithm_get_LongName ICspAlgorithm_get_Valid ICspAlgorithm_get_MaxLength ICspAlgorithm_get_MinLength ICspAlgorithm_get_Name ICspAlgorithm_get_Type ICspAlgorithm_get_Operations
            ICspAlgorithms_get_ItemByIndex ICspAlgorithms_get_Count ICspAlgorithms_get__NewEnum ICspAlgorithms_Add ICspAlgorithms_Remove ICspAlgorithms_Clear ICspAlgorithms_get_ItemByName ICspAlgorithms_get_IndexByObjectId
            ICspInformation_InitializeFromName ICspInformation_InitializeFromType ICspInformation_get_CspAlgorithms ICspInformation_get_HasHardwareRandomNumberGenerator ICspInformation_get_IsHardwareDevice ICspInformation_get_IsRemovable ICspInformation_get_IsSoftwareDevice ICspInformation_get_Valid ICspInformation_get_MaxKeyContainerNameLength ICspInformation_get_Name ICspInformation_get_Type ICspInformation_get_Version ICspInformation_get_KeySpec ICspInformation_get_IsSmartCard ICspInformation_GetDefaultSecurityDescriptor ICspInformation_get_LegacyCsp ICspInformation_GetCspStatusFromOperations
            ICspInformations_get_ItemByIndex ICspInformations_get_Count ICspInformations_get__NewEnum ICspInformations_Add ICspInformations_Remove ICspInformations_Clear ICspInformations_AddAvailableCsps ICspInformations_get_ItemByName ICspInformations_GetCspStatusFromProviderName ICspInformations_GetCspStatusesFromOperations ICspInformations_GetEncryptionCspAlgorithms ICspInformations_GetHashAlgorithms
            ICspStatus_Initialize ICspStatus_get_Ordinal ICspStatus_put_Ordinal ICspStatus_get_CspAlgorithm ICspStatus_get_CspInformation ICspStatus_get_EnrollmentStatus ICspStatus_get_DisplayName
            ICspStatuses_get_ItemByIndex ICspStatuses_get_Count ICspStatuses_get__NewEnum ICspStatuses_Add ICspStatuses_Remove ICspStatuses_Clear ICspStatuses_get_ItemByName ICspStatuses_get_ItemByOrdinal ICspStatuses_get_ItemByOperations ICspStatuses_get_ItemByProvider
            IEnroll_createFilePKCS10WStr IEnroll_acceptFilePKCS7WStr IEnroll_createPKCS10WStr IEnroll_acceptPKCS7Blob IEnroll_getCertContextFromPKCS7 IEnroll_getMyStore IEnroll_getCAStore IEnroll_getROOTHStore IEnroll_enumProvidersWStr IEnroll_enumContainersWStr IEnroll_freeRequestInfoBlob IEnroll_get_MyStoreNameWStr IEnroll_put_MyStoreNameWStr IEnroll_get_MyStoreTypeWStr IEnroll_put_MyStoreTypeWStr IEnroll_get_MyStoreFlags IEnroll_put_MyStoreFlags IEnroll_get_CAStoreNameWStr IEnroll_put_CAStoreNameWStr IEnroll_get_CAStoreTypeWStr IEnroll_put_CAStoreTypeWStr IEnroll_get_CAStoreFlags IEnroll_put_CAStoreFlags IEnroll_get_RootStoreNameWStr IEnroll_put_RootStoreNameWStr IEnroll_get_RootStoreTypeWStr IEnroll_put_RootStoreTypeWStr IEnroll_get_RootStoreFlags IEnroll_put_RootStoreFlags IEnroll_get_RequestStoreNameWStr IEnroll_put_RequestStoreNameWStr IEnroll_get_RequestStoreTypeWStr IEnroll_put_RequestStoreTypeWStr IEnroll_get_RequestStoreFlags IEnroll_put_RequestStoreFlags IEnroll_get_ContainerNameWStr IEnroll_put_ContainerNameWStr IEnroll_get_ProviderNameWStr IEnroll_put_ProviderNameWStr IEnroll_get_ProviderType IEnroll_put_ProviderType IEnroll_get_KeySpec IEnroll_put_KeySpec IEnroll_get_ProviderFlags IEnroll_put_ProviderFlags IEnroll_get_UseExistingKeySet IEnroll_put_UseExistingKeySet IEnroll_get_GenKeyFlags IEnroll_put_GenKeyFlags IEnroll_get_DeleteRequestCert IEnroll_put_DeleteRequestCert IEnroll_get_WriteCertToUserDS IEnroll_put_WriteCertToUserDS IEnroll_get_EnableT61DNEncoding IEnroll_put_EnableT61DNEncoding IEnroll_get_WriteCertToCSP IEnroll_put_WriteCertToCSP IEnroll_get_SPCFileNameWStr IEnroll_put_SPCFileNameWStr IEnroll_get_PVKFileNameWStr IEnroll_put_PVKFileNameWStr IEnroll_get_HashAlgorithmWStr IEnroll_put_HashAlgorithmWStr IEnroll_get_RenewalCertificate IEnroll_put_RenewalCertificate IEnroll_AddCertTypeToRequestWStr IEnroll_AddNameValuePairToSignatureWStr IEnroll_AddExtensionsToRequest IEnroll_AddAuthenticatedAttributesToPKCS7Request IEnroll_CreatePKCS7RequestFromRequest
            IEnroll2_InstallPKCS7Blob IEnroll2_Reset IEnroll2_GetSupportedKeySpec IEnroll2_GetKeyLen IEnroll2_EnumAlgs IEnroll2_GetAlgNameWStr IEnroll2_put_ReuseHardwareKeyIfUnableToGenNew IEnroll2_get_ReuseHardwareKeyIfUnableToGenNew IEnroll2_put_HashAlgID IEnroll2_get_HashAlgID IEnroll2_SetHStoreMy IEnroll2_SetHStoreCA IEnroll2_SetHStoreROOT IEnroll2_SetHStoreRequest IEnroll2_put_LimitExchangeKeyToEncipherment IEnroll2_get_LimitExchangeKeyToEncipherment IEnroll2_put_EnableSMIMECapabilities IEnroll2_get_EnableSMIMECapabilities
            IEnroll4_put_ThumbPrintWStr IEnroll4_get_ThumbPrintWStr IEnroll4_SetPrivateKeyArchiveCertificate IEnroll4_GetPrivateKeyArchiveCertificate IEnroll4_binaryBlobToString IEnroll4_stringToBinaryBlob IEnroll4_addExtensionToRequestWStr IEnroll4_addAttributeToRequestWStr IEnroll4_addNameValuePairToRequestWStr IEnroll4_resetExtensions IEnroll4_resetAttributes IEnroll4_createRequestWStr IEnroll4_createFileRequestWStr IEnroll4_acceptResponseBlob IEnroll4_acceptFileResponseWStr IEnroll4_getCertContextFromResponseBlob IEnroll4_getCertContextFromFileResponseWStr IEnroll4_createPFXWStr IEnroll4_createFilePFXWStr IEnroll4_setPendingRequestInfoWStr IEnroll4_enumPendingRequestWStr IEnroll4_removePendingRequestWStr IEnroll4_GetKeyLenEx IEnroll4_InstallPKCS7BlobEx IEnroll4_AddCertTypeToRequestWStrEx IEnroll4_getProviderTypeWStr IEnroll4_addBlobPropertyToCertificateWStr IEnroll4_SetSignerCertificate IEnroll4_put_ClientId IEnroll4_get_ClientId IEnroll4_put_IncludeSubjectKeyID IEnroll4_get_IncludeSubjectKeyID
            IEnumCERTVIEWATTRIBUTE_Next IEnumCERTVIEWATTRIBUTE_GetName IEnumCERTVIEWATTRIBUTE_GetValue IEnumCERTVIEWATTRIBUTE_Skip IEnumCERTVIEWATTRIBUTE_Reset IEnumCERTVIEWATTRIBUTE_Clone
            IEnumCERTVIEWCOLUMN_Next IEnumCERTVIEWCOLUMN_GetName IEnumCERTVIEWCOLUMN_GetDisplayName IEnumCERTVIEWCOLUMN_GetType IEnumCERTVIEWCOLUMN_IsIndexed IEnumCERTVIEWCOLUMN_GetMaxLength IEnumCERTVIEWCOLUMN_GetValue IEnumCERTVIEWCOLUMN_Skip IEnumCERTVIEWCOLUMN_Reset IEnumCERTVIEWCOLUMN_Clone
            IEnumCERTVIEWEXTENSION_Next IEnumCERTVIEWEXTENSION_GetName IEnumCERTVIEWEXTENSION_GetFlags IEnumCERTVIEWEXTENSION_GetValue IEnumCERTVIEWEXTENSION_Skip IEnumCERTVIEWEXTENSION_Reset IEnumCERTVIEWEXTENSION_Clone
            IEnumCERTVIEWROW_Next IEnumCERTVIEWROW_EnumCertViewColumn IEnumCERTVIEWROW_EnumCertViewAttribute IEnumCERTVIEWROW_EnumCertViewExtension IEnumCERTVIEWROW_Skip IEnumCERTVIEWROW_Reset IEnumCERTVIEWROW_Clone IEnumCERTVIEWROW_GetMaxIndex
            INDESPolicy_Initialize INDESPolicy_Uninitialize INDESPolicy_GenerateChallenge INDESPolicy_VerifyRequest INDESPolicy_Notify
            IOCSPAdmin_get_OCSPServiceProperties IOCSPAdmin_get_OCSPCAConfigurationCollection IOCSPAdmin_GetConfiguration IOCSPAdmin_SetConfiguration IOCSPAdmin_GetMyRoles IOCSPAdmin_Ping IOCSPAdmin_SetSecurity IOCSPAdmin_GetSecurity IOCSPAdmin_GetSigningCertificates IOCSPAdmin_GetHashAlgorithms
            IOCSPCAConfiguration_get_Identifier IOCSPCAConfiguration_get_CACertificate IOCSPCAConfiguration_get_HashAlgorithm IOCSPCAConfiguration_put_HashAlgorithm IOCSPCAConfiguration_get_SigningFlags IOCSPCAConfiguration_put_SigningFlags IOCSPCAConfiguration_get_SigningCertificate IOCSPCAConfiguration_put_SigningCertificate IOCSPCAConfiguration_get_ReminderDuration IOCSPCAConfiguration_put_ReminderDuration IOCSPCAConfiguration_get_ErrorCode IOCSPCAConfiguration_get_CSPName IOCSPCAConfiguration_get_KeySpec IOCSPCAConfiguration_get_ProviderCLSID IOCSPCAConfiguration_put_ProviderCLSID IOCSPCAConfiguration_get_ProviderProperties IOCSPCAConfiguration_put_ProviderProperties IOCSPCAConfiguration_get_Modified IOCSPCAConfiguration_get_LocalRevocationInformation IOCSPCAConfiguration_put_LocalRevocationInformation IOCSPCAConfiguration_get_SigningCertificateTemplate IOCSPCAConfiguration_put_SigningCertificateTemplate IOCSPCAConfiguration_get_CAConfig IOCSPCAConfiguration_put_CAConfig
            IOCSPCAConfigurationCollection_get__NewEnum IOCSPCAConfigurationCollection_get_Item IOCSPCAConfigurationCollection_get_Count IOCSPCAConfigurationCollection_get_ItemByName IOCSPCAConfigurationCollection_CreateCAConfiguration IOCSPCAConfigurationCollection_DeleteCAConfiguration
            IOCSPProperty_get_Name IOCSPProperty_get_Value IOCSPProperty_put_Value IOCSPProperty_get_Modified
            IOCSPPropertyCollection_get__NewEnum IOCSPPropertyCollection_get_Item IOCSPPropertyCollection_get_Count IOCSPPropertyCollection_get_ItemByName IOCSPPropertyCollection_CreateProperty IOCSPPropertyCollection_DeleteProperty IOCSPPropertyCollection_InitializeFromProperties IOCSPPropertyCollection_GetAllProperties
            IObjectId_InitializeFromName IObjectId_InitializeFromValue IObjectId_InitializeFromAlgorithmName IObjectId_get_Name IObjectId_get_FriendlyName IObjectId_put_FriendlyName IObjectId_get_Value IObjectId_GetAlgorithmName
            IObjectIds_get_ItemByIndex IObjectIds_get_Count IObjectIds_get__NewEnum IObjectIds_Add IObjectIds_Remove IObjectIds_Clear IObjectIds_AddRange
            IPolicyQualifier_InitializeEncode IPolicyQualifier_get_ObjectId IPolicyQualifier_get_Qualifier IPolicyQualifier_get_Type IPolicyQualifier_get_RawData
            IPolicyQualifiers_get_ItemByIndex IPolicyQualifiers_get_Count IPolicyQualifiers_get__NewEnum IPolicyQualifiers_Add IPolicyQualifiers_Remove IPolicyQualifiers_Clear
            ISignerCertificate_Initialize ISignerCertificate_get_Certificate ISignerCertificate_get_PrivateKey ISignerCertificate_get_Silent ISignerCertificate_put_Silent ISignerCertificate_get_ParentWindow ISignerCertificate_put_ParentWindow ISignerCertificate_get_UIContextMessage ISignerCertificate_put_UIContextMessage ISignerCertificate_put_Pin ISignerCertificate_get_SignatureInformation
            ISignerCertificates_get_ItemByIndex ISignerCertificates_get_Count ISignerCertificates_get__NewEnum ISignerCertificates_Add ISignerCertificates_Remove ISignerCertificates_Clear ISignerCertificates_Find
            ISmimeCapabilities_get_ItemByIndex ISmimeCapabilities_get_Count ISmimeCapabilities_get__NewEnum ISmimeCapabilities_Add ISmimeCapabilities_Remove ISmimeCapabilities_Clear ISmimeCapabilities_AddFromCsp ISmimeCapabilities_AddAvailableSmimeCapabilities
            ISmimeCapability_Initialize ISmimeCapability_get_ObjectId ISmimeCapability_get_BitCount
            IX500DistinguishedName_Decode IX500DistinguishedName_Encode IX500DistinguishedName_get_Name IX500DistinguishedName_get_EncodedName
            IX509Attribute_Initialize IX509Attribute_get_ObjectId IX509Attribute_get_RawData
            IX509AttributeArchiveKey_InitializeEncode IX509AttributeArchiveKey_InitializeDecode IX509AttributeArchiveKey_get_EncryptedKeyBlob IX509AttributeArchiveKey_get_EncryptionAlgorithm IX509AttributeArchiveKey_get_EncryptionStrength
            IX509AttributeArchiveKeyHash_InitializeEncodeFromEncryptedKeyBlob IX509AttributeArchiveKeyHash_InitializeDecode IX509AttributeArchiveKeyHash_get_EncryptedKeyHashBlob
            IX509AttributeClientId_InitializeEncode IX509AttributeClientId_InitializeDecode IX509AttributeClientId_get_ClientId IX509AttributeClientId_get_MachineDnsName IX509AttributeClientId_get_UserSamName IX509AttributeClientId_get_ProcessName
            IX509AttributeCspProvider_InitializeEncode IX509AttributeCspProvider_InitializeDecode IX509AttributeCspProvider_get_KeySpec IX509AttributeCspProvider_get_ProviderName IX509AttributeCspProvider_get_Signature
            IX509AttributeExtensions_InitializeEncode IX509AttributeExtensions_InitializeDecode IX509AttributeExtensions_get_X509Extensions
            IX509AttributeOSVersion_InitializeEncode IX509AttributeOSVersion_InitializeDecode IX509AttributeOSVersion_get_OSVersion
            IX509AttributeRenewalCertificate_InitializeEncode IX509AttributeRenewalCertificate_InitializeDecode IX509AttributeRenewalCertificate_get_RenewalCertificate
            IX509Attributes_get_ItemByIndex IX509Attributes_get_Count IX509Attributes_get__NewEnum IX509Attributes_Add IX509Attributes_Remove IX509Attributes_Clear
            IX509CertificateRequest_Initialize IX509CertificateRequest_Encode IX509CertificateRequest_ResetForEncode IX509CertificateRequest_GetInnerRequest IX509CertificateRequest_get_Type IX509CertificateRequest_get_EnrollmentContext IX509CertificateRequest_get_Silent IX509CertificateRequest_put_Silent IX509CertificateRequest_get_ParentWindow IX509CertificateRequest_put_ParentWindow IX509CertificateRequest_get_UIContextMessage IX509CertificateRequest_put_UIContextMessage IX509CertificateRequest_get_SuppressDefaults IX509CertificateRequest_put_SuppressDefaults IX509CertificateRequest_get_RenewalCertificate IX509CertificateRequest_put_RenewalCertificate IX509CertificateRequest_get_ClientId IX509CertificateRequest_put_ClientId IX509CertificateRequest_get_CspInformations IX509CertificateRequest_put_CspInformations IX509CertificateRequest_get_HashAlgorithm IX509CertificateRequest_put_HashAlgorithm IX509CertificateRequest_get_AlternateSignatureAlgorithm IX509CertificateRequest_put_AlternateSignatureAlgorithm IX509CertificateRequest_get_RawData
            IX509CertificateRequestCertificate_CheckPublicKeySignature IX509CertificateRequestCertificate_get_Issuer IX509CertificateRequestCertificate_put_Issuer IX509CertificateRequestCertificate_get_NotBefore IX509CertificateRequestCertificate_put_NotBefore IX509CertificateRequestCertificate_get_NotAfter IX509CertificateRequestCertificate_put_NotAfter IX509CertificateRequestCertificate_get_SerialNumber IX509CertificateRequestCertificate_put_SerialNumber IX509CertificateRequestCertificate_get_SignerCertificate IX509CertificateRequestCertificate_put_SignerCertificate
            IX509CertificateRequestPkcs10_InitializeFromTemplateName IX509CertificateRequestPkcs10_InitializeFromPrivateKey IX509CertificateRequestPkcs10_InitializeFromPublicKey IX509CertificateRequestPkcs10_InitializeFromCertificate IX509CertificateRequestPkcs10_InitializeDecode IX509CertificateRequestPkcs10_CheckSignature IX509CertificateRequestPkcs10_IsSmartCard IX509CertificateRequestPkcs10_get_TemplateObjectId IX509CertificateRequestPkcs10_get_PublicKey IX509CertificateRequestPkcs10_get_PrivateKey IX509CertificateRequestPkcs10_get_NullSigned IX509CertificateRequestPkcs10_get_ReuseKey IX509CertificateRequestPkcs10_get_OldCertificate IX509CertificateRequestPkcs10_get_Subject IX509CertificateRequestPkcs10_put_Subject IX509CertificateRequestPkcs10_get_CspStatuses IX509CertificateRequestPkcs10_get_SmimeCapabilities IX509CertificateRequestPkcs10_put_SmimeCapabilities IX509CertificateRequestPkcs10_get_SignatureInformation IX509CertificateRequestPkcs10_get_KeyContainerNamePrefix IX509CertificateRequestPkcs10_put_KeyContainerNamePrefix IX509CertificateRequestPkcs10_get_CryptAttributes IX509CertificateRequestPkcs10_get_X509Extensions IX509CertificateRequestPkcs10_get_CriticalExtensions IX509CertificateRequestPkcs10_get_SuppressOids IX509CertificateRequestPkcs10_get_RawDataToBeSigned IX509CertificateRequestPkcs10_get_Signature IX509CertificateRequestPkcs10_GetCspStatuses
            IX509CertificateRequestCertificate2_InitializeFromTemplate IX509CertificateRequestCertificate2_InitializeFromPrivateKeyTemplate IX509CertificateRequestCertificate2_get_PolicyServer IX509CertificateRequestCertificate2_get_Template
            IX509CertificateRequestCmc_InitializeFromInnerRequestTemplateName IX509CertificateRequestCmc_get_TemplateObjectId IX509CertificateRequestCmc_get_NullSigned IX509CertificateRequestCmc_get_CryptAttributes IX509CertificateRequestCmc_get_NameValuePairs IX509CertificateRequestCmc_get_X509Extensions IX509CertificateRequestCmc_get_CriticalExtensions IX509CertificateRequestCmc_get_SuppressOids IX509CertificateRequestCmc_get_TransactionId IX509CertificateRequestCmc_put_TransactionId IX509CertificateRequestCmc_get_SenderNonce IX509CertificateRequestCmc_put_SenderNonce IX509CertificateRequestCmc_get_SignatureInformation IX509CertificateRequestCmc_get_ArchivePrivateKey IX509CertificateRequestCmc_put_ArchivePrivateKey IX509CertificateRequestCmc_get_KeyArchivalCertificate IX509CertificateRequestCmc_put_KeyArchivalCertificate IX509CertificateRequestCmc_get_EncryptionAlgorithm IX509CertificateRequestCmc_put_EncryptionAlgorithm IX509CertificateRequestCmc_get_EncryptionStrength IX509CertificateRequestCmc_put_EncryptionStrength IX509CertificateRequestCmc_get_EncryptedKeyHash IX509CertificateRequestCmc_get_SignerCertificates
            IX509CertificateRequestPkcs7_InitializeFromTemplateName IX509CertificateRequestPkcs7_InitializeFromCertificate IX509CertificateRequestPkcs7_InitializeFromInnerRequest IX509CertificateRequestPkcs7_InitializeDecode IX509CertificateRequestPkcs7_get_RequesterName IX509CertificateRequestPkcs7_put_RequesterName IX509CertificateRequestPkcs7_get_SignerCertificate IX509CertificateRequestPkcs7_put_SignerCertificate
            IX509CertificateRequestCmc2_InitializeFromTemplate IX509CertificateRequestCmc2_InitializeFromInnerRequestTemplate IX509CertificateRequestCmc2_get_PolicyServer IX509CertificateRequestCmc2_get_Template IX509CertificateRequestCmc2_CheckSignature IX509CertificateRequestCmc2_CheckCertificateSignature
            IX509CertificateRequestPkcs10V2_InitializeFromTemplate IX509CertificateRequestPkcs10V2_InitializeFromPrivateKeyTemplate IX509CertificateRequestPkcs10V2_InitializeFromPublicKeyTemplate IX509CertificateRequestPkcs10V2_get_PolicyServer IX509CertificateRequestPkcs10V2_get_Template
            IX509CertificateRequestPkcs10V3_get_AttestPrivateKey IX509CertificateRequestPkcs10V3_put_AttestPrivateKey IX509CertificateRequestPkcs10V3_get_AttestationEncryptionCertificate IX509CertificateRequestPkcs10V3_put_AttestationEncryptionCertificate IX509CertificateRequestPkcs10V3_get_EncryptionAlgorithm IX509CertificateRequestPkcs10V3_put_EncryptionAlgorithm IX509CertificateRequestPkcs10V3_get_EncryptionStrength IX509CertificateRequestPkcs10V3_put_EncryptionStrength IX509CertificateRequestPkcs10V3_get_ChallengePassword IX509CertificateRequestPkcs10V3_put_ChallengePassword IX509CertificateRequestPkcs10V3_get_NameValuePairs
            IX509CertificateRequestPkcs10V4_get_ClaimType IX509CertificateRequestPkcs10V4_put_ClaimType IX509CertificateRequestPkcs10V4_get_AttestPrivateKeyPreferred IX509CertificateRequestPkcs10V4_put_AttestPrivateKeyPreferred
            IX509CertificateRequestPkcs7V2_InitializeFromTemplate IX509CertificateRequestPkcs7V2_get_PolicyServer IX509CertificateRequestPkcs7V2_get_Template IX509CertificateRequestPkcs7V2_CheckCertificateSignature
            IX509CertificateRevocationList_Initialize IX509CertificateRevocationList_InitializeDecode IX509CertificateRevocationList_Encode IX509CertificateRevocationList_ResetForEncode IX509CertificateRevocationList_CheckPublicKeySignature IX509CertificateRevocationList_CheckSignature IX509CertificateRevocationList_get_Issuer IX509CertificateRevocationList_put_Issuer IX509CertificateRevocationList_get_ThisUpdate IX509CertificateRevocationList_put_ThisUpdate IX509CertificateRevocationList_get_NextUpdate IX509CertificateRevocationList_put_NextUpdate IX509CertificateRevocationList_get_X509CRLEntries IX509CertificateRevocationList_get_X509Extensions IX509CertificateRevocationList_get_CriticalExtensions IX509CertificateRevocationList_get_SignerCertificate IX509CertificateRevocationList_put_SignerCertificate IX509CertificateRevocationList_get_CRLNumber IX509CertificateRevocationList_put_CRLNumber IX509CertificateRevocationList_get_CAVersion IX509CertificateRevocationList_put_CAVersion IX509CertificateRevocationList_get_BaseCRL IX509CertificateRevocationList_get_NullSigned IX509CertificateRevocationList_get_HashAlgorithm IX509CertificateRevocationList_put_HashAlgorithm IX509CertificateRevocationList_get_AlternateSignatureAlgorithm IX509CertificateRevocationList_put_AlternateSignatureAlgorithm IX509CertificateRevocationList_get_SignatureInformation IX509CertificateRevocationList_get_RawData IX509CertificateRevocationList_get_RawDataToBeSigned IX509CertificateRevocationList_get_Signature
            IX509CertificateRevocationListEntries_get_ItemByIndex IX509CertificateRevocationListEntries_get_Count IX509CertificateRevocationListEntries_get__NewEnum IX509CertificateRevocationListEntries_Add IX509CertificateRevocationListEntries_Remove IX509CertificateRevocationListEntries_Clear IX509CertificateRevocationListEntries_get_IndexBySerialNumber IX509CertificateRevocationListEntries_AddRange
            IX509CertificateRevocationListEntry_Initialize IX509CertificateRevocationListEntry_get_SerialNumber IX509CertificateRevocationListEntry_get_RevocationDate IX509CertificateRevocationListEntry_get_RevocationReason IX509CertificateRevocationListEntry_put_RevocationReason IX509CertificateRevocationListEntry_get_X509Extensions IX509CertificateRevocationListEntry_get_CriticalExtensions
            IX509CertificateTemplate_get_Property
            IX509CertificateTemplateWritable_Initialize IX509CertificateTemplateWritable_Commit IX509CertificateTemplateWritable_get_Property IX509CertificateTemplateWritable_put_Property IX509CertificateTemplateWritable_get_Template
            IX509CertificateTemplates_get_ItemByIndex IX509CertificateTemplates_get_Count IX509CertificateTemplates_get__NewEnum IX509CertificateTemplates_Add IX509CertificateTemplates_Remove IX509CertificateTemplates_Clear IX509CertificateTemplates_get_ItemByName IX509CertificateTemplates_get_ItemByOid
            IX509EndorsementKey_get_ProviderName IX509EndorsementKey_put_ProviderName IX509EndorsementKey_get_Length IX509EndorsementKey_get_Opened IX509EndorsementKey_AddCertificate IX509EndorsementKey_RemoveCertificate IX509EndorsementKey_GetCertificateByIndex IX509EndorsementKey_GetCertificateCount IX509EndorsementKey_ExportPublicKey IX509EndorsementKey_Open IX509EndorsementKey_Close
            IX509Enrollment_Initialize IX509Enrollment_InitializeFromTemplateName IX509Enrollment_InitializeFromRequest IX509Enrollment_CreateRequest IX509Enrollment_Enroll IX509Enrollment_InstallResponse IX509Enrollment_CreatePFX IX509Enrollment_get_Request IX509Enrollment_get_Silent IX509Enrollment_put_Silent IX509Enrollment_get_ParentWindow IX509Enrollment_put_ParentWindow IX509Enrollment_get_NameValuePairs IX509Enrollment_get_EnrollmentContext IX509Enrollment_get_Status IX509Enrollment_get_Certificate IX509Enrollment_get_Response IX509Enrollment_get_CertificateFriendlyName IX509Enrollment_put_CertificateFriendlyName IX509Enrollment_get_CertificateDescription IX509Enrollment_put_CertificateDescription IX509Enrollment_get_RequestId IX509Enrollment_get_CAConfigString
            IX509Enrollment2_InitializeFromTemplate IX509Enrollment2_InstallResponse2 IX509Enrollment2_get_PolicyServer IX509Enrollment2_get_Template IX509Enrollment2_get_RequestIdString
            IX509EnrollmentHelper_AddPolicyServer IX509EnrollmentHelper_AddEnrollmentServer IX509EnrollmentHelper_Enroll IX509EnrollmentHelper_Initialize
            IX509EnrollmentPolicyServer_Initialize IX509EnrollmentPolicyServer_LoadPolicy IX509EnrollmentPolicyServer_GetTemplates IX509EnrollmentPolicyServer_GetCAsForTemplate IX509EnrollmentPolicyServer_GetCAs IX509EnrollmentPolicyServer_Validate IX509EnrollmentPolicyServer_GetCustomOids IX509EnrollmentPolicyServer_GetNextUpdateTime IX509EnrollmentPolicyServer_GetLastUpdateTime IX509EnrollmentPolicyServer_GetPolicyServerUrl IX509EnrollmentPolicyServer_GetPolicyServerId IX509EnrollmentPolicyServer_GetFriendlyName IX509EnrollmentPolicyServer_GetIsDefaultCEP IX509EnrollmentPolicyServer_GetUseClientId IX509EnrollmentPolicyServer_GetAllowUnTrustedCA IX509EnrollmentPolicyServer_GetCachePath IX509EnrollmentPolicyServer_GetCacheDir IX509EnrollmentPolicyServer_GetAuthFlags IX509EnrollmentPolicyServer_SetCredential IX509EnrollmentPolicyServer_QueryChanges IX509EnrollmentPolicyServer_InitializeImport IX509EnrollmentPolicyServer_Export IX509EnrollmentPolicyServer_get_Cost IX509EnrollmentPolicyServer_put_Cost
            IX509EnrollmentStatus_AppendText IX509EnrollmentStatus_get_Text IX509EnrollmentStatus_put_Text IX509EnrollmentStatus_get_Selected IX509EnrollmentStatus_put_Selected IX509EnrollmentStatus_get_Display IX509EnrollmentStatus_put_Display IX509EnrollmentStatus_get_Status IX509EnrollmentStatus_put_Status IX509EnrollmentStatus_get_Error IX509EnrollmentStatus_put_Error IX509EnrollmentStatus_get_ErrorText
            IX509EnrollmentWebClassFactory_CreateObject
            IX509Extension_Initialize IX509Extension_get_ObjectId IX509Extension_get_RawData IX509Extension_get_Critical IX509Extension_put_Critical
            IX509ExtensionAlternativeNames_InitializeEncode IX509ExtensionAlternativeNames_InitializeDecode IX509ExtensionAlternativeNames_get_AlternativeNames
            IX509ExtensionAuthorityKeyIdentifier_InitializeEncode IX509ExtensionAuthorityKeyIdentifier_InitializeDecode IX509ExtensionAuthorityKeyIdentifier_get_AuthorityKeyIdentifier
            IX509ExtensionBasicConstraints_InitializeEncode IX509ExtensionBasicConstraints_InitializeDecode IX509ExtensionBasicConstraints_get_IsCA IX509ExtensionBasicConstraints_get_PathLenConstraint
            IX509ExtensionCertificatePolicies_InitializeEncode IX509ExtensionCertificatePolicies_InitializeDecode IX509ExtensionCertificatePolicies_get_Policies
            IX509ExtensionEnhancedKeyUsage_InitializeEncode IX509ExtensionEnhancedKeyUsage_InitializeDecode IX509ExtensionEnhancedKeyUsage_get_EnhancedKeyUsage
            IX509ExtensionKeyUsage_InitializeEncode IX509ExtensionKeyUsage_InitializeDecode IX509ExtensionKeyUsage_get_KeyUsage
            IX509ExtensionMSApplicationPolicies_InitializeEncode IX509ExtensionMSApplicationPolicies_InitializeDecode IX509ExtensionMSApplicationPolicies_get_Policies
            IX509ExtensionSmimeCapabilities_InitializeEncode IX509ExtensionSmimeCapabilities_InitializeDecode IX509ExtensionSmimeCapabilities_get_SmimeCapabilities
            IX509ExtensionSubjectKeyIdentifier_InitializeEncode IX509ExtensionSubjectKeyIdentifier_InitializeDecode IX509ExtensionSubjectKeyIdentifier_get_SubjectKeyIdentifier
            IX509ExtensionTemplate_InitializeEncode IX509ExtensionTemplate_InitializeDecode IX509ExtensionTemplate_get_TemplateOid IX509ExtensionTemplate_get_MajorVersion IX509ExtensionTemplate_get_MinorVersion
            IX509ExtensionTemplateName_InitializeEncode IX509ExtensionTemplateName_InitializeDecode IX509ExtensionTemplateName_get_TemplateName
            IX509Extensions_get_ItemByIndex IX509Extensions_get_Count IX509Extensions_get__NewEnum IX509Extensions_Add IX509Extensions_Remove IX509Extensions_Clear IX509Extensions_get_IndexByObjectId IX509Extensions_AddRange
            IX509MachineEnrollmentFactory_CreateObject
            IX509NameValuePair_Initialize IX509NameValuePair_get_Value IX509NameValuePair_get_Name
            IX509NameValuePairs_get_ItemByIndex IX509NameValuePairs_get_Count IX509NameValuePairs_get__NewEnum IX509NameValuePairs_Add IX509NameValuePairs_Remove IX509NameValuePairs_Clear
            IX509PolicyServerListManager_get_ItemByIndex IX509PolicyServerListManager_get_Count IX509PolicyServerListManager_get__NewEnum IX509PolicyServerListManager_Add IX509PolicyServerListManager_Remove IX509PolicyServerListManager_Clear IX509PolicyServerListManager_Initialize
            IX509PolicyServerUrl_Initialize IX509PolicyServerUrl_get_Url IX509PolicyServerUrl_put_Url IX509PolicyServerUrl_get_Default IX509PolicyServerUrl_put_Default IX509PolicyServerUrl_get_Flags IX509PolicyServerUrl_put_Flags IX509PolicyServerUrl_get_AuthFlags IX509PolicyServerUrl_put_AuthFlags IX509PolicyServerUrl_get_Cost IX509PolicyServerUrl_put_Cost IX509PolicyServerUrl_GetStringProperty IX509PolicyServerUrl_SetStringProperty IX509PolicyServerUrl_UpdateRegistry IX509PolicyServerUrl_RemoveFromRegistry
            IX509PrivateKey_Open IX509PrivateKey_Create IX509PrivateKey_Close IX509PrivateKey_Delete IX509PrivateKey_Verify IX509PrivateKey_Import IX509PrivateKey_Export IX509PrivateKey_ExportPublicKey IX509PrivateKey_get_ContainerName IX509PrivateKey_put_ContainerName IX509PrivateKey_get_ContainerNamePrefix IX509PrivateKey_put_ContainerNamePrefix IX509PrivateKey_get_ReaderName IX509PrivateKey_put_ReaderName IX509PrivateKey_get_CspInformations IX509PrivateKey_put_CspInformations IX509PrivateKey_get_CspStatus IX509PrivateKey_put_CspStatus IX509PrivateKey_get_ProviderName IX509PrivateKey_put_ProviderName IX509PrivateKey_get_ProviderType IX509PrivateKey_put_ProviderType IX509PrivateKey_get_LegacyCsp IX509PrivateKey_put_LegacyCsp IX509PrivateKey_get_Algorithm IX509PrivateKey_put_Algorithm IX509PrivateKey_get_KeySpec IX509PrivateKey_put_KeySpec IX509PrivateKey_get_Length IX509PrivateKey_put_Length IX509PrivateKey_get_ExportPolicy IX509PrivateKey_put_ExportPolicy IX509PrivateKey_get_KeyUsage IX509PrivateKey_put_KeyUsage IX509PrivateKey_get_KeyProtection IX509PrivateKey_put_KeyProtection IX509PrivateKey_get_MachineContext IX509PrivateKey_put_MachineContext IX509PrivateKey_get_SecurityDescriptor IX509PrivateKey_put_SecurityDescriptor IX509PrivateKey_get_Certificate IX509PrivateKey_put_Certificate IX509PrivateKey_get_UniqueContainerName IX509PrivateKey_get_Opened IX509PrivateKey_get_DefaultContainer IX509PrivateKey_get_Existing IX509PrivateKey_put_Existing IX509PrivateKey_get_Silent IX509PrivateKey_put_Silent IX509PrivateKey_get_ParentWindow IX509PrivateKey_put_ParentWindow IX509PrivateKey_get_UIContextMessage IX509PrivateKey_put_UIContextMessage IX509PrivateKey_put_Pin IX509PrivateKey_get_FriendlyName IX509PrivateKey_put_FriendlyName IX509PrivateKey_get_Description IX509PrivateKey_put_Description
            IX509PrivateKey2_get_HardwareKeyUsage IX509PrivateKey2_put_HardwareKeyUsage IX509PrivateKey2_get_AlternateStorageLocation IX509PrivateKey2_put_AlternateStorageLocation IX509PrivateKey2_get_AlgorithmName IX509PrivateKey2_put_AlgorithmName IX509PrivateKey2_get_AlgorithmParameters IX509PrivateKey2_put_AlgorithmParameters IX509PrivateKey2_get_ParametersExportType IX509PrivateKey2_put_ParametersExportType
            IX509PublicKey_Initialize IX509PublicKey_InitializeFromEncodedPublicKeyInfo IX509PublicKey_get_Algorithm IX509PublicKey_get_Length IX509PublicKey_get_EncodedKey IX509PublicKey_get_EncodedParameters IX509PublicKey_ComputeKeyIdentifier
            IX509SCEPEnrollment_Initialize IX509SCEPEnrollment_InitializeForPending IX509SCEPEnrollment_CreateRequestMessage IX509SCEPEnrollment_CreateRetrievePendingMessage IX509SCEPEnrollment_CreateRetrieveCertificateMessage IX509SCEPEnrollment_ProcessResponseMessage IX509SCEPEnrollment_put_ServerCapabilities IX509SCEPEnrollment_get_FailInfo IX509SCEPEnrollment_get_SignerCertificate IX509SCEPEnrollment_put_SignerCertificate IX509SCEPEnrollment_get_OldCertificate IX509SCEPEnrollment_put_OldCertificate IX509SCEPEnrollment_get_TransactionId IX509SCEPEnrollment_put_TransactionId IX509SCEPEnrollment_get_Request IX509SCEPEnrollment_get_CertificateFriendlyName IX509SCEPEnrollment_put_CertificateFriendlyName IX509SCEPEnrollment_get_Status IX509SCEPEnrollment_get_Certificate IX509SCEPEnrollment_get_Silent IX509SCEPEnrollment_put_Silent IX509SCEPEnrollment_DeleteRequest
            IX509SCEPEnrollment2_CreateChallengeAnswerMessage IX509SCEPEnrollment2_ProcessResponseMessage2 IX509SCEPEnrollment2_get_ResultMessageText IX509SCEPEnrollment2_get_DelayRetry IX509SCEPEnrollment2_get_ActivityId IX509SCEPEnrollment2_put_ActivityId
            IX509SCEPEnrollmentHelper_Initialize IX509SCEPEnrollmentHelper_InitializeForPending IX509SCEPEnrollmentHelper_Enroll IX509SCEPEnrollmentHelper_FetchPending IX509SCEPEnrollmentHelper_get_X509SCEPEnrollment IX509SCEPEnrollmentHelper_get_ResultMessageText
            IX509SignatureInformation_get_HashAlgorithm IX509SignatureInformation_put_HashAlgorithm IX509SignatureInformation_get_PublicKeyAlgorithm IX509SignatureInformation_put_PublicKeyAlgorithm IX509SignatureInformation_get_Parameters IX509SignatureInformation_put_Parameters IX509SignatureInformation_get_AlternateSignatureAlgorithm IX509SignatureInformation_put_AlternateSignatureAlgorithm IX509SignatureInformation_get_AlternateSignatureAlgorithmSet IX509SignatureInformation_get_NullSigned IX509SignatureInformation_put_NullSigned IX509SignatureInformation_GetSignatureAlgorithm IX509SignatureInformation_SetDefaultValues
        """,
    },
    "tests/windows_ui_richedit_com_contracts_api.rs": {
        "richedit_com_contract_vtables_dispatch_all_methods": """
            IRichEditOle_GetClientSite IRichEditOle_GetObjectCount IRichEditOle_GetLinkCount IRichEditOle_GetObject IRichEditOle_InsertObject IRichEditOle_ConvertObject IRichEditOle_ActivateAs IRichEditOle_SetHostNames IRichEditOle_SetLinkAvailable IRichEditOle_SetDvaspect IRichEditOle_HandsOffStorage IRichEditOle_SaveCompleted IRichEditOle_InPlaceDeactivate IRichEditOle_ContextSensitiveHelp IRichEditOle_GetClipboardData IRichEditOle_ImportDataObject
            IRichEditOleCallback_GetNewStorage IRichEditOleCallback_GetInPlaceContext IRichEditOleCallback_ShowContainerUI IRichEditOleCallback_QueryInsertObject IRichEditOleCallback_DeleteObject IRichEditOleCallback_QueryAcceptData IRichEditOleCallback_ContextSensitiveHelp IRichEditOleCallback_GetClipboardData IRichEditOleCallback_GetDragDropEffect IRichEditOleCallback_GetContextMenu
            IRicheditUiaOverrides_GetPropertyOverrideValue
            ITextDocument_GetName ITextDocument_GetSelection ITextDocument_GetStoryCount ITextDocument_GetStoryRanges ITextDocument_GetSaved ITextDocument_SetSaved ITextDocument_GetDefaultTabStop ITextDocument_SetDefaultTabStop ITextDocument_New ITextDocument_Open ITextDocument_Save ITextDocument_Freeze ITextDocument_Unfreeze ITextDocument_BeginEditCollection ITextDocument_EndEditCollection ITextDocument_Undo ITextDocument_Redo ITextDocument_Range ITextDocument_RangeFromPoint
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            ITextDocument2_GetCaretType ITextDocument2_SetCaretType ITextDocument2_GetDisplays ITextDocument2_GetDocumentFont ITextDocument2_SetDocumentFont ITextDocument2_GetDocumentPara ITextDocument2_SetDocumentPara ITextDocument2_GetEastAsianFlags ITextDocument2_GetGenerator ITextDocument2_SetIMEInProgress ITextDocument2_GetNotificationMode ITextDocument2_SetNotificationMode ITextDocument2_GetSelection2 ITextDocument2_GetStoryRanges2 ITextDocument2_GetTypographyOptions ITextDocument2_GetVersion ITextDocument2_GetWindow ITextDocument2_AttachMsgFilter ITextDocument2_CheckTextLimit ITextDocument2_GetCallManager ITextDocument2_GetClientRect ITextDocument2_GetEffectColor ITextDocument2_GetImmContext ITextDocument2_GetPreferredFont ITextDocument2_GetProperty ITextDocument2_GetStrings ITextDocument2_Notify ITextDocument2_Range2 ITextDocument2_RangeFromPoint2 ITextDocument2_ReleaseCallManager ITextDocument2_ReleaseImmContext ITextDocument2_SetEffectColor ITextDocument2_SetProperty ITextDocument2_SetTypographyOptions ITextDocument2_SysBeep ITextDocument2_Update ITextDocument2_UpdateWindow ITextDocument2_GetMathProperties ITextDocument2_SetMathProperties ITextDocument2_GetActiveStory ITextDocument2_SetActiveStory ITextDocument2_GetMainStory ITextDocument2_GetNewStory ITextDocument2_GetStory
            ITextDocument2Old_AttachMsgFilter ITextDocument2Old_SetEffectColor ITextDocument2Old_GetEffectColor ITextDocument2Old_GetCaretType ITextDocument2Old_SetCaretType ITextDocument2Old_GetImmContext ITextDocument2Old_ReleaseImmContext ITextDocument2Old_GetPreferredFont ITextDocument2Old_GetNotificationMode ITextDocument2Old_SetNotificationMode ITextDocument2Old_GetClientRect ITextDocument2Old_GetSelection2 ITextDocument2Old_GetWindow ITextDocument2Old_GetFEFlags ITextDocument2Old_UpdateWindow ITextDocument2Old_CheckTextLimit ITextDocument2Old_IMEInProgress ITextDocument2Old_SysBeep ITextDocument2Old_Update ITextDocument2Old_Notify ITextDocument2Old_GetDocumentFont ITextDocument2Old_GetDocumentPara ITextDocument2Old_GetCallManager ITextDocument2Old_ReleaseCallManager
            ITextFont_GetDuplicate ITextFont_SetDuplicate ITextFont_CanChange ITextFont_IsEqual ITextFont_Reset ITextFont_GetStyle ITextFont_SetStyle ITextFont_GetAllCaps ITextFont_SetAllCaps ITextFont_GetAnimation ITextFont_SetAnimation ITextFont_GetBackColor ITextFont_SetBackColor ITextFont_GetBold ITextFont_SetBold ITextFont_GetEmboss ITextFont_SetEmboss ITextFont_GetForeColor ITextFont_SetForeColor ITextFont_GetHidden ITextFont_SetHidden ITextFont_GetEngrave ITextFont_SetEngrave ITextFont_GetItalic ITextFont_SetItalic ITextFont_GetKerning ITextFont_SetKerning ITextFont_GetLanguageID ITextFont_SetLanguageID ITextFont_GetName ITextFont_SetName ITextFont_GetOutline ITextFont_SetOutline ITextFont_GetPosition ITextFont_SetPosition ITextFont_GetProtected ITextFont_SetProtected ITextFont_GetShadow ITextFont_SetShadow ITextFont_GetSize ITextFont_SetSize ITextFont_GetSmallCaps ITextFont_SetSmallCaps ITextFont_GetSpacing ITextFont_SetSpacing ITextFont_GetStrikeThrough ITextFont_SetStrikeThrough ITextFont_GetSubscript ITextFont_SetSubscript ITextFont_GetSuperscript ITextFont_SetSuperscript ITextFont_GetUnderline ITextFont_SetUnderline ITextFont_GetWeight ITextFont_SetWeight
            ITextFont2_GetCount ITextFont2_GetAutoLigatures ITextFont2_SetAutoLigatures ITextFont2_GetAutospaceAlpha ITextFont2_SetAutospaceAlpha ITextFont2_GetAutospaceNumeric ITextFont2_SetAutospaceNumeric ITextFont2_GetAutospaceParens ITextFont2_SetAutospaceParens ITextFont2_GetCharRep ITextFont2_SetCharRep ITextFont2_GetCompressionMode ITextFont2_SetCompressionMode ITextFont2_GetCookie ITextFont2_SetCookie ITextFont2_GetDoubleStrike ITextFont2_SetDoubleStrike ITextFont2_GetDuplicate2 ITextFont2_SetDuplicate2 ITextFont2_GetLinkType ITextFont2_GetMathZone ITextFont2_SetMathZone ITextFont2_GetModWidthPairs ITextFont2_SetModWidthPairs ITextFont2_GetModWidthSpace ITextFont2_SetModWidthSpace ITextFont2_GetOldNumbers ITextFont2_SetOldNumbers ITextFont2_GetOverlapping ITextFont2_SetOverlapping ITextFont2_GetPositionSubSuper ITextFont2_SetPositionSubSuper ITextFont2_GetScaling ITextFont2_SetScaling ITextFont2_GetSpaceExtension ITextFont2_SetSpaceExtension ITextFont2_GetUnderlinePositionMode ITextFont2_SetUnderlinePositionMode ITextFont2_GetEffects ITextFont2_GetEffects2 ITextFont2_GetProperty ITextFont2_GetPropertyInfo ITextFont2_IsEqual2 ITextFont2_SetEffects ITextFont2_SetEffects2 ITextFont2_SetProperty
            ITextHost_TxGetDC ITextHost_TxReleaseDC ITextHost_TxShowScrollBar ITextHost_TxEnableScrollBar ITextHost_TxSetScrollRange ITextHost_TxSetScrollPos ITextHost_TxInvalidateRect ITextHost_TxViewChange ITextHost_TxCreateCaret ITextHost_TxShowCaret ITextHost_TxSetCaretPos ITextHost_TxSetTimer ITextHost_TxKillTimer ITextHost_TxScrollWindowEx ITextHost_TxSetCapture ITextHost_TxSetFocus ITextHost_TxSetCursor ITextHost_TxScreenToClient ITextHost_TxClientToScreen ITextHost_TxActivate ITextHost_TxDeactivate ITextHost_TxGetClientRect ITextHost_TxGetViewInset ITextHost_TxGetCharFormat ITextHost_TxGetParaFormat ITextHost_TxGetSysColor ITextHost_TxGetBackStyle ITextHost_TxGetMaxLength ITextHost_TxGetScrollBars ITextHost_TxGetPasswordChar ITextHost_TxGetAcceleratorPos ITextHost_TxGetExtent ITextHost_OnTxCharFormatChange ITextHost_OnTxParaFormatChange ITextHost_TxGetPropertyBits ITextHost_TxNotify ITextHost_TxImmGetContext ITextHost_TxImmReleaseContext ITextHost_TxGetSelectionBarWidth
            ITextHost2_TxIsDoubleClickPending ITextHost2_TxGetWindow ITextHost2_TxSetForegroundWindow ITextHost2_TxGetPalette ITextHost2_TxGetEastAsianFlags ITextHost2_TxSetCursor2 ITextHost2_TxFreeTextServicesNotification ITextHost2_TxGetEditStyle ITextHost2_TxGetWindowStyles ITextHost2_TxShowDropCaret ITextHost2_TxDestroyCaret ITextHost2_TxGetHorzExtent
            ITextPara_GetDuplicate ITextPara_SetDuplicate ITextPara_CanChange ITextPara_IsEqual ITextPara_Reset ITextPara_GetStyle ITextPara_SetStyle ITextPara_GetAlignment ITextPara_SetAlignment ITextPara_GetHyphenation ITextPara_SetHyphenation ITextPara_GetFirstLineIndent ITextPara_GetKeepTogether ITextPara_SetKeepTogether ITextPara_GetKeepWithNext ITextPara_SetKeepWithNext ITextPara_GetLeftIndent ITextPara_GetLineSpacing ITextPara_GetLineSpacingRule ITextPara_GetListAlignment ITextPara_SetListAlignment ITextPara_GetListLevelIndex ITextPara_SetListLevelIndex ITextPara_GetListStart ITextPara_SetListStart ITextPara_GetListTab ITextPara_SetListTab ITextPara_GetListType ITextPara_SetListType ITextPara_GetNoLineNumber ITextPara_SetNoLineNumber ITextPara_GetPageBreakBefore ITextPara_SetPageBreakBefore ITextPara_GetRightIndent ITextPara_SetRightIndent ITextPara_SetIndents ITextPara_SetLineSpacing ITextPara_GetSpaceAfter ITextPara_SetSpaceAfter ITextPara_GetSpaceBefore ITextPara_SetSpaceBefore ITextPara_GetWidowControl ITextPara_SetWidowControl ITextPara_GetTabCount ITextPara_AddTab ITextPara_ClearAllTabs ITextPara_DeleteTab ITextPara_GetTab
            ITextPara2_GetBorders ITextPara2_GetDuplicate2 ITextPara2_SetDuplicate2 ITextPara2_GetFontAlignment ITextPara2_SetFontAlignment ITextPara2_GetHangingPunctuation ITextPara2_SetHangingPunctuation ITextPara2_GetSnapToGrid ITextPara2_SetSnapToGrid ITextPara2_GetTrimPunctuationAtStart ITextPara2_SetTrimPunctuationAtStart ITextPara2_GetEffects ITextPara2_GetProperty ITextPara2_IsEqual2 ITextPara2_SetEffects ITextPara2_SetProperty
            ITextRange_GetText ITextRange_SetText ITextRange_GetChar ITextRange_SetChar ITextRange_GetDuplicate ITextRange_GetFormattedText ITextRange_SetFormattedText ITextRange_GetStart ITextRange_SetStart ITextRange_GetEnd ITextRange_SetEnd ITextRange_GetFont ITextRange_SetFont ITextRange_GetPara ITextRange_SetPara ITextRange_GetStoryLength ITextRange_GetStoryType ITextRange_Collapse ITextRange_Expand ITextRange_GetIndex ITextRange_SetIndex ITextRange_SetRange ITextRange_InRange ITextRange_InStory ITextRange_IsEqual ITextRange_Select ITextRange_StartOf ITextRange_EndOf ITextRange_Move ITextRange_MoveStart ITextRange_MoveEnd ITextRange_MoveWhile ITextRange_MoveStartWhile ITextRange_MoveEndWhile ITextRange_MoveUntil ITextRange_MoveStartUntil ITextRange_MoveEndUntil ITextRange_FindText ITextRange_FindTextStart ITextRange_FindTextEnd ITextRange_Delete ITextRange_Cut ITextRange_Copy ITextRange_Paste ITextRange_CanPaste ITextRange_CanEdit ITextRange_ChangeCase ITextRange_GetPoint ITextRange_SetPoint ITextRange_ScrollIntoView ITextRange_GetEmbeddedObject
            ITextRange2_GetCch ITextRange2_GetCells ITextRange2_GetColumn ITextRange2_GetCount ITextRange2_GetDuplicate2 ITextRange2_GetFont2 ITextRange2_SetFont2 ITextRange2_GetFormattedText2 ITextRange2_SetFormattedText2 ITextRange2_GetGravity ITextRange2_SetGravity ITextRange2_GetPara2 ITextRange2_SetPara2 ITextRange2_GetRow ITextRange2_GetStartPara ITextRange2_GetTable ITextRange2_GetURL ITextRange2_SetURL ITextRange2_AddSubrange ITextRange2_BuildUpMath ITextRange2_DeleteSubrange ITextRange2_Find ITextRange2_GetChar2 ITextRange2_GetDropCap ITextRange2_GetInlineObject ITextRange2_GetProperty ITextRange2_GetRect ITextRange2_GetSubrange ITextRange2_GetText2 ITextRange2_HexToUnicode ITextRange2_InsertTable ITextRange2_Linearize ITextRange2_SetActiveSubrange ITextRange2_SetDropCap ITextRange2_SetProperty ITextRange2_SetText2 ITextRange2_UnicodeToHex ITextRange2_SetInlineObject ITextRange2_GetMathFunctionType ITextRange2_InsertImage
            ITextSelection_GetFlags ITextSelection_SetFlags ITextSelection_GetType ITextSelection_MoveLeft ITextSelection_MoveRight ITextSelection_MoveUp ITextSelection_MoveDown ITextSelection_HomeKey ITextSelection_EndKey ITextSelection_TypeText
            ITextRow_GetAlignment ITextRow_SetAlignment ITextRow_GetCellCount ITextRow_SetCellCount ITextRow_GetCellCountCache ITextRow_SetCellCountCache ITextRow_GetCellIndex ITextRow_SetCellIndex ITextRow_GetCellMargin ITextRow_SetCellMargin ITextRow_GetHeight ITextRow_SetHeight ITextRow_GetIndent ITextRow_SetIndent ITextRow_GetKeepTogether ITextRow_SetKeepTogether ITextRow_GetKeepWithNext ITextRow_SetKeepWithNext ITextRow_GetNestLevel ITextRow_GetRTL ITextRow_SetRTL ITextRow_GetCellAlignment ITextRow_SetCellAlignment ITextRow_GetCellColorBack ITextRow_SetCellColorBack ITextRow_GetCellColorFore ITextRow_SetCellColorFore ITextRow_GetCellMergeFlags ITextRow_SetCellMergeFlags ITextRow_GetCellShading ITextRow_SetCellShading ITextRow_GetCellVerticalText ITextRow_SetCellVerticalText ITextRow_GetCellWidth ITextRow_SetCellWidth ITextRow_GetCellBorderColors ITextRow_GetCellBorderWidths ITextRow_SetCellBorderColors ITextRow_SetCellBorderWidths ITextRow_Apply ITextRow_CanChange ITextRow_GetProperty ITextRow_Insert ITextRow_IsEqual ITextRow_Reset ITextRow_SetProperty
            ITextServices_TxSendMessage ITextServices_TxDraw ITextServices_TxGetHScroll ITextServices_TxGetVScroll ITextServices_OnTxSetCursor ITextServices_TxQueryHitPoint ITextServices_OnTxInPlaceActivate ITextServices_OnTxInPlaceDeactivate ITextServices_OnTxUIActivate ITextServices_OnTxUIDeactivate ITextServices_TxGetText ITextServices_TxSetText ITextServices_TxGetCurTargetX ITextServices_TxGetBaseLinePos ITextServices_TxGetNaturalSize ITextServices_TxGetDropTarget ITextServices_OnTxPropertyBitsChange ITextServices_TxGetCachedSize
            ITextServices2_TxGetNaturalSize2 ITextServices2_TxDrawD2D
            ITextStory_GetActive ITextStory_SetActive ITextStory_GetDisplay ITextStory_GetIndex ITextStory_GetType ITextStory_SetType ITextStory_GetProperty ITextStory_GetRange ITextStory_GetText ITextStory_SetFormattedText ITextStory_SetProperty ITextStory_SetText
            ITextStoryRanges__NewEnum ITextStoryRanges_Item ITextStoryRanges_GetCount
            ITextStoryRanges2_Item2
            ITextStrings_Item ITextStrings_GetCount ITextStrings_Add ITextStrings_Append ITextStrings_Cat2 ITextStrings_CatTop2 ITextStrings_DeleteRange ITextStrings_EncodeFunction ITextStrings_GetCch ITextStrings_InsertNullStr ITextStrings_MoveBoundary ITextStrings_PrefixTop ITextStrings_Remove ITextStrings_SetFormattedText ITextStrings_SetOpCp ITextStrings_SuffixTop ITextStrings_Swap
        """,
    },
    "tests/windows_system_active_script_com_contracts_api.rs": {
        "active_script_com_contract_vtables_dispatch_all_methods": """
            AsyncIDebugApplicationNodeEvents_Begin_onAddChild AsyncIDebugApplicationNodeEvents_Finish_onAddChild AsyncIDebugApplicationNodeEvents_Begin_onRemoveChild AsyncIDebugApplicationNodeEvents_Finish_onRemoveChild AsyncIDebugApplicationNodeEvents_Begin_onDetach AsyncIDebugApplicationNodeEvents_Finish_onDetach AsyncIDebugApplicationNodeEvents_Begin_onAttach AsyncIDebugApplicationNodeEvents_Finish_onAttach
            IActiveScript_SetScriptSite IActiveScript_GetScriptSite IActiveScript_SetScriptState IActiveScript_GetScriptState IActiveScript_Close IActiveScript_AddNamedItem IActiveScript_AddTypeLib IActiveScript_GetScriptDispatch IActiveScript_GetCurrentScriptThreadID IActiveScript_GetScriptThreadID IActiveScript_GetScriptThreadState IActiveScript_InterruptScriptThread IActiveScript_Clone
            IActiveScriptAuthor_AddNamedItem IActiveScriptAuthor_AddScriptlet IActiveScriptAuthor_ParseScriptText IActiveScriptAuthor_GetScriptTextAttributes IActiveScriptAuthor_GetScriptletTextAttributes IActiveScriptAuthor_GetRoot IActiveScriptAuthor_GetLanguageFlags IActiveScriptAuthor_GetEventHandler IActiveScriptAuthor_RemoveNamedItem IActiveScriptAuthor_AddTypeLib IActiveScriptAuthor_RemoveTypeLib IActiveScriptAuthor_GetChars IActiveScriptAuthor_GetInfoFromContext IActiveScriptAuthor_IsCommitChar
            IActiveScriptAuthorProcedure_ParseProcedureText
            IActiveScriptDebug32_GetScriptTextAttributes IActiveScriptDebug32_GetScriptletTextAttributes IActiveScriptDebug32_EnumCodeContextsOfPosition
            IActiveScriptDebug64_GetScriptTextAttributes IActiveScriptDebug64_GetScriptletTextAttributes IActiveScriptDebug64_EnumCodeContextsOfPosition
            IActiveScriptEncode_EncodeSection IActiveScriptEncode_DecodeScript IActiveScriptEncode_GetEncodeProgId
            IActiveScriptError_GetExceptionInfo IActiveScriptError_GetSourcePosition IActiveScriptError_GetSourceLineText
            IActiveScriptError64_GetSourcePosition64
            IActiveScriptErrorDebug_GetDocumentContext IActiveScriptErrorDebug_GetStackFrame
            IActiveScriptErrorDebug110_GetExceptionThrownKind
            IActiveScriptGarbageCollector_CollectGarbage
            IActiveScriptHostEncode_EncodeScriptHostFile
            IActiveScriptParse32_InitNew IActiveScriptParse32_AddScriptlet IActiveScriptParse32_ParseScriptText
            IActiveScriptParse64_InitNew IActiveScriptParse64_AddScriptlet IActiveScriptParse64_ParseScriptText
            IActiveScriptParseProcedure32_ParseProcedureText
            IActiveScriptParseProcedure64_ParseProcedureText
            IActiveScriptParseProcedureOld32_ParseProcedureText
            IActiveScriptParseProcedureOld64_ParseProcedureText
            IActiveScriptProfilerCallback_Initialize IActiveScriptProfilerCallback_Shutdown IActiveScriptProfilerCallback_ScriptCompiled IActiveScriptProfilerCallback_FunctionCompiled IActiveScriptProfilerCallback_OnFunctionEnter IActiveScriptProfilerCallback_OnFunctionExit
            IActiveScriptProfilerCallback2_OnFunctionEnterByName IActiveScriptProfilerCallback2_OnFunctionExitByName
            IActiveScriptProfilerCallback3_SetWebWorkerId
            IActiveScriptProfilerControl_StartProfiling IActiveScriptProfilerControl_SetProfilerEventMask IActiveScriptProfilerControl_StopProfiling
            IActiveScriptProfilerControl2_CompleteProfilerStart IActiveScriptProfilerControl2_PrepareProfilerStop
            IActiveScriptProfilerControl3_EnumHeap
            IActiveScriptProfilerControl4_SummarizeHeap
            IActiveScriptProfilerControl5_EnumHeap2
            IActiveScriptProfilerHeapEnum_Next IActiveScriptProfilerHeapEnum_GetOptionalInfo IActiveScriptProfilerHeapEnum_FreeObjectAndOptionalInfo IActiveScriptProfilerHeapEnum_GetNameIdMap
            IActiveScriptProperty_GetProperty IActiveScriptProperty_SetProperty
            IActiveScriptSIPInfo_GetSIPOID
            IActiveScriptSite_GetLCID IActiveScriptSite_GetItemInfo IActiveScriptSite_GetDocVersionString IActiveScriptSite_OnScriptTerminate IActiveScriptSite_OnStateChange IActiveScriptSite_OnScriptError IActiveScriptSite_OnEnterScript IActiveScriptSite_OnLeaveScript
            IActiveScriptSiteDebug32_GetDocumentContextFromPosition IActiveScriptSiteDebug32_GetApplication IActiveScriptSiteDebug32_GetRootApplicationNode IActiveScriptSiteDebug32_OnScriptErrorDebug
            IActiveScriptSiteDebug64_GetDocumentContextFromPosition IActiveScriptSiteDebug64_GetApplication IActiveScriptSiteDebug64_GetRootApplicationNode IActiveScriptSiteDebug64_OnScriptErrorDebug
            IActiveScriptSiteDebugEx_OnCanNotJITScriptErrorDebug
            IActiveScriptSiteInterruptPoll_QueryContinue
            IActiveScriptSiteTraceInfo_SendScriptTraceInfo
            IActiveScriptSiteUIControl_GetUIBehavior
            IActiveScriptSiteWindow_GetWindow IActiveScriptSiteWindow_EnableModeless
            IActiveScriptStats_GetStat IActiveScriptStats_GetStatEx IActiveScriptStats_ResetStats
            IActiveScriptStringCompare_StrComp
            IActiveScriptTraceInfo_StartScriptTracing IActiveScriptTraceInfo_StopScriptTracing
            IActiveScriptWinRTErrorDebug_GetRestrictedErrorString IActiveScriptWinRTErrorDebug_GetRestrictedErrorReference IActiveScriptWinRTErrorDebug_GetCapabilitySid
            IApplicationDebugger_QueryAlive IApplicationDebugger_CreateInstanceAtDebugger IApplicationDebugger_onDebugOutput IApplicationDebugger_onHandleBreakPoint IApplicationDebugger_onClose IApplicationDebugger_onDebuggerEvent
            IApplicationDebuggerUI_BringDocumentToTop IApplicationDebuggerUI_BringDocumentContextToTop
            IBindEventHandler_BindHandler
            IDebugApplication11032_SynchronousCallInMainThread IDebugApplication11032_AsynchronousCallInMainThread IDebugApplication11032_CallableWaitForHandles
            IRemoteDebugApplication110_SetDebuggerOptions IRemoteDebugApplication110_GetCurrentDebuggerOptions IRemoteDebugApplication110_GetMainThread
            IDebugApplication11064_SynchronousCallInMainThread IDebugApplication11064_AsynchronousCallInMainThread IDebugApplication11064_CallableWaitForHandles
            IDebugApplication32_SetName IDebugApplication32_StepOutComplete IDebugApplication32_DebugOutput IDebugApplication32_StartDebugSession IDebugApplication32_HandleBreakPoint IDebugApplication32_Close IDebugApplication32_GetBreakFlags IDebugApplication32_GetCurrentThread IDebugApplication32_CreateAsyncDebugOperation IDebugApplication32_AddStackFrameSniffer IDebugApplication32_RemoveStackFrameSniffer IDebugApplication32_QueryCurrentThreadIsDebuggerThread IDebugApplication32_SynchronousCallInDebuggerThread IDebugApplication32_CreateApplicationNode IDebugApplication32_FireDebuggerEvent IDebugApplication32_HandleRuntimeError IDebugApplication32_FCanJitDebug IDebugApplication32_FIsAutoJitDebugEnabled IDebugApplication32_AddGlobalExpressionContextProvider IDebugApplication32_RemoveGlobalExpressionContextProvider
            IRemoteDebugApplication_ResumeFromBreakPoint IRemoteDebugApplication_CauseBreak IRemoteDebugApplication_ConnectDebugger IRemoteDebugApplication_DisconnectDebugger IRemoteDebugApplication_GetDebugger IRemoteDebugApplication_CreateInstanceAtApplication IRemoteDebugApplication_QueryAlive IRemoteDebugApplication_EnumThreads IRemoteDebugApplication_GetName IRemoteDebugApplication_GetRootNode IRemoteDebugApplication_EnumGlobalExpressionContexts
            IDebugApplication64_SetName IDebugApplication64_StepOutComplete IDebugApplication64_DebugOutput IDebugApplication64_StartDebugSession IDebugApplication64_HandleBreakPoint IDebugApplication64_Close IDebugApplication64_GetBreakFlags IDebugApplication64_GetCurrentThread IDebugApplication64_CreateAsyncDebugOperation IDebugApplication64_AddStackFrameSniffer IDebugApplication64_RemoveStackFrameSniffer IDebugApplication64_QueryCurrentThreadIsDebuggerThread IDebugApplication64_SynchronousCallInDebuggerThread IDebugApplication64_CreateApplicationNode IDebugApplication64_FireDebuggerEvent IDebugApplication64_HandleRuntimeError IDebugApplication64_FCanJitDebug IDebugApplication64_FIsAutoJitDebugEnabled IDebugApplication64_AddGlobalExpressionContextProvider IDebugApplication64_RemoveGlobalExpressionContextProvider
            IDebugApplicationNode_EnumChildren IDebugApplicationNode_GetParent IDebugApplicationNode_SetDocumentProvider IDebugApplicationNode_Close IDebugApplicationNode_Attach IDebugApplicationNode_Detach
            IDebugDocumentProvider_GetDocument
            IDebugDocumentInfo_GetName IDebugDocumentInfo_GetDocumentClassId
            IDebugApplicationNode100_SetFilterForEventSink IDebugApplicationNode100_GetExcludedDocuments IDebugApplicationNode100_QueryIsChildNode
            IDebugApplicationNodeEvents_onAddChild IDebugApplicationNodeEvents_onRemoveChild IDebugApplicationNodeEvents_onDetach IDebugApplicationNodeEvents_onAttach
            IDebugApplicationThread_SynchronousCallIntoThread32 IDebugApplicationThread_QueryIsCurrentThread IDebugApplicationThread_QueryIsDebuggerThread IDebugApplicationThread_SetDescription IDebugApplicationThread_SetStateString
            IRemoteDebugApplicationThread_GetSystemThreadId IRemoteDebugApplicationThread_GetApplication IRemoteDebugApplicationThread_EnumStackFrames IRemoteDebugApplicationThread_GetDescription IRemoteDebugApplicationThread_SetNextStatement IRemoteDebugApplicationThread_GetState IRemoteDebugApplicationThread_Suspend IRemoteDebugApplicationThread_Resume IRemoteDebugApplicationThread_GetSuspendCount
            IDebugApplicationThread11032_GetActiveThreadRequestCount IDebugApplicationThread11032_IsSuspendedForBreakPoint IDebugApplicationThread11032_IsThreadCallable IDebugApplicationThread11032_AsynchronousCallIntoThread
            IDebugApplicationThread11064_GetActiveThreadRequestCount IDebugApplicationThread11064_IsSuspendedForBreakPoint IDebugApplicationThread11064_IsThreadCallable IDebugApplicationThread11064_AsynchronousCallIntoThread
            IDebugApplicationThread64_SynchronousCallIntoThread64
            IDebugApplicationThreadEvents110_OnSuspendForBreakPoint IDebugApplicationThreadEvents110_OnResumeFromBreakPoint IDebugApplicationThreadEvents110_OnThreadRequestComplete IDebugApplicationThreadEvents110_OnBeginThreadRequest
            IDebugAsyncOperation_GetSyncDebugOperation IDebugAsyncOperation_Start IDebugAsyncOperation_Abort IDebugAsyncOperation_QueryIsComplete IDebugAsyncOperation_GetResult
            IDebugAsyncOperationCallBack_onComplete
            IDebugCodeContext_GetDocumentContext IDebugCodeContext_SetBreakPoint
            IDebugCookie_SetDebugCookie
            IDebugDocumentContext_GetDocument IDebugDocumentContext_EnumCodeContexts
            IDebugDocumentHelper32_Init IDebugDocumentHelper32_Attach IDebugDocumentHelper32_Detach IDebugDocumentHelper32_AddUnicodeText IDebugDocumentHelper32_AddDBCSText IDebugDocumentHelper32_SetDebugDocumentHost IDebugDocumentHelper32_AddDeferredText IDebugDocumentHelper32_DefineScriptBlock IDebugDocumentHelper32_SetDefaultTextAttr IDebugDocumentHelper32_SetTextAttributes IDebugDocumentHelper32_SetLongName IDebugDocumentHelper32_SetShortName IDebugDocumentHelper32_SetDocumentAttr IDebugDocumentHelper32_GetDebugApplicationNode IDebugDocumentHelper32_GetScriptBlockInfo IDebugDocumentHelper32_CreateDebugDocumentContext IDebugDocumentHelper32_BringDocumentToTop IDebugDocumentHelper32_BringDocumentContextToTop
            IDebugDocumentHelper64_Init IDebugDocumentHelper64_Attach IDebugDocumentHelper64_Detach IDebugDocumentHelper64_AddUnicodeText IDebugDocumentHelper64_AddDBCSText IDebugDocumentHelper64_SetDebugDocumentHost IDebugDocumentHelper64_AddDeferredText IDebugDocumentHelper64_DefineScriptBlock IDebugDocumentHelper64_SetDefaultTextAttr IDebugDocumentHelper64_SetTextAttributes IDebugDocumentHelper64_SetLongName IDebugDocumentHelper64_SetShortName IDebugDocumentHelper64_SetDocumentAttr IDebugDocumentHelper64_GetDebugApplicationNode IDebugDocumentHelper64_GetScriptBlockInfo IDebugDocumentHelper64_CreateDebugDocumentContext IDebugDocumentHelper64_BringDocumentToTop IDebugDocumentHelper64_BringDocumentContextToTop
            IDebugDocumentHost_GetDeferredText IDebugDocumentHost_GetScriptTextAttributes IDebugDocumentHost_OnCreateDocumentContext IDebugDocumentHost_GetPathName IDebugDocumentHost_GetFileName IDebugDocumentHost_NotifyChanged
            IDebugDocumentText_GetDocumentAttributes IDebugDocumentText_GetSize IDebugDocumentText_GetPositionOfLine IDebugDocumentText_GetLineOfPosition IDebugDocumentText_GetText IDebugDocumentText_GetPositionOfContext IDebugDocumentText_GetContextOfPosition
            IDebugDocumentTextAuthor_InsertText IDebugDocumentTextAuthor_RemoveText IDebugDocumentTextAuthor_ReplaceText
            IDebugDocumentTextEvents_onDestroy IDebugDocumentTextEvents_onInsertText IDebugDocumentTextEvents_onRemoveText IDebugDocumentTextEvents_onReplaceText IDebugDocumentTextEvents_onUpdateTextAttributes IDebugDocumentTextEvents_onUpdateDocumentAttributes
            IDebugDocumentTextExternalAuthor_GetPathName IDebugDocumentTextExternalAuthor_GetFileName IDebugDocumentTextExternalAuthor_NotifyChanged
            IDebugExpression_Start IDebugExpression_Abort IDebugExpression_QueryIsComplete IDebugExpression_GetResultAsString IDebugExpression_GetResultAsDebugProperty
            IDebugExpressionCallBack_onComplete
            IDebugExpressionContext_ParseLanguageText IDebugExpressionContext_GetLanguageInfo
            IDebugFormatter_GetStringForVariant IDebugFormatter_GetVariantForString IDebugFormatter_GetStringForVarType
            IDebugHelper_CreatePropertyBrowser IDebugHelper_CreatePropertyBrowserEx IDebugHelper_CreateSimpleConnectionPoint
            IDebugSessionProvider_StartDebugSession
            IDebugStackFrame_GetCodeContext IDebugStackFrame_GetDescriptionString IDebugStackFrame_GetLanguageString IDebugStackFrame_GetThread IDebugStackFrame_GetDebugProperty
            IDebugStackFrame110_GetStackFrameType IDebugStackFrame110_GetScriptInvocationContext
            IDebugStackFrameSniffer_EnumStackFrames
            IDebugStackFrameSnifferEx32_EnumStackFramesEx32
            IDebugStackFrameSnifferEx64_EnumStackFramesEx64
            IDebugSyncOperation_GetTargetThread IDebugSyncOperation_Execute IDebugSyncOperation_InProgressAbort
            IDebugThreadCall32_ThreadCallHandler
            IDebugThreadCall64_ThreadCallHandler
            IEnumDebugApplicationNodes_Next IEnumDebugApplicationNodes_Skip IEnumDebugApplicationNodes_Reset IEnumDebugApplicationNodes_Clone
            IEnumDebugCodeContexts_Next IEnumDebugCodeContexts_Skip IEnumDebugCodeContexts_Reset IEnumDebugCodeContexts_Clone
            IEnumDebugExpressionContexts_Next IEnumDebugExpressionContexts_Skip IEnumDebugExpressionContexts_Reset IEnumDebugExpressionContexts_Clone
            IEnumDebugStackFrames_Next IEnumDebugStackFrames_Skip IEnumDebugStackFrames_Reset IEnumDebugStackFrames_Clone
            IEnumDebugStackFrames64_Next64
            IEnumJsStackFrames_Next IEnumJsStackFrames_Reset
            IEnumRemoteDebugApplicationThreads_Next IEnumRemoteDebugApplicationThreads_Skip IEnumRemoteDebugApplicationThreads_Reset IEnumRemoteDebugApplicationThreads_Clone
            IEnumRemoteDebugApplications_Next IEnumRemoteDebugApplications_Skip IEnumRemoteDebugApplications_Reset IEnumRemoteDebugApplications_Clone
            IJsDebug_OpenVirtualProcess
            IJsDebugBreakPoint_IsEnabled IJsDebugBreakPoint_Enable IJsDebugBreakPoint_Disable IJsDebugBreakPoint_Delete IJsDebugBreakPoint_GetDocumentPosition
            IJsDebugDataTarget_ReadMemory IJsDebugDataTarget_WriteMemory IJsDebugDataTarget_AllocateVirtualMemory IJsDebugDataTarget_FreeVirtualMemory IJsDebugDataTarget_GetTlsValue IJsDebugDataTarget_ReadBSTR IJsDebugDataTarget_ReadNullTerminatedString IJsDebugDataTarget_CreateStackFrameEnumerator IJsDebugDataTarget_GetThreadContext
            IJsDebugFrame_GetStackRange IJsDebugFrame_GetName IJsDebugFrame_GetDocumentPositionWithId IJsDebugFrame_GetDocumentPositionWithName IJsDebugFrame_GetDebugProperty IJsDebugFrame_GetReturnAddress IJsDebugFrame_Evaluate
            IJsDebugProcess_CreateStackWalker IJsDebugProcess_CreateBreakPoint IJsDebugProcess_PerformAsyncBreak IJsDebugProcess_GetExternalStepAddress
            IJsDebugProperty_GetPropertyInfo IJsDebugProperty_GetMembers
            IJsDebugStackWalker_GetNext
            IJsEnumDebugProperty_Next IJsEnumDebugProperty_GetCount
            IMachineDebugManager_AddApplication IMachineDebugManager_RemoveApplication IMachineDebugManager_EnumApplications
            IMachineDebugManagerCookie_AddApplication IMachineDebugManagerCookie_RemoveApplication IMachineDebugManagerCookie_EnumApplications
            IMachineDebugManagerEvents_onAddApplication IMachineDebugManagerEvents_onRemoveApplication
            IProcessDebugManager32_CreateApplication IProcessDebugManager32_GetDefaultApplication IProcessDebugManager32_AddApplication IProcessDebugManager32_RemoveApplication IProcessDebugManager32_CreateDebugDocumentHelper
            IProcessDebugManager64_CreateApplication IProcessDebugManager64_GetDefaultApplication IProcessDebugManager64_AddApplication IProcessDebugManager64_RemoveApplication IProcessDebugManager64_CreateDebugDocumentHelper
            IProvideExpressionContexts_EnumExpressionContexts
            IRemoteDebugApplicationEvents_OnConnectDebugger IRemoteDebugApplicationEvents_OnDisconnectDebugger IRemoteDebugApplicationEvents_OnSetName IRemoteDebugApplicationEvents_OnDebugOutput IRemoteDebugApplicationEvents_OnClose IRemoteDebugApplicationEvents_OnEnterBreakPoint IRemoteDebugApplicationEvents_OnLeaveBreakPoint IRemoteDebugApplicationEvents_OnCreateThread IRemoteDebugApplicationEvents_OnDestroyThread IRemoteDebugApplicationEvents_OnBreakFlagChange
            IRemoteDebugCriticalErrorEvent110_GetErrorInfo
            IRemoteDebugInfoEvent110_GetEventInfo
            IScriptEntry_GetText IScriptEntry_SetText IScriptEntry_GetBody IScriptEntry_SetBody IScriptEntry_GetName IScriptEntry_SetName IScriptEntry_GetItemName IScriptEntry_SetItemName IScriptEntry_GetSignature IScriptEntry_SetSignature IScriptEntry_GetRange
            IScriptNode_Alive IScriptNode_Delete IScriptNode_GetParent IScriptNode_GetIndexInParent IScriptNode_GetCookie IScriptNode_GetNumberOfChildren IScriptNode_GetChild IScriptNode_GetLanguage IScriptNode_CreateChildEntry IScriptNode_CreateChildHandler
            IScriptInvocationContext_GetContextType IScriptInvocationContext_GetContextDescription IScriptInvocationContext_GetContextObject
            IScriptScriptlet_GetSubItemName IScriptScriptlet_SetSubItemName IScriptScriptlet_GetEventName IScriptScriptlet_SetEventName IScriptScriptlet_GetSimpleEventName IScriptScriptlet_SetSimpleEventName
            ISimpleConnectionPoint_GetEventCount ISimpleConnectionPoint_DescribeEvents ISimpleConnectionPoint_Advise ISimpleConnectionPoint_Unadvise
            ITridentEventSink_FireEvent
            IWebAppDiagnosticsObjectInitialization_Initialize
            IWebAppDiagnosticsSetup_DiagnosticsSupported IWebAppDiagnosticsSetup_CreateObjectWithSiteAtWebApp
        """,
    },
    "tests/windows_storage_fsrm_com_contracts_api.rs": {
        "fsrm_com_contract_vtables_dispatch_all_methods": """
            IFsrmAccessDeniedRemediationClient_Show
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IFsrmAction_get_Id IFsrmAction_get_ActionType IFsrmAction_get_RunLimitInterval IFsrmAction_put_RunLimitInterval IFsrmAction_Delete
            IFsrmActionCommand_get_ExecutablePath IFsrmActionCommand_put_ExecutablePath IFsrmActionCommand_get_Arguments IFsrmActionCommand_put_Arguments IFsrmActionCommand_get_Account IFsrmActionCommand_put_Account IFsrmActionCommand_get_WorkingDirectory IFsrmActionCommand_put_WorkingDirectory IFsrmActionCommand_get_MonitorCommand IFsrmActionCommand_put_MonitorCommand IFsrmActionCommand_get_KillTimeOut IFsrmActionCommand_put_KillTimeOut IFsrmActionCommand_get_LogResult IFsrmActionCommand_put_LogResult
            IFsrmActionEmail_get_MailFrom IFsrmActionEmail_put_MailFrom IFsrmActionEmail_get_MailReplyTo IFsrmActionEmail_put_MailReplyTo IFsrmActionEmail_get_MailTo IFsrmActionEmail_put_MailTo IFsrmActionEmail_get_MailCc IFsrmActionEmail_put_MailCc IFsrmActionEmail_get_MailBcc IFsrmActionEmail_put_MailBcc IFsrmActionEmail_get_MailSubject IFsrmActionEmail_put_MailSubject IFsrmActionEmail_get_MessageText IFsrmActionEmail_put_MessageText
            IFsrmActionEmail2_get_AttachmentFileListSize IFsrmActionEmail2_put_AttachmentFileListSize
            IFsrmActionEventLog_get_EventType IFsrmActionEventLog_put_EventType IFsrmActionEventLog_get_MessageText IFsrmActionEventLog_put_MessageText
            IFsrmActionReport_get_ReportTypes IFsrmActionReport_put_ReportTypes IFsrmActionReport_get_MailTo IFsrmActionReport_put_MailTo
            IFsrmAutoApplyQuota_get_ExcludeFolders IFsrmAutoApplyQuota_put_ExcludeFolders IFsrmAutoApplyQuota_CommitAndUpdateDerived
            IFsrmQuotaObject_get_Path IFsrmQuotaObject_get_UserSid IFsrmQuotaObject_get_UserAccount IFsrmQuotaObject_get_SourceTemplateName IFsrmQuotaObject_get_MatchesSourceTemplate IFsrmQuotaObject_ApplyTemplate
            IFsrmQuotaBase_get_QuotaLimit IFsrmQuotaBase_put_QuotaLimit IFsrmQuotaBase_get_QuotaFlags IFsrmQuotaBase_put_QuotaFlags IFsrmQuotaBase_get_Thresholds IFsrmQuotaBase_AddThreshold IFsrmQuotaBase_DeleteThreshold IFsrmQuotaBase_ModifyThreshold IFsrmQuotaBase_CreateThresholdAction IFsrmQuotaBase_EnumThresholdActions
            IFsrmObject_get_Id IFsrmObject_get_Description IFsrmObject_put_Description IFsrmObject_Delete IFsrmObject_Commit
            IFsrmClassificationManager_get_ClassificationReportFormats IFsrmClassificationManager_put_ClassificationReportFormats IFsrmClassificationManager_get_Logging IFsrmClassificationManager_put_Logging IFsrmClassificationManager_get_ClassificationReportMailTo IFsrmClassificationManager_put_ClassificationReportMailTo IFsrmClassificationManager_get_ClassificationReportEnabled IFsrmClassificationManager_put_ClassificationReportEnabled IFsrmClassificationManager_get_ClassificationLastReportPathWithoutExtension IFsrmClassificationManager_get_ClassificationLastError IFsrmClassificationManager_get_ClassificationRunningStatus IFsrmClassificationManager_EnumPropertyDefinitions IFsrmClassificationManager_CreatePropertyDefinition IFsrmClassificationManager_GetPropertyDefinition IFsrmClassificationManager_EnumRules IFsrmClassificationManager_CreateRule IFsrmClassificationManager_GetRule IFsrmClassificationManager_EnumModuleDefinitions IFsrmClassificationManager_CreateModuleDefinition IFsrmClassificationManager_GetModuleDefinition IFsrmClassificationManager_RunClassification IFsrmClassificationManager_WaitForClassificationCompletion IFsrmClassificationManager_CancelClassification IFsrmClassificationManager_EnumFileProperties IFsrmClassificationManager_GetFileProperty IFsrmClassificationManager_SetFileProperty IFsrmClassificationManager_ClearFileProperty
            IFsrmClassificationManager2_ClassifyFiles
            IFsrmClassificationRule_get_ExecutionOption IFsrmClassificationRule_put_ExecutionOption IFsrmClassificationRule_get_PropertyAffected IFsrmClassificationRule_put_PropertyAffected IFsrmClassificationRule_get_Value IFsrmClassificationRule_put_Value
            IFsrmRule_get_Name IFsrmRule_put_Name IFsrmRule_get_RuleType IFsrmRule_get_ModuleDefinitionName IFsrmRule_put_ModuleDefinitionName IFsrmRule_get_NamespaceRoots IFsrmRule_put_NamespaceRoots IFsrmRule_get_RuleFlags IFsrmRule_put_RuleFlags IFsrmRule_get_Parameters IFsrmRule_put_Parameters IFsrmRule_get_LastModified
            IFsrmClassifierModuleDefinition_get_PropertiesAffected IFsrmClassifierModuleDefinition_put_PropertiesAffected IFsrmClassifierModuleDefinition_get_PropertiesUsed IFsrmClassifierModuleDefinition_put_PropertiesUsed IFsrmClassifierModuleDefinition_get_NeedsExplicitValue IFsrmClassifierModuleDefinition_put_NeedsExplicitValue
            IFsrmPipelineModuleDefinition_get_ModuleClsid IFsrmPipelineModuleDefinition_put_ModuleClsid IFsrmPipelineModuleDefinition_get_Name IFsrmPipelineModuleDefinition_put_Name IFsrmPipelineModuleDefinition_get_Company IFsrmPipelineModuleDefinition_put_Company IFsrmPipelineModuleDefinition_get_Version IFsrmPipelineModuleDefinition_put_Version IFsrmPipelineModuleDefinition_get_ModuleType IFsrmPipelineModuleDefinition_get_Enabled IFsrmPipelineModuleDefinition_put_Enabled IFsrmPipelineModuleDefinition_get_NeedsFileContent IFsrmPipelineModuleDefinition_put_NeedsFileContent IFsrmPipelineModuleDefinition_get_Account IFsrmPipelineModuleDefinition_put_Account IFsrmPipelineModuleDefinition_get_SupportedExtensions IFsrmPipelineModuleDefinition_put_SupportedExtensions IFsrmPipelineModuleDefinition_get_Parameters IFsrmPipelineModuleDefinition_put_Parameters
            IFsrmClassifierModuleImplementation_get_LastModified IFsrmClassifierModuleImplementation_UseRulesAndDefinitions IFsrmClassifierModuleImplementation_OnBeginFile IFsrmClassifierModuleImplementation_DoesPropertyValueApply IFsrmClassifierModuleImplementation_GetPropertyValueToApply IFsrmClassifierModuleImplementation_OnEndFile
            IFsrmPipelineModuleImplementation_OnLoad IFsrmPipelineModuleImplementation_OnUnload
            IFsrmCollection_get__NewEnum IFsrmCollection_get_Item IFsrmCollection_get_Count IFsrmCollection_get_State IFsrmCollection_Cancel IFsrmCollection_WaitForCompletion IFsrmCollection_GetById
            IFsrmCommittableCollection_Commit
            IFsrmMutableCollection_Add IFsrmMutableCollection_Remove IFsrmMutableCollection_RemoveById IFsrmMutableCollection_Clone
            IFsrmDerivedObjectsResult_get_DerivedObjects IFsrmDerivedObjectsResult_get_Results
            IFsrmExportImport_ExportFileGroups IFsrmExportImport_ImportFileGroups IFsrmExportImport_ExportFileScreenTemplates IFsrmExportImport_ImportFileScreenTemplates IFsrmExportImport_ExportQuotaTemplates IFsrmExportImport_ImportQuotaTemplates
            IFsrmFileCondition_get_Type IFsrmFileCondition_Delete
            IFsrmFileConditionProperty_get_PropertyName IFsrmFileConditionProperty_put_PropertyName IFsrmFileConditionProperty_get_PropertyId IFsrmFileConditionProperty_put_PropertyId IFsrmFileConditionProperty_get_Operator IFsrmFileConditionProperty_put_Operator IFsrmFileConditionProperty_get_ValueType IFsrmFileConditionProperty_put_ValueType IFsrmFileConditionProperty_get_Value IFsrmFileConditionProperty_put_Value
            IFsrmFileGroup_get_Name IFsrmFileGroup_put_Name IFsrmFileGroup_get_Members IFsrmFileGroup_put_Members IFsrmFileGroup_get_NonMembers IFsrmFileGroup_put_NonMembers
            IFsrmFileGroupImported_get_OverwriteOnCommit IFsrmFileGroupImported_put_OverwriteOnCommit
            IFsrmFileGroupManager_CreateFileGroup IFsrmFileGroupManager_GetFileGroup IFsrmFileGroupManager_EnumFileGroups IFsrmFileGroupManager_ExportFileGroups IFsrmFileGroupManager_ImportFileGroups
            IFsrmFileManagementJob_get_Name IFsrmFileManagementJob_put_Name IFsrmFileManagementJob_get_NamespaceRoots IFsrmFileManagementJob_put_NamespaceRoots IFsrmFileManagementJob_get_Enabled IFsrmFileManagementJob_put_Enabled IFsrmFileManagementJob_get_OperationType IFsrmFileManagementJob_put_OperationType IFsrmFileManagementJob_get_ExpirationDirectory IFsrmFileManagementJob_put_ExpirationDirectory IFsrmFileManagementJob_get_CustomAction IFsrmFileManagementJob_get_Notifications IFsrmFileManagementJob_get_Logging IFsrmFileManagementJob_put_Logging IFsrmFileManagementJob_get_ReportEnabled IFsrmFileManagementJob_put_ReportEnabled IFsrmFileManagementJob_get_Formats IFsrmFileManagementJob_put_Formats IFsrmFileManagementJob_get_MailTo IFsrmFileManagementJob_put_MailTo IFsrmFileManagementJob_get_DaysSinceFileCreated IFsrmFileManagementJob_put_DaysSinceFileCreated IFsrmFileManagementJob_get_DaysSinceFileLastAccessed IFsrmFileManagementJob_put_DaysSinceFileLastAccessed IFsrmFileManagementJob_get_DaysSinceFileLastModified IFsrmFileManagementJob_put_DaysSinceFileLastModified IFsrmFileManagementJob_get_PropertyConditions IFsrmFileManagementJob_get_FromDate IFsrmFileManagementJob_put_FromDate IFsrmFileManagementJob_get_Task IFsrmFileManagementJob_put_Task IFsrmFileManagementJob_get_Parameters IFsrmFileManagementJob_put_Parameters IFsrmFileManagementJob_get_RunningStatus IFsrmFileManagementJob_get_LastError IFsrmFileManagementJob_get_LastReportPathWithoutExtension IFsrmFileManagementJob_get_LastRun IFsrmFileManagementJob_get_FileNamePattern IFsrmFileManagementJob_put_FileNamePattern IFsrmFileManagementJob_Run IFsrmFileManagementJob_WaitForCompletion IFsrmFileManagementJob_Cancel IFsrmFileManagementJob_AddNotification IFsrmFileManagementJob_DeleteNotification IFsrmFileManagementJob_ModifyNotification IFsrmFileManagementJob_CreateNotificationAction IFsrmFileManagementJob_EnumNotificationActions IFsrmFileManagementJob_CreatePropertyCondition IFsrmFileManagementJob_CreateCustomAction
            IFsrmFileManagementJobManager_get_ActionVariables IFsrmFileManagementJobManager_get_ActionVariableDescriptions IFsrmFileManagementJobManager_EnumFileManagementJobs IFsrmFileManagementJobManager_CreateFileManagementJob IFsrmFileManagementJobManager_GetFileManagementJob
            IFsrmFileScreen_get_Path IFsrmFileScreen_get_SourceTemplateName IFsrmFileScreen_get_MatchesSourceTemplate IFsrmFileScreen_get_UserSid IFsrmFileScreen_get_UserAccount IFsrmFileScreen_ApplyTemplate
            IFsrmFileScreenBase_get_BlockedFileGroups IFsrmFileScreenBase_put_BlockedFileGroups IFsrmFileScreenBase_get_FileScreenFlags IFsrmFileScreenBase_put_FileScreenFlags IFsrmFileScreenBase_CreateAction IFsrmFileScreenBase_EnumActions
            IFsrmFileScreenException_get_Path IFsrmFileScreenException_get_AllowedFileGroups IFsrmFileScreenException_put_AllowedFileGroups
            IFsrmFileScreenManager_get_ActionVariables IFsrmFileScreenManager_get_ActionVariableDescriptions IFsrmFileScreenManager_CreateFileScreen IFsrmFileScreenManager_GetFileScreen IFsrmFileScreenManager_EnumFileScreens IFsrmFileScreenManager_CreateFileScreenException IFsrmFileScreenManager_GetFileScreenException IFsrmFileScreenManager_EnumFileScreenExceptions IFsrmFileScreenManager_CreateFileScreenCollection
            IFsrmFileScreenTemplate_get_Name IFsrmFileScreenTemplate_put_Name IFsrmFileScreenTemplate_CopyTemplate IFsrmFileScreenTemplate_CommitAndUpdateDerived
            IFsrmFileScreenTemplateImported_get_OverwriteOnCommit IFsrmFileScreenTemplateImported_put_OverwriteOnCommit
            IFsrmFileScreenTemplateManager_CreateTemplate IFsrmFileScreenTemplateManager_GetTemplate IFsrmFileScreenTemplateManager_EnumTemplates IFsrmFileScreenTemplateManager_ExportTemplates IFsrmFileScreenTemplateManager_ImportTemplates
            IFsrmPathMapper_GetSharePathsForLocalPath
            IFsrmPipelineModuleConnector_get_ModuleImplementation IFsrmPipelineModuleConnector_get_ModuleName IFsrmPipelineModuleConnector_get_HostingUserAccount IFsrmPipelineModuleConnector_get_HostingProcessPid IFsrmPipelineModuleConnector_Bind
            IFsrmProperty_get_Name IFsrmProperty_get_Value IFsrmProperty_get_Sources IFsrmProperty_get_PropertyFlags
            IFsrmPropertyBag_get_Name IFsrmPropertyBag_get_RelativePath IFsrmPropertyBag_get_VolumeName IFsrmPropertyBag_get_RelativeNamespaceRoot IFsrmPropertyBag_get_VolumeIndex IFsrmPropertyBag_get_FileId IFsrmPropertyBag_get_ParentDirectoryId IFsrmPropertyBag_get_Size IFsrmPropertyBag_get_SizeAllocated IFsrmPropertyBag_get_CreationTime IFsrmPropertyBag_get_LastAccessTime IFsrmPropertyBag_get_LastModificationTime IFsrmPropertyBag_get_Attributes IFsrmPropertyBag_get_OwnerSid IFsrmPropertyBag_get_FilePropertyNames IFsrmPropertyBag_get_Messages IFsrmPropertyBag_get_PropertyBagFlags IFsrmPropertyBag_GetFileProperty IFsrmPropertyBag_SetFileProperty IFsrmPropertyBag_AddMessage IFsrmPropertyBag_GetFileStreamInterface
            IFsrmPropertyBag2_GetFieldValue IFsrmPropertyBag2_GetUntrustedInFileProperties
            IFsrmPropertyCondition_get_Name IFsrmPropertyCondition_put_Name IFsrmPropertyCondition_get_Type IFsrmPropertyCondition_put_Type IFsrmPropertyCondition_get_Value IFsrmPropertyCondition_put_Value IFsrmPropertyCondition_Delete
            IFsrmPropertyDefinition_get_Name IFsrmPropertyDefinition_put_Name IFsrmPropertyDefinition_get_Type IFsrmPropertyDefinition_put_Type IFsrmPropertyDefinition_get_PossibleValues IFsrmPropertyDefinition_put_PossibleValues IFsrmPropertyDefinition_get_ValueDescriptions IFsrmPropertyDefinition_put_ValueDescriptions IFsrmPropertyDefinition_get_Parameters IFsrmPropertyDefinition_put_Parameters
            IFsrmPropertyDefinition2_get_PropertyDefinitionFlags IFsrmPropertyDefinition2_get_DisplayName IFsrmPropertyDefinition2_put_DisplayName IFsrmPropertyDefinition2_get_AppliesTo IFsrmPropertyDefinition2_get_ValueDefinitions
            IFsrmPropertyDefinitionValue_get_Name IFsrmPropertyDefinitionValue_get_DisplayName IFsrmPropertyDefinitionValue_get_Description IFsrmPropertyDefinitionValue_get_UniqueID
            IFsrmQuota_get_QuotaUsed IFsrmQuota_get_QuotaPeakUsage IFsrmQuota_get_QuotaPeakUsageTime IFsrmQuota_ResetPeakUsage IFsrmQuota_RefreshUsageProperties
            IFsrmQuotaManager_get_ActionVariables IFsrmQuotaManager_get_ActionVariableDescriptions IFsrmQuotaManager_CreateQuota IFsrmQuotaManager_CreateAutoApplyQuota IFsrmQuotaManager_GetQuota IFsrmQuotaManager_GetAutoApplyQuota IFsrmQuotaManager_GetRestrictiveQuota IFsrmQuotaManager_EnumQuotas IFsrmQuotaManager_EnumAutoApplyQuotas IFsrmQuotaManager_EnumEffectiveQuotas IFsrmQuotaManager_Scan IFsrmQuotaManager_CreateQuotaCollection
            IFsrmQuotaManagerEx_IsAffectedByQuota
            IFsrmQuotaTemplate_get_Name IFsrmQuotaTemplate_put_Name IFsrmQuotaTemplate_CopyTemplate IFsrmQuotaTemplate_CommitAndUpdateDerived
            IFsrmQuotaTemplateImported_get_OverwriteOnCommit IFsrmQuotaTemplateImported_put_OverwriteOnCommit
            IFsrmQuotaTemplateManager_CreateTemplate IFsrmQuotaTemplateManager_GetTemplate IFsrmQuotaTemplateManager_EnumTemplates IFsrmQuotaTemplateManager_ExportTemplates IFsrmQuotaTemplateManager_ImportTemplates
            IFsrmReport_get_Type IFsrmReport_get_Name IFsrmReport_put_Name IFsrmReport_get_Description IFsrmReport_put_Description IFsrmReport_get_LastGeneratedFileNamePrefix IFsrmReport_GetFilter IFsrmReport_SetFilter IFsrmReport_Delete
            IFsrmReportJob_get_Task IFsrmReportJob_put_Task IFsrmReportJob_get_NamespaceRoots IFsrmReportJob_put_NamespaceRoots IFsrmReportJob_get_Formats IFsrmReportJob_put_Formats IFsrmReportJob_get_MailTo IFsrmReportJob_put_MailTo IFsrmReportJob_get_RunningStatus IFsrmReportJob_get_LastRun IFsrmReportJob_get_LastError IFsrmReportJob_get_LastGeneratedInDirectory IFsrmReportJob_EnumReports IFsrmReportJob_CreateReport IFsrmReportJob_Run IFsrmReportJob_WaitForCompletion IFsrmReportJob_Cancel
            IFsrmReportManager_EnumReportJobs IFsrmReportManager_CreateReportJob IFsrmReportManager_GetReportJob IFsrmReportManager_GetOutputDirectory IFsrmReportManager_SetOutputDirectory IFsrmReportManager_IsFilterValidForReportType IFsrmReportManager_GetDefaultFilter IFsrmReportManager_SetDefaultFilter IFsrmReportManager_GetReportSizeLimit IFsrmReportManager_SetReportSizeLimit
            IFsrmReportScheduler_VerifyNamespaces IFsrmReportScheduler_CreateScheduleTask IFsrmReportScheduler_ModifyScheduleTask IFsrmReportScheduler_DeleteScheduleTask
            IFsrmSetting_get_SmtpServer IFsrmSetting_put_SmtpServer IFsrmSetting_get_MailFrom IFsrmSetting_put_MailFrom IFsrmSetting_get_AdminEmail IFsrmSetting_put_AdminEmail IFsrmSetting_get_DisableCommandLine IFsrmSetting_put_DisableCommandLine IFsrmSetting_get_EnableScreeningAudit IFsrmSetting_put_EnableScreeningAudit IFsrmSetting_EmailTest IFsrmSetting_SetActionRunLimitInterval IFsrmSetting_GetActionRunLimitInterval
            IFsrmStorageModuleDefinition_get_Capabilities IFsrmStorageModuleDefinition_put_Capabilities IFsrmStorageModuleDefinition_get_StorageType IFsrmStorageModuleDefinition_put_StorageType IFsrmStorageModuleDefinition_get_UpdatesFileContent IFsrmStorageModuleDefinition_put_UpdatesFileContent
            IFsrmStorageModuleImplementation_UseDefinitions IFsrmStorageModuleImplementation_LoadProperties IFsrmStorageModuleImplementation_SaveProperties
        """,
    },
    "tests/windows_storage_imapi_com_contracts_api.rs": {
        "imapi_com_contract_vtables_dispatch_all_methods": """
            DDiscFormat2DataEvents_Update
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            DDiscFormat2EraseEvents_Update
            DDiscFormat2RawCDEvents_Update
            DDiscFormat2TrackAtOnceEvents_Update
            DDiscMaster2Events_NotifyDeviceAdded DDiscMaster2Events_NotifyDeviceRemoved
            DFileSystemImageEvents_Update
            DFileSystemImageImportEvents_UpdateImport
            DWriteEngine2Events_Update
            IBlockRange_get_StartLba IBlockRange_get_EndLba
            IBlockRangeList_get_BlockRanges
            IBootOptions_get_BootImage IBootOptions_get_Manufacturer IBootOptions_put_Manufacturer IBootOptions_get_PlatformId IBootOptions_put_PlatformId IBootOptions_get_Emulation IBootOptions_put_Emulation IBootOptions_get_ImageSize IBootOptions_AssignBootImage
            IBurnVerification_put_BurnVerificationLevel IBurnVerification_get_BurnVerificationLevel
            IDiscFormat2_IsRecorderSupported IDiscFormat2_IsCurrentMediaSupported IDiscFormat2_get_MediaPhysicallyBlank IDiscFormat2_get_MediaHeuristicallyBlank IDiscFormat2_get_SupportedMediaTypes
            IDiscFormat2Data_put_Recorder IDiscFormat2Data_get_Recorder IDiscFormat2Data_put_BufferUnderrunFreeDisabled IDiscFormat2Data_get_BufferUnderrunFreeDisabled IDiscFormat2Data_put_PostgapAlreadyInImage IDiscFormat2Data_get_PostgapAlreadyInImage IDiscFormat2Data_get_CurrentMediaStatus IDiscFormat2Data_get_WriteProtectStatus IDiscFormat2Data_get_TotalSectorsOnMedia IDiscFormat2Data_get_FreeSectorsOnMedia IDiscFormat2Data_get_NextWritableAddress IDiscFormat2Data_get_StartAddressOfPreviousSession IDiscFormat2Data_get_LastWrittenAddressOfPreviousSession IDiscFormat2Data_put_ForceMediaToBeClosed IDiscFormat2Data_get_ForceMediaToBeClosed IDiscFormat2Data_put_DisableConsumerDvdCompatibilityMode IDiscFormat2Data_get_DisableConsumerDvdCompatibilityMode IDiscFormat2Data_get_CurrentPhysicalMediaType IDiscFormat2Data_put_ClientName IDiscFormat2Data_get_ClientName IDiscFormat2Data_get_RequestedWriteSpeed IDiscFormat2Data_get_RequestedRotationTypeIsPureCAV IDiscFormat2Data_get_CurrentWriteSpeed IDiscFormat2Data_get_CurrentRotationTypeIsPureCAV IDiscFormat2Data_get_SupportedWriteSpeeds IDiscFormat2Data_get_SupportedWriteSpeedDescriptors IDiscFormat2Data_put_ForceOverwrite IDiscFormat2Data_get_ForceOverwrite IDiscFormat2Data_get_MultisessionInterfaces IDiscFormat2Data_Write IDiscFormat2Data_CancelWrite IDiscFormat2Data_SetWriteSpeed
            IDiscFormat2DataEventArgs_get_ElapsedTime IDiscFormat2DataEventArgs_get_RemainingTime IDiscFormat2DataEventArgs_get_TotalTime IDiscFormat2DataEventArgs_get_CurrentAction
            IWriteEngine2EventArgs_get_StartLba IWriteEngine2EventArgs_get_SectorCount IWriteEngine2EventArgs_get_LastReadLba IWriteEngine2EventArgs_get_LastWrittenLba IWriteEngine2EventArgs_get_TotalSystemBuffer IWriteEngine2EventArgs_get_UsedSystemBuffer IWriteEngine2EventArgs_get_FreeSystemBuffer
            IDiscFormat2Erase_put_Recorder IDiscFormat2Erase_get_Recorder IDiscFormat2Erase_put_FullErase IDiscFormat2Erase_get_FullErase IDiscFormat2Erase_get_CurrentPhysicalMediaType IDiscFormat2Erase_put_ClientName IDiscFormat2Erase_get_ClientName IDiscFormat2Erase_EraseMedia
            IDiscFormat2RawCD_PrepareMedia IDiscFormat2RawCD_WriteMedia IDiscFormat2RawCD_WriteMedia2 IDiscFormat2RawCD_CancelWrite IDiscFormat2RawCD_ReleaseMedia IDiscFormat2RawCD_SetWriteSpeed IDiscFormat2RawCD_put_Recorder IDiscFormat2RawCD_get_Recorder IDiscFormat2RawCD_put_BufferUnderrunFreeDisabled IDiscFormat2RawCD_get_BufferUnderrunFreeDisabled IDiscFormat2RawCD_get_StartOfNextSession IDiscFormat2RawCD_get_LastPossibleStartOfLeadout IDiscFormat2RawCD_get_CurrentPhysicalMediaType IDiscFormat2RawCD_get_SupportedSectorTypes IDiscFormat2RawCD_put_RequestedSectorType IDiscFormat2RawCD_get_RequestedSectorType IDiscFormat2RawCD_put_ClientName IDiscFormat2RawCD_get_ClientName IDiscFormat2RawCD_get_RequestedWriteSpeed IDiscFormat2RawCD_get_RequestedRotationTypeIsPureCAV IDiscFormat2RawCD_get_CurrentWriteSpeed IDiscFormat2RawCD_get_CurrentRotationTypeIsPureCAV IDiscFormat2RawCD_get_SupportedWriteSpeeds IDiscFormat2RawCD_get_SupportedWriteSpeedDescriptors
            IDiscFormat2RawCDEventArgs_get_CurrentAction IDiscFormat2RawCDEventArgs_get_ElapsedTime IDiscFormat2RawCDEventArgs_get_RemainingTime
            IDiscFormat2TrackAtOnce_PrepareMedia IDiscFormat2TrackAtOnce_AddAudioTrack IDiscFormat2TrackAtOnce_CancelAddTrack IDiscFormat2TrackAtOnce_ReleaseMedia IDiscFormat2TrackAtOnce_SetWriteSpeed IDiscFormat2TrackAtOnce_put_Recorder IDiscFormat2TrackAtOnce_get_Recorder IDiscFormat2TrackAtOnce_put_BufferUnderrunFreeDisabled IDiscFormat2TrackAtOnce_get_BufferUnderrunFreeDisabled IDiscFormat2TrackAtOnce_get_NumberOfExistingTracks IDiscFormat2TrackAtOnce_get_TotalSectorsOnMedia IDiscFormat2TrackAtOnce_get_FreeSectorsOnMedia IDiscFormat2TrackAtOnce_get_UsedSectorsOnMedia IDiscFormat2TrackAtOnce_put_DoNotFinalizeMedia IDiscFormat2TrackAtOnce_get_DoNotFinalizeMedia IDiscFormat2TrackAtOnce_get_ExpectedTableOfContents IDiscFormat2TrackAtOnce_get_CurrentPhysicalMediaType IDiscFormat2TrackAtOnce_put_ClientName IDiscFormat2TrackAtOnce_get_ClientName IDiscFormat2TrackAtOnce_get_RequestedWriteSpeed IDiscFormat2TrackAtOnce_get_RequestedRotationTypeIsPureCAV IDiscFormat2TrackAtOnce_get_CurrentWriteSpeed IDiscFormat2TrackAtOnce_get_CurrentRotationTypeIsPureCAV IDiscFormat2TrackAtOnce_get_SupportedWriteSpeeds IDiscFormat2TrackAtOnce_get_SupportedWriteSpeedDescriptors
            IDiscFormat2TrackAtOnceEventArgs_get_CurrentTrackNumber IDiscFormat2TrackAtOnceEventArgs_get_CurrentAction IDiscFormat2TrackAtOnceEventArgs_get_ElapsedTime IDiscFormat2TrackAtOnceEventArgs_get_RemainingTime
            IDiscMaster_Open IDiscMaster_EnumDiscMasterFormats IDiscMaster_GetActiveDiscMasterFormat IDiscMaster_SetActiveDiscMasterFormat IDiscMaster_EnumDiscRecorders IDiscMaster_GetActiveDiscRecorder IDiscMaster_SetActiveDiscRecorder IDiscMaster_ClearFormatContent IDiscMaster_ProgressAdvise IDiscMaster_ProgressUnadvise IDiscMaster_RecordDisc IDiscMaster_Close
            IDiscMaster2_get__NewEnum IDiscMaster2_get_Item IDiscMaster2_get_Count IDiscMaster2_get_IsSupportedEnvironment
            IDiscMasterProgressEvents_QueryCancel IDiscMasterProgressEvents_NotifyPnPActivity IDiscMasterProgressEvents_NotifyAddProgress IDiscMasterProgressEvents_NotifyBlockProgress IDiscMasterProgressEvents_NotifyTrackProgress IDiscMasterProgressEvents_NotifyPreparingBurn IDiscMasterProgressEvents_NotifyClosingDisc IDiscMasterProgressEvents_NotifyBurnComplete IDiscMasterProgressEvents_NotifyEraseComplete
            IDiscRecorder_Init IDiscRecorder_GetRecorderGUID IDiscRecorder_GetRecorderType IDiscRecorder_GetDisplayNames IDiscRecorder_GetBasePnPID IDiscRecorder_GetPath IDiscRecorder_GetRecorderProperties IDiscRecorder_SetRecorderProperties IDiscRecorder_GetRecorderState IDiscRecorder_OpenExclusive IDiscRecorder_QueryMediaType IDiscRecorder_QueryMediaInfo IDiscRecorder_Eject IDiscRecorder_Erase IDiscRecorder_Close
            IDiscRecorder2_EjectMedia IDiscRecorder2_CloseTray IDiscRecorder2_AcquireExclusiveAccess IDiscRecorder2_ReleaseExclusiveAccess IDiscRecorder2_DisableMcn IDiscRecorder2_EnableMcn IDiscRecorder2_InitializeDiscRecorder IDiscRecorder2_get_ActiveDiscRecorder IDiscRecorder2_get_VendorId IDiscRecorder2_get_ProductId IDiscRecorder2_get_ProductRevision IDiscRecorder2_get_VolumeName IDiscRecorder2_get_VolumePathNames IDiscRecorder2_get_DeviceCanLoadMedia IDiscRecorder2_get_LegacyDeviceNumber IDiscRecorder2_get_SupportedFeaturePages IDiscRecorder2_get_CurrentFeaturePages IDiscRecorder2_get_SupportedProfiles IDiscRecorder2_get_CurrentProfiles IDiscRecorder2_get_SupportedModePages IDiscRecorder2_get_ExclusiveAccessOwner
            IDiscRecorder2Ex_SendCommandNoData IDiscRecorder2Ex_SendCommandSendDataToDevice IDiscRecorder2Ex_SendCommandGetDataFromDevice IDiscRecorder2Ex_ReadDvdStructure IDiscRecorder2Ex_SendDvdStructure IDiscRecorder2Ex_GetAdapterDescriptor IDiscRecorder2Ex_GetDeviceDescriptor IDiscRecorder2Ex_GetDiscInformation IDiscRecorder2Ex_GetTrackInformation IDiscRecorder2Ex_GetFeaturePage IDiscRecorder2Ex_GetModePage IDiscRecorder2Ex_SetModePage IDiscRecorder2Ex_GetSupportedFeaturePages IDiscRecorder2Ex_GetSupportedProfiles IDiscRecorder2Ex_GetSupportedModePages IDiscRecorder2Ex_GetByteAlignmentMask IDiscRecorder2Ex_GetMaximumNonPageAlignedTransferSize IDiscRecorder2Ex_GetMaximumPageAlignedTransferSize
            IEnumDiscMasterFormats_Next IEnumDiscMasterFormats_Skip IEnumDiscMasterFormats_Reset IEnumDiscMasterFormats_Clone
            IEnumDiscRecorders_Next IEnumDiscRecorders_Skip IEnumDiscRecorders_Reset IEnumDiscRecorders_Clone
            IEnumFsiItems_Next IEnumFsiItems_Skip IEnumFsiItems_Reset IEnumFsiItems_Clone
            IEnumProgressItems_Next IEnumProgressItems_Skip IEnumProgressItems_Reset IEnumProgressItems_Clone
            IFileSystemImage_get_Root IFileSystemImage_get_SessionStartBlock IFileSystemImage_put_SessionStartBlock IFileSystemImage_get_FreeMediaBlocks IFileSystemImage_put_FreeMediaBlocks IFileSystemImage_SetMaxMediaBlocksFromDevice IFileSystemImage_get_UsedBlocks IFileSystemImage_get_VolumeName IFileSystemImage_put_VolumeName IFileSystemImage_get_ImportedVolumeName IFileSystemImage_get_BootImageOptions IFileSystemImage_put_BootImageOptions IFileSystemImage_get_FileCount IFileSystemImage_get_DirectoryCount IFileSystemImage_get_WorkingDirectory IFileSystemImage_put_WorkingDirectory IFileSystemImage_get_ChangePoint IFileSystemImage_get_StrictFileSystemCompliance IFileSystemImage_put_StrictFileSystemCompliance IFileSystemImage_get_UseRestrictedCharacterSet IFileSystemImage_put_UseRestrictedCharacterSet IFileSystemImage_get_FileSystemsToCreate IFileSystemImage_put_FileSystemsToCreate IFileSystemImage_get_FileSystemsSupported IFileSystemImage_put_UDFRevision IFileSystemImage_get_UDFRevision IFileSystemImage_get_UDFRevisionsSupported IFileSystemImage_ChooseImageDefaults IFileSystemImage_ChooseImageDefaultsForMediaType IFileSystemImage_put_ISO9660InterchangeLevel IFileSystemImage_get_ISO9660InterchangeLevel IFileSystemImage_get_ISO9660InterchangeLevelsSupported IFileSystemImage_CreateResultImage IFileSystemImage_Exists IFileSystemImage_CalculateDiscIdentifier IFileSystemImage_IdentifyFileSystemsOnDisc IFileSystemImage_GetDefaultFileSystemForImport IFileSystemImage_ImportFileSystem IFileSystemImage_ImportSpecificFileSystem IFileSystemImage_RollbackToChangePoint IFileSystemImage_LockInChangePoint IFileSystemImage_CreateDirectoryItem IFileSystemImage_CreateFileItem IFileSystemImage_get_VolumeNameUDF IFileSystemImage_get_VolumeNameJoliet IFileSystemImage_get_VolumeNameISO9660 IFileSystemImage_get_StageFiles IFileSystemImage_put_StageFiles IFileSystemImage_get_MultisessionInterfaces IFileSystemImage_put_MultisessionInterfaces
            IFileSystemImage2_get_BootImageOptionsArray IFileSystemImage2_put_BootImageOptionsArray
            IFileSystemImage3_get_CreateRedundantUdfMetadataFiles IFileSystemImage3_put_CreateRedundantUdfMetadataFiles IFileSystemImage3_ProbeSpecificFileSystem
            IFileSystemImageResult_get_ImageStream IFileSystemImageResult_get_ProgressItems IFileSystemImageResult_get_TotalBlocks IFileSystemImageResult_get_BlockSize IFileSystemImageResult_get_DiscId
            IFileSystemImageResult2_get_ModifiedBlocks
            IFsiDirectoryItem_get__NewEnum IFsiDirectoryItem_get_Item IFsiDirectoryItem_get_Count IFsiDirectoryItem_get_EnumFsiItems IFsiDirectoryItem_AddDirectory IFsiDirectoryItem_AddFile IFsiDirectoryItem_AddTree IFsiDirectoryItem_Add IFsiDirectoryItem_Remove IFsiDirectoryItem_RemoveTree
            IFsiItem_get_Name IFsiItem_get_FullPath IFsiItem_get_CreationTime IFsiItem_put_CreationTime IFsiItem_get_LastAccessedTime IFsiItem_put_LastAccessedTime IFsiItem_get_LastModifiedTime IFsiItem_put_LastModifiedTime IFsiItem_get_IsHidden IFsiItem_put_IsHidden IFsiItem_FileSystemName IFsiItem_FileSystemPath
            IFsiDirectoryItem2_AddTreeWithNamedStreams
            IFsiFileItem_get_DataSize IFsiFileItem_get_DataSize32BitLow IFsiFileItem_get_DataSize32BitHigh IFsiFileItem_get_Data IFsiFileItem_put_Data
            IFsiFileItem2_get_FsiNamedStreams IFsiFileItem2_get_IsNamedStream IFsiFileItem2_AddStream IFsiFileItem2_RemoveStream IFsiFileItem2_get_IsRealTime IFsiFileItem2_put_IsRealTime
            IFsiNamedStreams_get__NewEnum IFsiNamedStreams_get_Item IFsiNamedStreams_get_Count IFsiNamedStreams_get_EnumNamedStreams
            IIsoImageManager_get_Path IIsoImageManager_get_Stream IIsoImageManager_SetPath IIsoImageManager_SetStream IIsoImageManager_Validate
            IJolietDiscMaster_GetTotalDataBlocks IJolietDiscMaster_GetUsedDataBlocks IJolietDiscMaster_GetDataBlockSize IJolietDiscMaster_AddData IJolietDiscMaster_GetJolietProperties IJolietDiscMaster_SetJolietProperties
            IMultisession_get_IsSupportedOnCurrentMediaState IMultisession_put_InUse IMultisession_get_InUse IMultisession_get_ImportRecorder
            IMultisessionRandomWrite_get_WriteUnitSize IMultisessionRandomWrite_get_LastWrittenAddress IMultisessionRandomWrite_get_TotalSectorsOnMedia
            IMultisessionSequential_get_IsFirstDataSession IMultisessionSequential_get_StartAddressOfPreviousSession IMultisessionSequential_get_LastWrittenAddressOfPreviousSession IMultisessionSequential_get_NextWritableAddress IMultisessionSequential_get_FreeSectorsOnMedia
            IMultisessionSequential2_get_WriteUnitSize
            IProgressItem_get_Description IProgressItem_get_FirstBlock IProgressItem_get_LastBlock IProgressItem_get_BlockCount
            IProgressItems_get__NewEnum IProgressItems_get_Item IProgressItems_get_Count IProgressItems_ProgressItemFromBlock IProgressItems_ProgressItemFromDescription IProgressItems_get_EnumProgressItems
            IRawCDImageCreator_CreateResultImage IRawCDImageCreator_AddTrack IRawCDImageCreator_AddSpecialPregap IRawCDImageCreator_AddSubcodeRWGenerator IRawCDImageCreator_put_ResultingImageType IRawCDImageCreator_get_ResultingImageType IRawCDImageCreator_get_StartOfLeadout IRawCDImageCreator_put_StartOfLeadoutLimit IRawCDImageCreator_get_StartOfLeadoutLimit IRawCDImageCreator_put_DisableGaplessAudio IRawCDImageCreator_get_DisableGaplessAudio IRawCDImageCreator_put_MediaCatalogNumber IRawCDImageCreator_get_MediaCatalogNumber IRawCDImageCreator_put_StartingTrackNumber IRawCDImageCreator_get_StartingTrackNumber IRawCDImageCreator_get_TrackInfo IRawCDImageCreator_get_NumberOfExistingTracks IRawCDImageCreator_get_LastUsedUserSectorInImage IRawCDImageCreator_get_ExpectedTableOfContents
            IRawCDImageTrackInfo_get_StartingLba IRawCDImageTrackInfo_get_SectorCount IRawCDImageTrackInfo_get_TrackNumber IRawCDImageTrackInfo_get_SectorType IRawCDImageTrackInfo_get_ISRC IRawCDImageTrackInfo_put_ISRC IRawCDImageTrackInfo_get_DigitalAudioCopySetting IRawCDImageTrackInfo_put_DigitalAudioCopySetting IRawCDImageTrackInfo_get_AudioHasPreemphasis IRawCDImageTrackInfo_put_AudioHasPreemphasis IRawCDImageTrackInfo_get_TrackIndexes IRawCDImageTrackInfo_AddTrackIndex IRawCDImageTrackInfo_ClearTrackIndex
            IRedbookDiscMaster_GetTotalAudioTracks IRedbookDiscMaster_GetTotalAudioBlocks IRedbookDiscMaster_GetUsedAudioBlocks IRedbookDiscMaster_GetAvailableAudioTrackBlocks IRedbookDiscMaster_GetAudioBlockSize IRedbookDiscMaster_CreateAudioTrack IRedbookDiscMaster_AddAudioTrackBlocks IRedbookDiscMaster_CloseAudioTrack
            IStreamConcatenate_Initialize IStreamConcatenate_Initialize2 IStreamConcatenate_Append IStreamConcatenate_Append2
            IStream_Seek IStream_SetSize IStream_CopyTo IStream_Commit IStream_Revert IStream_LockRegion IStream_UnlockRegion IStream_Stat IStream_Clone
            ISequentialStream_Read ISequentialStream_Write
            IStreamInterleave_Initialize
            IStreamPseudoRandomBased_put_Seed IStreamPseudoRandomBased_get_Seed IStreamPseudoRandomBased_put_ExtendedSeed IStreamPseudoRandomBased_get_ExtendedSeed
            IWriteEngine2_WriteSection IWriteEngine2_CancelWrite IWriteEngine2_put_Recorder IWriteEngine2_get_Recorder IWriteEngine2_put_UseStreamingWrite12 IWriteEngine2_get_UseStreamingWrite12 IWriteEngine2_put_StartingSectorsPerSecond IWriteEngine2_get_StartingSectorsPerSecond IWriteEngine2_put_EndingSectorsPerSecond IWriteEngine2_get_EndingSectorsPerSecond IWriteEngine2_put_BytesPerSector IWriteEngine2_get_BytesPerSector IWriteEngine2_get_WriteInProgress
            IWriteSpeedDescriptor_get_MediaType IWriteSpeedDescriptor_get_RotationTypeIsPureCAV IWriteSpeedDescriptor_get_WriteSpeed
        """,
    },
    "tests/windows_networking_bits_com_contracts_api.rs": {
        "bits_com_contract_vtables_dispatch_all_methods": """
            AsyncIBackgroundCopyCallback_Begin_JobTransferred AsyncIBackgroundCopyCallback_Finish_JobTransferred AsyncIBackgroundCopyCallback_Begin_JobError AsyncIBackgroundCopyCallback_Finish_JobError AsyncIBackgroundCopyCallback_Begin_JobModification AsyncIBackgroundCopyCallback_Finish_JobModification
            IBITSExtensionSetup_EnableBITSUploads IBITSExtensionSetup_DisableBITSUploads IBITSExtensionSetup_GetCleanupTaskName IBITSExtensionSetup_GetCleanupTask
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IBITSExtensionSetupFactory_GetObject
            IBackgroundCopyCallback_JobTransferred IBackgroundCopyCallback_JobError IBackgroundCopyCallback_JobModification
            IBackgroundCopyCallback1_OnStatus IBackgroundCopyCallback1_OnProgress IBackgroundCopyCallback1_OnProgressEx
            IBackgroundCopyCallback2_FileTransferred
            IBackgroundCopyCallback3_FileRangesTransferred
            IBackgroundCopyError_GetError IBackgroundCopyError_GetFile IBackgroundCopyError_GetErrorDescription IBackgroundCopyError_GetErrorContextDescription IBackgroundCopyError_GetProtocol
            IBackgroundCopyFile_GetRemoteName IBackgroundCopyFile_GetLocalName IBackgroundCopyFile_GetProgress
            IBackgroundCopyFile2_GetFileRanges IBackgroundCopyFile2_SetRemoteName
            IBackgroundCopyFile3_GetTemporaryName IBackgroundCopyFile3_SetValidationState IBackgroundCopyFile3_GetValidationState IBackgroundCopyFile3_IsDownloadedFromPeer
            IBackgroundCopyFile4_GetPeerDownloadStats
            IBackgroundCopyFile5_SetProperty IBackgroundCopyFile5_GetProperty
            IBackgroundCopyFile6_UpdateDownloadPosition IBackgroundCopyFile6_RequestFileRanges IBackgroundCopyFile6_GetFilledFileRanges
            IBackgroundCopyGroup_GetProp IBackgroundCopyGroup_SetProp IBackgroundCopyGroup_GetProgress IBackgroundCopyGroup_GetStatus IBackgroundCopyGroup_GetJob IBackgroundCopyGroup_SuspendGroup IBackgroundCopyGroup_ResumeGroup IBackgroundCopyGroup_CancelGroup IBackgroundCopyGroup_get_Size IBackgroundCopyGroup_get_GroupID IBackgroundCopyGroup_CreateJob IBackgroundCopyGroup_EnumJobs IBackgroundCopyGroup_SwitchToForeground IBackgroundCopyGroup_QueryNewJobInterface IBackgroundCopyGroup_SetNotificationPointer
            IBackgroundCopyJob_AddFileSet IBackgroundCopyJob_AddFile IBackgroundCopyJob_EnumFiles IBackgroundCopyJob_Suspend IBackgroundCopyJob_Resume IBackgroundCopyJob_Cancel IBackgroundCopyJob_Complete IBackgroundCopyJob_GetId IBackgroundCopyJob_GetType IBackgroundCopyJob_GetProgress IBackgroundCopyJob_GetTimes IBackgroundCopyJob_GetState IBackgroundCopyJob_GetError IBackgroundCopyJob_GetOwner IBackgroundCopyJob_SetDisplayName IBackgroundCopyJob_GetDisplayName IBackgroundCopyJob_SetDescription IBackgroundCopyJob_GetDescription IBackgroundCopyJob_SetPriority IBackgroundCopyJob_GetPriority IBackgroundCopyJob_SetNotifyFlags IBackgroundCopyJob_GetNotifyFlags IBackgroundCopyJob_SetNotifyInterface IBackgroundCopyJob_GetNotifyInterface IBackgroundCopyJob_SetMinimumRetryDelay IBackgroundCopyJob_GetMinimumRetryDelay IBackgroundCopyJob_SetNoProgressTimeout IBackgroundCopyJob_GetNoProgressTimeout IBackgroundCopyJob_GetErrorCount IBackgroundCopyJob_SetProxySettings IBackgroundCopyJob_GetProxySettings IBackgroundCopyJob_TakeOwnership
            IBackgroundCopyJob1_CancelJob IBackgroundCopyJob1_GetProgress IBackgroundCopyJob1_GetStatus IBackgroundCopyJob1_AddFiles IBackgroundCopyJob1_GetFile IBackgroundCopyJob1_GetFileCount IBackgroundCopyJob1_SwitchToForeground IBackgroundCopyJob1_get_JobID
            IBackgroundCopyJob2_SetNotifyCmdLine IBackgroundCopyJob2_GetNotifyCmdLine IBackgroundCopyJob2_GetReplyProgress IBackgroundCopyJob2_GetReplyData IBackgroundCopyJob2_SetReplyFileName IBackgroundCopyJob2_GetReplyFileName IBackgroundCopyJob2_SetCredentials IBackgroundCopyJob2_RemoveCredentials
            IBackgroundCopyJob3_ReplaceRemotePrefix IBackgroundCopyJob3_AddFileWithRanges IBackgroundCopyJob3_SetFileACLFlags IBackgroundCopyJob3_GetFileACLFlags
            IBackgroundCopyJob4_SetPeerCachingFlags IBackgroundCopyJob4_GetPeerCachingFlags IBackgroundCopyJob4_GetOwnerIntegrityLevel IBackgroundCopyJob4_GetOwnerElevationState IBackgroundCopyJob4_SetMaximumDownloadTime IBackgroundCopyJob4_GetMaximumDownloadTime
            IBackgroundCopyJob5_SetProperty IBackgroundCopyJob5_GetProperty
            IBackgroundCopyJobHttpOptions_SetClientCertificateByID IBackgroundCopyJobHttpOptions_SetClientCertificateByName IBackgroundCopyJobHttpOptions_RemoveClientCertificate IBackgroundCopyJobHttpOptions_GetClientCertificate IBackgroundCopyJobHttpOptions_SetCustomHeaders IBackgroundCopyJobHttpOptions_GetCustomHeaders IBackgroundCopyJobHttpOptions_SetSecurityFlags IBackgroundCopyJobHttpOptions_GetSecurityFlags
            IBackgroundCopyJobHttpOptions2_SetHttpMethod IBackgroundCopyJobHttpOptions2_GetHttpMethod
            IBackgroundCopyJobHttpOptions3_SetServerCertificateValidationInterface IBackgroundCopyJobHttpOptions3_MakeCustomHeadersWriteOnly
            IBackgroundCopyManager_CreateJob IBackgroundCopyManager_GetJob IBackgroundCopyManager_EnumJobs IBackgroundCopyManager_GetErrorDescription
            IBackgroundCopyQMgr_CreateGroup IBackgroundCopyQMgr_GetGroup IBackgroundCopyQMgr_EnumGroups
            IBackgroundCopyServerCertificateValidationCallback_ValidateServerCertificate
            IBitsPeer_GetPeerName IBitsPeer_IsAuthenticated IBitsPeer_IsAvailable
            IBitsPeerCacheAdministration_GetMaximumCacheSize IBitsPeerCacheAdministration_SetMaximumCacheSize IBitsPeerCacheAdministration_GetMaximumContentAge IBitsPeerCacheAdministration_SetMaximumContentAge IBitsPeerCacheAdministration_GetConfigurationFlags IBitsPeerCacheAdministration_SetConfigurationFlags IBitsPeerCacheAdministration_EnumRecords IBitsPeerCacheAdministration_GetRecord IBitsPeerCacheAdministration_ClearRecords IBitsPeerCacheAdministration_DeleteRecord IBitsPeerCacheAdministration_DeleteUrl IBitsPeerCacheAdministration_EnumPeers IBitsPeerCacheAdministration_ClearPeers IBitsPeerCacheAdministration_DiscoverPeers
            IBitsPeerCacheRecord_GetId IBitsPeerCacheRecord_GetOriginUrl IBitsPeerCacheRecord_GetFileSize IBitsPeerCacheRecord_GetFileModificationTime IBitsPeerCacheRecord_GetLastAccessTime IBitsPeerCacheRecord_IsFileValidated IBitsPeerCacheRecord_GetFileRanges
            IBitsTokenOptions_SetHelperTokenFlags IBitsTokenOptions_GetHelperTokenFlags IBitsTokenOptions_SetHelperToken IBitsTokenOptions_ClearHelperToken IBitsTokenOptions_GetHelperTokenSid
            IEnumBackgroundCopyFiles_Next IEnumBackgroundCopyFiles_Skip IEnumBackgroundCopyFiles_Reset IEnumBackgroundCopyFiles_Clone IEnumBackgroundCopyFiles_GetCount
            IEnumBackgroundCopyGroups_Next IEnumBackgroundCopyGroups_Skip IEnumBackgroundCopyGroups_Reset IEnumBackgroundCopyGroups_Clone IEnumBackgroundCopyGroups_GetCount
            IEnumBackgroundCopyJobs_Next IEnumBackgroundCopyJobs_Skip IEnumBackgroundCopyJobs_Reset IEnumBackgroundCopyJobs_Clone IEnumBackgroundCopyJobs_GetCount
            IEnumBackgroundCopyJobs1_Next IEnumBackgroundCopyJobs1_Skip IEnumBackgroundCopyJobs1_Reset IEnumBackgroundCopyJobs1_Clone IEnumBackgroundCopyJobs1_GetCount
            IEnumBitsPeerCacheRecords_Next IEnumBitsPeerCacheRecords_Skip IEnumBitsPeerCacheRecords_Reset IEnumBitsPeerCacheRecords_Clone IEnumBitsPeerCacheRecords_GetCount
            IEnumBitsPeers_Next IEnumBitsPeers_Skip IEnumBitsPeers_Reset IEnumBitsPeers_Clone IEnumBitsPeers_GetCount
        """,
    },
    "tests/windows_system_desktop_sharing_com_contracts_api.rs": {
        "desktop_sharing_com_contract_vtables_dispatch_all_methods": """
            IRDPSRAPIApplication_get_Windows IRDPSRAPIApplication_get_Id IRDPSRAPIApplication_get_Shared IRDPSRAPIApplication_put_Shared IRDPSRAPIApplication_get_Name IRDPSRAPIApplication_get_Flags
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IRDPSRAPIApplicationFilter_get_Applications IRDPSRAPIApplicationFilter_get_Windows IRDPSRAPIApplicationFilter_get_Enabled IRDPSRAPIApplicationFilter_put_Enabled
            IRDPSRAPIApplicationList_get__NewEnum IRDPSRAPIApplicationList_get_Item
            IRDPSRAPIAttendee_get_Id IRDPSRAPIAttendee_get_RemoteName IRDPSRAPIAttendee_get_ControlLevel IRDPSRAPIAttendee_put_ControlLevel IRDPSRAPIAttendee_get_Invitation IRDPSRAPIAttendee_TerminateConnection IRDPSRAPIAttendee_get_Flags IRDPSRAPIAttendee_get_ConnectivityInfo
            IRDPSRAPIAttendeeDisconnectInfo_get_Attendee IRDPSRAPIAttendeeDisconnectInfo_get_Reason IRDPSRAPIAttendeeDisconnectInfo_get_Code
            IRDPSRAPIAttendeeManager_get__NewEnum IRDPSRAPIAttendeeManager_get_Item
            IRDPSRAPIAudioStream_Initialize IRDPSRAPIAudioStream_Start IRDPSRAPIAudioStream_Stop IRDPSRAPIAudioStream_GetBuffer IRDPSRAPIAudioStream_FreeBuffer
            IRDPSRAPIClipboardUseEvents_OnPasteFromClipboard
            IRDPSRAPIDebug_put_CLXCmdLine IRDPSRAPIDebug_get_CLXCmdLine
            IRDPSRAPIFrameBuffer_get_Width IRDPSRAPIFrameBuffer_get_Height IRDPSRAPIFrameBuffer_get_Bpp IRDPSRAPIFrameBuffer_GetFrameBufferBits
            IRDPSRAPIInvitation_get_ConnectionString IRDPSRAPIInvitation_get_GroupName IRDPSRAPIInvitation_get_Password IRDPSRAPIInvitation_get_AttendeeLimit IRDPSRAPIInvitation_put_AttendeeLimit IRDPSRAPIInvitation_get_Revoked IRDPSRAPIInvitation_put_Revoked
            IRDPSRAPIInvitationManager_get__NewEnum IRDPSRAPIInvitationManager_get_Item IRDPSRAPIInvitationManager_get_Count IRDPSRAPIInvitationManager_CreateInvitation
            IRDPSRAPIPerfCounterLogger_LogValue
            IRDPSRAPIPerfCounterLoggingManager_CreateLogger
            IRDPSRAPISessionProperties_get_Property IRDPSRAPISessionProperties_put_Property
            IRDPSRAPISharingSession_Open IRDPSRAPISharingSession_Close IRDPSRAPISharingSession_put_ColorDepth IRDPSRAPISharingSession_get_ColorDepth IRDPSRAPISharingSession_get_Properties IRDPSRAPISharingSession_get_Attendees IRDPSRAPISharingSession_get_Invitations IRDPSRAPISharingSession_get_ApplicationFilter IRDPSRAPISharingSession_get_VirtualChannelManager IRDPSRAPISharingSession_Pause IRDPSRAPISharingSession_Resume IRDPSRAPISharingSession_ConnectToClient IRDPSRAPISharingSession_SetDesktopSharedRect IRDPSRAPISharingSession_GetDesktopSharedRect
            IRDPSRAPISharingSession2_ConnectUsingTransportStream IRDPSRAPISharingSession2_get_FrameBuffer IRDPSRAPISharingSession2_SendControlLevelChangeResponse
            IRDPSRAPITcpConnectionInfo_get_Protocol IRDPSRAPITcpConnectionInfo_get_LocalPort IRDPSRAPITcpConnectionInfo_get_LocalIP IRDPSRAPITcpConnectionInfo_get_PeerPort IRDPSRAPITcpConnectionInfo_get_PeerIP
            IRDPSRAPITransportStream_AllocBuffer IRDPSRAPITransportStream_FreeBuffer IRDPSRAPITransportStream_WriteBuffer IRDPSRAPITransportStream_ReadBuffer IRDPSRAPITransportStream_Open IRDPSRAPITransportStream_Close
            IRDPSRAPITransportStreamBuffer_get_Storage IRDPSRAPITransportStreamBuffer_get_StorageSize IRDPSRAPITransportStreamBuffer_get_PayloadSize IRDPSRAPITransportStreamBuffer_put_PayloadSize IRDPSRAPITransportStreamBuffer_get_PayloadOffset IRDPSRAPITransportStreamBuffer_put_PayloadOffset IRDPSRAPITransportStreamBuffer_get_Flags IRDPSRAPITransportStreamBuffer_put_Flags IRDPSRAPITransportStreamBuffer_get_Context IRDPSRAPITransportStreamBuffer_put_Context
            IRDPSRAPITransportStreamEvents_OnWriteCompleted IRDPSRAPITransportStreamEvents_OnReadCompleted IRDPSRAPITransportStreamEvents_OnStreamClosed
            IRDPSRAPIViewer_Connect IRDPSRAPIViewer_Disconnect IRDPSRAPIViewer_get_Attendees IRDPSRAPIViewer_get_Invitations IRDPSRAPIViewer_get_ApplicationFilter IRDPSRAPIViewer_get_VirtualChannelManager IRDPSRAPIViewer_put_SmartSizing IRDPSRAPIViewer_get_SmartSizing IRDPSRAPIViewer_RequestControl IRDPSRAPIViewer_put_DisconnectedText IRDPSRAPIViewer_get_DisconnectedText IRDPSRAPIViewer_RequestColorDepthChange IRDPSRAPIViewer_get_Properties IRDPSRAPIViewer_StartReverseConnectListener
            IRDPSRAPIVirtualChannel_SendData IRDPSRAPIVirtualChannel_SetAccess IRDPSRAPIVirtualChannel_get_Name IRDPSRAPIVirtualChannel_get_Flags IRDPSRAPIVirtualChannel_get_Priority
            IRDPSRAPIVirtualChannelManager_get__NewEnum IRDPSRAPIVirtualChannelManager_get_Item IRDPSRAPIVirtualChannelManager_CreateVirtualChannel
            IRDPSRAPIWindow_get_Id IRDPSRAPIWindow_get_Application IRDPSRAPIWindow_get_Shared IRDPSRAPIWindow_put_Shared IRDPSRAPIWindow_get_Name IRDPSRAPIWindow_Show IRDPSRAPIWindow_get_Flags
            IRDPSRAPIWindowList_get__NewEnum IRDPSRAPIWindowList_get_Item
            IRDPViewerInputSink_SendMouseButtonEvent IRDPViewerInputSink_SendMouseMoveEvent IRDPViewerInputSink_SendMouseWheelEvent IRDPViewerInputSink_SendKeyboardEvent IRDPViewerInputSink_SendSyncEvent IRDPViewerInputSink_BeginTouchFrame IRDPViewerInputSink_AddTouchInput IRDPViewerInputSink_EndTouchFrame
        """,
    },
    "tests/windows_system_com_events_com_contracts_api.rs": {
        "com_events_com_contract_vtables_dispatch_all_methods": """
            IEnumEventObject_Clone IEnumEventObject_Next IEnumEventObject_Reset IEnumEventObject_Skip
            IEventClass_get_EventClassID IEventClass_put_EventClassID IEventClass_get_EventClassName IEventClass_put_EventClassName IEventClass_get_OwnerSID IEventClass_put_OwnerSID IEventClass_get_FiringInterfaceID IEventClass_put_FiringInterfaceID IEventClass_get_Description IEventClass_put_Description IEventClass_get_CustomConfigCLSID IEventClass_put_CustomConfigCLSID IEventClass_get_TypeLib IEventClass_put_TypeLib
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IEventClass2_get_PublisherID IEventClass2_put_PublisherID IEventClass2_get_MultiInterfacePublisherFilterCLSID IEventClass2_put_MultiInterfacePublisherFilterCLSID IEventClass2_get_AllowInprocActivation IEventClass2_put_AllowInprocActivation IEventClass2_get_FireInParallel IEventClass2_put_FireInParallel
            IEventControl_SetPublisherFilter IEventControl_get_AllowInprocActivation IEventControl_put_AllowInprocActivation IEventControl_GetSubscriptions IEventControl_SetDefaultQuery
            IEventObjectChange_ChangedSubscription IEventObjectChange_ChangedEventClass IEventObjectChange_ChangedPublisher
            IEventObjectChange2_ChangedSubscription IEventObjectChange2_ChangedEventClass
            IEventObjectCollection_get__NewEnum IEventObjectCollection_get_Item IEventObjectCollection_get_NewEnum IEventObjectCollection_get_Count IEventObjectCollection_Add IEventObjectCollection_Remove
            IEventProperty_get_Name IEventProperty_put_Name IEventProperty_get_Value IEventProperty_put_Value
            IEventPublisher_get_PublisherID IEventPublisher_put_PublisherID IEventPublisher_get_PublisherName IEventPublisher_put_PublisherName IEventPublisher_get_PublisherType IEventPublisher_put_PublisherType IEventPublisher_get_OwnerSID IEventPublisher_put_OwnerSID IEventPublisher_get_Description IEventPublisher_put_Description IEventPublisher_GetDefaultProperty IEventPublisher_PutDefaultProperty IEventPublisher_RemoveDefaultProperty IEventPublisher_GetDefaultPropertyCollection
            IEventSubscription_get_SubscriptionID IEventSubscription_put_SubscriptionID IEventSubscription_get_SubscriptionName IEventSubscription_put_SubscriptionName IEventSubscription_get_PublisherID IEventSubscription_put_PublisherID IEventSubscription_get_EventClassID IEventSubscription_put_EventClassID IEventSubscription_get_MethodName IEventSubscription_put_MethodName IEventSubscription_get_SubscriberCLSID IEventSubscription_put_SubscriberCLSID IEventSubscription_get_SubscriberInterface IEventSubscription_put_SubscriberInterface IEventSubscription_get_PerUser IEventSubscription_put_PerUser IEventSubscription_get_OwnerSID IEventSubscription_put_OwnerSID IEventSubscription_get_Enabled IEventSubscription_put_Enabled IEventSubscription_get_Description IEventSubscription_put_Description IEventSubscription_get_MachineName IEventSubscription_put_MachineName IEventSubscription_GetPublisherProperty IEventSubscription_PutPublisherProperty IEventSubscription_RemovePublisherProperty IEventSubscription_GetPublisherPropertyCollection IEventSubscription_GetSubscriberProperty IEventSubscription_PutSubscriberProperty IEventSubscription_RemoveSubscriberProperty IEventSubscription_GetSubscriberPropertyCollection IEventSubscription_get_InterfaceID IEventSubscription_put_InterfaceID
            IEventSystem_Query IEventSystem_Store IEventSystem_Remove IEventSystem_get_EventObjectChangeEventClassID IEventSystem_QueryS IEventSystem_RemoveS
            IFiringControl_FireSubscription
            IMultiInterfaceEventControl_SetMultiInterfacePublisherFilter IMultiInterfaceEventControl_GetSubscriptions IMultiInterfaceEventControl_SetDefaultQuery IMultiInterfaceEventControl_get_AllowInprocActivation IMultiInterfaceEventControl_put_AllowInprocActivation IMultiInterfaceEventControl_get_FireInParallel IMultiInterfaceEventControl_put_FireInParallel
            IMultiInterfacePublisherFilter_Initialize IMultiInterfacePublisherFilter_PrepareToFire
            IPublisherFilter_Initialize IPublisherFilter_PrepareToFire
        """,
    },
    "tests/windows_devices_image_acquisition_com_contracts_api.rs": {
        "image_acquisition_com_contract_vtables_dispatch_all_methods": """
            Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_CAPS.Next Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_CAPS.Skip Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_CAPS.Reset Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_CAPS.Clone Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_CAPS.GetCount
            Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_INFO.Next Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_INFO.Skip Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_INFO.Reset Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_INFO.Clone Windows.Win32.Devices.ImageAcquisition.IEnumWIA_DEV_INFO.GetCount
            Windows.Win32.Devices.ImageAcquisition.IEnumWIA_FORMAT_INFO.Next Windows.Win32.Devices.ImageAcquisition.IEnumWIA_FORMAT_INFO.Skip Windows.Win32.Devices.ImageAcquisition.IEnumWIA_FORMAT_INFO.Reset Windows.Win32.Devices.ImageAcquisition.IEnumWIA_FORMAT_INFO.Clone Windows.Win32.Devices.ImageAcquisition.IEnumWIA_FORMAT_INFO.GetCount
            IEnumWiaItem_Next IEnumWiaItem_Skip IEnumWiaItem_Reset IEnumWiaItem_Clone IEnumWiaItem_GetCount
            IEnumWiaItem2_Next IEnumWiaItem2_Skip IEnumWiaItem2_Reset IEnumWiaItem2_Clone IEnumWiaItem2_GetCount
            IWiaAppErrorHandler_GetWindow IWiaAppErrorHandler_ReportStatus
            IWiaDataCallback_BandedDataCallback
            IWiaDataTransfer_idtGetData IWiaDataTransfer_idtGetBandedData IWiaDataTransfer_idtQueryGetData IWiaDataTransfer_idtEnumWIA_FORMAT_INFO IWiaDataTransfer_idtGetExtendedTransferInfo
            IWiaDevMgr_EnumDeviceInfo IWiaDevMgr_CreateDevice IWiaDevMgr_SelectDeviceDlg IWiaDevMgr_SelectDeviceDlgID IWiaDevMgr_GetImageDlg IWiaDevMgr_RegisterEventCallbackProgram IWiaDevMgr_RegisterEventCallbackInterface IWiaDevMgr_RegisterEventCallbackCLSID IWiaDevMgr_AddDeviceDlg
            IWiaDevMgr2_EnumDeviceInfo IWiaDevMgr2_CreateDevice IWiaDevMgr2_SelectDeviceDlg IWiaDevMgr2_SelectDeviceDlgID IWiaDevMgr2_RegisterEventCallbackInterface IWiaDevMgr2_RegisterEventCallbackProgram IWiaDevMgr2_RegisterEventCallbackCLSID IWiaDevMgr2_GetImageDlg
            IWiaDrvItem_GetItemFlags IWiaDrvItem_GetDeviceSpecContext IWiaDrvItem_GetFullItemName IWiaDrvItem_GetItemName IWiaDrvItem_AddItemToFolder IWiaDrvItem_UnlinkItemTree IWiaDrvItem_RemoveItemFromFolder IWiaDrvItem_FindItemByName IWiaDrvItem_FindChildItemByName IWiaDrvItem_GetParentItem IWiaDrvItem_GetFirstChildItem IWiaDrvItem_GetNextSiblingItem IWiaDrvItem_DumpItemData
            IWiaErrorHandler_ReportStatus IWiaErrorHandler_GetStatusDescription
            IWiaEventCallback_ImageEventCallback
            IWiaImageFilter_InitializeFilter IWiaImageFilter_SetNewCallback IWiaImageFilter_FilterPreviewImage IWiaImageFilter_ApplyProperties
            IWiaItem_GetItemType IWiaItem_AnalyzeItem IWiaItem_EnumChildItems IWiaItem_DeleteItem IWiaItem_CreateChildItem IWiaItem_EnumRegisterEventInfo IWiaItem_FindItemByName IWiaItem_DeviceDlg IWiaItem_DeviceCommand IWiaItem_GetRootItem IWiaItem_EnumDeviceCapabilities IWiaItem_DumpItemData IWiaItem_DumpDrvItemData IWiaItem_DumpTreeItemData IWiaItem_Diagnostic
            IWiaItem2_CreateChildItem IWiaItem2_DeleteItem IWiaItem2_EnumChildItems IWiaItem2_FindItemByName IWiaItem2_GetItemCategory IWiaItem2_GetItemType IWiaItem2_DeviceDlg IWiaItem2_DeviceCommand IWiaItem2_EnumDeviceCapabilities IWiaItem2_CheckExtension IWiaItem2_GetExtension IWiaItem2_GetParentItem IWiaItem2_GetRootItem IWiaItem2_GetPreviewComponent IWiaItem2_EnumRegisterEventInfo IWiaItem2_Diagnostic
            IWiaItemExtras_GetExtendedErrorInfo IWiaItemExtras_Escape IWiaItemExtras_CancelPendingIO
            IWiaLog_InitializeLog IWiaLog_hResult IWiaLog_Log
            IWiaLogEx_InitializeLogEx IWiaLogEx_hResult IWiaLogEx_Log IWiaLogEx_hResultEx IWiaLogEx_LogEx
            IWiaMiniDrv_drvInitializeWia IWiaMiniDrv_drvAcquireItemData IWiaMiniDrv_drvInitItemProperties IWiaMiniDrv_drvValidateItemProperties IWiaMiniDrv_drvWriteItemProperties IWiaMiniDrv_drvReadItemProperties IWiaMiniDrv_drvLockWiaDevice IWiaMiniDrv_drvUnLockWiaDevice IWiaMiniDrv_drvAnalyzeItem IWiaMiniDrv_drvGetDeviceErrorStr IWiaMiniDrv_drvDeviceCommand IWiaMiniDrv_drvGetCapabilities IWiaMiniDrv_drvDeleteItem IWiaMiniDrv_drvFreeDrvItemContext IWiaMiniDrv_drvGetWiaFormatInfo IWiaMiniDrv_drvNotifyPnpEvent IWiaMiniDrv_drvUnInitializeWia
            IWiaMiniDrvCallBack_MiniDrvCallback
            IWiaMiniDrvTransferCallback_GetNextStream IWiaMiniDrvTransferCallback_SendMessage
            IWiaNotifyDevMgr_NewDeviceArrival
            IWiaPreview_GetNewPreview IWiaPreview_UpdatePreview IWiaPreview_DetectRegions IWiaPreview_Clear
            IWiaPropertyStorage_ReadMultiple IWiaPropertyStorage_WriteMultiple IWiaPropertyStorage_DeleteMultiple IWiaPropertyStorage_ReadPropertyNames IWiaPropertyStorage_WritePropertyNames IWiaPropertyStorage_DeletePropertyNames IWiaPropertyStorage_Commit IWiaPropertyStorage_Revert IWiaPropertyStorage_Enum IWiaPropertyStorage_SetTimes IWiaPropertyStorage_SetClass IWiaPropertyStorage_Stat IWiaPropertyStorage_GetPropertyAttributes IWiaPropertyStorage_GetCount IWiaPropertyStorage_GetPropertyStream IWiaPropertyStorage_SetPropertyStream
            IWiaSegmentationFilter_DetectRegions
            IWiaTransfer_Download IWiaTransfer_Upload IWiaTransfer_Cancel IWiaTransfer_EnumWIA_FORMAT_INFO
            IWiaTransferCallback_TransferCallback IWiaTransferCallback_GetNextStream
            IWiaUIExtension_DeviceDialog IWiaUIExtension_GetDeviceIcon IWiaUIExtension_GetDeviceBitmapLogo
            IWiaUIExtension2_DeviceDialog IWiaUIExtension2_GetDeviceIcon
            IWiaVideo_get_PreviewVisible IWiaVideo_put_PreviewVisible IWiaVideo_get_ImagesDirectory IWiaVideo_put_ImagesDirectory IWiaVideo_CreateVideoByWiaDevID IWiaVideo_CreateVideoByDevNum IWiaVideo_CreateVideoByName IWiaVideo_DestroyVideo IWiaVideo_Play IWiaVideo_Pause IWiaVideo_TakePicture IWiaVideo_ResizeVideo IWiaVideo_GetCurrentState
        """,
    },
    "tests/windows_media_device_manager_com_contracts_api.rs": {
        "media_device_manager_com_contract_vtables_dispatch_all_methods": """
            IComponentAuthenticate_SACAuth IComponentAuthenticate_SACGetProtocols
            IMDSPDevice_GetName IMDSPDevice_GetManufacturer IMDSPDevice_GetVersion IMDSPDevice_GetType IMDSPDevice_GetSerialNumber IMDSPDevice_GetPowerSource IMDSPDevice_GetStatus IMDSPDevice_GetDeviceIcon IMDSPDevice_EnumStorage IMDSPDevice_GetFormatSupport IMDSPDevice_SendOpaqueCommand
            IMDSPDevice2_GetStorage IMDSPDevice2_GetFormatSupport2 IMDSPDevice2_GetSpecifyPropertyPages IMDSPDevice2_GetCanonicalName
            IMDSPDevice3_GetProperty IMDSPDevice3_SetProperty IMDSPDevice3_GetFormatCapability IMDSPDevice3_DeviceIoControl IMDSPDevice3_FindStorage
            IMDSPDeviceControl_GetDCStatus IMDSPDeviceControl_GetCapabilities IMDSPDeviceControl_Play IMDSPDeviceControl_Record IMDSPDeviceControl_Pause IMDSPDeviceControl_Resume IMDSPDeviceControl_Stop IMDSPDeviceControl_Seek
            IMDSPDirectTransfer_TransferToDevice
            IMDSPEnumDevice_Next IMDSPEnumDevice_Skip IMDSPEnumDevice_Reset IMDSPEnumDevice_Clone
            IMDSPEnumStorage_Next IMDSPEnumStorage_Skip IMDSPEnumStorage_Reset IMDSPEnumStorage_Clone
            IMDSPObject_Open IMDSPObject_Read IMDSPObject_Write IMDSPObject_Delete IMDSPObject_Seek IMDSPObject_Rename IMDSPObject_Move IMDSPObject_Close
            IMDSPObject2_ReadOnClearChannel IMDSPObject2_WriteOnClearChannel
            IMDSPObjectInfo_GetPlayLength IMDSPObjectInfo_SetPlayLength IMDSPObjectInfo_GetPlayOffset IMDSPObjectInfo_SetPlayOffset IMDSPObjectInfo_GetTotalLength IMDSPObjectInfo_GetLastPlayPosition IMDSPObjectInfo_GetLongestPlayPosition
            IMDSPRevoked_GetRevocationURL
            IMDSPStorage_SetAttributes IMDSPStorage_GetStorageGlobals IMDSPStorage_GetAttributes IMDSPStorage_GetName IMDSPStorage_GetDate IMDSPStorage_GetSize IMDSPStorage_GetRights IMDSPStorage_CreateStorage IMDSPStorage_EnumStorage IMDSPStorage_SendOpaqueCommand
            IMDSPStorage2_GetStorage IMDSPStorage2_CreateStorage2 IMDSPStorage2_SetAttributes2 IMDSPStorage2_GetAttributes2
            IMDSPStorage3_GetMetadata IMDSPStorage3_SetMetadata
            IMDSPStorage4_SetReferences IMDSPStorage4_GetReferences IMDSPStorage4_CreateStorageWithMetadata IMDSPStorage4_GetSpecifiedMetadata IMDSPStorage4_FindStorage IMDSPStorage4_GetParent
            IMDSPStorageGlobals_GetCapabilities IMDSPStorageGlobals_GetSerialNumber IMDSPStorageGlobals_GetTotalSize IMDSPStorageGlobals_GetTotalFree IMDSPStorageGlobals_GetTotalBad IMDSPStorageGlobals_GetStatus IMDSPStorageGlobals_Initialize IMDSPStorageGlobals_GetDevice IMDSPStorageGlobals_GetRootStorage
            IMDServiceProvider_GetDeviceCount IMDServiceProvider_EnumDevices
            IMDServiceProvider2_CreateDevice
            IMDServiceProvider3_SetDeviceEnumPreference
            ISCPSecureAuthenticate_GetSecureQuery
            ISCPSecureAuthenticate2_GetSCPSession
            ISCPSecureExchange_TransferContainerData ISCPSecureExchange_ObjectData ISCPSecureExchange_TransferComplete
            ISCPSecureExchange2_TransferContainerData2
            ISCPSecureExchange3_TransferContainerDataOnClearChannel ISCPSecureExchange3_GetObjectDataOnClearChannel ISCPSecureExchange3_TransferCompleteForDevice
            ISCPSecureQuery_GetDataDemands ISCPSecureQuery_ExamineData ISCPSecureQuery_MakeDecision ISCPSecureQuery_GetRights
            ISCPSecureQuery2_MakeDecision2
            ISCPSecureQuery3_GetRightsOnClearChannel ISCPSecureQuery3_MakeDecisionOnClearChannel
            ISCPSession_BeginSession ISCPSession_EndSession ISCPSession_GetSecureQuery
            IWMDMDevice_GetName IWMDMDevice_GetManufacturer IWMDMDevice_GetVersion IWMDMDevice_GetType IWMDMDevice_GetSerialNumber IWMDMDevice_GetPowerSource IWMDMDevice_GetStatus IWMDMDevice_GetDeviceIcon IWMDMDevice_EnumStorage IWMDMDevice_GetFormatSupport IWMDMDevice_SendOpaqueCommand
            IWMDMDevice2_GetStorage IWMDMDevice2_GetFormatSupport2 IWMDMDevice2_GetSpecifyPropertyPages IWMDMDevice2_GetCanonicalName
            IWMDMDevice3_GetProperty IWMDMDevice3_SetProperty IWMDMDevice3_GetFormatCapability IWMDMDevice3_DeviceIoControl IWMDMDevice3_FindStorage
            IWMDMDeviceControl_GetStatus IWMDMDeviceControl_GetCapabilities IWMDMDeviceControl_Play IWMDMDeviceControl_Record IWMDMDeviceControl_Pause IWMDMDeviceControl_Resume IWMDMDeviceControl_Stop IWMDMDeviceControl_Seek
            IWMDMDeviceSession_BeginSession IWMDMDeviceSession_EndSession
            IWMDMEnumDevice_Next IWMDMEnumDevice_Skip IWMDMEnumDevice_Reset IWMDMEnumDevice_Clone
            IWMDMEnumStorage_Next IWMDMEnumStorage_Skip IWMDMEnumStorage_Reset IWMDMEnumStorage_Clone
            IWMDMLogger_IsEnabled IWMDMLogger_Enable IWMDMLogger_GetLogFileName IWMDMLogger_SetLogFileName IWMDMLogger_LogString IWMDMLogger_LogDword IWMDMLogger_Reset IWMDMLogger_GetSizeParams IWMDMLogger_SetSizeParams
            IWMDMMetaData_AddItem IWMDMMetaData_QueryByName IWMDMMetaData_QueryByIndex IWMDMMetaData_GetItemCount
            IWMDMNotification_WMDMMessage
            IWMDMObjectInfo_GetPlayLength IWMDMObjectInfo_SetPlayLength IWMDMObjectInfo_GetPlayOffset IWMDMObjectInfo_SetPlayOffset IWMDMObjectInfo_GetTotalLength IWMDMObjectInfo_GetLastPlayPosition IWMDMObjectInfo_GetLongestPlayPosition
            IWMDMOperation_BeginRead IWMDMOperation_BeginWrite IWMDMOperation_GetObjectName IWMDMOperation_SetObjectName IWMDMOperation_GetObjectAttributes IWMDMOperation_SetObjectAttributes IWMDMOperation_GetObjectTotalSize IWMDMOperation_SetObjectTotalSize IWMDMOperation_TransferObjectData IWMDMOperation_End
            IWMDMOperation2_SetObjectAttributes2 IWMDMOperation2_GetObjectAttributes2
            IWMDMOperation3_TransferObjectDataOnClearChannel
            IWMDMProgress_Begin IWMDMProgress_Progress IWMDMProgress_End
            IWMDMProgress2_End2
            IWMDMProgress3_Begin3 IWMDMProgress3_Progress3 IWMDMProgress3_End3
            IWMDMRevoked_GetRevocationURL
            IWMDMStorage_SetAttributes IWMDMStorage_GetStorageGlobals IWMDMStorage_GetAttributes IWMDMStorage_GetName IWMDMStorage_GetDate IWMDMStorage_GetSize IWMDMStorage_GetRights IWMDMStorage_EnumStorage IWMDMStorage_SendOpaqueCommand
            IWMDMStorage2_GetStorage IWMDMStorage2_SetAttributes2 IWMDMStorage2_GetAttributes2
            IWMDMStorage3_GetMetadata IWMDMStorage3_SetMetadata IWMDMStorage3_CreateEmptyMetadataObject IWMDMStorage3_SetEnumPreference
            IWMDMStorage4_SetReferences IWMDMStorage4_GetReferences IWMDMStorage4_GetRightsWithProgress IWMDMStorage4_GetSpecifiedMetadata IWMDMStorage4_FindStorage IWMDMStorage4_GetParent
            IWMDMStorageControl_Insert IWMDMStorageControl_Delete IWMDMStorageControl_Rename IWMDMStorageControl_Read IWMDMStorageControl_Move
            IWMDMStorageControl2_Insert2
            IWMDMStorageControl3_Insert3
            IWMDMStorageGlobals_GetCapabilities IWMDMStorageGlobals_GetSerialNumber IWMDMStorageGlobals_GetTotalSize IWMDMStorageGlobals_GetTotalFree IWMDMStorageGlobals_GetTotalBad IWMDMStorageGlobals_GetStatus IWMDMStorageGlobals_Initialize
            IWMDeviceManager_GetRevision IWMDeviceManager_GetDeviceCount IWMDeviceManager_EnumDevices
            IWMDeviceManager2_GetDeviceFromCanonicalName IWMDeviceManager2_EnumDevices2 IWMDeviceManager2_Reinitialize
            IWMDeviceManager3_SetDeviceEnumPreference
        """,
    },
    "tests/windows_media_player_com_contracts_api.rs": {
        "media_player_com_contract_vtables_dispatch_all_methods": """
            IFeed_Xml IFeed_get_Name IFeed_Rename IFeed_get_Url IFeed_put_Url IFeed_get_LocalId IFeed_get_Path IFeed_Move IFeed_get_Parent IFeed_get_LastWriteTime IFeed_Delete IFeed_Download IFeed_AsyncDownload IFeed_CancelAsyncDownload IFeed_get_SyncSetting IFeed_put_SyncSetting IFeed_get_Interval IFeed_put_Interval IFeed_get_LastDownloadTime IFeed_get_LocalEnclosurePath IFeed_get_Items IFeed_GetItem IFeed_get_Title IFeed_get_Description IFeed_get_Link IFeed_get_Image IFeed_get_LastBuildDate IFeed_get_PubDate IFeed_get_Ttl IFeed_get_Language IFeed_get_Copyright IFeed_get_MaxItemCount IFeed_put_MaxItemCount IFeed_get_DownloadEnclosuresAutomatically IFeed_put_DownloadEnclosuresAutomatically IFeed_get_DownloadStatus IFeed_get_LastDownloadError IFeed_Merge IFeed_get_DownloadUrl IFeed_get_IsList IFeed_MarkAllItemsRead IFeed_GetWatcher IFeed_get_UnreadItemCount IFeed_get_ItemCount
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            IFeed2_GetItemByEffectiveId IFeed2_get_LastItemDownloadTime IFeed2_get_Username IFeed2_get_Password IFeed2_SetCredentials IFeed2_ClearCredentials
            IFeedEnclosure_get_Url IFeedEnclosure_get_Type IFeedEnclosure_get_Length IFeedEnclosure_AsyncDownload IFeedEnclosure_CancelAsyncDownload IFeedEnclosure_get_DownloadStatus IFeedEnclosure_get_LastDownloadError IFeedEnclosure_get_LocalPath IFeedEnclosure_get_Parent IFeedEnclosure_get_DownloadUrl IFeedEnclosure_get_DownloadMimeType IFeedEnclosure_RemoveFile IFeedEnclosure_SetFile
            IFeedEvents_Error IFeedEvents_FeedDeleted IFeedEvents_FeedRenamed IFeedEvents_FeedUrlChanged IFeedEvents_FeedMoved IFeedEvents_FeedDownloading IFeedEvents_FeedDownloadCompleted IFeedEvents_FeedItemCountChanged
            IFeedFolder_get_Feeds IFeedFolder_get_Subfolders IFeedFolder_CreateFeed IFeedFolder_CreateSubfolder IFeedFolder_ExistsFeed IFeedFolder_GetFeed IFeedFolder_ExistsSubfolder IFeedFolder_GetSubfolder IFeedFolder_Delete IFeedFolder_get_Name IFeedFolder_Rename IFeedFolder_get_Path IFeedFolder_Move IFeedFolder_get_Parent IFeedFolder_get_IsRoot IFeedFolder_get_TotalUnreadItemCount IFeedFolder_get_TotalItemCount IFeedFolder_GetWatcher
            IFeedFolderEvents_Error IFeedFolderEvents_FolderAdded IFeedFolderEvents_FolderDeleted IFeedFolderEvents_FolderRenamed IFeedFolderEvents_FolderMovedFrom IFeedFolderEvents_FolderMovedTo IFeedFolderEvents_FolderItemCountChanged IFeedFolderEvents_FeedAdded IFeedFolderEvents_FeedDeleted IFeedFolderEvents_FeedRenamed IFeedFolderEvents_FeedUrlChanged IFeedFolderEvents_FeedMovedFrom IFeedFolderEvents_FeedMovedTo IFeedFolderEvents_FeedDownloading IFeedFolderEvents_FeedDownloadCompleted IFeedFolderEvents_FeedItemCountChanged
            IFeedItem_Xml IFeedItem_get_Title IFeedItem_get_Link IFeedItem_get_Guid IFeedItem_get_Description IFeedItem_get_PubDate IFeedItem_get_Comments IFeedItem_get_Author IFeedItem_get_Enclosure IFeedItem_get_IsRead IFeedItem_put_IsRead IFeedItem_get_LocalId IFeedItem_get_Parent IFeedItem_Delete IFeedItem_get_DownloadUrl IFeedItem_get_LastDownloadTime IFeedItem_get_Modified
            IFeedItem2_get_EffectiveId
            IFeedsEnum_get_Count IFeedsEnum_Item IFeedsEnum_get__NewEnum
            IFeedsManager_get_RootFolder IFeedsManager_IsSubscribed IFeedsManager_ExistsFeed IFeedsManager_GetFeed IFeedsManager_GetFeedByUrl IFeedsManager_ExistsFolder IFeedsManager_GetFolder IFeedsManager_DeleteFeed IFeedsManager_DeleteFolder IFeedsManager_BackgroundSync IFeedsManager_get_BackgroundSyncStatus IFeedsManager_get_DefaultInterval IFeedsManager_put_DefaultInterval IFeedsManager_AsyncSyncAll IFeedsManager_Normalize IFeedsManager_get_ItemCountLimit
            IWMPAudioRenderConfig_get_audioOutputDevice IWMPAudioRenderConfig_put_audioOutputDevice
            IWMPCdrom_get_driveSpecifier IWMPCdrom_get_playlist IWMPCdrom_eject
            IWMPCdromBurn_isAvailable IWMPCdromBurn_getItemInfo IWMPCdromBurn_get_label IWMPCdromBurn_put_label IWMPCdromBurn_get_burnFormat IWMPCdromBurn_put_burnFormat IWMPCdromBurn_get_burnPlaylist IWMPCdromBurn_put_burnPlaylist IWMPCdromBurn_refreshStatus IWMPCdromBurn_get_burnState IWMPCdromBurn_get_burnProgress IWMPCdromBurn_startBurn IWMPCdromBurn_stopBurn IWMPCdromBurn_erase
            IWMPCdromCollection_get_count IWMPCdromCollection_item IWMPCdromCollection_getByDriveSpecifier
            IWMPCdromRip_get_ripState IWMPCdromRip_get_ripProgress IWMPCdromRip_startRip IWMPCdromRip_stopRip
            IWMPClosedCaption_get_SAMIStyle IWMPClosedCaption_put_SAMIStyle IWMPClosedCaption_get_SAMILang IWMPClosedCaption_put_SAMILang IWMPClosedCaption_get_SAMIFileName IWMPClosedCaption_put_SAMIFileName IWMPClosedCaption_get_captioningId IWMPClosedCaption_put_captioningId
            IWMPClosedCaption2_get_SAMILangCount IWMPClosedCaption2_getSAMILangName IWMPClosedCaption2_getSAMILangID IWMPClosedCaption2_get_SAMIStyleCount IWMPClosedCaption2_getSAMIStyleName
            IWMPContentContainer_GetID IWMPContentContainer_GetPrice IWMPContentContainer_GetType IWMPContentContainer_GetContentCount IWMPContentContainer_GetContentPrice IWMPContentContainer_GetContentID
            IWMPContentContainerList_GetTransactionType IWMPContentContainerList_GetContainerCount IWMPContentContainerList_GetContainer
            IWMPContentPartner_SetCallback IWMPContentPartner_Notify IWMPContentPartner_GetItemInfo IWMPContentPartner_GetContentPartnerInfo IWMPContentPartner_GetCommands IWMPContentPartner_InvokeCommand IWMPContentPartner_CanBuySilent IWMPContentPartner_Buy IWMPContentPartner_GetStreamingURL IWMPContentPartner_Download IWMPContentPartner_DownloadTrackComplete IWMPContentPartner_RefreshLicense IWMPContentPartner_GetCatalogURL IWMPContentPartner_GetTemplate IWMPContentPartner_UpdateDevice IWMPContentPartner_GetListContents IWMPContentPartner_Login IWMPContentPartner_Authenticate IWMPContentPartner_Logout IWMPContentPartner_SendMessage IWMPContentPartner_StationEvent IWMPContentPartner_CompareContainerListPrices IWMPContentPartner_VerifyPermission
            IWMPContentPartnerCallback_Notify IWMPContentPartnerCallback_BuyComplete IWMPContentPartnerCallback_DownloadTrack IWMPContentPartnerCallback_GetCatalogVersion IWMPContentPartnerCallback_UpdateDeviceComplete IWMPContentPartnerCallback_ChangeView IWMPContentPartnerCallback_AddListContents IWMPContentPartnerCallback_ListContentsComplete IWMPContentPartnerCallback_SendMessageComplete IWMPContentPartnerCallback_GetContentIDsInLibrary IWMPContentPartnerCallback_RefreshLicenseComplete IWMPContentPartnerCallback_ShowPopup IWMPContentPartnerCallback_VerifyPermissionComplete
            IWMPControls_get_isAvailable IWMPControls_play IWMPControls_stop IWMPControls_pause IWMPControls_fastForward IWMPControls_fastReverse IWMPControls_get_currentPosition IWMPControls_put_currentPosition IWMPControls_get_currentPositionString IWMPControls_next IWMPControls_previous IWMPControls_get_currentItem IWMPControls_put_currentItem IWMPControls_get_currentMarker IWMPControls_put_currentMarker IWMPControls_playItem
            IWMPControls2_step
            IWMPControls3_get_audioLanguageCount IWMPControls3_getAudioLanguageID IWMPControls3_getAudioLanguageDescription IWMPControls3_get_currentAudioLanguage IWMPControls3_put_currentAudioLanguage IWMPControls3_get_currentAudioLanguageIndex IWMPControls3_put_currentAudioLanguageIndex IWMPControls3_getLanguageName IWMPControls3_get_currentPositionTimecode IWMPControls3_put_currentPositionTimecode
            IWMPConvert_ConvertFile IWMPConvert_GetErrorURL
            IWMPCore_close IWMPCore_get_URL IWMPCore_put_URL IWMPCore_get_openState IWMPCore_get_playState IWMPCore_get_controls IWMPCore_get_settings IWMPCore_get_currentMedia IWMPCore_put_currentMedia IWMPCore_get_mediaCollection IWMPCore_get_playlistCollection IWMPCore_get_versionInfo IWMPCore_launchURL IWMPCore_get_network IWMPCore_get_currentPlaylist IWMPCore_put_currentPlaylist IWMPCore_get_cdromCollection IWMPCore_get_closedCaption IWMPCore_get_isOnline IWMPCore_get_error IWMPCore_get_status
            IWMPCore2_get_dvd
            IWMPCore3_newPlaylist IWMPCore3_newMedia
            IWMPDVD_get_isAvailable IWMPDVD_get_domain IWMPDVD_topMenu IWMPDVD_titleMenu IWMPDVD_back IWMPDVD_resume
            IWMPDownloadCollection_get_id IWMPDownloadCollection_get_count IWMPDownloadCollection_item IWMPDownloadCollection_startDownload IWMPDownloadCollection_removeItem IWMPDownloadCollection_Clear
            IWMPDownloadItem_get_sourceURL IWMPDownloadItem_get_size IWMPDownloadItem_get_type IWMPDownloadItem_get_progress IWMPDownloadItem_get_downloadState IWMPDownloadItem_pause IWMPDownloadItem_resume IWMPDownloadItem_cancel
            IWMPDownloadItem2_getItemInfo
            IWMPDownloadManager_getDownloadCollection IWMPDownloadManager_createDownloadCollection
            IWMPEffects_Render IWMPEffects_MediaInfo IWMPEffects_GetCapabilities IWMPEffects_GetTitle IWMPEffects_GetPresetTitle IWMPEffects_GetPresetCount IWMPEffects_SetCurrentPreset IWMPEffects_GetCurrentPreset IWMPEffects_DisplayPropertyPage IWMPEffects_GoFullscreen IWMPEffects_RenderFullScreen
            IWMPEffects2_SetCore IWMPEffects2_Create IWMPEffects2_Destroy IWMPEffects2_NotifyNewMedia IWMPEffects2_OnWindowMessage IWMPEffects2_RenderWindowed
            IWMPError_clearErrorQueue IWMPError_get_errorCount IWMPError_get_item IWMPError_webHelp
            IWMPErrorItem_get_errorCode IWMPErrorItem_get_errorDescription IWMPErrorItem_get_errorContext IWMPErrorItem_get_remedy IWMPErrorItem_get_customUrl
            IWMPErrorItem2_get_condition
            IWMPEvents_OpenStateChange IWMPEvents_PlayStateChange IWMPEvents_AudioLanguageChange IWMPEvents_StatusChange IWMPEvents_ScriptCommand IWMPEvents_NewStream IWMPEvents_Disconnect IWMPEvents_Buffering IWMPEvents_Error IWMPEvents_Warning IWMPEvents_EndOfStream IWMPEvents_PositionChange IWMPEvents_MarkerHit IWMPEvents_DurationUnitChange IWMPEvents_CdromMediaChange IWMPEvents_PlaylistChange IWMPEvents_CurrentPlaylistChange IWMPEvents_CurrentPlaylistItemAvailable IWMPEvents_MediaChange IWMPEvents_CurrentMediaItemAvailable IWMPEvents_CurrentItemChange IWMPEvents_MediaCollectionChange IWMPEvents_MediaCollectionAttributeStringAdded IWMPEvents_MediaCollectionAttributeStringRemoved IWMPEvents_MediaCollectionAttributeStringChanged IWMPEvents_PlaylistCollectionChange IWMPEvents_PlaylistCollectionPlaylistAdded IWMPEvents_PlaylistCollectionPlaylistRemoved IWMPEvents_PlaylistCollectionPlaylistSetAsDeleted IWMPEvents_ModeChange IWMPEvents_MediaError IWMPEvents_OpenPlaylistSwitch IWMPEvents_DomainChange IWMPEvents_SwitchedToPlayerApplication IWMPEvents_SwitchedToControl IWMPEvents_PlayerDockedStateChange IWMPEvents_PlayerReconnect IWMPEvents_Click IWMPEvents_DoubleClick IWMPEvents_KeyDown IWMPEvents_KeyPress IWMPEvents_KeyUp IWMPEvents_MouseDown IWMPEvents_MouseMove IWMPEvents_MouseUp
            IWMPEvents2_DeviceConnect IWMPEvents2_DeviceDisconnect IWMPEvents2_DeviceStatusChange IWMPEvents2_DeviceSyncStateChange IWMPEvents2_DeviceSyncError IWMPEvents2_CreatePartnershipComplete
            IWMPEvents3_CdromRipStateChange IWMPEvents3_CdromRipMediaError IWMPEvents3_CdromBurnStateChange IWMPEvents3_CdromBurnMediaError IWMPEvents3_CdromBurnError IWMPEvents3_LibraryConnect IWMPEvents3_LibraryDisconnect IWMPEvents3_FolderScanStateChange IWMPEvents3_StringCollectionChange IWMPEvents3_MediaCollectionMediaAdded IWMPEvents3_MediaCollectionMediaRemoved
            IWMPEvents4_DeviceEstimation
            IWMPFolderMonitorServices_get_count IWMPFolderMonitorServices_item IWMPFolderMonitorServices_add IWMPFolderMonitorServices_remove IWMPFolderMonitorServices_get_scanState IWMPFolderMonitorServices_get_currentFolder IWMPFolderMonitorServices_get_scannedFilesCount IWMPFolderMonitorServices_get_addedFilesCount IWMPFolderMonitorServices_get_updateProgress IWMPFolderMonitorServices_startScan IWMPFolderMonitorServices_stopScan
            IWMPGraphCreation_GraphCreationPreRender IWMPGraphCreation_GraphCreationPostRender IWMPGraphCreation_GetGraphCreationFlags
            IWMPLibrary_get_name IWMPLibrary_get_type IWMPLibrary_get_mediaCollection IWMPLibrary_isIdentical
            IWMPLibrary2_getItemInfo
            IWMPLibraryServices_getCountByType IWMPLibraryServices_getLibraryByType
            IWMPLibrarySharingServices_isLibraryShared IWMPLibrarySharingServices_isLibrarySharingEnabled IWMPLibrarySharingServices_showLibrarySharing
            IWMPMedia_get_isIdentical IWMPMedia_get_sourceURL IWMPMedia_get_name IWMPMedia_put_name IWMPMedia_get_imageSourceWidth IWMPMedia_get_imageSourceHeight IWMPMedia_get_markerCount IWMPMedia_getMarkerTime IWMPMedia_getMarkerName IWMPMedia_get_duration IWMPMedia_get_durationString IWMPMedia_get_attributeCount IWMPMedia_getAttributeName IWMPMedia_getItemInfo IWMPMedia_setItemInfo IWMPMedia_getItemInfoByAtom IWMPMedia_isMemberOf IWMPMedia_isReadOnlyItem
            IWMPMedia2_get_error
            IWMPMedia3_getAttributeCountByType IWMPMedia3_getItemInfoByType
            IWMPMediaCollection_add IWMPMediaCollection_getAll IWMPMediaCollection_getByName IWMPMediaCollection_getByGenre IWMPMediaCollection_getByAuthor IWMPMediaCollection_getByAlbum IWMPMediaCollection_getByAttribute IWMPMediaCollection_remove IWMPMediaCollection_getAttributeStringCollection IWMPMediaCollection_getMediaAtom IWMPMediaCollection_setDeleted IWMPMediaCollection_isDeleted
            IWMPMediaCollection2_createQuery IWMPMediaCollection2_getPlaylistByQuery IWMPMediaCollection2_getStringCollectionByQuery IWMPMediaCollection2_getByAttributeAndMediaType
            IWMPMediaPluginRegistrar_WMPRegisterPlayerPlugin IWMPMediaPluginRegistrar_WMPUnRegisterPlayerPlugin
            IWMPMetadataPicture_get_mimeType IWMPMetadataPicture_get_pictureType IWMPMetadataPicture_get_description IWMPMetadataPicture_get_URL
            IWMPMetadataText_get_description IWMPMetadataText_get_text
            IWMPNetwork_get_bandWidth IWMPNetwork_get_recoveredPackets IWMPNetwork_get_sourceProtocol IWMPNetwork_get_receivedPackets IWMPNetwork_get_lostPackets IWMPNetwork_get_receptionQuality IWMPNetwork_get_bufferingCount IWMPNetwork_get_bufferingProgress IWMPNetwork_get_bufferingTime IWMPNetwork_put_bufferingTime IWMPNetwork_get_frameRate IWMPNetwork_get_maxBitRate IWMPNetwork_get_bitRate IWMPNetwork_getProxySettings IWMPNetwork_setProxySettings IWMPNetwork_getProxyName IWMPNetwork_setProxyName IWMPNetwork_getProxyPort IWMPNetwork_setProxyPort IWMPNetwork_getProxyExceptionList IWMPNetwork_setProxyExceptionList IWMPNetwork_getProxyBypassForLocal IWMPNetwork_setProxyBypassForLocal IWMPNetwork_get_maxBandwidth IWMPNetwork_put_maxBandwidth IWMPNetwork_get_downloadProgress IWMPNetwork_get_encodedFrameRate IWMPNetwork_get_framesSkipped
            IWMPNodeRealEstate_GetDesiredSize IWMPNodeRealEstate_SetRects IWMPNodeRealEstate_GetRects IWMPNodeRealEstate_SetWindowless IWMPNodeRealEstate_GetWindowless IWMPNodeRealEstate_SetFullScreen IWMPNodeRealEstate_GetFullScreen
            IWMPNodeRealEstateHost_OnDesiredSizeChange IWMPNodeRealEstateHost_OnFullScreenTransition
            IWMPNodeWindowed_SetOwnerWindow IWMPNodeWindowed_GetOwnerWindow
            IWMPNodeWindowedHost_OnWindowMessageFromRenderer
            IWMPNodeWindowless_OnDraw
            IWMPWindowMessageSink_OnWindowMessage
            IWMPNodeWindowlessHost_InvalidateRect
            IWMPPlayer_get_enabled IWMPPlayer_put_enabled IWMPPlayer_get_fullScreen IWMPPlayer_put_fullScreen IWMPPlayer_get_enableContextMenu IWMPPlayer_put_enableContextMenu IWMPPlayer_put_uiMode IWMPPlayer_get_uiMode
            IWMPPlayer2_get_enabled IWMPPlayer2_put_enabled IWMPPlayer2_get_fullScreen IWMPPlayer2_put_fullScreen IWMPPlayer2_get_enableContextMenu IWMPPlayer2_put_enableContextMenu IWMPPlayer2_put_uiMode IWMPPlayer2_get_uiMode IWMPPlayer2_get_stretchToFit IWMPPlayer2_put_stretchToFit IWMPPlayer2_get_windowlessVideo IWMPPlayer2_put_windowlessVideo
            IWMPPlayer3_get_enabled IWMPPlayer3_put_enabled IWMPPlayer3_get_fullScreen IWMPPlayer3_put_fullScreen IWMPPlayer3_get_enableContextMenu IWMPPlayer3_put_enableContextMenu IWMPPlayer3_put_uiMode IWMPPlayer3_get_uiMode IWMPPlayer3_get_stretchToFit IWMPPlayer3_put_stretchToFit IWMPPlayer3_get_windowlessVideo IWMPPlayer3_put_windowlessVideo
            IWMPPlayer4_get_enabled IWMPPlayer4_put_enabled IWMPPlayer4_get_fullScreen IWMPPlayer4_put_fullScreen IWMPPlayer4_get_enableContextMenu IWMPPlayer4_put_enableContextMenu IWMPPlayer4_put_uiMode IWMPPlayer4_get_uiMode IWMPPlayer4_get_stretchToFit IWMPPlayer4_put_stretchToFit IWMPPlayer4_get_windowlessVideo IWMPPlayer4_put_windowlessVideo IWMPPlayer4_get_isRemote IWMPPlayer4_get_playerApplication IWMPPlayer4_openPlayer
            IWMPPlayerApplication_switchToPlayerApplication IWMPPlayerApplication_switchToControl IWMPPlayerApplication_get_playerDocked IWMPPlayerApplication_get_hasDisplay
            IWMPPlayerServices_activateUIPlugin IWMPPlayerServices_setTaskPane IWMPPlayerServices_setTaskPaneURL
            IWMPPlayerServices2_setBackgroundProcessingPriority
            IWMPPlaylist_get_count IWMPPlaylist_get_name IWMPPlaylist_put_name IWMPPlaylist_get_attributeCount IWMPPlaylist_get_attributeName IWMPPlaylist_get_item IWMPPlaylist_getItemInfo IWMPPlaylist_setItemInfo IWMPPlaylist_get_isIdentical IWMPPlaylist_clear IWMPPlaylist_insertItem IWMPPlaylist_appendItem IWMPPlaylist_removeItem IWMPPlaylist_moveItem
            IWMPPlaylistArray_get_count IWMPPlaylistArray_item
            IWMPPlaylistCollection_newPlaylist IWMPPlaylistCollection_getAll IWMPPlaylistCollection_getByName IWMPPlaylistCollection_remove IWMPPlaylistCollection_setDeleted IWMPPlaylistCollection_isDeleted IWMPPlaylistCollection_importPlaylist
            IWMPPlugin_Init IWMPPlugin_Shutdown IWMPPlugin_GetID IWMPPlugin_GetCaps IWMPPlugin_AdviseWMPServices IWMPPlugin_UnAdviseWMPServices
            IWMPPluginEnable_SetEnable IWMPPluginEnable_GetEnable
            IWMPPluginUI_SetCore IWMPPluginUI_Create IWMPPluginUI_Destroy IWMPPluginUI_DisplayPropertyPage IWMPPluginUI_GetProperty IWMPPluginUI_SetProperty IWMPPluginUI_TranslateAccelerator
            IWMPQuery_addCondition IWMPQuery_beginNextGroup
            IWMPRemoteMediaServices_GetServiceType IWMPRemoteMediaServices_GetApplicationName IWMPRemoteMediaServices_GetScriptableObject IWMPRemoteMediaServices_GetCustomUIMode
            IWMPRenderConfig_put_inProcOnly IWMPRenderConfig_get_inProcOnly
            IWMPServices_GetStreamTime IWMPServices_GetStreamState
            IWMPSettings_get_isAvailable IWMPSettings_get_autoStart IWMPSettings_put_autoStart IWMPSettings_get_baseURL IWMPSettings_put_baseURL IWMPSettings_get_defaultFrame IWMPSettings_put_defaultFrame IWMPSettings_get_invokeURLs IWMPSettings_put_invokeURLs IWMPSettings_get_mute IWMPSettings_put_mute IWMPSettings_get_playCount IWMPSettings_put_playCount IWMPSettings_get_rate IWMPSettings_put_rate IWMPSettings_get_balance IWMPSettings_put_balance IWMPSettings_get_volume IWMPSettings_put_volume IWMPSettings_getMode IWMPSettings_setMode IWMPSettings_get_enableErrorDialogs IWMPSettings_put_enableErrorDialogs
            IWMPSettings2_get_defaultAudioLanguage IWMPSettings2_get_mediaAccessRights IWMPSettings2_requestMediaAccessRights
            IWMPSkinManager_SetVisualStyle
            IWMPStringCollection_get_count IWMPStringCollection_item
            IWMPStringCollection2_isIdentical IWMPStringCollection2_getItemInfo IWMPStringCollection2_getAttributeCountByType IWMPStringCollection2_getItemInfoByType
            IWMPSubscriptionService_allowPlay IWMPSubscriptionService_allowCDBurn IWMPSubscriptionService_allowPDATransfer IWMPSubscriptionService_startBackgroundProcessing
            IWMPSubscriptionService2_stopBackgroundProcessing IWMPSubscriptionService2_serviceEvent IWMPSubscriptionService2_deviceAvailable IWMPSubscriptionService2_prepareForSync
            IWMPSubscriptionServiceCallback_onComplete
            IWMPSyncDevice_get_friendlyName IWMPSyncDevice_put_friendlyName IWMPSyncDevice_get_deviceName IWMPSyncDevice_get_deviceId IWMPSyncDevice_get_partnershipIndex IWMPSyncDevice_get_connected IWMPSyncDevice_get_status IWMPSyncDevice_get_syncState IWMPSyncDevice_get_progress IWMPSyncDevice_getItemInfo IWMPSyncDevice_createPartnership IWMPSyncDevice_deletePartnership IWMPSyncDevice_start IWMPSyncDevice_stop IWMPSyncDevice_showSettings IWMPSyncDevice_isIdentical
            IWMPSyncDevice2_setItemInfo
            IWMPSyncDevice3_estimateSyncSize IWMPSyncDevice3_cancelEstimation
            IWMPSyncServices_get_deviceCount IWMPSyncServices_getDevice
            IWMPTranscodePolicy_allowTranscode
            IWMPUserEventSink_NotifyUserEvent
            IWMPVideoRenderConfig_put_presenterActivate
            IXFeed_Xml IXFeed_Name IXFeed_Rename IXFeed_Url IXFeed_SetUrl IXFeed_LocalId IXFeed_Path IXFeed_Move IXFeed_Parent IXFeed_LastWriteTime IXFeed_Delete IXFeed_Download IXFeed_AsyncDownload IXFeed_CancelAsyncDownload IXFeed_SyncSetting IXFeed_SetSyncSetting IXFeed_Interval IXFeed_SetInterval IXFeed_LastDownloadTime IXFeed_LocalEnclosurePath IXFeed_Items IXFeed_GetItem IXFeed_MarkAllItemsRead IXFeed_MaxItemCount IXFeed_SetMaxItemCount IXFeed_DownloadEnclosuresAutomatically IXFeed_SetDownloadEnclosuresAutomatically IXFeed_DownloadStatus IXFeed_LastDownloadError IXFeed_Merge IXFeed_DownloadUrl IXFeed_Title IXFeed_Description IXFeed_Link IXFeed_Image IXFeed_LastBuildDate IXFeed_PubDate IXFeed_Ttl IXFeed_Language IXFeed_Copyright IXFeed_IsList IXFeed_GetWatcher IXFeed_UnreadItemCount IXFeed_ItemCount
            IXFeed2_GetItemByEffectiveId IXFeed2_LastItemDownloadTime IXFeed2_Username IXFeed2_Password IXFeed2_SetCredentials IXFeed2_ClearCredentials
            IXFeedEnclosure_Url IXFeedEnclosure_Type IXFeedEnclosure_Length IXFeedEnclosure_AsyncDownload IXFeedEnclosure_CancelAsyncDownload IXFeedEnclosure_DownloadStatus IXFeedEnclosure_LastDownloadError IXFeedEnclosure_LocalPath IXFeedEnclosure_Parent IXFeedEnclosure_DownloadUrl IXFeedEnclosure_DownloadMimeType IXFeedEnclosure_RemoveFile IXFeedEnclosure_SetFile
            IXFeedEvents_Error IXFeedEvents_FeedDeleted IXFeedEvents_FeedRenamed IXFeedEvents_FeedUrlChanged IXFeedEvents_FeedMoved IXFeedEvents_FeedDownloading IXFeedEvents_FeedDownloadCompleted IXFeedEvents_FeedItemCountChanged
            IXFeedFolder_Feeds IXFeedFolder_Subfolders IXFeedFolder_CreateFeed IXFeedFolder_CreateSubfolder IXFeedFolder_ExistsFeed IXFeedFolder_ExistsSubfolder IXFeedFolder_GetFeed IXFeedFolder_GetSubfolder IXFeedFolder_Delete IXFeedFolder_Name IXFeedFolder_Rename IXFeedFolder_Path IXFeedFolder_Move IXFeedFolder_Parent IXFeedFolder_IsRoot IXFeedFolder_GetWatcher IXFeedFolder_TotalUnreadItemCount IXFeedFolder_TotalItemCount
            IXFeedFolderEvents_Error IXFeedFolderEvents_FolderAdded IXFeedFolderEvents_FolderDeleted IXFeedFolderEvents_FolderRenamed IXFeedFolderEvents_FolderMovedFrom IXFeedFolderEvents_FolderMovedTo IXFeedFolderEvents_FolderItemCountChanged IXFeedFolderEvents_FeedAdded IXFeedFolderEvents_FeedDeleted IXFeedFolderEvents_FeedRenamed IXFeedFolderEvents_FeedUrlChanged IXFeedFolderEvents_FeedMovedFrom IXFeedFolderEvents_FeedMovedTo IXFeedFolderEvents_FeedDownloading IXFeedFolderEvents_FeedDownloadCompleted IXFeedFolderEvents_FeedItemCountChanged
            IXFeedItem_Xml IXFeedItem_Title IXFeedItem_Link IXFeedItem_Guid IXFeedItem_Description IXFeedItem_PubDate IXFeedItem_Comments IXFeedItem_Author IXFeedItem_Enclosure IXFeedItem_IsRead IXFeedItem_SetIsRead IXFeedItem_LocalId IXFeedItem_Parent IXFeedItem_Delete IXFeedItem_DownloadUrl IXFeedItem_LastDownloadTime IXFeedItem_Modified
            IXFeedItem2_EffectiveId
            IXFeedsEnum_Count IXFeedsEnum_Item
            IXFeedsManager_RootFolder IXFeedsManager_IsSubscribed IXFeedsManager_ExistsFeed IXFeedsManager_GetFeed IXFeedsManager_GetFeedByUrl IXFeedsManager_ExistsFolder IXFeedsManager_GetFolder IXFeedsManager_DeleteFeed IXFeedsManager_DeleteFolder IXFeedsManager_BackgroundSync IXFeedsManager_BackgroundSyncStatus IXFeedsManager_DefaultInterval IXFeedsManager_SetDefaultInterval IXFeedsManager_AsyncSyncAll IXFeedsManager_Normalize IXFeedsManager_ItemCountLimit
        """,
    },
    "tests/windows_media_speech_com_contracts_api.rs": {
        "speech_com_contract_vtables_dispatch_all_methods": """
            IEnumSpObjectTokens_Next IEnumSpObjectTokens_Skip IEnumSpObjectTokens_Reset IEnumSpObjectTokens_Clone IEnumSpObjectTokens_Item IEnumSpObjectTokens_GetCount
            ISpAudio_SetState ISpAudio_SetFormat ISpAudio_GetStatus ISpAudio_SetBufferInfo ISpAudio_GetBufferInfo ISpAudio_GetDefaultFormat ISpAudio_EventHandle ISpAudio_GetVolumeLevel ISpAudio_SetVolumeLevel ISpAudio_GetBufferNotifySize ISpAudio_SetBufferNotifySize
            ISpStreamFormat_GetFormat
            IStream_Seek IStream_SetSize IStream_CopyTo IStream_Commit IStream_Revert IStream_LockRegion IStream_UnlockRegion IStream_Stat IStream_Clone
            ISequentialStream_Read ISequentialStream_Write
            ISpCFGInterpreter_InitGrammar ISpCFGInterpreter_Interpret
            ISpCFGInterpreterSite_AddTextReplacement ISpCFGInterpreterSite_AddProperty ISpCFGInterpreterSite_GetResourceValue
            ISpContainerLexicon_AddLexicon
            ISpLexicon_GetPronunciations ISpLexicon_AddPronunciation ISpLexicon_RemovePronunciation ISpLexicon_GetGeneration ISpLexicon_GetGenerationChange ISpLexicon_GetWords
            ISpDataKey_SetData ISpDataKey_GetData ISpDataKey_SetStringValue ISpDataKey_GetStringValue ISpDataKey_SetDWORD ISpDataKey_GetDWORD ISpDataKey_OpenKey ISpDataKey_CreateKey ISpDataKey_DeleteKey ISpDataKey_DeleteValue ISpDataKey_EnumKeys ISpDataKey_EnumValues
            ISpDisplayAlternates_GetDisplayAlternates ISpDisplayAlternates_SetFullStopTrailSpace
            ISpEnginePronunciation_Normalize ISpEnginePronunciation_GetPronunciations
            ISpErrorLog_AddError
            ISpEventSink_AddEvents ISpEventSink_GetEventInterest
            ISpEventSource_SetInterest ISpEventSource_GetEvents ISpEventSource_GetInfo
            ISpNotifySource_SetNotifySink ISpNotifySource_SetNotifyWindowMessage ISpNotifySource_SetNotifyCallbackFunction ISpNotifySource_SetNotifyCallbackInterface ISpNotifySource_SetNotifyWin32Event ISpNotifySource_WaitForNotifyEvent ISpNotifySource_GetNotifyEventHandle
            ISpEventSource2_GetEventsEx
            ISpGramCompBackend_SetSaveObjects ISpGramCompBackend_InitFromBinaryGrammar
            ISpGrammarBuilder_ResetGrammar ISpGrammarBuilder_GetRule ISpGrammarBuilder_ClearRule ISpGrammarBuilder_CreateNewState ISpGrammarBuilder_AddWordTransition ISpGrammarBuilder_AddRuleTransition ISpGrammarBuilder_AddResource ISpGrammarBuilder_Commit
            ISpGrammarBuilder2_AddTextSubset ISpGrammarBuilder2_SetPhoneticAlphabet
            ISpGrammarCompiler_CompileStream
            ISpITNProcessor_LoadITNGrammar ISpITNProcessor_ITNPhrase
            ISpMMSysAudio_GetDeviceId ISpMMSysAudio_SetDeviceId ISpMMSysAudio_GetMMHandle ISpMMSysAudio_GetLineId ISpMMSysAudio_SetLineId
            ISpNotifySink_Notify
            ISpNotifyTranslator_InitWindowMessage ISpNotifyTranslator_InitCallback ISpNotifyTranslator_InitSpNotifyCallback ISpNotifyTranslator_InitWin32Event ISpNotifyTranslator_Wait ISpNotifyTranslator_GetEventHandle
            ISpObjectToken_SetId ISpObjectToken_GetId ISpObjectToken_GetCategory ISpObjectToken_CreateInstance ISpObjectToken_GetStorageFileName ISpObjectToken_RemoveStorageFileName ISpObjectToken_Remove ISpObjectToken_IsUISupported ISpObjectToken_DisplayUI ISpObjectToken_MatchesAttributes
            ISpObjectTokenCategory_SetId ISpObjectTokenCategory_GetId ISpObjectTokenCategory_GetDataKey ISpObjectTokenCategory_EnumTokens ISpObjectTokenCategory_SetDefaultTokenId ISpObjectTokenCategory_GetDefaultTokenId
            ISpObjectTokenEnumBuilder_SetAttribs ISpObjectTokenEnumBuilder_AddTokens ISpObjectTokenEnumBuilder_AddTokensFromDataKey ISpObjectTokenEnumBuilder_AddTokensFromTokenEnum ISpObjectTokenEnumBuilder_Sort
            ISpObjectTokenInit_InitFromDataKey
            ISpObjectWithToken_SetObjectToken ISpObjectWithToken_GetObjectToken
            ISpPhoneConverter_PhoneToId ISpPhoneConverter_IdToPhone
            ISpPhoneticAlphabetConverter_GetLangId ISpPhoneticAlphabetConverter_SetLangId ISpPhoneticAlphabetConverter_SAPI2UPS ISpPhoneticAlphabetConverter_UPS2SAPI ISpPhoneticAlphabetConverter_GetMaxConvertLength
            ISpPhoneticAlphabetSelection_IsAlphabetUPS ISpPhoneticAlphabetSelection_SetAlphabetToUPS
            ISpPhrase_GetPhrase ISpPhrase_GetSerializedPhrase ISpPhrase_GetText ISpPhrase_Discard
            ISpPhrase2_GetXMLResult ISpPhrase2_GetXMLErrorInfo ISpPhrase2_GetAudio
            ISpPhraseAlt_GetAltInfo ISpPhraseAlt_Commit
            ISpPhraseBuilder_InitFromPhrase ISpPhraseBuilder_InitFromSerializedPhrase ISpPhraseBuilder_AddElements ISpPhraseBuilder_AddRules ISpPhraseBuilder_AddProperties ISpPhraseBuilder_AddReplacements
            ISpPrivateEngineCallEx_CallEngineSynchronize ISpPrivateEngineCallEx_CallEngineImmediate
            ISpProperties_SetPropertyNum ISpProperties_GetPropertyNum ISpProperties_SetPropertyString ISpProperties_GetPropertyString
            ISpRecoContext_GetRecognizer ISpRecoContext_CreateGrammar ISpRecoContext_GetStatus ISpRecoContext_GetMaxAlternates ISpRecoContext_SetMaxAlternates ISpRecoContext_SetAudioOptions ISpRecoContext_GetAudioOptions ISpRecoContext_DeserializeResult ISpRecoContext_Bookmark ISpRecoContext_SetAdaptationData ISpRecoContext_Pause ISpRecoContext_Resume ISpRecoContext_SetVoice ISpRecoContext_GetVoice ISpRecoContext_SetVoicePurgeEvent ISpRecoContext_GetVoicePurgeEvent ISpRecoContext_SetContextState ISpRecoContext_GetContextState
            ISpRecoContext2_SetGrammarOptions ISpRecoContext2_GetGrammarOptions ISpRecoContext2_SetAdaptationData2
            ISpRecoGrammar_GetGrammarId ISpRecoGrammar_GetRecoContext ISpRecoGrammar_LoadCmdFromFile ISpRecoGrammar_LoadCmdFromObject ISpRecoGrammar_LoadCmdFromResource ISpRecoGrammar_LoadCmdFromMemory ISpRecoGrammar_LoadCmdFromProprietaryGrammar ISpRecoGrammar_SetRuleState ISpRecoGrammar_SetRuleIdState ISpRecoGrammar_LoadDictation ISpRecoGrammar_UnloadDictation ISpRecoGrammar_SetDictationState ISpRecoGrammar_SetWordSequenceData ISpRecoGrammar_SetTextSelection ISpRecoGrammar_IsPronounceable ISpRecoGrammar_SetGrammarState ISpRecoGrammar_SaveCmd ISpRecoGrammar_GetGrammarState
            ISpRecoGrammar2_GetRules ISpRecoGrammar2_LoadCmdFromFile2 ISpRecoGrammar2_LoadCmdFromMemory2 ISpRecoGrammar2_SetRulePriority ISpRecoGrammar2_SetRuleWeight ISpRecoGrammar2_SetDictationWeight ISpRecoGrammar2_SetGrammarLoader ISpRecoGrammar2_SetSMLSecurityManager
            ISpRecoResult_GetResultTimes ISpRecoResult_GetAlternates ISpRecoResult_GetAudio ISpRecoResult_SpeakAudio ISpRecoResult_Serialize ISpRecoResult_ScaleAudio ISpRecoResult_GetRecoContext
            ISpRecoResult2_CommitAlternate ISpRecoResult2_CommitText ISpRecoResult2_SetTextFeedback
            ISpRecognizer_SetRecognizer ISpRecognizer_GetRecognizer ISpRecognizer_SetInput ISpRecognizer_GetInputObjectToken ISpRecognizer_GetInputStream ISpRecognizer_CreateRecoContext ISpRecognizer_GetRecoProfile ISpRecognizer_SetRecoProfile ISpRecognizer_IsSharedInstance ISpRecognizer_GetRecoState ISpRecognizer_SetRecoState ISpRecognizer_GetStatus ISpRecognizer_GetFormat ISpRecognizer_IsUISupported ISpRecognizer_DisplayUI ISpRecognizer_EmulateRecognition
            ISpRecognizer2_EmulateRecognitionEx ISpRecognizer2_SetTrainingState ISpRecognizer2_ResetAcousticModelAdaptation
            ISpRegDataKey_SetKey
            ISpResourceManager_SetObject ISpResourceManager_GetObject
            IServiceProvider_QueryService
            ISpSRAlternates_GetAlternates ISpSRAlternates_Commit
            ISpSRAlternates2_CommitText
            ISpSREngine_SetSite ISpSREngine_GetInputAudioFormat ISpSREngine_RecognizeStream ISpSREngine_SetRecoProfile ISpSREngine_OnCreateGrammar ISpSREngine_OnDeleteGrammar ISpSREngine_LoadProprietaryGrammar ISpSREngine_UnloadProprietaryGrammar ISpSREngine_SetProprietaryRuleState ISpSREngine_SetProprietaryRuleIdState ISpSREngine_LoadSLM ISpSREngine_UnloadSLM ISpSREngine_SetSLMState ISpSREngine_SetWordSequenceData ISpSREngine_SetTextSelection ISpSREngine_IsPronounceable ISpSREngine_OnCreateRecoContext ISpSREngine_OnDeleteRecoContext ISpSREngine_PrivateCall ISpSREngine_SetAdaptationData ISpSREngine_SetPropertyNum ISpSREngine_GetPropertyNum ISpSREngine_SetPropertyString ISpSREngine_GetPropertyString ISpSREngine_SetGrammarState ISpSREngine_WordNotify ISpSREngine_RuleNotify ISpSREngine_PrivateCallEx ISpSREngine_SetContextState
            ISpSREngine2_PrivateCallImmediate ISpSREngine2_SetAdaptationData2 ISpSREngine2_SetGrammarPrefix ISpSREngine2_SetRulePriority ISpSREngine2_EmulateRecognition ISpSREngine2_SetSLMWeight ISpSREngine2_SetRuleWeight ISpSREngine2_SetTrainingState ISpSREngine2_ResetAcousticModelAdaptation ISpSREngine2_OnLoadCFG ISpSREngine2_OnUnloadCFG
            ISpSREngineSite_Read ISpSREngineSite_DataAvailable ISpSREngineSite_SetBufferNotifySize ISpSREngineSite_ParseFromTransitions ISpSREngineSite_Recognition ISpSREngineSite_AddEvent ISpSREngineSite_Synchronize ISpSREngineSite_GetWordInfo ISpSREngineSite_SetWordClientContext ISpSREngineSite_GetRuleInfo ISpSREngineSite_SetRuleClientContext ISpSREngineSite_GetStateInfo ISpSREngineSite_GetResource ISpSREngineSite_GetTransitionProperty ISpSREngineSite_IsAlternate ISpSREngineSite_GetMaxAlternates ISpSREngineSite_GetContextMaxAlternates ISpSREngineSite_UpdateRecoPos
            ISpSREngineSite2_AddEventEx ISpSREngineSite2_UpdateRecoPosEx ISpSREngineSite2_GetRuleTransition ISpSREngineSite2_RecognitionEx
            ISpSerializeState_GetSerializedState ISpSerializeState_SetSerializedState
            ISpShortcut_AddShortcut ISpShortcut_RemoveShortcut ISpShortcut_GetShortcuts ISpShortcut_GetGeneration ISpShortcut_GetWordsFromGenerationChange ISpShortcut_GetWords ISpShortcut_GetShortcutsForGeneration ISpShortcut_GetGenerationChange
            ISpStream_SetBaseStream ISpStream_GetBaseStream ISpStream_BindToFile ISpStream_Close
            ISpStreamFormatConverter_SetBaseStream ISpStreamFormatConverter_GetBaseStream ISpStreamFormatConverter_SetFormat ISpStreamFormatConverter_ResetSeekPosition ISpStreamFormatConverter_ScaleConvertedToBaseOffset ISpStreamFormatConverter_ScaleBaseToConvertedOffset
            ISpTTSEngine_Speak ISpTTSEngine_GetOutputFormat
            ISpTTSEngineSite_GetActions ISpTTSEngineSite_Write ISpTTSEngineSite_GetRate ISpTTSEngineSite_GetVolume ISpTTSEngineSite_GetSkipInfo ISpTTSEngineSite_CompleteSkip
            ISpTaskManager_SetThreadPoolInfo ISpTaskManager_GetThreadPoolInfo ISpTaskManager_QueueTask ISpTaskManager_CreateReoccurringTask ISpTaskManager_CreateThreadControl ISpTaskManager_TerminateTask ISpTaskManager_TerminateTaskGroup
            ISpThreadControl_StartThread ISpThreadControl_WaitForThreadDone ISpThreadControl_TerminateThread ISpThreadControl_ThreadHandle ISpThreadControl_ThreadId ISpThreadControl_NotifyEvent ISpThreadControl_WindowHandle ISpThreadControl_ThreadCompleteEvent ISpThreadControl_ExitThreadEvent
            ISpTokenUI_IsUISupported ISpTokenUI_DisplayUI
            ISpTranscript_GetTranscript ISpTranscript_AppendTranscript
            ISpVoice_SetOutput ISpVoice_GetOutputObjectToken ISpVoice_GetOutputStream ISpVoice_Pause ISpVoice_Resume ISpVoice_SetVoice ISpVoice_GetVoice ISpVoice_Speak ISpVoice_SpeakStream ISpVoice_GetStatus ISpVoice_Skip ISpVoice_SetPriority ISpVoice_GetPriority ISpVoice_SetAlertBoundary ISpVoice_GetAlertBoundary ISpVoice_SetRate ISpVoice_GetRate ISpVoice_SetVolume ISpVoice_GetVolume ISpVoice_WaitUntilDone ISpVoice_SetSyncSpeakTimeout ISpVoice_GetSyncSpeakTimeout ISpVoice_SpeakCompleteEvent ISpVoice_IsUISupported ISpVoice_DisplayUI
            ISpXMLRecoResult_GetXMLResult ISpXMLRecoResult_GetXMLErrorInfo
            ISpeechAudio_get_Status ISpeechAudio_get_BufferInfo ISpeechAudio_get_DefaultFormat ISpeechAudio_get_Volume ISpeechAudio_put_Volume ISpeechAudio_get_BufferNotifySize ISpeechAudio_put_BufferNotifySize ISpeechAudio_get_EventHandle ISpeechAudio_SetState
            ISpeechBaseStream_get_Format ISpeechBaseStream_putref_Format ISpeechBaseStream_Read ISpeechBaseStream_Write ISpeechBaseStream_Seek
            IDispatch_GetTypeInfoCount IDispatch_GetTypeInfo IDispatch_GetIDsOfNames IDispatch_Invoke
            ISpeechAudioBufferInfo_get_MinNotification ISpeechAudioBufferInfo_put_MinNotification ISpeechAudioBufferInfo_get_BufferSize ISpeechAudioBufferInfo_put_BufferSize ISpeechAudioBufferInfo_get_EventBias ISpeechAudioBufferInfo_put_EventBias
            ISpeechAudioFormat_get_Type ISpeechAudioFormat_put_Type ISpeechAudioFormat_get_Guid ISpeechAudioFormat_put_Guid ISpeechAudioFormat_GetWaveFormatEx ISpeechAudioFormat_SetWaveFormatEx
            ISpeechAudioStatus_get_FreeBufferSpace ISpeechAudioStatus_get_NonBlockingIO ISpeechAudioStatus_get_State ISpeechAudioStatus_get_CurrentSeekPosition ISpeechAudioStatus_get_CurrentDevicePosition
            ISpeechCustomStream_get_BaseStream ISpeechCustomStream_putref_BaseStream
            ISpeechDataKey_SetBinaryValue ISpeechDataKey_GetBinaryValue ISpeechDataKey_SetStringValue ISpeechDataKey_GetStringValue ISpeechDataKey_SetLongValue ISpeechDataKey_GetLongValue ISpeechDataKey_OpenKey ISpeechDataKey_CreateKey ISpeechDataKey_DeleteKey ISpeechDataKey_DeleteValue ISpeechDataKey_EnumKeys ISpeechDataKey_EnumValues
            ISpeechFileStream_Open ISpeechFileStream_Close
            ISpeechGrammarRule_get_Attributes ISpeechGrammarRule_get_InitialState ISpeechGrammarRule_get_Name ISpeechGrammarRule_get_Id ISpeechGrammarRule_Clear ISpeechGrammarRule_AddResource ISpeechGrammarRule_AddState
            ISpeechGrammarRuleState_get_Rule ISpeechGrammarRuleState_get_Transitions ISpeechGrammarRuleState_AddWordTransition ISpeechGrammarRuleState_AddRuleTransition ISpeechGrammarRuleState_AddSpecialTransition
            ISpeechGrammarRuleStateTransition_get_Type ISpeechGrammarRuleStateTransition_get_Text ISpeechGrammarRuleStateTransition_get_Rule ISpeechGrammarRuleStateTransition_get_Weight ISpeechGrammarRuleStateTransition_get_PropertyName ISpeechGrammarRuleStateTransition_get_PropertyId ISpeechGrammarRuleStateTransition_get_PropertyValue ISpeechGrammarRuleStateTransition_get_NextState
            ISpeechGrammarRuleStateTransitions_get_Count ISpeechGrammarRuleStateTransitions_Item ISpeechGrammarRuleStateTransitions_get__NewEnum
            ISpeechGrammarRules_get_Count ISpeechGrammarRules_FindRule ISpeechGrammarRules_Item ISpeechGrammarRules_get__NewEnum ISpeechGrammarRules_get_Dynamic ISpeechGrammarRules_Add ISpeechGrammarRules_Commit ISpeechGrammarRules_CommitAndSave
            ISpeechLexicon_get_GenerationId ISpeechLexicon_GetWords ISpeechLexicon_AddPronunciation ISpeechLexicon_AddPronunciationByPhoneIds ISpeechLexicon_RemovePronunciation ISpeechLexicon_RemovePronunciationByPhoneIds ISpeechLexicon_GetPronunciations ISpeechLexicon_GetGenerationChange
            ISpeechLexiconPronunciation_get_Type ISpeechLexiconPronunciation_get_LangId ISpeechLexiconPronunciation_get_PartOfSpeech ISpeechLexiconPronunciation_get_PhoneIds ISpeechLexiconPronunciation_get_Symbolic
            ISpeechLexiconPronunciations_get_Count ISpeechLexiconPronunciations_Item ISpeechLexiconPronunciations_get__NewEnum
            ISpeechLexiconWord_get_LangId ISpeechLexiconWord_get_Type ISpeechLexiconWord_get_Word ISpeechLexiconWord_get_Pronunciations
            ISpeechLexiconWords_get_Count ISpeechLexiconWords_Item ISpeechLexiconWords_get__NewEnum
            ISpeechMMSysAudio_get_DeviceId ISpeechMMSysAudio_put_DeviceId ISpeechMMSysAudio_get_LineId ISpeechMMSysAudio_put_LineId ISpeechMMSysAudio_get_MMHandle
            ISpeechMemoryStream_SetData ISpeechMemoryStream_GetData
            ISpeechObjectToken_get_Id ISpeechObjectToken_get_DataKey ISpeechObjectToken_get_Category ISpeechObjectToken_GetDescription ISpeechObjectToken_SetId ISpeechObjectToken_GetAttribute ISpeechObjectToken_CreateInstance ISpeechObjectToken_Remove ISpeechObjectToken_GetStorageFileName ISpeechObjectToken_RemoveStorageFileName ISpeechObjectToken_IsUISupported ISpeechObjectToken_DisplayUI ISpeechObjectToken_MatchesAttributes
            ISpeechObjectTokenCategory_get_Id ISpeechObjectTokenCategory_put_Default ISpeechObjectTokenCategory_get_Default ISpeechObjectTokenCategory_SetId ISpeechObjectTokenCategory_GetDataKey ISpeechObjectTokenCategory_EnumerateTokens
            ISpeechObjectTokens_get_Count ISpeechObjectTokens_Item ISpeechObjectTokens_get__NewEnum
            ISpeechPhoneConverter_get_LanguageId ISpeechPhoneConverter_put_LanguageId ISpeechPhoneConverter_PhoneToId ISpeechPhoneConverter_IdToPhone
            ISpeechPhraseAlternate_get_RecoResult ISpeechPhraseAlternate_get_StartElementInResult ISpeechPhraseAlternate_get_NumberOfElementsInResult ISpeechPhraseAlternate_get_PhraseInfo ISpeechPhraseAlternate_Commit
            ISpeechPhraseAlternates_get_Count ISpeechPhraseAlternates_Item ISpeechPhraseAlternates_get__NewEnum
            ISpeechPhraseElement_get_AudioTimeOffset ISpeechPhraseElement_get_AudioSizeTime ISpeechPhraseElement_get_AudioStreamOffset ISpeechPhraseElement_get_AudioSizeBytes ISpeechPhraseElement_get_RetainedStreamOffset ISpeechPhraseElement_get_RetainedSizeBytes ISpeechPhraseElement_get_DisplayText ISpeechPhraseElement_get_LexicalForm ISpeechPhraseElement_get_Pronunciation ISpeechPhraseElement_get_DisplayAttributes ISpeechPhraseElement_get_RequiredConfidence ISpeechPhraseElement_get_ActualConfidence ISpeechPhraseElement_get_EngineConfidence
            ISpeechPhraseElements_get_Count ISpeechPhraseElements_Item ISpeechPhraseElements_get__NewEnum
            ISpeechPhraseInfo_get_LanguageId ISpeechPhraseInfo_get_GrammarId ISpeechPhraseInfo_get_StartTime ISpeechPhraseInfo_get_AudioStreamPosition ISpeechPhraseInfo_get_AudioSizeBytes ISpeechPhraseInfo_get_RetainedSizeBytes ISpeechPhraseInfo_get_AudioSizeTime ISpeechPhraseInfo_get_Rule ISpeechPhraseInfo_get_Properties ISpeechPhraseInfo_get_Elements ISpeechPhraseInfo_get_Replacements ISpeechPhraseInfo_get_EngineId ISpeechPhraseInfo_get_EnginePrivateData ISpeechPhraseInfo_SaveToMemory ISpeechPhraseInfo_GetText ISpeechPhraseInfo_GetDisplayAttributes
            ISpeechPhraseInfoBuilder_RestorePhraseFromMemory
            ISpeechPhraseProperties_get_Count ISpeechPhraseProperties_Item ISpeechPhraseProperties_get__NewEnum
            ISpeechPhraseProperty_get_Name ISpeechPhraseProperty_get_Id ISpeechPhraseProperty_get_Value ISpeechPhraseProperty_get_FirstElement ISpeechPhraseProperty_get_NumberOfElements ISpeechPhraseProperty_get_EngineConfidence ISpeechPhraseProperty_get_Confidence ISpeechPhraseProperty_get_Parent ISpeechPhraseProperty_get_Children
            ISpeechPhraseReplacement_get_DisplayAttributes ISpeechPhraseReplacement_get_Text ISpeechPhraseReplacement_get_FirstElement ISpeechPhraseReplacement_get_NumberOfElements
            ISpeechPhraseReplacements_get_Count ISpeechPhraseReplacements_Item ISpeechPhraseReplacements_get__NewEnum
            ISpeechPhraseRule_get_Name ISpeechPhraseRule_get_Id ISpeechPhraseRule_get_FirstElement ISpeechPhraseRule_get_NumberOfElements ISpeechPhraseRule_get_Parent ISpeechPhraseRule_get_Children ISpeechPhraseRule_get_Confidence ISpeechPhraseRule_get_EngineConfidence
            ISpeechPhraseRules_get_Count ISpeechPhraseRules_Item ISpeechPhraseRules_get__NewEnum
            ISpeechRecoContext_get_Recognizer ISpeechRecoContext_get_AudioInputInterferenceStatus ISpeechRecoContext_get_RequestedUIType ISpeechRecoContext_putref_Voice ISpeechRecoContext_get_Voice ISpeechRecoContext_put_AllowVoiceFormatMatchingOnNextSet ISpeechRecoContext_get_AllowVoiceFormatMatchingOnNextSet ISpeechRecoContext_put_VoicePurgeEvent ISpeechRecoContext_get_VoicePurgeEvent ISpeechRecoContext_put_EventInterests ISpeechRecoContext_get_EventInterests ISpeechRecoContext_put_CmdMaxAlternates ISpeechRecoContext_get_CmdMaxAlternates ISpeechRecoContext_put_State ISpeechRecoContext_get_State ISpeechRecoContext_put_RetainedAudio ISpeechRecoContext_get_RetainedAudio ISpeechRecoContext_putref_RetainedAudioFormat ISpeechRecoContext_get_RetainedAudioFormat ISpeechRecoContext_Pause ISpeechRecoContext_Resume ISpeechRecoContext_CreateGrammar ISpeechRecoContext_CreateResultFromMemory ISpeechRecoContext_Bookmark ISpeechRecoContext_SetAdaptationData
            ISpeechRecoGrammar_get_Id ISpeechRecoGrammar_get_RecoContext ISpeechRecoGrammar_put_State ISpeechRecoGrammar_get_State ISpeechRecoGrammar_get_Rules ISpeechRecoGrammar_Reset ISpeechRecoGrammar_CmdLoadFromFile ISpeechRecoGrammar_CmdLoadFromObject ISpeechRecoGrammar_CmdLoadFromResource ISpeechRecoGrammar_CmdLoadFromMemory ISpeechRecoGrammar_CmdLoadFromProprietaryGrammar ISpeechRecoGrammar_CmdSetRuleState ISpeechRecoGrammar_CmdSetRuleIdState ISpeechRecoGrammar_DictationLoad ISpeechRecoGrammar_DictationUnload ISpeechRecoGrammar_DictationSetState ISpeechRecoGrammar_SetWordSequenceData ISpeechRecoGrammar_SetTextSelection ISpeechRecoGrammar_IsPronounceable
            ISpeechRecoResult_get_RecoContext ISpeechRecoResult_get_Times ISpeechRecoResult_putref_AudioFormat ISpeechRecoResult_get_AudioFormat ISpeechRecoResult_get_PhraseInfo ISpeechRecoResult_Alternates ISpeechRecoResult_Audio ISpeechRecoResult_SpeakAudio ISpeechRecoResult_SaveToMemory ISpeechRecoResult_DiscardResultInfo
            ISpeechRecoResult2_SetTextFeedback
            ISpeechRecoResultDispatch_get_RecoContext ISpeechRecoResultDispatch_get_Times ISpeechRecoResultDispatch_putref_AudioFormat ISpeechRecoResultDispatch_get_AudioFormat ISpeechRecoResultDispatch_get_PhraseInfo ISpeechRecoResultDispatch_Alternates ISpeechRecoResultDispatch_Audio ISpeechRecoResultDispatch_SpeakAudio ISpeechRecoResultDispatch_SaveToMemory ISpeechRecoResultDispatch_DiscardResultInfo ISpeechRecoResultDispatch_GetXMLResult ISpeechRecoResultDispatch_GetXMLErrorInfo ISpeechRecoResultDispatch_SetTextFeedback
            ISpeechRecoResultTimes_get_StreamTime ISpeechRecoResultTimes_get_Length ISpeechRecoResultTimes_get_TickCount ISpeechRecoResultTimes_get_OffsetFromStart
            ISpeechRecognizer_putref_Recognizer ISpeechRecognizer_get_Recognizer ISpeechRecognizer_put_AllowAudioInputFormatChangesOnNextSet ISpeechRecognizer_get_AllowAudioInputFormatChangesOnNextSet ISpeechRecognizer_putref_AudioInput ISpeechRecognizer_get_AudioInput ISpeechRecognizer_putref_AudioInputStream ISpeechRecognizer_get_AudioInputStream ISpeechRecognizer_get_IsShared ISpeechRecognizer_put_State ISpeechRecognizer_get_State ISpeechRecognizer_get_Status ISpeechRecognizer_putref_Profile ISpeechRecognizer_get_Profile ISpeechRecognizer_EmulateRecognition ISpeechRecognizer_CreateRecoContext ISpeechRecognizer_GetFormat ISpeechRecognizer_SetPropertyNumber ISpeechRecognizer_GetPropertyNumber ISpeechRecognizer_SetPropertyString ISpeechRecognizer_GetPropertyString ISpeechRecognizer_IsUISupported ISpeechRecognizer_DisplayUI ISpeechRecognizer_GetRecognizers ISpeechRecognizer_GetAudioInputs ISpeechRecognizer_GetProfiles
            ISpeechRecognizerStatus_get_AudioStatus ISpeechRecognizerStatus_get_CurrentStreamPosition ISpeechRecognizerStatus_get_CurrentStreamNumber ISpeechRecognizerStatus_get_NumberOfActiveRules ISpeechRecognizerStatus_get_ClsidEngine ISpeechRecognizerStatus_get_SupportedLanguages
            ISpeechResourceLoader_LoadResource ISpeechResourceLoader_GetLocalCopy ISpeechResourceLoader_ReleaseLocalCopy
            ISpeechTextSelectionInformation_put_ActiveOffset ISpeechTextSelectionInformation_get_ActiveOffset ISpeechTextSelectionInformation_put_ActiveLength ISpeechTextSelectionInformation_get_ActiveLength ISpeechTextSelectionInformation_put_SelectionOffset ISpeechTextSelectionInformation_get_SelectionOffset ISpeechTextSelectionInformation_put_SelectionLength ISpeechTextSelectionInformation_get_SelectionLength
            ISpeechVoice_get_Status ISpeechVoice_get_Voice ISpeechVoice_putref_Voice ISpeechVoice_get_AudioOutput ISpeechVoice_putref_AudioOutput ISpeechVoice_get_AudioOutputStream ISpeechVoice_putref_AudioOutputStream ISpeechVoice_get_Rate ISpeechVoice_put_Rate ISpeechVoice_get_Volume ISpeechVoice_put_Volume ISpeechVoice_put_AllowAudioOutputFormatChangesOnNextSet ISpeechVoice_get_AllowAudioOutputFormatChangesOnNextSet ISpeechVoice_get_EventInterests ISpeechVoice_put_EventInterests ISpeechVoice_put_Priority ISpeechVoice_get_Priority ISpeechVoice_put_AlertBoundary ISpeechVoice_get_AlertBoundary ISpeechVoice_put_SynchronousSpeakTimeout ISpeechVoice_get_SynchronousSpeakTimeout ISpeechVoice_Speak ISpeechVoice_SpeakStream ISpeechVoice_Pause ISpeechVoice_Resume ISpeechVoice_Skip ISpeechVoice_GetVoices ISpeechVoice_GetAudioOutputs ISpeechVoice_WaitUntilDone ISpeechVoice_SpeakCompleteEvent ISpeechVoice_IsUISupported ISpeechVoice_DisplayUI
            ISpeechVoiceStatus_get_CurrentStreamNumber ISpeechVoiceStatus_get_LastStreamNumberQueued ISpeechVoiceStatus_get_LastHResult ISpeechVoiceStatus_get_RunningState ISpeechVoiceStatus_get_InputWordPosition ISpeechVoiceStatus_get_InputWordLength ISpeechVoiceStatus_get_InputSentencePosition ISpeechVoiceStatus_get_InputSentenceLength ISpeechVoiceStatus_get_LastBookmark ISpeechVoiceStatus_get_LastBookmarkId ISpeechVoiceStatus_get_PhonemeId ISpeechVoiceStatus_get_VisemeId
            ISpeechWaveFormatEx_get_FormatTag ISpeechWaveFormatEx_put_FormatTag ISpeechWaveFormatEx_get_Channels ISpeechWaveFormatEx_put_Channels ISpeechWaveFormatEx_get_SamplesPerSec ISpeechWaveFormatEx_put_SamplesPerSec ISpeechWaveFormatEx_get_AvgBytesPerSec ISpeechWaveFormatEx_put_AvgBytesPerSec ISpeechWaveFormatEx_get_BlockAlign ISpeechWaveFormatEx_put_BlockAlign ISpeechWaveFormatEx_get_BitsPerSample ISpeechWaveFormatEx_put_BitsPerSample ISpeechWaveFormatEx_get_ExtraData ISpeechWaveFormatEx_put_ExtraData
            ISpeechXMLRecoResult_GetXMLResult ISpeechXMLRecoResult_GetXMLErrorInfo
            Windows.Win32.Media.Speech._ISpPrivateEngineCall.CallEngine Windows.Win32.Media.Speech._ISpPrivateEngineCall.CallEngineEx
        """,
    },
    "tests/windows_media_format_com_contracts_api.rs": {
        "windows_media_format_com_contract_vtables_dispatch_all_methods": """
            INSNetSourceCreator_Initialize INSNetSourceCreator_CreateNetSource INSNetSourceCreator_GetNetSourceProperties INSNetSourceCreator_GetNetSourceSharedNamespace INSNetSourceCreator_GetNetSourceAdminInterface INSNetSourceCreator_GetNumProtocolsSupported INSNetSourceCreator_GetProtocolName INSNetSourceCreator_Shutdown
            INSSBuffer_GetLength INSSBuffer_SetLength INSSBuffer_GetMaxLength INSSBuffer_GetBuffer INSSBuffer_GetBufferAndLength
            INSSBuffer2_GetSampleProperties INSSBuffer2_SetSampleProperties
            INSSBuffer3_SetProperty INSSBuffer3_GetProperty
            INSSBuffer4_GetPropertyCount INSSBuffer4_GetPropertyByIndex
            IWMAddressAccess_GetAccessEntryCount IWMAddressAccess_GetAccessEntry IWMAddressAccess_AddAccessEntry IWMAddressAccess_RemoveAccessEntry
            IWMAddressAccess2_GetAccessEntryEx IWMAddressAccess2_AddAccessEntryEx
            IWMAuthorizer_GetCertCount IWMAuthorizer_GetCert IWMAuthorizer_GetSharedData
            IWMBackupRestoreProps_GetPropCount IWMBackupRestoreProps_GetPropByIndex IWMBackupRestoreProps_GetPropByName IWMBackupRestoreProps_SetProp IWMBackupRestoreProps_RemoveProp IWMBackupRestoreProps_RemoveAllProps
            IWMBandwidthSharing_GetType IWMBandwidthSharing_SetType IWMBandwidthSharing_GetBandwidth IWMBandwidthSharing_SetBandwidth
            IWMStreamList_GetStreams IWMStreamList_AddStream IWMStreamList_RemoveStream
            IWMClientConnections_GetClientCount IWMClientConnections_GetClientProperties
            IWMClientConnections2_GetClientInfo
            IWMCodecInfo_GetCodecInfoCount IWMCodecInfo_GetCodecFormatCount IWMCodecInfo_GetCodecFormat
            IWMCodecInfo2_GetCodecName IWMCodecInfo2_GetCodecFormatDesc
            IWMCodecInfo3_GetCodecFormatProp IWMCodecInfo3_GetCodecProp IWMCodecInfo3_SetCodecEnumerationSetting IWMCodecInfo3_GetCodecEnumerationSetting
            IWMCredentialCallback_AcquireCredentials
            IWMDRMEditor_GetDRMProperty
            IWMDRMMessageParser_ParseRegistrationReqMsg IWMDRMMessageParser_ParseLicenseRequestMsg
            IWMDRMReader_AcquireLicense IWMDRMReader_CancelLicenseAcquisition IWMDRMReader_Individualize IWMDRMReader_CancelIndividualization IWMDRMReader_MonitorLicenseAcquisition IWMDRMReader_CancelMonitorLicenseAcquisition IWMDRMReader_SetDRMProperty IWMDRMReader_GetDRMProperty
            IWMDRMReader2_SetEvaluateOutputLevelLicenses IWMDRMReader2_GetPlayOutputLevels IWMDRMReader2_GetCopyOutputLevels IWMDRMReader2_TryNextLicense
            IWMDRMReader3_GetInclusionList
            IWMDRMTranscryptionManager_CreateTranscryptor
            IWMDRMTranscryptor_Initialize IWMDRMTranscryptor_Seek IWMDRMTranscryptor_Read IWMDRMTranscryptor_Close
            IWMDRMTranscryptor2_SeekEx IWMDRMTranscryptor2_ZeroAdjustTimestamps IWMDRMTranscryptor2_GetSeekStartTime IWMDRMTranscryptor2_GetDuration
            IWMDRMWriter_GenerateKeySeed IWMDRMWriter_GenerateKeyID IWMDRMWriter_GenerateSigningKeyPair IWMDRMWriter_SetDRMAttribute
            IWMDRMWriter2_SetWMDRMNetEncryption
            IWMDRMWriter3_SetProtectStreamSamples
            IWMDeviceRegistration_RegisterDevice IWMDeviceRegistration_UnregisterDevice IWMDeviceRegistration_GetRegistrationStats IWMDeviceRegistration_GetFirstRegisteredDevice IWMDeviceRegistration_GetNextRegisteredDevice IWMDeviceRegistration_GetRegisteredDeviceByID
            IWMGetSecureChannel_GetPeerSecureChannelInterface
            IWMHeaderInfo_GetAttributeCount IWMHeaderInfo_GetAttributeByIndex IWMHeaderInfo_GetAttributeByName IWMHeaderInfo_SetAttribute IWMHeaderInfo_GetMarkerCount IWMHeaderInfo_GetMarker IWMHeaderInfo_AddMarker IWMHeaderInfo_RemoveMarker IWMHeaderInfo_GetScriptCount IWMHeaderInfo_GetScript IWMHeaderInfo_AddScript IWMHeaderInfo_RemoveScript
            IWMHeaderInfo2_GetCodecInfoCount IWMHeaderInfo2_GetCodecInfo
            IWMHeaderInfo3_GetAttributeCountEx IWMHeaderInfo3_GetAttributeIndices IWMHeaderInfo3_GetAttributeByIndexEx IWMHeaderInfo3_ModifyAttribute IWMHeaderInfo3_AddAttribute IWMHeaderInfo3_DeleteAttribute IWMHeaderInfo3_AddCodecInfo
            IWMIStreamProps_GetProperty
            IWMImageInfo_GetImageCount IWMImageInfo_GetImage
            IWMIndexer_StartIndexing IWMIndexer_Cancel
            IWMIndexer2_Configure
            IWMInputMediaProps_GetConnectionName IWMInputMediaProps_GetGroupName
            IWMMediaProps_GetType IWMMediaProps_GetMediaType IWMMediaProps_SetMediaType
            IWMLanguageList_GetLanguageCount IWMLanguageList_GetLanguageDetails IWMLanguageList_AddLanguageByRFC1766String
            IWMLicenseBackup_BackupLicenses IWMLicenseBackup_CancelLicenseBackup
            IWMLicenseRestore_RestoreLicenses IWMLicenseRestore_CancelLicenseRestore
            IWMLicenseRevocationAgent_GetLRBChallenge IWMLicenseRevocationAgent_ProcessLRB
            IWMMetadataEditor_Open IWMMetadataEditor_Close IWMMetadataEditor_Flush
            IWMMetadataEditor2_OpenEx
            IWMMutualExclusion_GetType IWMMutualExclusion_SetType
            IWMMutualExclusion2_GetName IWMMutualExclusion2_SetName IWMMutualExclusion2_GetRecordCount IWMMutualExclusion2_AddRecord IWMMutualExclusion2_RemoveRecord IWMMutualExclusion2_GetRecordName IWMMutualExclusion2_SetRecordName IWMMutualExclusion2_GetStreamsForRecord IWMMutualExclusion2_AddStreamForRecord IWMMutualExclusion2_RemoveStreamForRecord
            IWMOutputMediaProps_GetStreamGroupName IWMOutputMediaProps_GetConnectionName
            IWMPacketSize_GetMaxPacketSize IWMPacketSize_SetMaxPacketSize
            IWMPacketSize2_GetMinPacketSize IWMPacketSize2_SetMinPacketSize
            IWMPlayerHook_PreDecode
            IWMPlayerTimestampHook_MapTimestamp
            IWMProfile_GetVersion IWMProfile_GetName IWMProfile_SetName IWMProfile_GetDescription IWMProfile_SetDescription IWMProfile_GetStreamCount IWMProfile_GetStream IWMProfile_GetStreamByNumber IWMProfile_RemoveStream IWMProfile_RemoveStreamByNumber IWMProfile_AddStream IWMProfile_ReconfigStream IWMProfile_CreateNewStream IWMProfile_GetMutualExclusionCount IWMProfile_GetMutualExclusion IWMProfile_RemoveMutualExclusion IWMProfile_AddMutualExclusion IWMProfile_CreateNewMutualExclusion
            IWMProfile2_GetProfileID
            IWMProfile3_GetStorageFormat IWMProfile3_SetStorageFormat IWMProfile3_GetBandwidthSharingCount IWMProfile3_GetBandwidthSharing IWMProfile3_RemoveBandwidthSharing IWMProfile3_AddBandwidthSharing IWMProfile3_CreateNewBandwidthSharing IWMProfile3_GetStreamPrioritization IWMProfile3_SetStreamPrioritization IWMProfile3_RemoveStreamPrioritization IWMProfile3_CreateNewStreamPrioritization IWMProfile3_GetExpectedPacketCount
            IWMProfileManager_CreateEmptyProfile IWMProfileManager_LoadProfileByID IWMProfileManager_LoadProfileByData IWMProfileManager_SaveProfile IWMProfileManager_GetSystemProfileCount IWMProfileManager_LoadSystemProfile
            IWMProfileManager2_GetSystemProfileVersion IWMProfileManager2_SetSystemProfileVersion
            IWMProfileManagerLanguage_GetUserLanguageID IWMProfileManagerLanguage_SetUserLanguageID
            IWMPropertyVault_GetPropertyCount IWMPropertyVault_GetPropertyByName IWMPropertyVault_SetProperty IWMPropertyVault_GetPropertyByIndex IWMPropertyVault_CopyPropertiesFrom IWMPropertyVault_Clear
            IWMProximityDetection_StartDetection
            IWMReader_Open IWMReader_Close IWMReader_GetOutputCount IWMReader_GetOutputProps IWMReader_SetOutputProps IWMReader_GetOutputFormatCount IWMReader_GetOutputFormat IWMReader_Start IWMReader_Stop IWMReader_Pause IWMReader_Resume
            IWMReaderAccelerator_GetCodecInterface IWMReaderAccelerator_Notify
            IWMReaderAdvanced_SetUserProvidedClock IWMReaderAdvanced_GetUserProvidedClock IWMReaderAdvanced_DeliverTime IWMReaderAdvanced_SetManualStreamSelection IWMReaderAdvanced_GetManualStreamSelection IWMReaderAdvanced_SetStreamsSelected IWMReaderAdvanced_GetStreamSelected IWMReaderAdvanced_SetReceiveSelectionCallbacks IWMReaderAdvanced_GetReceiveSelectionCallbacks IWMReaderAdvanced_SetReceiveStreamSamples IWMReaderAdvanced_GetReceiveStreamSamples IWMReaderAdvanced_SetAllocateForOutput IWMReaderAdvanced_GetAllocateForOutput IWMReaderAdvanced_SetAllocateForStream IWMReaderAdvanced_GetAllocateForStream IWMReaderAdvanced_GetStatistics IWMReaderAdvanced_SetClientInfo IWMReaderAdvanced_GetMaxOutputSampleSize IWMReaderAdvanced_GetMaxStreamSampleSize IWMReaderAdvanced_NotifyLateDelivery
            IWMReaderAdvanced2_SetPlayMode IWMReaderAdvanced2_GetPlayMode IWMReaderAdvanced2_GetBufferProgress IWMReaderAdvanced2_GetDownloadProgress IWMReaderAdvanced2_GetSaveAsProgress IWMReaderAdvanced2_SaveFileAs IWMReaderAdvanced2_GetProtocolName IWMReaderAdvanced2_StartAtMarker IWMReaderAdvanced2_GetOutputSetting IWMReaderAdvanced2_SetOutputSetting IWMReaderAdvanced2_Preroll IWMReaderAdvanced2_SetLogClientID IWMReaderAdvanced2_GetLogClientID IWMReaderAdvanced2_StopBuffering IWMReaderAdvanced2_OpenStream
            IWMReaderAdvanced3_StopNetStreaming IWMReaderAdvanced3_StartAtPosition
            IWMReaderAdvanced4_GetLanguageCount IWMReaderAdvanced4_GetLanguage IWMReaderAdvanced4_GetMaxSpeedFactor IWMReaderAdvanced4_IsUsingFastCache IWMReaderAdvanced4_AddLogParam IWMReaderAdvanced4_SendLogParams IWMReaderAdvanced4_CanSaveFileAs IWMReaderAdvanced4_CancelSaveFileAs IWMReaderAdvanced4_GetURL
            IWMReaderAdvanced5_SetPlayerHook
            IWMReaderAdvanced6_SetProtectStreamSamples
            IWMReaderAllocatorEx_AllocateForStreamEx IWMReaderAllocatorEx_AllocateForOutputEx
            IWMReaderCallback_OnSample
            IWMStatusCallback_OnStatus
            IWMReaderCallbackAdvanced_OnStreamSample IWMReaderCallbackAdvanced_OnTime IWMReaderCallbackAdvanced_OnStreamSelection IWMReaderCallbackAdvanced_OnOutputPropsChanged IWMReaderCallbackAdvanced_AllocateForStream IWMReaderCallbackAdvanced_AllocateForOutput
            IWMReaderNetworkConfig_GetBufferingTime IWMReaderNetworkConfig_SetBufferingTime IWMReaderNetworkConfig_GetUDPPortRanges IWMReaderNetworkConfig_SetUDPPortRanges IWMReaderNetworkConfig_GetProxySettings IWMReaderNetworkConfig_SetProxySettings IWMReaderNetworkConfig_GetProxyHostName IWMReaderNetworkConfig_SetProxyHostName IWMReaderNetworkConfig_GetProxyPort IWMReaderNetworkConfig_SetProxyPort IWMReaderNetworkConfig_GetProxyExceptionList IWMReaderNetworkConfig_SetProxyExceptionList IWMReaderNetworkConfig_GetProxyBypassForLocal IWMReaderNetworkConfig_SetProxyBypassForLocal IWMReaderNetworkConfig_GetForceRerunAutoProxyDetection IWMReaderNetworkConfig_SetForceRerunAutoProxyDetection IWMReaderNetworkConfig_GetEnableMulticast IWMReaderNetworkConfig_SetEnableMulticast IWMReaderNetworkConfig_GetEnableHTTP IWMReaderNetworkConfig_SetEnableHTTP IWMReaderNetworkConfig_GetEnableUDP IWMReaderNetworkConfig_SetEnableUDP IWMReaderNetworkConfig_GetEnableTCP IWMReaderNetworkConfig_SetEnableTCP IWMReaderNetworkConfig_ResetProtocolRollover IWMReaderNetworkConfig_GetConnectionBandwidth IWMReaderNetworkConfig_SetConnectionBandwidth IWMReaderNetworkConfig_GetNumProtocolsSupported IWMReaderNetworkConfig_GetSupportedProtocolName IWMReaderNetworkConfig_AddLoggingUrl IWMReaderNetworkConfig_GetLoggingUrl IWMReaderNetworkConfig_GetLoggingUrlCount IWMReaderNetworkConfig_ResetLoggingUrlList
            IWMReaderNetworkConfig2_GetEnableContentCaching IWMReaderNetworkConfig2_SetEnableContentCaching IWMReaderNetworkConfig2_GetEnableFastCache IWMReaderNetworkConfig2_SetEnableFastCache IWMReaderNetworkConfig2_GetAcceleratedStreamingDuration IWMReaderNetworkConfig2_SetAcceleratedStreamingDuration IWMReaderNetworkConfig2_GetAutoReconnectLimit IWMReaderNetworkConfig2_SetAutoReconnectLimit IWMReaderNetworkConfig2_GetEnableResends IWMReaderNetworkConfig2_SetEnableResends IWMReaderNetworkConfig2_GetEnableThinning IWMReaderNetworkConfig2_SetEnableThinning IWMReaderNetworkConfig2_GetMaxNetPacketSize
            IWMReaderPlaylistBurn_InitPlaylistBurn IWMReaderPlaylistBurn_GetInitResults IWMReaderPlaylistBurn_Cancel IWMReaderPlaylistBurn_EndPlaylistBurn
            IWMReaderStreamClock_GetTime IWMReaderStreamClock_SetTimer IWMReaderStreamClock_KillTimer
            IWMReaderTimecode_GetTimecodeRangeCount IWMReaderTimecode_GetTimecodeRangeBounds
            IWMReaderTypeNegotiation_TryOutputProps
            IWMRegisterCallback_Advise IWMRegisterCallback_Unadvise
            IWMRegisteredDevice_GetDeviceSerialNumber IWMRegisteredDevice_GetDeviceCertificate IWMRegisteredDevice_GetDeviceType IWMRegisteredDevice_GetAttributeCount IWMRegisteredDevice_GetAttributeByIndex IWMRegisteredDevice_GetAttributeByName IWMRegisteredDevice_SetAttributeByName IWMRegisteredDevice_Approve IWMRegisteredDevice_IsValid IWMRegisteredDevice_IsApproved IWMRegisteredDevice_IsWmdrmCompliant IWMRegisteredDevice_IsOpened IWMRegisteredDevice_Open IWMRegisteredDevice_Close
            IWMSBufferAllocator_AllocateBuffer IWMSBufferAllocator_AllocatePageSizeBuffer
            IWMSInternalAdminNetSource_Initialize IWMSInternalAdminNetSource_GetNetSourceCreator IWMSInternalAdminNetSource_SetCredentials IWMSInternalAdminNetSource_GetCredentials IWMSInternalAdminNetSource_DeleteCredentials IWMSInternalAdminNetSource_GetCredentialFlags IWMSInternalAdminNetSource_SetCredentialFlags IWMSInternalAdminNetSource_FindProxyForURL IWMSInternalAdminNetSource_RegisterProxyFailure IWMSInternalAdminNetSource_ShutdownProxyContext IWMSInternalAdminNetSource_IsUsingIE
            IWMSInternalAdminNetSource2_SetCredentialsEx IWMSInternalAdminNetSource2_GetCredentialsEx IWMSInternalAdminNetSource2_DeleteCredentialsEx IWMSInternalAdminNetSource2_FindProxyForURLEx
            IWMSInternalAdminNetSource3_GetNetSourceCreator2 IWMSInternalAdminNetSource3_FindProxyForURLEx2 IWMSInternalAdminNetSource3_RegisterProxyFailure2 IWMSInternalAdminNetSource3_ShutdownProxyContext2 IWMSInternalAdminNetSource3_IsUsingIE2 IWMSInternalAdminNetSource3_SetCredentialsEx2 IWMSInternalAdminNetSource3_GetCredentialsEx2
            IWMSecureChannel_WMSC_AddCertificate IWMSecureChannel_WMSC_AddSignature IWMSecureChannel_WMSC_Connect IWMSecureChannel_WMSC_IsConnected IWMSecureChannel_WMSC_Disconnect IWMSecureChannel_WMSC_GetValidCertificate IWMSecureChannel_WMSC_Encrypt IWMSecureChannel_WMSC_Decrypt IWMSecureChannel_WMSC_Lock IWMSecureChannel_WMSC_Unlock IWMSecureChannel_WMSC_SetSharedData
            IWMStreamConfig_GetStreamType IWMStreamConfig_GetStreamNumber IWMStreamConfig_SetStreamNumber IWMStreamConfig_GetStreamName IWMStreamConfig_SetStreamName IWMStreamConfig_GetConnectionName IWMStreamConfig_SetConnectionName IWMStreamConfig_GetBitrate IWMStreamConfig_SetBitrate IWMStreamConfig_GetBufferWindow IWMStreamConfig_SetBufferWindow
            IWMStreamConfig2_GetTransportType IWMStreamConfig2_SetTransportType IWMStreamConfig2_AddDataUnitExtension IWMStreamConfig2_GetDataUnitExtensionCount IWMStreamConfig2_GetDataUnitExtension IWMStreamConfig2_RemoveAllDataUnitExtensions
            IWMStreamConfig3_GetLanguage IWMStreamConfig3_SetLanguage
            IWMStreamPrioritization_GetPriorityRecords IWMStreamPrioritization_SetPriorityRecords
            IWMSyncReader_Open IWMSyncReader_Close IWMSyncReader_SetRange IWMSyncReader_SetRangeByFrame IWMSyncReader_GetNextSample IWMSyncReader_SetStreamsSelected IWMSyncReader_GetStreamSelected IWMSyncReader_SetReadStreamSamples IWMSyncReader_GetReadStreamSamples IWMSyncReader_GetOutputSetting IWMSyncReader_SetOutputSetting IWMSyncReader_GetOutputCount IWMSyncReader_GetOutputProps IWMSyncReader_SetOutputProps IWMSyncReader_GetOutputFormatCount IWMSyncReader_GetOutputFormat IWMSyncReader_GetOutputNumberForStream IWMSyncReader_GetStreamNumberForOutput IWMSyncReader_GetMaxOutputSampleSize IWMSyncReader_GetMaxStreamSampleSize IWMSyncReader_OpenStream
            IWMSyncReader2_SetRangeByTimecode IWMSyncReader2_SetRangeByFrameEx IWMSyncReader2_SetAllocateForOutput IWMSyncReader2_GetAllocateForOutput IWMSyncReader2_SetAllocateForStream IWMSyncReader2_GetAllocateForStream
            IWMVideoMediaProps_GetMaxKeyFrameSpacing IWMVideoMediaProps_SetMaxKeyFrameSpacing IWMVideoMediaProps_GetQuality IWMVideoMediaProps_SetQuality
            IWMWatermarkInfo_GetWatermarkEntryCount IWMWatermarkInfo_GetWatermarkEntry
            IWMWriter_SetProfileByID IWMWriter_SetProfile IWMWriter_SetOutputFilename IWMWriter_GetInputCount IWMWriter_GetInputProps IWMWriter_SetInputProps IWMWriter_GetInputFormatCount IWMWriter_GetInputFormat IWMWriter_BeginWriting IWMWriter_EndWriting IWMWriter_AllocateSample IWMWriter_WriteSample IWMWriter_Flush
            IWMWriterAdvanced_GetSinkCount IWMWriterAdvanced_GetSink IWMWriterAdvanced_AddSink IWMWriterAdvanced_RemoveSink IWMWriterAdvanced_WriteStreamSample IWMWriterAdvanced_SetLiveSource IWMWriterAdvanced_IsRealTime IWMWriterAdvanced_GetWriterTime IWMWriterAdvanced_GetStatistics IWMWriterAdvanced_SetSyncTolerance IWMWriterAdvanced_GetSyncTolerance
            IWMWriterAdvanced2_GetInputSetting IWMWriterAdvanced2_SetInputSetting
            IWMWriterAdvanced3_GetStatisticsEx IWMWriterAdvanced3_SetNonBlocking
            IWMWriterFileSink_Open
            IWMWriterSink_OnHeader IWMWriterSink_IsRealTime IWMWriterSink_AllocateDataUnit IWMWriterSink_OnDataUnit IWMWriterSink_OnEndWriting
            IWMWriterFileSink2_Start IWMWriterFileSink2_Stop IWMWriterFileSink2_IsStopped IWMWriterFileSink2_GetFileDuration IWMWriterFileSink2_GetFileSize IWMWriterFileSink2_Close IWMWriterFileSink2_IsClosed
            IWMWriterFileSink3_SetAutoIndexing IWMWriterFileSink3_GetAutoIndexing IWMWriterFileSink3_SetControlStream IWMWriterFileSink3_GetMode IWMWriterFileSink3_OnDataUnitEx IWMWriterFileSink3_SetUnbufferedIO IWMWriterFileSink3_GetUnbufferedIO IWMWriterFileSink3_CompleteOperations
            IWMWriterNetworkSink_SetMaximumClients IWMWriterNetworkSink_GetMaximumClients IWMWriterNetworkSink_SetNetworkProtocol IWMWriterNetworkSink_GetNetworkProtocol IWMWriterNetworkSink_GetHostURL IWMWriterNetworkSink_Open IWMWriterNetworkSink_Disconnect IWMWriterNetworkSink_Close
            IWMWriterPostView_SetPostViewCallback IWMWriterPostView_SetReceivePostViewSamples IWMWriterPostView_GetReceivePostViewSamples IWMWriterPostView_GetPostViewProps IWMWriterPostView_SetPostViewProps IWMWriterPostView_GetPostViewFormatCount IWMWriterPostView_GetPostViewFormat IWMWriterPostView_SetAllocateForPostView IWMWriterPostView_GetAllocateForPostView
            IWMWriterPostViewCallback_OnPostViewSample IWMWriterPostViewCallback_AllocateForPostView
            IWMWriterPreprocess_GetMaxPreprocessingPasses IWMWriterPreprocess_SetNumPreprocessingPasses IWMWriterPreprocess_BeginPreprocessingPass IWMWriterPreprocess_PreprocessSample IWMWriterPreprocess_EndPreprocessingPass
            IWMWriterPushSink_Connect IWMWriterPushSink_Disconnect IWMWriterPushSink_EndSession
        """,
    },
}

# Test sources may use a newer SDK header spelling than the pinned metadata
# package. Keep these source-to-catalog name aliases explicit and one-way.
NATIVE_API_ALIASES = {
    "IDxcUtils_GetBlobAsUtf16": "IDxcUtils_GetBlobAsWide",
    "IDxcBlobWide_GetStringPointer": "IDxcBlobUtf16_GetStringPointer",
    "IDxcBlobWide_GetStringLength": "IDxcBlobUtf16_GetStringLength",
}


def snapshot(repo, ref, root):
    git = ["git", "--no-optional-locks", "-C", str(repo)]

    def read(*cmd):
        return subprocess.check_output([*git, *cmd]).decode("utf8").strip()

    sha = read("rev-parse", "--verify", "--end-of-options", ref + "^{commit}")
    suites = set(windows.RULES) | {
        line
        for line in read("show", sha + ":spec/calls-suites.txt").splitlines()
        if line and not line.startswith("#")
    }
    paths = ["runner", "calls", "shirusu.rev", "spec/calls-suites.txt"]

    def tracked(path):
        return subprocess.run(
            [*git, "cat-file", "-e", f"{sha}:{path}"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode == 0

    for source in sorted(NATIVE_API_TESTS):
        if tracked(source):
            paths.append(source)
    for probe in sorted(set(windows.PROBE_RULES) | set(windows.MARKER_PROBES) | set(windows.X86_PROBES)):
        candidates = [f"probes/src/{probe}{suffix}" for suffix in (".c", "_data.h", ".rc")]
        candidates += [f"probes/{name}" for name in windows.PROBE_COMMON]
        arches = ("32",) if probe in windows.X86_PROBES else ("32", "64")
        candidates += [f"golden/probes/{probe}-{arch}" for arch in arches]
        paths.extend(path for path in candidates if tracked(path))
    for suite in sorted(suites):
        path = f"cases/{suite}.txt"
        data = read("show", sha + ":" + path)
        paths.append(path)
        paths.extend(f"golden/{suite}-{arch}" for arch in windows.architectures(data))
    with subprocess.Popen([*git, "archive", sha, *paths], stdout=subprocess.PIPE) as proc:
        with tarfile.open(fileobj=proc.stdout, mode="r|") as files:
            files.extractall(root, filter="data")
        while proc.stdout.read(1024 * 1024):
            pass
        if proc.wait():
            raise RuntimeError("git archive failed")
    return sha


def csv_file(out, name, cols, rows):
    with (out / (name + ".csv")).open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(cols.split())
        for row in rows:
            writer.writerow(
                ["'" + x if isinstance(x, str) and x.startswith(("=", "+", "-", "@")) else x for x in row]
            )


def api_id(k):
    ns, t, name = k
    return (ns + "." if ns else "") + (t + "." if t and t != "Apis" else "") + name


def test_presence(cat):
    """Return reviewed case rules and explicitly registered native API test calls."""
    rows = []
    for suite, rules in sorted(windows.RULES.items()):
        for rule in rules:
            test_name, selector, symbols = rule[:3]
            for symbol in symbols.split():
                matches = cat.resolve(symbol)
                key = next(iter(matches)) if len(matches) == 1 else None
                rows.append(
                    (
                        api_id(key) if key else "",
                        symbol,
                        "windows-case",
                        f"cases/{suite}.txt",
                        suite,
                        test_name,
                        selector,
                        "resolved" if key else "ambiguous" if matches else "unmapped",
                    )
                )

    for source, tests in sorted(NATIVE_API_TESTS.items()):
        for test_name, symbols in sorted(tests.items()):
            for symbol in symbols.split():
                catalog_symbol = NATIVE_API_ALIASES.get(symbol, symbol)
                matches = cat.resolve(catalog_symbol)
                if len(matches) != 1:
                    found = ", ".join(sorted(api_id(key) for key in matches)) or "no catalog match"
                    raise ValueError(
                        f"Native API test registry {source} {symbol} "
                        f"(catalog name {catalog_symbol}): {found}"
                    )
                rows.append(
                    (
                        api_id(next(iter(matches))),
                        symbol,
                        "native-integration",
                        source,
                        "",
                        test_name,
                        "",
                        "resolved",
                    )
                )
    return rows


def test_sources_by_api(presence, root):
    """Group test-presence entries by catalog API and distinct source file."""
    grouped = defaultdict(dict)
    for api, symbol, source_type, source, suite, test_name, selector, resolution in presence:
        if not api:
            continue
        item = grouped[api].setdefault(
            source,
            {
                "source": source,
                "source_type": source_type,
                "link": source if (root / source).is_file() else "",
                "tests": [],
            },
        )
        detail = {
            "suite": suite,
            "test_name": test_name,
            "selector": selector,
            "symbol": symbol,
        }
        if detail not in item["tests"]:
            item["tests"].append(detail)
    return {
        api: [
            {
                **source,
                "tests": sorted(
                    source["tests"],
                    key=lambda x: (x["suite"], x["test_name"], x["selector"], x["symbol"]),
                ),
            }
            for _, source in sorted(sources.items())
        ]
        for api, sources in grouped.items()
    }


def state(src, modes):
    if {"golden", "same"} & set(modes):
        return 4
    if modes:
        return 3
    if "call" in src or "pointer" in src:
        return 2
    return 1 if "lookup" in src else 0


def generate(root, sha, metadata, out, base=None):
    for suite in windows.RULES:
        modules = RUNNER.get(suite, suite)
        if isinstance(modules, str):
            modules = (modules,)
        reviewed = REVIEWED.get(suite)
        for module in modules:
            expected = reviewed.get(module) if isinstance(reviewed, dict) else reviewed
            expected = expected or REVIEWED.get(module)
            if expected is None:
                raise ValueError(f"Review Windows result bindings for runner/{module}.c")
            if hashlib.sha256((root / "runner" / (module + ".c")).read_bytes()).hexdigest() != expected:
                raise ValueError(f"Review Windows result bindings for changed runner/{module}.c")
    with metadata.open(encoding="utf8") as f:
        cat = catalog.Catalog(f)
    if len(cat.entries) != PIN["names"] or sum(x[3] for x in cat.entries.values()) != PIN["definitions"]:
        raise ValueError("metadata definition count changed")
    cat.scan(root)
    evidence, checks, stats = windows.collect(root, cat)
    presence = test_presence(cat)
    presence_sources = test_sources_by_api(presence, root)
    out.mkdir(exist_ok=True, parents=True)
    modes = defaultdict(lambda: defaultdict(list))
    details = defaultdict(list)
    examples = []
    depth = defaultdict(lambda: defaultdict(set))
    for (k, arch, mode), (num, suite, case, cmd, loc, gold, result, cases) in sorted(evidence.items()):
        modes[k][arch].append(mode)
        depth[k][arch] |= cases
        examples.append((api_id(k), arch, mode, num, len(cases), suite, case, cmd, loc, gold, result))
        details[api_id(k)].append([arch, mode, num, case, cmd, loc, gold, result])
    csv_file(
        out,
        "windows-evidence",
        "id arch mode occurrences cases sample_suite sample_case input record golden sample_result",
        examples,
    )
    csv_file(
        out,
        "windows-inputs",
        "suite_arch input_cases output_cases eligible_complete_cases exit_status "
        "excluded_crash_case unrun_input_cases runner_sha256 stdout_sha256 calls_sha256",
        checks,
    )
    csv_file(
        out,
        "api-tests",
        "id symbol source_type source suite test_name selector resolution",
        presence,
    )
    presence_summary = {
        "rows": len(presence),
        "resolved_api_names": len({r[0] for r in presence if r[0]}),
        "case_rows": sum(r[2] == "windows-case" for r in presence),
        "case_api_names": len({r[0] for r in presence if r[2] == "windows-case" and r[0]}),
        "case_suites": len({r[4] for r in presence if r[2] == "windows-case"}),
        "case_unresolved_symbols": len(
            {r[1] for r in presence if r[2] == "windows-case" and not r[0]}
        ),
        "native_rows": sum(r[2] == "native-integration" for r in presence),
        "native_api_names": len(
            {r[0] for r in presence if r[2] == "native-integration" and r[0]}
        ),
        "native_sources": len(
            {r[3] for r in presence if r[2] == "native-integration"}
        ),
    }
    rows, flat, gaps = [], [], []
    groups = defaultdict(Counter)

    def arch_modes(k, a):
        return "+".join(sorted(modes[k][a]))

    for k, (file, dll, export, count) in sorted(cat.entries.items()):
        ns, t, name = k
        group = ns.removeprefix("Windows.Win32.")
        typ = "" if t == "Apis" else t
        kind = "method" if typ else "function"
        src = cat.source.get(k, {})
        loc = src.get("call") or src.get("pointer") or src.get("lookup", "")
        a, b = arch_modes(k, "32"), arch_modes(k, "64")
        both = all(state({}, modes[k][arch]) == 4 for arch in ("32", "64"))
        status = state(src, modes[k]["32"] + modes[k]["64"])
        for scope in ["all", kind, "ns." + group, "family." + group.split(".")[0]]:
            g = groups[scope]
            g["total"] += 1
            g["windows"] += int(status == 4)
            g["both"] += int(both)
            g["trace"] += int("same" in (modes[k]["32"] + modes[k]["64"]))
            g["golden"] += int("golden" in (modes[k]["32"] + modes[k]["64"]))
            g["any"] += int(status > 0)
            g["source"] += int(bool(src))
            g["call_only"] += int(status == 2)
            g["lookup_only"] += int(status == 1)
            g["partial_only"] += int(status == 3)
            g["no_hit"] += int(status == 0)
        api = api_id(k)
        test_sources = presence_sources.get(api, [])
        if state({}, modes[k]["32"]) != 4:
            gaps.append((api, TAGS[status], int(bool(test_sources)), loc, a, sha))
        rows.append(
            [group, typ, name, dll, status, a, b, loc, count, bool(test_sources), len(test_sources), test_sources]
        )
        flat.append([
            api_id(k), kind, ns, typ, name, dll, export, count, TAGS[status], a, b,
            len(depth[k]["32"]), len(depth[k]["64"]), loc, file, sha,
        ])
    csv_file(
        out,
        "windows-api",
        "id kind namespace interface name dll entry_point definitions status x86 x64 x86_cases x64_cases runner metadata commit",
        flat,
    )
    csv_file(
        out,
        "unobserved-x86",
        "id status registered runner x86 commit",
        gaps,
    )
    csv_file(
        out,
        "unmapped",
        "symbol reason source x86 x64",
        (
            (s, reason, loc, arch_modes(("", "", s), "32"), arch_modes(("", "", s), "64"))
            for s, (reason, loc) in sorted(cat.extra.items())
        ),
    )
    cols = "total windows both trace golden source any call_only lookup_only partial_only no_hit"
    csv_file(
        out,
        "coverage",
        "scope " + cols + " windows_pct any_pct",
        (
            (
                k,
                *(v[x] for x in cols.split()),
                round(100 * v["windows"] / v["total"], 5),
                round(100 * v["any"] / v["total"], 5),
            )
            for k, v in sorted(groups.items())
        ),
    )
    distribution = Counter()
    for k in cat.entries:
        if state(cat.source.get(k, {}), modes[k]["32"] + modes[k]["64"]) != 4:
            continue
        n = len(depth[k]["32"] | depth[k]["64"])
        distribution["1" if n == 1 else "2-4" if n <= 4 else "5+"] += 1
    summary = dict(
        commit=sha,
        metadata=VERSION,
        unmapped_candidates=len(cat.extra),
        groups=groups,
        behavioral_depth=distribution,
        trace_quality=stats,
        inspected_arch_suites=len(checks),
        test_presence=presence_summary,
    )
    (out / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf8")
    page = (HERE / "view.html").read_text(encoding="utf8")
    payload = json.dumps(
        dict(
            rows=rows,
            tags=TAGS,
            details=details,
            version=VERSION,
            sha=sha,
            base=BASE + sha + "/",
        ),
        ensure_ascii=False,
        separators=(",", ":"),
    ).replace("<", r"\u003c")
    (out / "index.html").write_text(page.replace("/*LEDGER*/", payload), encoding="utf8")
    lines = [
        "## Win32 API coverage",
        "",
        f"Win32Metadata {VERSION} · kikizake {sha[:12]} · {len(checks)} suite / architecture pairs",
        "",
        "| Scope | API names | Windows results | Both architectures | Including source candidates | No match |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for scope in ("all", "function", "method", "family.Graphics", "ns.Graphics.Gdi"):
        g = groups[scope]
        pct = 100 * g["windows"] / g["total"]
        lines.append(
            f"| {scope} | {g['total']:,} | {g['windows']:,} ({pct:.3f}%) | "
            f"{g['both']:,} | {g['any']:,} | {g['no_hit']:,} |"
        )
    lines += [
        "",
        "| Behavioral depth | APIs |",
        "|---|---:|",
        f"| observed in 1 distinct case | {distribution['1']:,} |",
        f"| observed in 2-4 distinct cases | {distribution['2-4']:,} |",
        f"| observed in 5 or more distinct cases | {distribution['5+']:,} |",
        "",
        "Windows results count names with at least one attributed observation. The behavioral "
        "depth counts the distinct recorded cases exercising each observed name (either "
        "architecture, x86_cases and x64_cases in windows-api.csv): an observation rate says "
        "nothing about how much of a name's behavior the recordings cover, and neither figure "
        "measures model agreement or proof coverage.",
        f"The **windows-api-ledger** artifact includes the offline index, CSV files and "
        f"{len(cat.extra)} unmapped candidates outside the denominator.",
        "",
        "### Test presence (not Windows results)",
        "",
        f"`api-tests.csv` lists {presence_summary['resolved_api_names']:,} catalog API names "
        f"with source-level test presence: {presence_summary['case_api_names']:,} names in "
        f"{presence_summary['case_suites']:,} reviewed case suites "
        f"({presence_summary['case_rows']:,} case-rule/API entries), and "
        f"{presence_summary['native_api_names']:,} names in "
        f"{presence_summary['native_sources']:,} native integration-test source files "
        f"({presence_summary['native_rows']:,} explicit API-call entries). "
        f"{presence_summary['case_unresolved_symbols']:,} additional case-rule symbols do "
        "not resolve in the pinned metadata catalog.",
        "This inventory means only that a reviewed case rule or registered native test source "
        "names the API. It is not a passing test result, a Windows observation, or evidence "
        "of correctness; it does not change the Windows result statuses or observation floor.",
    ]
    report = "\n".join(lines) + "\n"
    print(report)
    (out / "summary.md").write_text(report, encoding="utf8")
    observed = sorted(
        f"{api_id(k)} {arch}"
        for k, by_arch in modes.items()
        if k in cat.entries
        for arch, kinds in by_arch.items()
        if state({}, kinds) == 4
    )
    (out / "observed.txt").write_text("\n".join(observed) + "\n", encoding="utf8")
    check_floor(observed, (HERE / "observed.txt").read_text(encoding="utf8").splitlines())
    if base is not None:
        try:
            before = subprocess.check_output(
                ["git", "--no-optional-locks", "-C", str(ROOT), "show", base + ":tools/api-ledger/observed.txt"],
                stderr=subprocess.DEVNULL,
                encoding="utf8",
            ).splitlines()
        except subprocess.CalledProcessError:
            print(f"note: no observed.txt at the base revision {base[:12]}; the floor starts here")
        else:
            check_floor(observed, before)


def check_floor(observed, required):
    lost = sorted(set(required) - set(observed))
    if lost:
        raise ValueError("Lost Windows observations:\n" + "\n".join(lost))


if __name__ == "__main__":
    import sys

    if sys.argv[1:2] == ["external"]:
        import external

        sys.exit(external.main(sys.argv[2:]))
    parser = argparse.ArgumentParser()
    parser.add_argument("--metadata", type=Path, required=True)
    parser.add_argument("--base", help="base revision whose Windows observations must survive")
    a = parser.parse_args()
    with tempfile.TemporaryDirectory() as d:
        sha = snapshot(ROOT, "HEAD", Path(d))
        generate(Path(d), sha, a.metadata, REPORT, a.base)
