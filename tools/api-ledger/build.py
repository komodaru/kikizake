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
    "d2d": "0c5bba989b6422f907e475ff53b014e070c5c26c3c643bf9d1f78a706992229a",
    "d3d9": "499b43e2513278496aaf2835e19bb7fbea8cf7adb4cc4b69ff3fe2eddfb43b58",
    "d3d9draw": "af80dad94b0174e2da1f84433143184fbf55e6fd434ef39f49f74bf771053823",
    "d3d9video": "af80dad94b0174e2da1f84433143184fbf55e6fd434ef39f49f74bf771053823",
    "d3d11": "2c10383a4295f42054fc86571c875d4ee80c45ebed091f1692c1a197d1dbbccb",
    "d3d12": "11689ff20f777ee4c572cc8699c67b7be117de3a04f4626a02bca533a965aecb",
    "d3d12root": "d9d7697e96b4f8db831c63edf9789e5081eb301ccec3e598f7e3ec4c68784652",
    "d3dres": "6ac7d289cf336414b004ce6eb99d4352e9f137c1af485baf91299c1b5166f4ec",
    "d3d7": "6c1809b97adc9916badb81db0d0c1aad5c1ee34b84a12a5733d16da2b34f22fb",
    "d3dx9": "bdeb56a67ab15064ba815e46ceb45fca03877ab5f686b954ffce786e110f2f7d",
    "dcomp": "bc0efda1e28a630db369d3f9bec6152f1108889ab8659462bbefc19e9679a485",
    "dsound": "ca3c23bcd9fcc284208b5c664f279cf6b8c97b15681696f9f82dcd337bacc75f",
    "xaudio2": "ea080964d3b4021041a54a64946d4a15de311f20e351b51e03347b563b2d0a86",
    "d3dsync": "db51013d98a0587ff203b683de3c0eae995e8f7217ee595e28d5ea2fb2599e49",
    "ddraw": "bb99a6313e649acc0f52c705f2775e254e25a36da2cda83e04ce159ee157f50c",
    "dwrite": "da236504875dc8c8a25400e35e1281761b97452b1c7e93d4095e8e7b2647c01c",
    "dxgi": "4ae12c10f8fa9b2f73e3b8a173a967bce8438536938e4973c13b7c0c39e7d14a",
    "ntcase": "ad3a908853d6c5a73ce32382e1262c6891f41ca1fee626d522f93cd3f5452264",
    "ntstr": "d843ee13046be98bb40741edb47fbb360a0aad3051b117109400f0f3cde6988f",
    "opengl": "ea397c72a239dfc2f819a3996ecca6bbc249e45fd6f371d21450b38ea503544f",
    "wic": "9d147018fa59c10d22ba0b28150abb31f302f70eb64dc2663ffd2b87484aaf63",
    "wicimage": "6293c6b0d55126786928398657d390763253748dadc9582e7953fab1cb079a4c",
}

# Suites whose operations live in another module (the executor links every module).
RUNNER = {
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
    "tests/windows_ad_convert_api.rs": {
        "allocator_and_string_memory_lifecycle": """
            AllocADsMem AllocADsStr FreeADsMem FreeADsStr ReallocADsMem ReallocADsStr
        """,
        "binary_data_encode_decode_roundtrip": """
            ADsDecodeBinaryData ADsEncodeBinaryData FreeADsMem
        """,
        "last_error_thread_machinery": """
            ADsGetLastError ADsSetLastError
        """,
        "rdn_quoting_and_mangling_pure_parsing": """
            DsIsMangledDnW DsIsMangledRdnValueA DsIsMangledRdnValueW DsUnquoteRdnValueA
            DsUnquoteRdnValueW
        """,
        "spn_composition_pure_machinery": """
            DsMakeSpnA DsMakeSpnW
        """,
    },
    "tests/windows_ad_parse_api.rs": {
        "rdn_quote_roundtrip_and_mangled_crack": """
            DsCrackUnquotedMangledRdnA DsCrackUnquotedMangledRdnW DsQuoteRdnValueA DsQuoteRdnValueW
            DsUnquoteRdnValueW
        """,
        "spn_compose_crack_roundtrip": """
            DsClientMakeSpnForTargetServerA DsClientMakeSpnForTargetServerW DsCrackSpn2A
            DsCrackSpn2W DsCrackSpn3W DsCrackSpn4W DsCrackSpnA DsCrackSpnW DsMakeSpnW
        """,
        "spn_generation_and_subnet_validation": """
            DsFreePasswordCredentials DsFreeSpnArrayA DsFreeSpnArrayW DsGetSpnA DsGetSpnW
            DsMakePasswordCredentialsA DsMakePasswordCredentialsW DsValidateSubnetNameA
            DsValidateSubnetNameW
        """,
    },
    "tests/windows_ad_rpc_api.rs": {
        "bind_lifecycle_honest_failures": """
            DsBindA DsBindByInstanceA DsBindByInstanceW DsBindToISTGA DsBindToISTGW
            DsBindW DsBindWithCredA DsBindWithCredW DsBindWithSpnA DsBindWithSpnExA
            DsBindWithSpnExW DsBindWithSpnW DsBindingSetTimeout DsUnBindA DsUnBindW
        """,
        "dc_location_honest_failures": """
            DsAddressToSiteNamesA DsAddressToSiteNamesExA DsAddressToSiteNamesExW DsAddressToSiteNamesW
            DsGetDcCloseW DsGetDcNameA DsGetDcNameW DsGetDcNextW DsGetDcOpenA DsGetDcOpenW
            DsGetDcSiteCoverageA DsGetDcSiteCoverageW
        """,
        "directory_operation_surfaces_honest_failures": """
            DsAddSidHistoryA DsAddSidHistoryW DsCrackNamesA DsCrackNamesW DsFreeNameResultW
            DsFreeSchemaGuidMapA DsFreeSchemaGuidMapW DsGetDomainControllerInfoA DsGetDomainControllerInfoW
            DsInheritSecurityIdentityA DsInheritSecurityIdentityW DsListDomainsInSiteA
            DsListDomainsInSiteW DsListInfoForServerA DsListInfoForServerW DsListRolesA
            DsListRolesW DsListServersForDomainInSiteA DsListServersForDomainInSiteW
            DsListServersInSiteA DsListServersInSiteW DsListSitesA DsListSitesW DsMapSchemaGuidsA
            DsMapSchemaGuidsW DsRemoveDsDomainA DsRemoveDsDomainW DsRemoveDsServerA
            DsRemoveDsServerW DsServerRegisterSpnA DsServerRegisterSpnW DsWriteAccountSpnW
        """,
        "replication_surfaces_honest_failures": """
            DsReplicaAddA DsReplicaAddW DsReplicaConsistencyCheck DsReplicaDelA DsReplicaDelW
            DsReplicaFreeInfo DsReplicaGetInfo2W DsReplicaGetInfoW DsReplicaModifyA
            DsReplicaModifyW DsReplicaSyncA DsReplicaSyncAllA DsReplicaSyncAllW DsReplicaSyncW
            DsReplicaUpdateRefsA DsReplicaUpdateRefsW DsReplicaVerifyObjectsA DsReplicaVerifyObjectsW
        """,
    },
    "tests/windows_ad_final_api.rs": {
        "machine_role_and_sitename_genuine_interrogation": """
            DsGetSiteNameA DsGetSiteNameW DsIsMangledDnA DsRoleFreeMemory DsRoleGetPrimaryDomainInformation
        """,
        "rdn_key_value_parsing_pure": """
            DsGetRdnW
        """,
        "security_descriptor_conversion_roundtrip": """
            BinarySDToSecurityDescriptor SecurityDescriptorToBinarySD
        """,
        "trust_and_cost_surfaces_honest_failures": """
            ADsGetObject ADsOpenObject DsDeregisterDnsHostRecordsA DsDeregisterDnsHostRecordsW
            DsEnumerateDomainTrustsA DsEnumerateDomainTrustsW DsFreeDomainControllerInfoA
            DsFreeDomainControllerInfoW DsFreeNameResultA DsGetDcNextA DsGetForestTrustInformationW
            DsMergeForestTrustInformationW DsQuerySitesByCostA DsQuerySitesByCostW DsQuerySitesFree
            DsWriteAccountSpnA
        """,
        "variant_array_and_conversion_machinery": """
            ADsBuildEnumerator ADsBuildVarArrayInt ADsBuildVarArrayStr ADsEnumerateNext
            ADsFreeEnumerator AdsFreeAdsValues AdsTypeToPropVariant PropVariantToAdsType
        """,
    },
    "tests/windows_ad_ui_api.rs": {
        "adsprop_helpers_honest_validation": """
            ADsPropCheckIfWritable ADsPropCreateNotifyObj ADsPropGetInitInfo ADsPropSendErrorMessage
            ADsPropSetHwnd ADsPropSetHwndWithTitle ADsPropShowErrorDialog
        """,
        "container_browse_dialog_documented": """
            DsBrowseForContainerA DsBrowseForContainerW
        """,
        "friendly_class_name_and_icon_genuine": """
            DsGetFriendlyClassName DsGetIcon
        """,
    },
    "tests/windows_a11y_api.rs": {
        "a11y_role_text_positive": """
            GetRoleTextW
        """,
        "a11y_shape_child": """
            UiaNodeRelease UiaRaiseActiveTextPositionChangedEvent UiaSetFocus
        """,
        "a11y_state_text_positive": """
            GetStateTextW
        """,
        "a11y_validation_surface_exact": """
            AccNotifyTouchInteraction AccSetRunningUtilityState AccessibleChildren
            AccessibleObjectFromEvent AccessibleObjectFromPoint AccessibleObjectFromWindow
            CreateStdAccessibleObject CreateStdAccessibleProxyA CreateStdAccessibleProxyW
            DockPattern_SetDockPosition ExpandCollapsePattern_Collapse ExpandCollapsePattern_Expand
            GridPattern_GetItem InvokePattern_Invoke ItemContainerPattern_FindItemByProperty
            LegacyIAccessiblePattern_DoDefaultAction LegacyIAccessiblePattern_GetIAccessible
            LegacyIAccessiblePattern_Select LegacyIAccessiblePattern_SetValue LresultFromObject
            MultipleViewPattern_GetViewName MultipleViewPattern_SetCurrentView ObjectFromLresult
            RangeValuePattern_SetValue ScrollItemPattern_ScrollIntoView ScrollPattern_Scroll
            ScrollPattern_SetScrollPercent SelectionItemPattern_AddToSelection
            SelectionItemPattern_RemoveFromSelection SelectionItemPattern_Select
            SynchronizedInputPattern_Cancel SynchronizedInputPattern_StartListening
            TextPattern_GetSelection TextPattern_GetVisibleRanges TextPattern_RangeFromChild
            TextPattern_RangeFromPoint TextPattern_get_DocumentRange
            TextPattern_get_SupportedTextSelection TextRange_AddToSelection TextRange_Clone
            TextRange_Compare TextRange_CompareEndpoints TextRange_ExpandToEnclosingUnit
            TextRange_FindAttribute TextRange_FindText TextRange_GetAttributeValue
            TextRange_GetBoundingRectangles TextRange_GetChildren TextRange_GetEnclosingElement
            TextRange_GetText TextRange_Move TextRange_MoveEndpointByRange TextRange_MoveEndpointByUnit
            TextRange_RemoveFromSelection TextRange_ScrollIntoView TextRange_Select TogglePattern_Toggle
            TransformPattern_Move TransformPattern_Resize TransformPattern_Rotate UiaAddEvent
            UiaDisconnectProvider UiaEventAddWindow UiaEventRemoveWindow UiaFind UiaGetPatternProvider
            UiaGetPropertyValue UiaGetReservedMixedAttributeValue UiaGetReservedNotSupportedValue
            UiaGetRootNode UiaGetRuntimeId UiaGetUpdatedCache UiaHPatternObjectFromVariant
            UiaHTextRangeFromVariant UiaHUiaNodeFromVariant UiaHostProviderFromHwnd
            UiaIAccessibleFromProvider UiaNavigate UiaNodeFromFocus UiaNodeFromHandle UiaNodeFromPoint
            UiaNodeFromProvider UiaProviderForNonClient UiaProviderFromIAccessible
            UiaRaiseAsyncContentLoadedEvent UiaRaiseAutomationEvent
            UiaRaiseAutomationPropertyChangedEvent UiaRaiseChangesEvent UiaRaiseNotificationEvent
            UiaRaiseStructureChangedEvent UiaRaiseTextEditTextChangedEvent UiaRemoveEvent
            ValuePattern_SetValue VirtualizedItemPattern_Realize WindowFromAccessibleObject
            WindowPattern_Close WindowPattern_SetWindowVisualState WindowPattern_WaitForInputIdle
        """,
        "a11y_validation_surface_positional": """
            GetOleaccVersionInfo GetRoleTextA GetStateTextA IsWinEventHookInstalled NotifyWinEvent
            RegisterPointerInputTarget RegisterPointerInputTargetEx SetWinEventHook
            UiaClientsAreListening UiaDisconnectAllProviders UiaGetErrorDescription
            UiaHasServerSideProvider UiaLookupId UiaPatternRelease UiaRegisterProviderCallback
            UiaReturnRawElementProvider UiaTextRangeRelease UnhookWinEvent UnregisterPointerInputTarget
            UnregisterPointerInputTargetEx
        """,
    },
    "tests/windows_audio_acm2_api.rs": {
        "filter_surfaces_genuine": """
            acmDriverClose acmDriverEnum acmDriverOpen acmFilterDetailsA acmFilterDetailsW
            acmFilterEnumA acmFilterEnumW acmFilterTagDetailsA acmFilterTagDetailsW
            acmFilterTagEnumA acmFilterTagEnumW
        """,
        "format_tag_enumeration_genuine": """
            acmDriverClose acmDriverEnum acmDriverOpen acmFormatDetailsA acmFormatDetailsW
            acmFormatEnumA acmFormatEnumW acmFormatTagDetailsA acmFormatTagDetailsW
            acmFormatTagEnumA acmFormatTagEnumW acmGetVersion
        """,
        "stream_reset_and_driver_validation": """
            acmDriverAddA acmDriverAddW acmDriverRemove acmFilterChooseA acmFilterChooseW
            acmFormatChooseA acmFormatChooseW acmStreamClose acmStreamOpen acmStreamReset
        """,
    },
    "tests/windows_audio_acm_api.rs": {
        "conversion_stream_genuine_endtoend": """
            acmStreamClose acmStreamConvert acmStreamMessage acmStreamOpen acmStreamPrepareHeader
            acmStreamSize acmStreamUnprepareHeader
        """,
        "driver_enumeration_genuine": """
            acmDriverClose acmDriverDetailsA acmDriverDetailsW acmDriverEnum acmDriverID
            acmDriverMessage acmDriverOpen acmDriverPriority acmMetrics
        """,
        "format_enumeration_and_suggestion_genuine": """
            acmDriverClose acmDriverEnum acmDriverOpen acmFormatDetailsA acmFormatDetailsW
            acmFormatSuggest
        """,
    },
    "tests/windows_audio_midi_api.rs": {
        "midiin_and_aux_honest_surfaces": """
            auxGetDevCapsW auxGetNumDevs auxGetVolume auxOutMessage auxSetVolume midiConnect
            midiDisconnect midiInAddBuffer midiInClose midiInGetDevCapsA midiInGetDevCapsW
            midiInGetErrorTextA midiInGetErrorTextW midiInGetID midiInGetNumDevs midiInMessage
            midiInOpen midiInPrepareHeader midiInReset midiInStart midiInStop midiInUnprepareHeader
        """,
        "midiout_device_and_messages_genuine": """
            midiOutCacheDrumPatches midiOutCachePatches midiOutClose midiOutGetDevCapsA
            midiOutGetDevCapsW midiOutGetErrorTextA midiOutGetErrorTextW midiOutGetID
            midiOutGetNumDevs midiOutGetVolume midiOutLongMsg midiOutMessage midiOutOpen
            midiOutPrepareHeader midiOutReset midiOutSetVolume midiOutShortMsg
            midiOutUnprepareHeader
        """,
        "midistream_lifecycle_genuine": """
            midiOutPrepareHeader midiOutUnprepareHeader midiStreamClose midiStreamOpen
            midiStreamOut midiStreamPause midiStreamPosition midiStreamProperty midiStreamRestart
            midiStreamStop
        """,
    },
    "tests/windows_audio_misc_api.rs": {
        "activation_and_com_validation": """
            ActivateAudioInterfaceAsync CoRegisterMessageFilter auxGetDevCapsA mixerClose
            mixerGetLineControlsA mixerGetLineInfoW mixerOpen
        """,
        "audio_state_monitors_genuine": """
            CreateCaptureAudioStateMonitor CreateCaptureAudioStateMonitorForCategory
            CreateCaptureAudioStateMonitorForCategoryAndDeviceId
            CreateCaptureAudioStateMonitorForCategoryAndDeviceRole CreateRenderAudioStateMonitor
            CreateRenderAudioStateMonitorForCategory
            CreateRenderAudioStateMonitorForCategoryAndDeviceId
            CreateRenderAudioStateMonitorForCategoryAndDeviceRole
        """,
        "playsound_genuine_wav_playback": """
            PlaySoundA PlaySoundW sndPlaySoundA sndPlaySoundW
        """,
    },
    "tests/windows_audio_mixer_wavein_api.rs": {
        "mixer_topology_enumeration_genuine": """
            mixerClose mixerGetControlDetailsA mixerGetControlDetailsW mixerGetDevCapsA
            mixerGetDevCapsW mixerGetID mixerGetLineControlsW mixerGetLineInfoA mixerGetLineInfoW
            mixerGetNumDevs mixerMessage mixerOpen mixerSetControlDetails
        """,
        "wavein_capture_lifecycle_genuine": """
            waveInAddBuffer waveInClose waveInGetDevCapsA waveInGetDevCapsW waveInGetErrorTextA
            waveInGetErrorTextW waveInGetID waveInGetNumDevs waveInGetPosition waveInMessage
            waveInOpen waveInPrepareHeader waveInReset waveInStart waveInStop waveInUnprepareHeader
        """,
        "waveout_id_resolution_genuine": """
            waveOutBreakLoop waveOutClose waveOutGetID waveOutOpen
        """,
    },
    "tests/windows_audio_waveout_api.rs": {
        "device_enumeration_genuine": """
            waveOutGetDevCapsA waveOutGetDevCapsW waveOutGetErrorTextA waveOutGetErrorTextW
            waveOutGetNumDevs
        """,
        "playback_lifecycle_genuine_endtoend": """
            waveOutClose waveOutGetPitch waveOutGetPlaybackRate waveOutGetPosition waveOutGetVolume
            waveOutMessage waveOutOpen waveOutPause waveOutPrepareHeader waveOutReset
            waveOutRestart waveOutSetPitch waveOutSetPlaybackRate waveOutSetVolume
            waveOutUnprepareHeader waveOutWrite
        """,
        "waveout_open_validation_honest": """
            waveOutOpen
        """,
    },
    "tests/windows_ais_api.rs": {
        "ais_record_lifecycle_positive": """
            MsiCloseHandle MsiCreateRecord MsiRecordGetStringA MsiRecordSetStringA
        """,
        "ais_shape_child": """
            CreateActCtxA CreateActCtxW GetDeltaInfoA GetDeltaInfoB GetDeltaInfoW
        """,
        "ais_validation_surface_exact": """
            CreateDeltaA CreateDeltaB CreateDeltaW MsiAdvertiseProductA MsiAdvertiseProductExA
            MsiAdvertiseProductExW MsiAdvertiseProductW MsiAdvertiseScriptA MsiAdvertiseScriptW
            MsiApplyMultiplePatchesA MsiApplyMultiplePatchesW MsiApplyPatchA MsiApplyPatchW
            MsiBeginTransactionA MsiBeginTransactionW MsiCollectUserInfoA MsiCollectUserInfoW
            MsiConfigureFeatureA MsiConfigureFeatureW MsiConfigureProductA MsiConfigureProductExA
            MsiConfigureProductExW MsiConfigureProductW MsiCreateTransformSummaryInfoA
            MsiCreateTransformSummaryInfoW MsiDatabaseApplyTransformA MsiDatabaseApplyTransformW
            MsiDatabaseCommit MsiDatabaseExportA MsiDatabaseExportW MsiDatabaseGenerateTransformA
            MsiDatabaseGenerateTransformW MsiDatabaseGetPrimaryKeysA MsiDatabaseGetPrimaryKeysW
            MsiDatabaseImportA MsiDatabaseImportW MsiDatabaseIsTablePersistentA
            MsiDatabaseIsTablePersistentW MsiDatabaseMergeA MsiDatabaseMergeW MsiDatabaseOpenViewA
            MsiDatabaseOpenViewW MsiDetermineApplicablePatchesA MsiDetermineApplicablePatchesW
            MsiDeterminePatchSequenceA MsiDeterminePatchSequenceW MsiDoActionA MsiDoActionW
            MsiEnableUIPreview MsiEndTransaction MsiEnumClientsA MsiEnumClientsExA MsiEnumClientsExW
            MsiEnumClientsW MsiEnumComponentCostsA MsiEnumComponentCostsW MsiEnumComponentQualifiersA
            MsiEnumComponentQualifiersW MsiEnumComponentsA MsiEnumComponentsExA MsiEnumComponentsExW
            MsiEnumComponentsW MsiEnumFeaturesA MsiEnumFeaturesW MsiEnumPatchesA MsiEnumPatchesExA
            MsiEnumPatchesExW MsiEnumPatchesW MsiEnumProductsA MsiEnumProductsExA MsiEnumProductsExW
            MsiEnumProductsW MsiEnumRelatedProductsA MsiEnumRelatedProductsW MsiEvaluateConditionA
            MsiEvaluateConditionW MsiExtractPatchXMLDataA MsiExtractPatchXMLDataW MsiFormatRecordA
            MsiFormatRecordW MsiGetComponentPathA MsiGetComponentPathExA MsiGetComponentPathExW
            MsiGetComponentPathW MsiGetComponentStateA MsiGetComponentStateW MsiGetDatabaseState
            MsiGetFeatureCostA MsiGetFeatureCostW MsiGetFeatureInfoA MsiGetFeatureInfoW
            MsiGetFeatureStateA MsiGetFeatureStateW MsiGetFeatureUsageA MsiGetFeatureUsageW
            MsiGetFeatureValidStatesA MsiGetFeatureValidStatesW MsiGetFileHashA MsiGetFileHashW
            MsiGetFileSignatureInformationA MsiGetFileSignatureInformationW MsiGetFileVersionA
            MsiGetFileVersionW MsiGetLanguage MsiGetPatchInfoA MsiGetPatchInfoExA MsiGetPatchInfoExW
            MsiGetPatchInfoW MsiGetProductCodeA MsiGetProductCodeW MsiGetProductInfoA
            MsiGetProductInfoExA MsiGetProductInfoExW MsiGetProductInfoFromScriptA
            MsiGetProductInfoFromScriptW MsiGetProductInfoW MsiGetProductPropertyA
            MsiGetProductPropertyW MsiGetPropertyA MsiGetPropertyW MsiGetShortcutTargetA
            MsiGetShortcutTargetW MsiGetSourcePathA MsiGetSourcePathW MsiGetSummaryInformationA
            MsiGetSummaryInformationW MsiGetTargetPathA MsiGetTargetPathW MsiGetUserInfoA
            MsiGetUserInfoW MsiInstallMissingComponentA MsiInstallMissingComponentW
            MsiInstallMissingFileA MsiInstallMissingFileW MsiInstallProductA MsiInstallProductW
            MsiIsProductElevatedA MsiIsProductElevatedW MsiJoinTransaction MsiLocateComponentA
            MsiLocateComponentW MsiNotifySidChangeA MsiNotifySidChangeW MsiOpenDatabaseA
            MsiOpenDatabaseW MsiOpenPackageA MsiOpenPackageExA MsiOpenPackageExW MsiOpenPackageW
            MsiOpenProductA MsiOpenProductW MsiPreviewBillboardA MsiPreviewBillboardW MsiPreviewDialogA
            MsiPreviewDialogW MsiProcessAdvertiseScriptA MsiProcessAdvertiseScriptW MsiProcessMessage
            MsiProvideAssemblyA MsiProvideAssemblyW MsiProvideComponentA MsiProvideComponentW
            MsiProvideQualifiedComponentA MsiProvideQualifiedComponentExA
            MsiProvideQualifiedComponentExW MsiProvideQualifiedComponentW MsiQueryComponentStateA
            MsiQueryComponentStateW MsiQueryFeatureStateA MsiQueryFeatureStateExA
            MsiQueryFeatureStateExW MsiQueryFeatureStateW MsiQueryProductStateA MsiQueryProductStateW
            MsiRecordClearData MsiRecordGetFieldCount MsiRecordGetInteger MsiRecordGetStringW
            MsiRecordReadStream MsiRecordSetInteger MsiRecordSetStreamA MsiRecordSetStreamW
            MsiRecordSetStringW MsiReinstallFeatureA MsiReinstallFeatureW MsiReinstallProductA
            MsiReinstallProductW MsiRemovePatchesA MsiRemovePatchesW MsiSequenceA MsiSequenceW
            MsiSetComponentStateA MsiSetComponentStateW MsiSetFeatureAttributesA
            MsiSetFeatureAttributesW MsiSetFeatureStateA MsiSetFeatureStateW MsiSetInstallLevel
            MsiSetMode MsiSetPropertyA MsiSetPropertyW MsiSetTargetPathA MsiSetTargetPathW
            MsiSourceListAddMediaDiskA MsiSourceListAddMediaDiskW MsiSourceListAddSourceA
            MsiSourceListAddSourceExA MsiSourceListAddSourceExW MsiSourceListAddSourceW
            MsiSourceListClearAllA MsiSourceListClearAllExA MsiSourceListClearAllExW
            MsiSourceListClearAllW MsiSourceListClearMediaDiskA MsiSourceListClearMediaDiskW
            MsiSourceListClearSourceA MsiSourceListClearSourceW MsiSourceListEnumMediaDisksA
            MsiSourceListEnumMediaDisksW MsiSourceListEnumSourcesA MsiSourceListEnumSourcesW
            MsiSourceListForceResolutionA MsiSourceListForceResolutionExA
            MsiSourceListForceResolutionExW MsiSourceListForceResolutionW MsiSourceListGetInfoA
            MsiSourceListGetInfoW MsiSourceListSetInfoA MsiSourceListSetInfoW MsiSummaryInfoGetPropertyA
            MsiSummaryInfoGetPropertyCount MsiSummaryInfoGetPropertyW MsiSummaryInfoPersist
            MsiSummaryInfoSetPropertyA MsiSummaryInfoSetPropertyW MsiUseFeatureA MsiUseFeatureExA
            MsiUseFeatureExW MsiUseFeatureW MsiVerifyDiskSpace MsiVerifyPackageA MsiVerifyPackageW
            MsiViewClose MsiViewExecute MsiViewFetch MsiViewGetColumnInfo MsiViewGetErrorA
            MsiViewGetErrorW MsiViewModify
        """,
        "ais_validation_surface_positional": """
            AddRefActCtx ApplyDeltaGetReverseB ApplyDeltaProvidedB ApplyDeltaW ApplyPatchToFileA
            ApplyPatchToFileByBuffers ApplyPatchToFileByHandles ApplyPatchToFileByHandlesEx
            ApplyPatchToFileExA ApplyPatchToFileExW ApplyPatchToFileW CreatePatchFileA
            CreatePatchFileByHandles CreatePatchFileByHandlesEx CreatePatchFileExA CreatePatchFileExW
            CreatePatchFileW DeltaNormalizeProvidedB ExtractPatchHeaderToFileA
            ExtractPatchHeaderToFileByHandles ExtractPatchHeaderToFileW FindActCtxSectionGuid
            FindActCtxSectionStringA FindActCtxSectionStringW GetCurrentActCtx GetDeltaSignatureA
            GetDeltaSignatureB GetDeltaSignatureW GetFilePatchSignatureA GetFilePatchSignatureByBuffer
            GetFilePatchSignatureByHandle GetFilePatchSignatureW MsiCloseAllHandles MsiEnableLogA
            MsiEnableLogW MsiGetActiveDatabase MsiGetLastErrorRecord MsiGetMode MsiGetPatchFileListA
            MsiGetPatchFileListW MsiRecordDataSize MsiRecordIsNull MsiSetExternalUIA
            MsiSetExternalUIRecord MsiSetExternalUIW MsiSetInternalUI NormalizeFileForPatchSignature
            QueryActCtxSettingsW QueryActCtxW ReleaseActCtx SfcGetNextProtectedFile SfcIsFileProtected
            SfcIsKeyProtected SfpVerifyFile TestApplyPatchToFileA TestApplyPatchToFileByBuffers
            TestApplyPatchToFileByHandles TestApplyPatchToFileW ZombifyActCtx
        """,
    },
    "tests/windows_ais_api.rs": {
        "ais_record_lifecycle_positive": """
            MsiCloseHandle MsiCreateRecord MsiRecordGetStringA MsiRecordSetStringA
        """,
        "ais_shape_child": """
            CreateActCtxA CreateActCtxW GetDeltaInfoA GetDeltaInfoB GetDeltaInfoW
        """,
        "ais_validation_surface_exact": """
            ActivateActCtx ApplyDeltaA ApplyDeltaB CreateDeltaA CreateDeltaB CreateDeltaW
            DeactivateActCtx DeltaFree MsiAdvertiseProductA MsiAdvertiseProductExA
            MsiAdvertiseProductExW MsiAdvertiseProductW MsiAdvertiseScriptA MsiAdvertiseScriptW
            MsiApplyMultiplePatchesA MsiApplyMultiplePatchesW MsiApplyPatchA MsiApplyPatchW
            MsiBeginTransactionA MsiBeginTransactionW MsiCollectUserInfoA MsiCollectUserInfoW
            MsiConfigureFeatureA MsiConfigureFeatureW MsiConfigureProductA MsiConfigureProductExA
            MsiConfigureProductExW MsiConfigureProductW MsiCreateTransformSummaryInfoA
            MsiCreateTransformSummaryInfoW MsiDatabaseApplyTransformA MsiDatabaseApplyTransformW
            MsiDatabaseCommit MsiDatabaseExportA MsiDatabaseExportW MsiDatabaseGenerateTransformA
            MsiDatabaseGenerateTransformW MsiDatabaseGetPrimaryKeysA MsiDatabaseGetPrimaryKeysW
            MsiDatabaseImportA MsiDatabaseImportW MsiDatabaseIsTablePersistentA
            MsiDatabaseIsTablePersistentW MsiDatabaseMergeA MsiDatabaseMergeW MsiDatabaseOpenViewA
            MsiDatabaseOpenViewW MsiDetermineApplicablePatchesA MsiDetermineApplicablePatchesW
            MsiDeterminePatchSequenceA MsiDeterminePatchSequenceW MsiDoActionA MsiDoActionW
            MsiEnableUIPreview MsiEndTransaction MsiEnumClientsA MsiEnumClientsExA MsiEnumClientsExW
            MsiEnumClientsW MsiEnumComponentCostsA MsiEnumComponentCostsW MsiEnumComponentQualifiersA
            MsiEnumComponentQualifiersW MsiEnumComponentsA MsiEnumComponentsExA MsiEnumComponentsExW
            MsiEnumComponentsW MsiEnumFeaturesA MsiEnumFeaturesW MsiEnumPatchesA MsiEnumPatchesExA
            MsiEnumPatchesExW MsiEnumPatchesW MsiEnumProductsA MsiEnumProductsExA MsiEnumProductsExW
            MsiEnumProductsW MsiEnumRelatedProductsA MsiEnumRelatedProductsW MsiEvaluateConditionA
            MsiEvaluateConditionW MsiExtractPatchXMLDataA MsiExtractPatchXMLDataW MsiFormatRecordA
            MsiFormatRecordW MsiGetComponentPathA MsiGetComponentPathExA MsiGetComponentPathExW
            MsiGetComponentPathW MsiGetComponentStateA MsiGetComponentStateW MsiGetDatabaseState
            MsiGetFeatureCostA MsiGetFeatureCostW MsiGetFeatureInfoA MsiGetFeatureInfoW
            MsiGetFeatureStateA MsiGetFeatureStateW MsiGetFeatureUsageA MsiGetFeatureUsageW
            MsiGetFeatureValidStatesA MsiGetFeatureValidStatesW MsiGetFileHashA MsiGetFileHashW
            MsiGetFileSignatureInformationA MsiGetFileSignatureInformationW MsiGetFileVersionA
            MsiGetFileVersionW MsiGetLanguage MsiGetPatchInfoA MsiGetPatchInfoExA MsiGetPatchInfoExW
            MsiGetPatchInfoW MsiGetProductCodeA MsiGetProductCodeW MsiGetProductInfoA
            MsiGetProductInfoExA MsiGetProductInfoExW MsiGetProductInfoFromScriptA
            MsiGetProductInfoFromScriptW MsiGetProductInfoW MsiGetProductPropertyA
            MsiGetProductPropertyW MsiGetPropertyA MsiGetPropertyW MsiGetShortcutTargetA
            MsiGetShortcutTargetW MsiGetSourcePathA MsiGetSourcePathW MsiGetSummaryInformationA
            MsiGetSummaryInformationW MsiGetTargetPathA MsiGetTargetPathW MsiGetUserInfoA
            MsiGetUserInfoW MsiInstallMissingComponentA MsiInstallMissingComponentW
            MsiInstallMissingFileA MsiInstallMissingFileW MsiInstallProductA MsiInstallProductW
            MsiIsProductElevatedA MsiIsProductElevatedW MsiJoinTransaction MsiLocateComponentA
            MsiLocateComponentW MsiNotifySidChangeA MsiNotifySidChangeW MsiOpenDatabaseA
            MsiOpenDatabaseW MsiOpenPackageA MsiOpenPackageExA MsiOpenPackageExW MsiOpenPackageW
            MsiOpenProductA MsiOpenProductW MsiPreviewBillboardA MsiPreviewBillboardW MsiPreviewDialogA
            MsiPreviewDialogW MsiProcessAdvertiseScriptA MsiProcessAdvertiseScriptW MsiProcessMessage
            MsiProvideAssemblyA MsiProvideAssemblyW MsiProvideComponentA MsiProvideComponentW
            MsiProvideQualifiedComponentA MsiProvideQualifiedComponentExA
            MsiProvideQualifiedComponentExW MsiProvideQualifiedComponentW MsiQueryComponentStateA
            MsiQueryComponentStateW MsiQueryFeatureStateA MsiQueryFeatureStateExA
            MsiQueryFeatureStateExW MsiQueryFeatureStateW MsiQueryProductStateA MsiQueryProductStateW
            MsiRecordClearData MsiRecordGetFieldCount MsiRecordGetInteger MsiRecordGetStringW
            MsiRecordReadStream MsiRecordSetInteger MsiRecordSetStreamA MsiRecordSetStreamW
            MsiRecordSetStringW MsiReinstallFeatureA MsiReinstallFeatureW MsiReinstallProductA
            MsiReinstallProductW MsiRemovePatchesA MsiRemovePatchesW MsiSequenceA MsiSequenceW
            MsiSetComponentStateA MsiSetComponentStateW MsiSetFeatureAttributesA
            MsiSetFeatureAttributesW MsiSetFeatureStateA MsiSetFeatureStateW MsiSetInstallLevel
            MsiSetMode MsiSetPropertyA MsiSetPropertyW MsiSetTargetPathA MsiSetTargetPathW
            MsiSourceListAddMediaDiskA MsiSourceListAddMediaDiskW MsiSourceListAddSourceA
            MsiSourceListAddSourceExA MsiSourceListAddSourceExW MsiSourceListAddSourceW
            MsiSourceListClearAllA MsiSourceListClearAllExA MsiSourceListClearAllExW
            MsiSourceListClearAllW MsiSourceListClearMediaDiskA MsiSourceListClearMediaDiskW
            MsiSourceListClearSourceA MsiSourceListClearSourceW MsiSourceListEnumMediaDisksA
            MsiSourceListEnumMediaDisksW MsiSourceListEnumSourcesA MsiSourceListEnumSourcesW
            MsiSourceListForceResolutionA MsiSourceListForceResolutionExA
            MsiSourceListForceResolutionExW MsiSourceListForceResolutionW MsiSourceListGetInfoA
            MsiSourceListGetInfoW MsiSourceListSetInfoA MsiSourceListSetInfoW MsiSummaryInfoGetPropertyA
            MsiSummaryInfoGetPropertyCount MsiSummaryInfoGetPropertyW MsiSummaryInfoPersist
            MsiSummaryInfoSetPropertyA MsiSummaryInfoSetPropertyW MsiUseFeatureA MsiUseFeatureExA
            MsiUseFeatureExW MsiUseFeatureW MsiVerifyDiskSpace MsiVerifyPackageA MsiVerifyPackageW
            MsiViewClose MsiViewExecute MsiViewFetch MsiViewGetColumnInfo MsiViewGetErrorA
            MsiViewGetErrorW MsiViewModify
        """,
        "ais_validation_surface_positional": """
            AddRefActCtx ApplyDeltaGetReverseB ApplyDeltaProvidedB ApplyDeltaW ApplyPatchToFileA
            ApplyPatchToFileByBuffers ApplyPatchToFileByHandles ApplyPatchToFileByHandlesEx
            ApplyPatchToFileExA ApplyPatchToFileExW ApplyPatchToFileW CreatePatchFileA
            CreatePatchFileByHandles CreatePatchFileByHandlesEx CreatePatchFileExA CreatePatchFileExW
            CreatePatchFileW DeltaNormalizeProvidedB ExtractPatchHeaderToFileA
            ExtractPatchHeaderToFileByHandles ExtractPatchHeaderToFileW FindActCtxSectionGuid
            FindActCtxSectionStringA FindActCtxSectionStringW GetCurrentActCtx GetDeltaSignatureA
            GetDeltaSignatureB GetDeltaSignatureW GetFilePatchSignatureA GetFilePatchSignatureByBuffer
            GetFilePatchSignatureByHandle GetFilePatchSignatureW MsiCloseAllHandles MsiEnableLogA
            MsiEnableLogW MsiGetActiveDatabase MsiGetLastErrorRecord MsiGetMode MsiGetPatchFileListA
            MsiGetPatchFileListW MsiRecordDataSize MsiRecordIsNull MsiSetExternalUIA
            MsiSetExternalUIRecord MsiSetExternalUIW MsiSetInternalUI NormalizeFileForPatchSignature
            QueryActCtxSettingsW QueryActCtxW ReleaseActCtx SfcGetNextProtectedFile SfcIsFileProtected
            SfcIsKeyProtected SfpVerifyFile TestApplyPatchToFileA TestApplyPatchToFileByBuffers
            TestApplyPatchToFileByHandles TestApplyPatchToFileW ZombifyActCtx
        """,
    },
    "tests/windows_alljoyn_api.rs": {
        "alljoyn_surface_is_genuinely_absent_on_this_machine": """
            AllJoynAcceptBusConnection AllJoynCloseBusHandle AllJoynConnectToBus AllJoynCreateBus
            AllJoynEnumEvents AllJoynEventSelect AllJoynReceiveFromBus AllJoynSendToBus QCC_StatusText
            alljoyn_aboutdata_create alljoyn_aboutdata_create_empty alljoyn_aboutdata_create_full
            alljoyn_aboutdata_createfrommsgarg alljoyn_aboutdata_createfromxml alljoyn_aboutdata_destroy
            alljoyn_aboutdata_getaboutdata alljoyn_aboutdata_getajsoftwareversion
            alljoyn_aboutdata_getannouncedaboutdata alljoyn_aboutdata_getappid alljoyn_aboutdata_getappname
            alljoyn_aboutdata_getdateofmanufacture alljoyn_aboutdata_getdefaultlanguage
            alljoyn_aboutdata_getdescription alljoyn_aboutdata_getdeviceid alljoyn_aboutdata_getdevicename
            alljoyn_aboutdata_getfield alljoyn_aboutdata_getfields alljoyn_aboutdata_getfieldsignature
            alljoyn_aboutdata_gethardwareversion alljoyn_aboutdata_getmanufacturer
            alljoyn_aboutdata_getmodelnumber alljoyn_aboutdata_getsoftwareversion
            alljoyn_aboutdata_getsupportedlanguages alljoyn_aboutdata_getsupporturl
            alljoyn_aboutdata_isfieldannounced alljoyn_aboutdata_isfieldlocalized
            alljoyn_aboutdata_isfieldrequired alljoyn_aboutdata_isvalid alljoyn_aboutdata_setappid
            alljoyn_aboutdata_setappid_fromstring alljoyn_aboutdata_setappname
            alljoyn_aboutdata_setdateofmanufacture alljoyn_aboutdata_setdefaultlanguage
            alljoyn_aboutdata_setdescription alljoyn_aboutdata_setdeviceid alljoyn_aboutdata_setdevicename
            alljoyn_aboutdata_setfield alljoyn_aboutdata_sethardwareversion
            alljoyn_aboutdata_setmanufacturer alljoyn_aboutdata_setmodelnumber
            alljoyn_aboutdata_setsoftwareversion alljoyn_aboutdata_setsupportedlanguage
            alljoyn_aboutdata_setsupporturl alljoyn_aboutdatalistener_create
            alljoyn_aboutdatalistener_destroy alljoyn_abouticon_clear alljoyn_abouticon_create
            alljoyn_abouticon_destroy alljoyn_abouticon_getcontent alljoyn_abouticon_geturl
            alljoyn_abouticon_setcontent alljoyn_abouticon_setcontent_frommsgarg alljoyn_abouticon_seturl
            alljoyn_abouticonobj_create alljoyn_abouticonobj_destroy alljoyn_abouticonproxy_create
            alljoyn_abouticonproxy_destroy alljoyn_abouticonproxy_geticon alljoyn_abouticonproxy_getversion
            alljoyn_aboutlistener_create alljoyn_aboutlistener_destroy alljoyn_aboutobj_announce
            alljoyn_aboutobj_announce_using_datalistener alljoyn_aboutobj_create alljoyn_aboutobj_destroy
            alljoyn_aboutobj_unannounce alljoyn_aboutobjectdescription_clear
            alljoyn_aboutobjectdescription_create alljoyn_aboutobjectdescription_create_full
            alljoyn_aboutobjectdescription_createfrommsgarg alljoyn_aboutobjectdescription_destroy
            alljoyn_aboutobjectdescription_getinterfacepaths alljoyn_aboutobjectdescription_getinterfaces
            alljoyn_aboutobjectdescription_getmsgarg alljoyn_aboutobjectdescription_getpaths
            alljoyn_aboutobjectdescription_hasinterface alljoyn_aboutobjectdescription_hasinterfaceatpath
            alljoyn_aboutobjectdescription_haspath alljoyn_aboutproxy_create alljoyn_aboutproxy_destroy
            alljoyn_aboutproxy_getaboutdata alljoyn_aboutproxy_getobjectdescription
            alljoyn_aboutproxy_getversion alljoyn_applicationstatelistener_create
            alljoyn_applicationstatelistener_destroy alljoyn_authlistener_create
            alljoyn_authlistener_destroy alljoyn_authlistener_requestcredentialsresponse
            alljoyn_authlistener_setsharedsecret alljoyn_authlistener_verifycredentialsresponse
            alljoyn_authlistenerasync_create alljoyn_authlistenerasync_destroy
            alljoyn_autopinger_adddestination alljoyn_autopinger_addpinggroup alljoyn_autopinger_create
            alljoyn_autopinger_destroy alljoyn_autopinger_pause alljoyn_autopinger_removedestination
            alljoyn_autopinger_removepinggroup alljoyn_autopinger_resume alljoyn_autopinger_setpinginterval
            alljoyn_busattachment_addlogonentry alljoyn_busattachment_addmatch
            alljoyn_busattachment_advertisename alljoyn_busattachment_bindsessionport
            alljoyn_busattachment_canceladvertisename alljoyn_busattachment_cancelfindadvertisedname
            alljoyn_busattachment_cancelfindadvertisednamebytransport
            alljoyn_busattachment_cancelwhoimplements_interface
            alljoyn_busattachment_cancelwhoimplements_interfaces alljoyn_busattachment_clearkeys
            alljoyn_busattachment_clearkeystore alljoyn_busattachment_connect alljoyn_busattachment_create
            alljoyn_busattachment_create_concurrency alljoyn_busattachment_createinterface
            alljoyn_busattachment_createinterface_secure alljoyn_busattachment_createinterfacesfromxml
            alljoyn_busattachment_deletedefaultkeystore alljoyn_busattachment_deleteinterface
            alljoyn_busattachment_destroy alljoyn_busattachment_disconnect
            alljoyn_busattachment_enableconcurrentcallbacks alljoyn_busattachment_enablepeersecurity
            alljoyn_busattachment_enablepeersecuritywithpermissionconfigurationlistener
            alljoyn_busattachment_findadvertisedname alljoyn_busattachment_findadvertisednamebytransport
            alljoyn_busattachment_getalljoyndebugobj alljoyn_busattachment_getalljoynproxyobj
            alljoyn_busattachment_getconcurrency alljoyn_busattachment_getconnectspec
            alljoyn_busattachment_getdbusproxyobj alljoyn_busattachment_getglobalguidstring
            alljoyn_busattachment_getinterface alljoyn_busattachment_getinterfaces
            alljoyn_busattachment_getkeyexpiration alljoyn_busattachment_getpeerguid
            alljoyn_busattachment_getpermissionconfigurator alljoyn_busattachment_gettimestamp
            alljoyn_busattachment_getuniquename alljoyn_busattachment_isconnected
            alljoyn_busattachment_ispeersecurityenabled alljoyn_busattachment_isstarted
            alljoyn_busattachment_isstopping alljoyn_busattachment_join alljoyn_busattachment_joinsession
            alljoyn_busattachment_joinsessionasync alljoyn_busattachment_leavesession
            alljoyn_busattachment_namehasowner alljoyn_busattachment_ping
            alljoyn_busattachment_registeraboutlistener
            alljoyn_busattachment_registerapplicationstatelistener
            alljoyn_busattachment_registerbuslistener alljoyn_busattachment_registerbusobject
            alljoyn_busattachment_registerbusobject_secure alljoyn_busattachment_registerkeystorelistener
            alljoyn_busattachment_registersignalhandler alljoyn_busattachment_registersignalhandlerwithrule
            alljoyn_busattachment_releasename alljoyn_busattachment_reloadkeystore
            alljoyn_busattachment_removematch alljoyn_busattachment_removesessionmember
            alljoyn_busattachment_requestname alljoyn_busattachment_secureconnection
            alljoyn_busattachment_secureconnectionasync alljoyn_busattachment_setdaemondebug
            alljoyn_busattachment_setkeyexpiration alljoyn_busattachment_setlinktimeout
            alljoyn_busattachment_setlinktimeoutasync alljoyn_busattachment_setsessionlistener
            alljoyn_busattachment_start alljoyn_busattachment_stop alljoyn_busattachment_unbindsessionport
            alljoyn_busattachment_unregisteraboutlistener alljoyn_busattachment_unregisterallaboutlisteners
            alljoyn_busattachment_unregisterallhandlers
            alljoyn_busattachment_unregisterapplicationstatelistener
            alljoyn_busattachment_unregisterbuslistener alljoyn_busattachment_unregisterbusobject
            alljoyn_busattachment_unregistersignalhandler
            alljoyn_busattachment_unregistersignalhandlerwithrule
            alljoyn_busattachment_whoimplements_interface alljoyn_busattachment_whoimplements_interfaces
            alljoyn_buslistener_create alljoyn_buslistener_destroy alljoyn_busobject_addinterface
            alljoyn_busobject_addinterface_announced alljoyn_busobject_addmethodhandler
            alljoyn_busobject_addmethodhandlers alljoyn_busobject_cancelsessionlessmessage
            alljoyn_busobject_cancelsessionlessmessage_serial alljoyn_busobject_create
            alljoyn_busobject_destroy alljoyn_busobject_emitpropertieschanged
            alljoyn_busobject_emitpropertychanged alljoyn_busobject_getannouncedinterfacenames
            alljoyn_busobject_getbusattachment alljoyn_busobject_getname alljoyn_busobject_getpath
            alljoyn_busobject_issecure alljoyn_busobject_methodreply_args alljoyn_busobject_methodreply_err
            alljoyn_busobject_methodreply_status alljoyn_busobject_setannounceflag alljoyn_busobject_signal
            alljoyn_credentials_clear alljoyn_credentials_create alljoyn_credentials_destroy
            alljoyn_credentials_getcertchain alljoyn_credentials_getexpiration
            alljoyn_credentials_getlogonentry alljoyn_credentials_getpassword
            alljoyn_credentials_getprivateKey alljoyn_credentials_getusername alljoyn_credentials_isset
            alljoyn_credentials_setcertchain alljoyn_credentials_setexpiration
            alljoyn_credentials_setlogonentry alljoyn_credentials_setpassword
            alljoyn_credentials_setprivatekey alljoyn_credentials_setusername alljoyn_getbuildinfo
            alljoyn_getnumericversion alljoyn_getversion alljoyn_init alljoyn_interfacedescription_activate
            alljoyn_interfacedescription_addannotation alljoyn_interfacedescription_addargannotation
            alljoyn_interfacedescription_addmember alljoyn_interfacedescription_addmemberannotation
            alljoyn_interfacedescription_addmethod alljoyn_interfacedescription_addproperty
            alljoyn_interfacedescription_addpropertyannotation alljoyn_interfacedescription_addsignal
            alljoyn_interfacedescription_eql alljoyn_interfacedescription_getannotation
            alljoyn_interfacedescription_getannotationatindex
            alljoyn_interfacedescription_getannotationscount
            alljoyn_interfacedescription_getargdescriptionforlanguage
            alljoyn_interfacedescription_getdescriptionforlanguage
            alljoyn_interfacedescription_getdescriptionlanguages
            alljoyn_interfacedescription_getdescriptionlanguages2
            alljoyn_interfacedescription_getdescriptiontranslationcallback
            alljoyn_interfacedescription_getmember alljoyn_interfacedescription_getmemberannotation
            alljoyn_interfacedescription_getmemberargannotation
            alljoyn_interfacedescription_getmemberdescriptionforlanguage
            alljoyn_interfacedescription_getmembers alljoyn_interfacedescription_getmethod
            alljoyn_interfacedescription_getname alljoyn_interfacedescription_getproperties
            alljoyn_interfacedescription_getproperty alljoyn_interfacedescription_getpropertyannotation
            alljoyn_interfacedescription_getpropertydescriptionforlanguage
            alljoyn_interfacedescription_getsecuritypolicy alljoyn_interfacedescription_getsignal
            alljoyn_interfacedescription_hasdescription alljoyn_interfacedescription_hasmember
            alljoyn_interfacedescription_hasproperties alljoyn_interfacedescription_hasproperty
            alljoyn_interfacedescription_introspect alljoyn_interfacedescription_issecure
            alljoyn_interfacedescription_member_eql alljoyn_interfacedescription_member_getannotation
            alljoyn_interfacedescription_member_getannotationatindex
            alljoyn_interfacedescription_member_getannotationscount
            alljoyn_interfacedescription_member_getargannotation
            alljoyn_interfacedescription_member_getargannotationatindex
            alljoyn_interfacedescription_member_getargannotationscount
            alljoyn_interfacedescription_property_eql alljoyn_interfacedescription_property_getannotation
            alljoyn_interfacedescription_property_getannotationatindex
            alljoyn_interfacedescription_property_getannotationscount
            alljoyn_interfacedescription_setargdescription
            alljoyn_interfacedescription_setargdescriptionforlanguage
            alljoyn_interfacedescription_setdescription
            alljoyn_interfacedescription_setdescriptionforlanguage
            alljoyn_interfacedescription_setdescriptionlanguage
            alljoyn_interfacedescription_setdescriptiontranslationcallback
            alljoyn_interfacedescription_setmemberdescription
            alljoyn_interfacedescription_setmemberdescriptionforlanguage
            alljoyn_interfacedescription_setpropertydescription
            alljoyn_interfacedescription_setpropertydescriptionforlanguage alljoyn_keystorelistener_create
            alljoyn_keystorelistener_destroy alljoyn_keystorelistener_getkeys
            alljoyn_keystorelistener_putkeys alljoyn_keystorelistener_with_synchronization_create
            alljoyn_message_create alljoyn_message_description alljoyn_message_destroy alljoyn_message_eql
            alljoyn_message_getarg alljoyn_message_getargs alljoyn_message_getauthmechanism
            alljoyn_message_getcallserial alljoyn_message_getcompressiontoken
            alljoyn_message_getdestination alljoyn_message_geterrorname alljoyn_message_getflags
            alljoyn_message_getinterface alljoyn_message_getmembername alljoyn_message_getobjectpath
            alljoyn_message_getreceiveendpointname alljoyn_message_getreplyserial alljoyn_message_getsender
            alljoyn_message_getsessionid alljoyn_message_getsignature alljoyn_message_gettimestamp
            alljoyn_message_gettype alljoyn_message_isbroadcastsignal alljoyn_message_isencrypted
            alljoyn_message_isexpired alljoyn_message_isglobalbroadcast alljoyn_message_issessionless
            alljoyn_message_isunreliable alljoyn_message_parseargs alljoyn_message_setendianess
            alljoyn_message_tostring alljoyn_msgarg_array_create alljoyn_msgarg_array_element
            alljoyn_msgarg_array_get alljoyn_msgarg_array_set alljoyn_msgarg_array_set_offset
            alljoyn_msgarg_array_signature alljoyn_msgarg_array_tostring alljoyn_msgarg_clear
            alljoyn_msgarg_clone alljoyn_msgarg_copy alljoyn_msgarg_create alljoyn_msgarg_create_and_set
            alljoyn_msgarg_destroy alljoyn_msgarg_equal alljoyn_msgarg_get alljoyn_msgarg_get_array_element
            alljoyn_msgarg_get_array_elementsignature alljoyn_msgarg_get_array_numberofelements
            alljoyn_msgarg_get_bool alljoyn_msgarg_get_bool_array alljoyn_msgarg_get_double
            alljoyn_msgarg_get_double_array alljoyn_msgarg_get_int16 alljoyn_msgarg_get_int16_array
            alljoyn_msgarg_get_int32 alljoyn_msgarg_get_int32_array alljoyn_msgarg_get_int64
            alljoyn_msgarg_get_int64_array alljoyn_msgarg_get_objectpath alljoyn_msgarg_get_signature
            alljoyn_msgarg_get_string alljoyn_msgarg_get_uint16 alljoyn_msgarg_get_uint16_array
            alljoyn_msgarg_get_uint32 alljoyn_msgarg_get_uint32_array alljoyn_msgarg_get_uint64
            alljoyn_msgarg_get_uint64_array alljoyn_msgarg_get_uint8 alljoyn_msgarg_get_uint8_array
            alljoyn_msgarg_get_variant alljoyn_msgarg_get_variant_array alljoyn_msgarg_getdictelement
            alljoyn_msgarg_getkey alljoyn_msgarg_getmember alljoyn_msgarg_getnummembers
            alljoyn_msgarg_gettype alljoyn_msgarg_getvalue alljoyn_msgarg_hassignature alljoyn_msgarg_set
            alljoyn_msgarg_set_and_stabilize alljoyn_msgarg_set_bool alljoyn_msgarg_set_bool_array
            alljoyn_msgarg_set_double alljoyn_msgarg_set_double_array alljoyn_msgarg_set_int16
            alljoyn_msgarg_set_int16_array alljoyn_msgarg_set_int32 alljoyn_msgarg_set_int32_array
            alljoyn_msgarg_set_int64 alljoyn_msgarg_set_int64_array alljoyn_msgarg_set_objectpath
            alljoyn_msgarg_set_objectpath_array alljoyn_msgarg_set_signature
            alljoyn_msgarg_set_signature_array alljoyn_msgarg_set_string alljoyn_msgarg_set_string_array
            alljoyn_msgarg_set_uint16 alljoyn_msgarg_set_uint16_array alljoyn_msgarg_set_uint32
            alljoyn_msgarg_set_uint32_array alljoyn_msgarg_set_uint64 alljoyn_msgarg_set_uint64_array
            alljoyn_msgarg_set_uint8 alljoyn_msgarg_set_uint8_array alljoyn_msgarg_setdictentry
            alljoyn_msgarg_setstruct alljoyn_msgarg_signature alljoyn_msgarg_stabilize
            alljoyn_msgarg_tostring alljoyn_observer_create alljoyn_observer_destroy alljoyn_observer_get
            alljoyn_observer_getfirst alljoyn_observer_getnext alljoyn_observer_registerlistener
            alljoyn_observer_unregisteralllisteners alljoyn_observer_unregisterlistener
            alljoyn_observerlistener_create alljoyn_observerlistener_destroy
            alljoyn_passwordmanager_setcredentials alljoyn_permissionconfigurationlistener_create
            alljoyn_permissionconfigurationlistener_destroy
            alljoyn_permissionconfigurator_certificatechain_destroy
            alljoyn_permissionconfigurator_certificateid_cleanup
            alljoyn_permissionconfigurator_certificateidarray_cleanup alljoyn_permissionconfigurator_claim
            alljoyn_permissionconfigurator_endmanagement alljoyn_permissionconfigurator_getapplicationstate
            alljoyn_permissionconfigurator_getclaimcapabilities
            alljoyn_permissionconfigurator_getclaimcapabilitiesadditionalinfo
            alljoyn_permissionconfigurator_getdefaultclaimcapabilities
            alljoyn_permissionconfigurator_getdefaultpolicy alljoyn_permissionconfigurator_getidentity
            alljoyn_permissionconfigurator_getidentitycertificateid
            alljoyn_permissionconfigurator_getmanifests alljoyn_permissionconfigurator_getmanifesttemplate
            alljoyn_permissionconfigurator_getmembershipsummaries alljoyn_permissionconfigurator_getpolicy
            alljoyn_permissionconfigurator_getpublickey alljoyn_permissionconfigurator_installmanifests
            alljoyn_permissionconfigurator_installmembership
            alljoyn_permissionconfigurator_manifestarray_cleanup
            alljoyn_permissionconfigurator_manifesttemplate_destroy
            alljoyn_permissionconfigurator_policy_destroy alljoyn_permissionconfigurator_publickey_destroy
            alljoyn_permissionconfigurator_removemembership alljoyn_permissionconfigurator_reset
            alljoyn_permissionconfigurator_resetpolicy alljoyn_permissionconfigurator_setapplicationstate
            alljoyn_permissionconfigurator_setclaimcapabilities
            alljoyn_permissionconfigurator_setclaimcapabilitiesadditionalinfo
            alljoyn_permissionconfigurator_setmanifesttemplatefromxml
            alljoyn_permissionconfigurator_startmanagement alljoyn_permissionconfigurator_updateidentity
            alljoyn_permissionconfigurator_updatepolicy alljoyn_pinglistener_create
            alljoyn_pinglistener_destroy alljoyn_proxybusobject_addchild
            alljoyn_proxybusobject_addinterface alljoyn_proxybusobject_addinterface_by_name
            alljoyn_proxybusobject_copy alljoyn_proxybusobject_create alljoyn_proxybusobject_create_secure
            alljoyn_proxybusobject_destroy alljoyn_proxybusobject_enablepropertycaching
            alljoyn_proxybusobject_getallproperties alljoyn_proxybusobject_getallpropertiesasync
            alljoyn_proxybusobject_getchild alljoyn_proxybusobject_getchildren
            alljoyn_proxybusobject_getinterface alljoyn_proxybusobject_getinterfaces
            alljoyn_proxybusobject_getpath alljoyn_proxybusobject_getproperty
            alljoyn_proxybusobject_getpropertyasync alljoyn_proxybusobject_getservicename
            alljoyn_proxybusobject_getsessionid alljoyn_proxybusobject_getuniquename
            alljoyn_proxybusobject_implementsinterface alljoyn_proxybusobject_introspectremoteobject
            alljoyn_proxybusobject_introspectremoteobjectasync alljoyn_proxybusobject_issecure
            alljoyn_proxybusobject_isvalid alljoyn_proxybusobject_methodcall
            alljoyn_proxybusobject_methodcall_member alljoyn_proxybusobject_methodcall_member_noreply
            alljoyn_proxybusobject_methodcall_noreply alljoyn_proxybusobject_methodcallasync
            alljoyn_proxybusobject_methodcallasync_member alljoyn_proxybusobject_parsexml
            alljoyn_proxybusobject_ref_create alljoyn_proxybusobject_ref_decref
            alljoyn_proxybusobject_ref_get alljoyn_proxybusobject_ref_incref
            alljoyn_proxybusobject_registerpropertieschangedlistener alljoyn_proxybusobject_removechild
            alljoyn_proxybusobject_secureconnection alljoyn_proxybusobject_secureconnectionasync
            alljoyn_proxybusobject_setproperty alljoyn_proxybusobject_setpropertyasync
            alljoyn_proxybusobject_unregisterpropertieschangedlistener alljoyn_routerinit
            alljoyn_routerinitwithconfig alljoyn_routershutdown alljoyn_securityapplicationproxy_claim
            alljoyn_securityapplicationproxy_computemanifestdigest alljoyn_securityapplicationproxy_create
            alljoyn_securityapplicationproxy_destroy alljoyn_securityapplicationproxy_digest_destroy
            alljoyn_securityapplicationproxy_eccpublickey_destroy
            alljoyn_securityapplicationproxy_endmanagement
            alljoyn_securityapplicationproxy_getapplicationstate
            alljoyn_securityapplicationproxy_getclaimcapabilities
            alljoyn_securityapplicationproxy_getclaimcapabilitiesadditionalinfo
            alljoyn_securityapplicationproxy_getdefaultpolicy
            alljoyn_securityapplicationproxy_geteccpublickey
            alljoyn_securityapplicationproxy_getmanifesttemplate
            alljoyn_securityapplicationproxy_getpermissionmanagementsessionport
            alljoyn_securityapplicationproxy_getpolicy alljoyn_securityapplicationproxy_installmembership
            alljoyn_securityapplicationproxy_manifest_destroy
            alljoyn_securityapplicationproxy_manifesttemplate_destroy
            alljoyn_securityapplicationproxy_policy_destroy alljoyn_securityapplicationproxy_reset
            alljoyn_securityapplicationproxy_resetpolicy
            alljoyn_securityapplicationproxy_setmanifestsignature
            alljoyn_securityapplicationproxy_signmanifest alljoyn_securityapplicationproxy_startmanagement
            alljoyn_securityapplicationproxy_updateidentity alljoyn_securityapplicationproxy_updatepolicy
            alljoyn_sessionlistener_create alljoyn_sessionlistener_destroy alljoyn_sessionopts_cmp
            alljoyn_sessionopts_create alljoyn_sessionopts_destroy alljoyn_sessionopts_get_multipoint
            alljoyn_sessionopts_get_proximity alljoyn_sessionopts_get_traffic
            alljoyn_sessionopts_get_transports alljoyn_sessionopts_iscompatible
            alljoyn_sessionopts_set_multipoint alljoyn_sessionopts_set_proximity
            alljoyn_sessionopts_set_traffic alljoyn_sessionopts_set_transports
            alljoyn_sessionportlistener_create alljoyn_sessionportlistener_destroy alljoyn_shutdown
            alljoyn_unity_deferred_callbacks_process alljoyn_unity_set_deferred_callback_mainthread_only
        """,
    },
    "tests/windows_wfp_engine_api.rs": {
        "appid_resolution_genuine": """
            FwpmFreeMemory0 FwpmGetAppIdFromFileName0
        """,
        "engine_open_close_lifecycle_genuine": """
            FwpmEngineClose0 FwpmEngineOpen0
        """,
        "engine_query_surfaces_honest_failures": """
            FwpmDynamicKeywordSubscribe0 FwpmDynamicKeywordUnsubscribe0 FwpmEngineClose0
            FwpmEngineGetOption0 FwpmEngineGetSecurityInfo0 FwpmEngineSetOption0 FwpmEngineSetSecurityInfo0
            FwpmFreeMemory0 FwpmSessionCreateEnumHandle0 FwpmSessionDestroyEnumHandle0
            FwpmSessionEnum0 FwpmSystemPortsGet0 FwpmSystemPortsSubscribe0 FwpmSystemPortsUnsubscribe0
            FwpmTransactionAbort0 FwpmTransactionBegin0 FwpmTransactionCommit0 FwpmvSwitchEventSubscribe0
            FwpmvSwitchEventUnsubscribe0 FwpmvSwitchEventsGetSecurityInfo0 FwpmvSwitchEventsSetSecurityInfo0
        """,
    },
    "tests/windows_wfp_objects_api.rs": {
        "callout_surfaces_honest_failures": """
            FwpmCalloutAdd0 FwpmCalloutCreateEnumHandle0 FwpmCalloutDeleteById0 FwpmCalloutDeleteByKey0
            FwpmCalloutDestroyEnumHandle0 FwpmCalloutEnum0 FwpmCalloutGetById0 FwpmCalloutGetByKey0
            FwpmCalloutGetSecurityInfoByKey0 FwpmCalloutSetSecurityInfoByKey0 FwpmCalloutSubscribeChanges0
            FwpmCalloutSubscriptionsGet0 FwpmCalloutUnsubscribeChanges0 FwpmEngineClose0
            FwpmFreeMemory0
        """,
        "filter_surfaces_honest_failures": """
            FwpmEngineClose0 FwpmFilterAdd0 FwpmFilterCreateEnumHandle0 FwpmFilterDeleteById0
            FwpmFilterDeleteByKey0 FwpmFilterDestroyEnumHandle0 FwpmFilterEnum0 FwpmFilterGetById0
            FwpmFilterGetByKey0 FwpmFilterGetSecurityInfoByKey0 FwpmFilterSetSecurityInfoByKey0
            FwpmFilterSubscribeChanges0 FwpmFilterSubscriptionsGet0 FwpmFilterUnsubscribeChanges0
            FwpmFreeMemory0
        """,
        "layer_and_sublayer_surfaces": """
            FwpmEngineClose0 FwpmFreeMemory0 FwpmLayerCreateEnumHandle0 FwpmLayerDestroyEnumHandle0
            FwpmLayerEnum0 FwpmLayerGetById0 FwpmLayerGetByKey0 FwpmLayerGetSecurityInfoByKey0
            FwpmLayerSetSecurityInfoByKey0 FwpmSubLayerAdd0 FwpmSubLayerCreateEnumHandle0
            FwpmSubLayerDeleteByKey0 FwpmSubLayerDestroyEnumHandle0 FwpmSubLayerEnum0
            FwpmSubLayerGetByKey0 FwpmSubLayerGetSecurityInfoByKey0 FwpmSubLayerSetSecurityInfoByKey0
            FwpmSubLayerSubscribeChanges0 FwpmSubLayerSubscriptionsGet0 FwpmSubLayerUnsubscribeChanges0
        """,
    },
    "tests/windows_wfp_provider_api.rs": {
        "connection_and_netevent_surfaces": """
            FwpmConnectionCreateEnumHandle0 FwpmConnectionDestroyEnumHandle0 FwpmConnectionEnum0
            FwpmConnectionGetById0 FwpmConnectionGetSecurityInfo0 FwpmConnectionSetSecurityInfo0
            FwpmConnectionSubscribe0 FwpmConnectionUnsubscribe0 FwpmEngineClose0 FwpmFreeMemory0
            FwpmNetEventCreateEnumHandle0 FwpmNetEventDestroyEnumHandle0 FwpmNetEventEnum0
            FwpmNetEventEnum1 FwpmNetEventEnum2 FwpmNetEventEnum3 FwpmNetEventEnum4
            FwpmNetEventEnum5 FwpmNetEventSubscribe0 FwpmNetEventSubscribe1 FwpmNetEventSubscribe2
            FwpmNetEventSubscribe3 FwpmNetEventSubscribe4 FwpmNetEventSubscriptionsGet0
            FwpmNetEventUnsubscribe0 FwpmNetEventsGetSecurityInfo0 FwpmNetEventsSetSecurityInfo0
        """,
        "provider_context_surfaces_all_versions": """
            FwpmEngineClose0 FwpmFreeMemory0 FwpmIPsecTunnelAdd0 FwpmIPsecTunnelAdd1
            FwpmIPsecTunnelAdd2 FwpmIPsecTunnelAdd3 FwpmIPsecTunnelDeleteByKey0 FwpmProviderContextAdd0
            FwpmProviderContextAdd1 FwpmProviderContextAdd2 FwpmProviderContextAdd3
            FwpmProviderContextCreateEnumHandle0 FwpmProviderContextDeleteById0 FwpmProviderContextDeleteByKey0
            FwpmProviderContextDestroyEnumHandle0 FwpmProviderContextEnum0 FwpmProviderContextEnum1
            FwpmProviderContextEnum2 FwpmProviderContextEnum3 FwpmProviderContextGetById0
            FwpmProviderContextGetById1 FwpmProviderContextGetById2 FwpmProviderContextGetById3
            FwpmProviderContextGetByKey0 FwpmProviderContextGetByKey1 FwpmProviderContextGetByKey2
            FwpmProviderContextGetByKey3 FwpmProviderContextGetSecurityInfoByKey0 FwpmProviderContextSetSecurityInfoByKey0
            FwpmProviderContextSubscribeChanges0 FwpmProviderContextSubscriptionsGet0
            FwpmProviderContextUnsubscribeChanges0
        """,
        "provider_surfaces_honest_failures": """
            FwpmEngineClose0 FwpmFreeMemory0 FwpmProviderAdd0 FwpmProviderCreateEnumHandle0
            FwpmProviderDeleteByKey0 FwpmProviderDestroyEnumHandle0 FwpmProviderEnum0
            FwpmProviderGetByKey0 FwpmProviderGetSecurityInfoByKey0 FwpmProviderSetSecurityInfoByKey0
            FwpmProviderSubscribeChanges0 FwpmProviderSubscriptionsGet0 FwpmProviderUnsubscribeChanges0
        """,
    },
    "tests/windows_wfp_ipsec_api.rs": {
        "ikeext_surfaces": """
            FwpmEngineClose0 IkeextGetStatistics0 IkeextGetStatistics1 IkeextSaCreateEnumHandle0
            IkeextSaDbGetSecurityInfo0 IkeextSaDbSetSecurityInfo0 IkeextSaDeleteById0
            IkeextSaDestroyEnumHandle0 IkeextSaEnum0 IkeextSaEnum1 IkeextSaEnum2 IkeextSaGetById0
            IkeextSaGetById1 IkeextSaGetById2
        """,
        "ipsec_sa_context_surfaces": """
            FwpmEngineClose0 FwpmFreeMemory0 IPsecGetStatistics0 IPsecGetStatistics1
            IPsecSaContextAddInbound0 IPsecSaContextAddInbound1 IPsecSaContextAddOutbound0
            IPsecSaContextAddOutbound1 IPsecSaContextCreate0 IPsecSaContextCreate1 IPsecSaContextCreateEnumHandle0
            IPsecSaContextDeleteById0 IPsecSaContextDestroyEnumHandle0 IPsecSaContextEnum0
            IPsecSaContextEnum1 IPsecSaContextExpire0 IPsecSaContextGetById0 IPsecSaContextGetById1
            IPsecSaContextGetSpi0 IPsecSaContextGetSpi1 IPsecSaContextSetSpi0 IPsecSaContextSubscribe0
            IPsecSaContextSubscriptionsGet0 IPsecSaContextUnsubscribe0 IPsecSaContextUpdate0
            IPsecSaCreateEnumHandle0 IPsecSaDbGetSecurityInfo0 IPsecSaDbSetSecurityInfo0
            IPsecSaDestroyEnumHandle0 IPsecSaEnum0 IPsecSaEnum1
        """,
        "keymanager_and_dosp_surfaces": """
            FwpmEngineClose0 FwpmFreeMemory0 IPsecDospGetSecurityInfo0 IPsecDospGetStatistics0
            IPsecDospSetSecurityInfo0 IPsecDospStateCreateEnumHandle0 IPsecDospStateDestroyEnumHandle0
            IPsecDospStateEnum0 IPsecKeyManagerAddAndRegister0 IPsecKeyManagerGetSecurityInfoByKey0
            IPsecKeyManagerSetSecurityInfoByKey0 IPsecKeyManagerUnregisterAndDelete0
            IPsecKeyManagersGet0
        """,
    },
    "tests/windows_wifi_api.rs": {
        "wifi_memory_machinery_positive": """
            WlanAllocateMemory WlanFreeMemory
        """,
        "wifi_service_state_machine_truth": """
            WlanOpenHandle
        """,
        "wifi_shape_child": """
            WlanConnect WlanUIEditProfile
        """,
        "wifi_validation_surface_exact": """
            WFDCancelOpenSession WFDCloseHandle WFDCloseSession WFDOpenHandle WFDOpenLegacySession
            WFDStartOpenSession WFDUpdateDeviceVisibility WlanCloseHandle WlanDeleteProfile
            WlanDeviceServiceCommand WlanDisconnect WlanEnumInterfaces WlanExtractPsdIEDataList
            WlanGetAvailableNetworkList WlanGetAvailableNetworkList2 WlanGetFilterList
            WlanGetInterfaceCapability WlanGetNetworkBssList WlanGetProfile WlanGetProfileCustomUserData
            WlanGetProfileList WlanGetSecuritySettings WlanGetSupportedDeviceServices
            WlanHostedNetworkForceStart WlanHostedNetworkForceStop WlanHostedNetworkInitSettings
            WlanHostedNetworkQueryProperty WlanHostedNetworkQuerySecondaryKey
            WlanHostedNetworkQueryStatus WlanHostedNetworkRefreshSecuritySettings
            WlanHostedNetworkSetProperty WlanHostedNetworkSetSecondaryKey WlanHostedNetworkStartUsing
            WlanHostedNetworkStopUsing WlanIhvControl WlanQueryAutoConfigParameter WlanQueryInterface
            WlanReasonCodeToString WlanRegisterDeviceServiceNotification WlanRegisterNotification
            WlanRegisterVirtualStationNotification WlanRenameProfile WlanSaveTemporaryProfile WlanScan
            WlanSetAutoConfigParameter WlanSetFilterList WlanSetInterface WlanSetProfile
            WlanSetProfileCustomUserData WlanSetProfileEapUserData WlanSetProfileEapXmlUserData
            WlanSetProfileList WlanSetProfilePosition WlanSetPsdIEDataList WlanSetSecuritySettings
        """,
        "wlanconnect2_runtime_absent_machine_truth": """
            WlanConnect2
        """,
    },
    "tests/windows_winprog_api.rs": {
        "apiset_realtime_and_feature_census_machine_truths": """
            ConvertAuxiliaryCounterToPerformanceCounter ConvertPerformanceCounterToAuxiliaryCounter
            GdiEntry13 GetCurrentHwProfileA QueryAuxiliaryCounterFrequency RaiseCustomSystemEventTrigger
            UnsubscribeFeatureStateChangeNotification
        """,
        "census_surfaces_genuinely_positive": """
            DnsHostnameToComputerNameW GetComputerNameA GetComputerNameW GetCurrentHwProfileW
            GetUserNameA GetUserNameW IsTokenUntrusted QueryInterruptTime QueryUnbiasedInterruptTime
        """,
        "cycle_time_and_system_census_positive": """
            GetSystemRegistryQuota GetThreadEnabledXStateFeatures GlobalCompact GlobalFix GlobalUnWire
            GlobalUnfix GlobalWire IsBadHugeReadPtr IsBadHugeWritePtr IsNativeVhdBoot LocalCompact
            LocalShrink MulDiv QueryIdleProcessorCycleTime QueryIdleProcessorCycleTimeEx
            QueryProcessCycleTime QueryThreadCycleTime SetHandleCount
        """,
        "feature_staging_and_misc_surface": """
            CancelDeviceWakeupRequest EnableProcessOptionalXStateFeatures GetFeatureEnabledState
            RecordFeatureUsage
        """,
        "handle_and_firmware_validation_surface": """
            DnsHostnameToComputerNameA GetFirmwareEnvironmentVariableA GetFirmwareEnvironmentVariableExA
            GetFirmwareEnvironmentVariableExW GetFirmwareEnvironmentVariableW OpenMutexA OpenSemaphoreA
            ReplacePartitionUnit RequestDeviceWakeup SetFirmwareEnvironmentVariableA
            SetFirmwareEnvironmentVariableExA SetFirmwareEnvironmentVariableExW
            SetFirmwareEnvironmentVariableW SetMessageWaitingIndicator
        """,
        "install_dci_ime_validation_surface_exact_truths": """
            AddDelBackupEntryA AddDelBackupEntryW AdvInstallFileA AdvInstallFileW CloseINFEngine
            DCIBeginAccess DCIDestroy DCIDraw DCIEndAccess DCIOpenProvider DCISetClipList
            DCISetDestination DCISetSrcDestClip DelNodeA DelNodeRunDLL32W DelNodeW ExecuteCabW
            ExtractFilesA ExtractFilesW FileSaveMarkNotExistA FileSaveMarkNotExistW
            FileSaveRestoreOnINFA FileSaveRestoreOnINFW FileSaveRestoreW GetPrivateProfileSectionNamesA
            GetVersionFromFileA GetWindowRegionData IsNTAdmin LaunchINFSectionExW NeedReboot
            NeedRebootInit OpenINFEngineA OpenINFEngineW RebootCheckOnInstallA RebootCheckOnInstallW
            RtlRaiseCustomSystemEventTrigger RunSetupCommandA RunSetupCommandW SetPerUserSecValuesW
            TranslateInfStringA TranslateInfStringExA TranslateInfStringExW TranslateInfStringW
            UserInstStubWrapperA UserInstStubWrapperW UserUnInstStubWrapperA UserUnInstStubWrapperW
            WINNLSEnableIME WINNLSGetEnableStatus WINNLSGetIMEHotkey WinWatchOpen
            WldpQueryDeviceSecurityInformation WritePrivateProfileSectionA
        """,
        "legacy_file_io_and_uaw_string_round_trips": """
            _hread _hwrite _lclose _lcreat _llseek _lopen _lread _lwrite uaw_lstrcmpW uaw_lstrcmpiW
            uaw_lstrlenW uaw_wcschr uaw_wcscpy uaw_wcsicmp uaw_wcslen uaw_wcsrchr
        """,
        "private_profile_machinery_round_trips_genuinely": """
            GetPrivateProfileIntW GetPrivateProfileSectionW GetPrivateProfileStringW
            GetPrivateProfileStructW WritePrivateProfileSectionW WritePrivateProfileStringW
            WritePrivateProfileStructW
        """,
        "rtl_string_machinery_round_trips_genuinely": """
            RtlAnsiStringToUnicodeString RtlCharToInteger RtlFreeAnsiString RtlFreeUnicodeString
            RtlGetReturnAddressHijackTarget RtlInitAnsiString RtlInitUnicodeString
            RtlIsNameLegalDOS8Dot3 RtlTimeToSecondsSince1970 RtlUnicodeStringToAnsiString
            RtlUnicodeToMultiByteSize RtlUniform
        """,
        "time_conversion_machinery_genuinely_exact": """
            DosDateTimeToFileTime FileTimeToDosDateTime RtlLocalTimeToSystemTime
        """,
        "winini_profile_surface_positive": """
            GetPrivateProfileIntA GetPrivateProfileSectionA GetPrivateProfileSectionNamesW
            GetPrivateProfileStringA GetPrivateProfileStructA GetProfileIntA GetProfileIntW
            GetProfileSectionA GetProfileSectionW GetProfileStringA GetProfileStringW
            WritePrivateProfileStringA WritePrivateProfileStructA WriteProfileSectionA
            WriteProfileSectionW WriteProfileStringA WriteProfileStringW
        """,
        "winprog_final_straggler_machine_truths": """
            DCICloseProvider DCICreateOffscreen DCICreateOverlay DCIEnum GetDCRegionData RegInstallA
            RegInstallW RegRestoreAllA RegRestoreAllW RegSaveRestoreOnINFA RegSaveRestoreOnINFW
            SendIMEMessageExA SendIMEMessageExW WinWatchNotify WldpCanExecuteBuffer WldpCanExecuteFile
            WldpCanExecuteStream
        """,
        "wldp_crash_child": """
            ApphelpCheckShellObject DCICreatePrimary ExecuteCabA GetFeatureVariant GetVersionFromFileExA
            GetVersionFromFileExW GetVersionFromFileW IMPGetIMEA IMPGetIMEW IMPQueryIMEA IMPQueryIMEW
            IMPSetIMEA IMPSetIMEW IsApiSetImplemented LaunchINFSectionW QueryInterruptTimePrecise
            QueryUnbiasedInterruptTimePrecise RecordFeatureError RegSaveRestoreA RegSaveRestoreW
            RtlFreeOemString RtlInitAnsiStringEx RtlInitString RtlInitStringEx
            RtlUnicodeStringToOemString SetEnvironmentStringsA SetPerUserSecValuesA
            SubscribeFeatureStateChangeNotification WinWatchClose WinWatchDidStatusChange
            WinWatchGetClipList WldpIsClassInApprovedList WldpIsDynamicCodePolicyEnabled
        """,
        "wldp_lockdown_census_machine_truths": """
            WldpGetLockdownPolicy WldpQueryDynamicCodeTrust WldpSetDynamicCodeTrust
        """,
    },
    "tests/windows_ole_api.rs": {
        "crash_child": """
            DispGetIDsOfNames DispInvoke IsAccelerator OleCreateMenuDescriptor OleDoAutoConvert
            OleInitialize SafeArrayReleaseDescriptor
        """,
        "ole_object_and_clipboard_surface": """
            DoDragDrop GetActiveObject OleConvertOLESTREAMToIStorage2 OleConvertOLESTREAMToIStorageEx2
            OleCreate OleCreateDefaultHandler OleCreateEmbeddingHelper OleCreateEx OleCreateFromData
            OleCreateFromDataEx OleCreateFromFile OleCreateFromFileEx OleCreateLink OleCreateLinkEx
            OleCreateLinkFromData OleCreateLinkFromDataEx OleCreateLinkToFile OleCreateLinkToFileEx
            OleCreateStaticFromData OleDestroyMenuDescriptor OleDraw OleDuplicateData OleFlushClipboard
            OleGetAutoConvert OleGetClipboard OleGetClipboardWithEnterpriseInfo OleGetIconOfClass
            OleGetIconOfFile OleIsCurrentClipboard OleIsRunning OleLoad OleLoadFromStream OleLockRunning
            OleNoteObjectVisible OleQueryCreateFromData OleQueryLinkFromData OleRegEnumFormatEtc
            OleRegEnumVerbs OleRegGetMiscStatus OleRegGetUserType OleRun OleSave OleSaveToStream
            OleSetAutoConvert OleSetClipboard OleSetContainedObject OleSetMenuDescriptor
            OleTranslateAccelerator OleTranslateColor OleUninitialize RegisterActiveObject RegisterDragDrop
            RevokeActiveObject RevokeDragDrop
        """,
        "ole_picture_and_ui_surface": """
            OleCreateFontIndirect OleCreatePictureIndirect OleCreatePropertyFrame
            OleCreatePropertyFrameIndirect OleIconToCursor OleLoadPicture OleLoadPictureEx
            OleLoadPictureFile OleLoadPictureFileEx OleLoadPicturePath OleMetafilePictFromIconAndLabel
            OleSavePictureFile OleUIAddVerbMenuA OleUIAddVerbMenuW OleUIBusyA OleUIBusyW
            OleUICanConvertOrActivateAs OleUIChangeIconA OleUIChangeIconW OleUIChangeSourceA
            OleUIChangeSourceW OleUIConvertA OleUIConvertW OleUIEditLinksA OleUIEditLinksW
            OleUIInsertObjectA OleUIInsertObjectW OleUIObjectPropertiesA OleUIObjectPropertiesW
            OleUIPasteSpecialA OleUIPasteSpecialW OleUIPromptUserA OleUIPromptUserW OleUIUpdateLinksA
            OleUIUpdateLinksW
        """,
        "safearray_vector_round_trips_genuinely": """
            BstrFromVector SafeArrayAccessData SafeArrayAddRef SafeArrayAllocData SafeArrayAllocDescriptor
            SafeArrayAllocDescriptorEx SafeArrayCopy SafeArrayCopyData SafeArrayCreate SafeArrayCreateEx
            SafeArrayCreateVector SafeArrayCreateVectorEx SafeArrayDestroy SafeArrayDestroyData
            SafeArrayDestroyDescriptor SafeArrayGetDim SafeArrayGetElement SafeArrayGetElemsize
            SafeArrayGetIID SafeArrayGetLBound SafeArrayGetRecordInfo SafeArrayGetUBound
            SafeArrayGetVartype SafeArrayLock SafeArrayPtrOfIndex SafeArrayPutElement SafeArrayRedim
            SafeArraySetIID SafeArraySetRecordInfo SafeArrayUnaccessData SafeArrayUnlock VectorFromBstr
        """,
        "typelib_error_dispatch_and_misc_surface": """
            ClearCustData CreateDispTypeInfo CreateErrorInfo CreateOleAdviseHolder CreateStdDispatch
            CreateTypeLib CreateTypeLib2 DispCallFunc DispGetParam GetAltMonthNames GetRecordInfoFromGuids
            GetRecordInfoFromTypeInfo HRGN_UserFree HRGN_UserFree64 HRGN_UserMarshal HRGN_UserMarshal64
            HRGN_UserSize HRGN_UserSize64 HRGN_UserUnmarshal HRGN_UserUnmarshal64 LHashValOfNameSys
            LHashValOfNameSysA LoadRegTypeLib LoadTypeLib LoadTypeLibEx OaBuildVersion
            OaEnablePerUserTLibRegistration OleBuildVersion QueryPathOfRegTypeLib RegisterTypeLib
            RegisterTypeLibForUser ReleaseStgMedium SafeArrayReleaseData UnRegisterTypeLib
            UnRegisterTypeLibForUser
        """,
        "variant_conversion_matrix_positive": """
            VarAbs VarAdd VarAnd VarBoolFromCy VarBoolFromDate VarBoolFromDec VarBoolFromDisp VarBoolFromI1
            VarBoolFromI2 VarBoolFromI4 VarBoolFromI8 VarBoolFromR4 VarBoolFromR8 VarBoolFromStr
            VarBoolFromUI1 VarBoolFromUI2 VarBoolFromUI4 VarBoolFromUI8 VarBstrCat VarBstrCmp
            VarBstrFromBool VarBstrFromCy VarBstrFromDate VarBstrFromDec VarBstrFromDisp VarBstrFromI1
            VarBstrFromI2 VarBstrFromI4 VarBstrFromI8 VarBstrFromR4 VarBstrFromR8 VarBstrFromUI1
            VarBstrFromUI2 VarBstrFromUI4 VarBstrFromUI8 VarCat VarCmp VarCyAbs VarCyAdd VarCyCmp
            VarCyCmpR8 VarCyFix VarCyFromBool VarCyFromDate VarCyFromDec VarCyFromDisp VarCyFromI1
            VarCyFromI2 VarCyFromI4 VarCyFromI8 VarCyFromR4 VarCyFromR8 VarCyFromStr VarCyFromUI1
            VarCyFromUI2 VarCyFromUI4 VarCyFromUI8 VarCyInt VarCyMul VarCyMulI4 VarCyMulI8 VarCyNeg
            VarCyRound VarCySub VarDateFromBool VarDateFromCy VarDateFromDec VarDateFromDisp VarDateFromI1
            VarDateFromI2 VarDateFromI4 VarDateFromI8 VarDateFromR4 VarDateFromR8 VarDateFromStr
            VarDateFromUI1 VarDateFromUI2 VarDateFromUI4 VarDateFromUI8 VarDateFromUdate VarDateFromUdateEx
            VarDecAbs VarDecAdd VarDecCmp VarDecCmpR8 VarDecDiv VarDecFix VarDecFromBool VarDecFromCy
            VarDecFromDate VarDecFromDisp VarDecFromI1 VarDecFromI2 VarDecFromI4 VarDecFromI8 VarDecFromR4
            VarDecFromR8 VarDecFromStr VarDecFromUI1 VarDecFromUI2 VarDecFromUI4 VarDecFromUI8 VarDecInt
            VarDecMul VarDecNeg VarDecRound VarDecSub VarDiv VarEqv VarFix VarFormat VarFormatCurrency
            VarFormatDateTime VarFormatFromTokens VarFormatNumber VarFormatPercent VarI1FromBool
            VarI1FromCy VarI1FromDate VarI1FromDec VarI1FromDisp VarI1FromI2 VarI1FromI4 VarI1FromI8
            VarI1FromR4 VarI1FromR8 VarI1FromStr VarI1FromUI1 VarI1FromUI2 VarI1FromUI4 VarI1FromUI8
            VarI2FromBool VarI2FromCy VarI2FromDate VarI2FromDec VarI2FromDisp VarI2FromI1 VarI2FromI4
            VarI2FromI8 VarI2FromR4 VarI2FromR8 VarI2FromStr VarI2FromUI1 VarI2FromUI2 VarI2FromUI4
            VarI2FromUI8 VarI4FromBool VarI4FromCy VarI4FromDate VarI4FromDec VarI4FromDisp VarI4FromI1
            VarI4FromI2 VarI4FromI8 VarI4FromR4 VarI4FromR8 VarI4FromStr VarI4FromUI1 VarI4FromUI2
            VarI4FromUI4 VarI4FromUI8 VarI8FromBool VarI8FromCy VarI8FromDate VarI8FromDec VarI8FromDisp
            VarI8FromI1 VarI8FromI2 VarI8FromR4 VarI8FromR8 VarI8FromStr VarI8FromUI1 VarI8FromUI2
            VarI8FromUI4 VarI8FromUI8 VarIdiv VarImp VarInt VarMod VarMonthName VarMul VarNeg VarNot
            VarNumFromParseNum VarOr VarParseNumFromStr VarPow VarR4CmpR8 VarR4FromBool VarR4FromCy
            VarR4FromDate VarR4FromDec VarR4FromDisp VarR4FromI1 VarR4FromI2 VarR4FromI4 VarR4FromI8
            VarR4FromR8 VarR4FromStr VarR4FromUI1 VarR4FromUI2 VarR4FromUI4 VarR4FromUI8 VarR8FromBool
            VarR8FromCy VarR8FromDate VarR8FromDec VarR8FromDisp VarR8FromI1 VarR8FromI2 VarR8FromI4
            VarR8FromI8 VarR8FromR4 VarR8FromStr VarR8FromUI1 VarR8FromUI2 VarR8FromUI4 VarR8FromUI8
            VarR8Pow VarR8Round VarRound VarSub VarTokenizeFormatString VarUI1FromBool VarUI1FromCy
            VarUI1FromDate VarUI1FromDec VarUI1FromDisp VarUI1FromI1 VarUI1FromI2 VarUI1FromI4 VarUI1FromI8
            VarUI1FromR4 VarUI1FromR8 VarUI1FromStr VarUI1FromUI2 VarUI1FromUI4 VarUI1FromUI8
            VarUI2FromBool VarUI2FromCy VarUI2FromDate VarUI2FromDec VarUI2FromDisp VarUI2FromI1
            VarUI2FromI2 VarUI2FromI4 VarUI2FromI8 VarUI2FromR4 VarUI2FromR8 VarUI2FromStr VarUI2FromUI1
            VarUI2FromUI4 VarUI2FromUI8 VarUI4FromBool VarUI4FromCy VarUI4FromDate VarUI4FromDec
            VarUI4FromDisp VarUI4FromI1 VarUI4FromI2 VarUI4FromI4 VarUI4FromI8 VarUI4FromR4 VarUI4FromR8
            VarUI4FromStr VarUI4FromUI1 VarUI4FromUI2 VarUI4FromUI8 VarUI8FromBool VarUI8FromCy
            VarUI8FromDate VarUI8FromDec VarUI8FromDisp VarUI8FromI1 VarUI8FromI2 VarUI8FromI8 VarUI8FromR4
            VarUI8FromR8 VarUI8FromStr VarUI8FromUI1 VarUI8FromUI2 VarUI8FromUI4 VarUdateFromDate
            VarWeekdayName VarXor
        """,
    },
    "tests/windows_jet_core_api.rs": {
        "database_attach_open_close_executes": """
            JetAttachDatabaseW JetCloseDatabase JetDetachDatabaseW JetGetDatabaseInfoW JetOpenDatabaseW
        """,
        "instance_lifecycle_and_parameters_execute": """
            JetBeginSessionA JetBeginSessionW JetCreateDatabaseW JetDupSession JetEndSession
            JetGetSystemParameterW JetGetVersion JetInit
        """,
        "table_crud_and_navigation_execute": """
            JetBeginTransaction JetCloseDatabase JetCloseTable JetCommitTransaction JetDelete JetDupCursor
            JetGetBookmark JetGotoBookmark JetMakeKey JetMove JetPrepareUpdate JetRetrieveColumn
            JetRetrieveKey JetRollback JetSeek JetSetColumn JetUpdate
        """,
    },
    "tests/windows_jet_info_api.rs": {
        "column_default_value_and_dup_cursor_info_execute": """
            JetCloseDatabase JetCloseTable JetGetTableColumnInfoW JetOpenTableW JetSetColumnDefaultValueW
        """,
        "column_index_object_info_execute": """
            JetCloseDatabase JetCloseTable JetGetColumnInfoW JetGetCurrentIndexW JetGetCursorInfo
            JetGetIndexInfoW JetGetObjectInfoW JetGetRecordPosition JetGetRecordSize JetGetRecordSize2
            JetGetTableColumnInfoW JetGetTableIndexInfoW JetGetTableInfoW JetMove
        """,
        "schema_mutation_and_batch_columns_execute": """
            JetAddColumnW JetBeginTransaction JetCloseDatabase JetCloseTable JetCommitTransaction
            JetComputeStats JetCreateTableColumnIndexW JetDeleteColumnW JetDeleteIndexW JetDeleteTableW
            JetEscrowUpdate JetMove JetOpenTableW JetPrepareUpdate JetRenameColumnW JetRenameTableW
            JetRetrieveColumn JetRetrieveColumns JetRollback JetSetColumns JetUpdate
        """,
        "temp_table_and_enumerate_columns_execute": """
            JetBeginTransaction JetCloseTable JetCommitTransaction JetEnumerateColumns JetFreeBuffer JetMove
            JetOpenTempTable JetPrepareUpdate JetResetTableSequential JetRetrieveColumn JetSetColumn
            JetSetTableSequential JetUpdate
        """,
    },
    "tests/windows_jet_variants_api.rs": {
        "alternate_instance_lifecycle_executes": """
            JetCreateInstance2W JetCreateInstanceA JetCreateInstanceW JetGetSystemParameterA JetInit2
            JetSetSystemParameterA JetSetSystemParameterW JetStopServiceInstance JetStopServiceInstance2
            JetTerm JetTerm2
        """,
        "ansi_info_and_open_variants_execute": """
            JetAddColumnA JetCloseDatabase JetCloseTable JetCreateDatabaseA JetCreateTableA JetDeleteColumnA
            JetDeleteIndexA JetDeleteTableA JetGetColumnInfoA JetGetCurrentIndexA JetGetDatabaseFileInfoA
            JetGetDatabaseFileInfoW JetGetDatabaseInfoA JetGetIndexInfoA JetGetObjectInfoA
            JetGetTableColumnInfoA JetGetTableIndexInfoA JetGetTableInfoA JetOpenDatabaseA JetOpenTableA
            JetRenameColumnA JetRenameTableA
        """,
        "instance_info_and_thread_stats_execute": """
            JetFreeBuffer JetGetInstanceInfoW JetGetInstanceMiscInfo JetGetThreadStats JetIdle
        """,
        "legacy_table_and_index_create_variants_execute": """
            JetAddColumnA JetAddColumnW JetCloseDatabase JetCloseTable JetCreateIndexA JetCreateIndexW
            JetCreateTableA JetCreateTableW
        """,
        "numbered_schema_builders_execute": """
            JetAddColumnW JetCloseDatabase JetCloseTable JetCreateIndex2W JetCreateIndex3W JetCreateIndex4W
            JetCreateTableColumnIndex2W JetCreateTableColumnIndex3W JetCreateTableColumnIndex4W
            JetCreateTableColumnIndexA JetCreateTableW
        """,
        "session_context_ls_and_misc_state_execute": """
            JetCloseDatabase JetCloseTable JetGetLS JetGetLock JetGetSessionParameter JetGrowDatabase
            JetMove JetResetSessionContext JetResizeDatabase JetSetDatabaseSizeW JetSetLS
            JetSetSessionContext
        """,
        "transaction_variants_execute": """
            JetBeginTransaction2 JetBeginTransaction3 JetCloseDatabase JetCloseTable JetCommitTransaction2
            JetRollback
        """,
    },
    "tests/windows_jet_index_api.rs": {
        "index_range_and_record_count_execute": """
            JetCloseDatabase JetCloseTable JetGetRecordPosition JetGotoPosition JetIndexRecordCount
            JetMakeKey JetMove JetRetrieveColumn JetSeek JetSetIndexRange
        """,
        "index_selection_variants_execute": """
            JetCloseDatabase JetCloseTable JetSetCurrentIndex2A JetSetCurrentIndex2W JetSetCurrentIndex3A
            JetSetCurrentIndex3W JetSetCurrentIndex4A JetSetCurrentIndex4W JetSetCurrentIndexA
            JetSetCurrentIndexW
        """,
        "secondary_bookmark_and_preread_execute": """
            JetCloseDatabase JetCloseTable JetGetSecondaryIndexBookmark JetGotoSecondaryIndexBookmark
            JetMakeKey JetMove JetPrereadKeys JetRetrieveColumn JetSeek
        """,
        "temp_table_open_variants_execute": """
            JetCloseTable JetOpenTempTable2 JetOpenTempTable3 JetOpenTemporaryTable
        """,
        "update2_bookmark_writeback_executes": """
            JetBeginTransaction JetCloseDatabase JetCloseTable JetCommitTransaction JetPrepareUpdate
            JetSetColumn JetUpdate2
        """,
    },
    "tests/windows_iscsi_api.rs": {
        "iscsi_shape_child": """
            AddISNSServerW AddIScsiSendTargetPortalA AddIScsiSendTargetPortalW AddRadiusServerW
            GetDevicesForIScsiSessionA GetDevicesForIScsiSessionW GetIScsiSessionListA
            GetIScsiSessionListEx GetIScsiSessionListW GetIScsiTargetInformationA
            GetIScsiTargetInformationW GetIScsiVersionInformation LogoutIScsiTarget
            RefreshIScsiSendTargetPortalA RemoveIScsiSendTargetPortalA ReportActiveIScsiTargetMappingsA
            ReportActiveIScsiTargetMappingsW ReportISNSServerListA ReportISNSServerListW
            ReportIScsiInitiatorListA ReportIScsiInitiatorListW ReportIScsiPersistentLoginsA
            ReportIScsiPersistentLoginsW ReportIScsiSendTargetPortalsA ReportIScsiSendTargetPortalsExA
            ReportIScsiSendTargetPortalsExW ReportIScsiSendTargetPortalsW ReportIScsiTargetPortalsA
            ReportIScsiTargetPortalsW ReportIScsiTargetsA ReportIScsiTargetsW
            ReportPersistentIScsiDevicesA ReportPersistentIScsiDevicesW ReportRadiusServerListA
            ReportRadiusServerListW SendScsiInquiry SendScsiReadCapacity SendScsiReportLuns
            SetIScsiIKEInfoW
        """,
        "iscsi_validation_surface_exact": """
            AddISNSServerA AddIScsiConnectionA AddIScsiConnectionW AddIScsiStaticTargetA
            AddIScsiStaticTargetW AddPersistentIScsiDeviceA AddPersistentIScsiDeviceW AddRadiusServerA
            ClearPersistentIScsiDevices GetIScsiIKEInfoA GetIScsiIKEInfoW GetIScsiInitiatorNodeNameA
            GetIScsiInitiatorNodeNameW LoginIScsiTargetA LoginIScsiTargetW RefreshISNSServerA
            RefreshISNSServerW RefreshIScsiSendTargetPortalW RemoveISNSServerA RemoveISNSServerW
            RemoveIScsiConnection RemoveIScsiPersistentTargetA RemoveIScsiPersistentTargetW
            RemoveIScsiSendTargetPortalW RemoveIScsiStaticTargetA RemoveIScsiStaticTargetW
            RemovePersistentIScsiDeviceA RemovePersistentIScsiDeviceW RemoveRadiusServerA
            RemoveRadiusServerW SetIScsiGroupPresharedKey SetIScsiIKEInfoA
            SetIScsiInitiatorCHAPSharedSecret SetIScsiInitiatorNodeNameA SetIScsiInitiatorNodeNameW
            SetIScsiInitiatorRADIUSSharedSecret SetIScsiTunnelModeOuterAddressA
            SetIScsiTunnelModeOuterAddressW SetupPersistentIScsiDevices SetupPersistentIScsiVolumes
        """,
    },
    "tests/windows_iso_api.rs": {
        "iso_hostabsent_census": """
            IsCrossIsolatedEnvironmentClipboardContent IsProcessInIsolatedWindowsEnvironment
        """,
        "iso_validation_surface_exact": """
            CreateAppContainerProfile DeleteAppContainerProfile
            DeriveAppContainerSidFromAppContainerName
            DeriveRestrictedAppContainerSidFromAppContainerSidAndRestrictedName
            GetAppContainerFolderPath GetAppContainerRegistryLocation IsProcessInIsolatedContainer
            IsProcessInWDAGContainer
        """,
        "iso_validation_surface_positional": """
            GetAppContainerNamedObjectPath
        """,
    },
    "tests/windows_jet_backup_api.rs": {
        "one_shot_backup_and_compact_execute": """
            JetBackupInstanceA JetBackupInstanceW JetCloseDatabase JetCloseTable JetCompactW JetDefragmentW
            JetOpenDatabaseW
        """,
        "snapshot_surface_gates_honestly": """
            JetOSSnapshotAbort JetOSSnapshotEnd JetOSSnapshotPrepare
        """,
        "streaming_external_backup_executes": """
            JetBeginExternalBackupInstance JetCloseDatabase JetCloseFileInstance JetCloseTable
            JetEndExternalBackupInstance2 JetGetAttachInfoInstanceW JetGetLogInfoInstanceW
            JetGetTruncateLogInfoInstanceW JetOpenFileInstanceW JetReadFileInstance
        """,
    },
    "tests/windows_jet_misc_api.rs": {
        "attach2_create2_and_error_info_execute": """
            JetAttachDatabase2A JetAttachDatabase2W JetAttachDatabaseA JetCloseDatabase JetCreateDatabase2A
            JetCreateDatabase2W JetDetachDatabase2A JetDetachDatabase2W JetDetachDatabaseA
            JetDetachDatabaseW JetGetErrorInfoW JetGetSessionParameter JetSetSessionParameter
        """,
        "callback_registration_roundtrip_executes": """
            JetCloseDatabase JetCloseTable JetRegisterCallback JetUnregisterCallback
        """,
        "defragment_and_compact_variants_execute": """
            JetCloseDatabase JetCloseTable JetCompactA JetDefragment2A JetDefragment2W JetDefragment3A
            JetDefragment3W JetDefragmentA
        """,
        "engine_configuration_and_init3_execute": """
            JetBackupA JetBackupW JetConfigureProcessForCrashDump JetCreateInstanceW JetEnableMultiInstanceA
            JetEnableMultiInstanceW JetInit3A JetInit3W JetSetSystemParameterW JetStopBackup
            JetStopBackupInstance JetStopService JetTerm
        """,
        "index_intersection_filter_and_preread_ranges_execute": """
            JetCloseDatabase JetCloseTable JetCreateIndexW JetIntersectIndexes JetPrereadIndexRanges
            JetSetCursorFilter
        """,
        "legacy_streaming_backup_primitives_execute": """
            JetBeginExternalBackup JetBeginExternalBackupInstance JetCloseDatabase JetCloseFile
            JetCloseFileInstance JetCloseTable JetEndExternalBackup JetEndExternalBackupInstance
            JetGetAttachInfoA JetGetAttachInfoInstanceA JetGetAttachInfoW JetGetLogInfoA
            JetGetLogInfoInstance2A JetGetLogInfoInstance2W JetGetLogInfoInstanceA JetGetLogInfoInstanceW
            JetGetLogInfoW JetGetTruncateLogInfoInstanceA JetOpenFileA JetOpenFileInstanceA JetOpenFileW
            JetReadFile JetTruncateLog JetTruncateLogInstance
        """,
        "remaining_numbered_ansi_variants_execute": """
            JetAddColumnA JetCloseDatabase JetCloseTable JetCreateIndex2A JetCreateIndex3A JetCreateIndex4A
            JetCreateInstance2A JetCreateTableA JetDeleteColumn2A JetDeleteColumn2W JetFreeBuffer
            JetGetInstanceInfoA JetSetColumnDefaultValueA JetSetDatabaseSizeA JetTerm
        """,
        "restore_surface_executes_genuine_gate": """
            JetExternalRestore2A JetExternalRestore2W JetExternalRestoreA JetExternalRestoreW JetRestore2A
            JetRestore2W JetRestoreA JetRestoreInstanceA JetRestoreInstanceW JetRestoreW
        """,
        "snapshot_freeze_family_gates_honestly": """
            JetFreeBuffer JetOSSnapshotAbort JetOSSnapshotFreezeA JetOSSnapshotFreezeW
            JetOSSnapshotGetFreezeInfoA JetOSSnapshotGetFreezeInfoW JetOSSnapshotPrepare
            JetOSSnapshotPrepareInstance JetOSSnapshotThaw JetOSSnapshotTruncateLog
            JetOSSnapshotTruncateLogInstance
        """,
        "temporary_table2_carrier_and_columnindex_ansi_execute": """
            JetCloseDatabase JetCloseTable JetCreateTableColumnIndex2A JetCreateTableColumnIndex3A
            JetCreateTableColumnIndex4A JetOpenTemporaryTable2
        """,
    },    "tests/windows_identity_api.rs": {
        "audit_category_census_positive_round_trips": """
            AuditEnumerateCategories AuditEnumerateSubCategories AuditFree
            AuditLookupCategoryGuidFromCategoryId AuditLookupCategoryIdFromCategoryGuid
            AuditLookupCategoryNameW
        """,
        "identity_crash_child": """
            AuditQuerySecurity AuditSetSecurity CredMarshalTargetInfo EnumerateSecurityPackagesA
            GetComputerObjectNameA LsaDeregisterLogonProcess LsaLookupAuthenticationPackage
            LsaOpenPolicy LsaOpenTrustedDomainByName LsaRegisterLogonProcess SaslEnumerateProfilesA
            SaslEnumerateProfilesW SaslIdentifyPackageA SaslIdentifyPackageW SspiCopyAuthIdentity
            SspiDecryptAuthIdentity SspiEncryptAuthIdentity SspiEncryptAuthIdentityEx SspiExcludePackage
            SspiGetTargetHostName SspiIsAuthIdentityEncrypted SspiMarshalAuthIdentity
            SspiPrepareForCredRead SspiPrepareForCredWrite SspiSetChannelBindingFlags
            SspiUnmarshalAuthIdentity SspiValidateAuthIdentity TokenBindingDeleteBinding
            TokenBindingGetKeyTypesClient TokenBindingGetKeyTypesServer TranslateNameA
        """,
        "identity_validation_surface_exact_machine_truths": """
            AcceptSecurityContext AcquireCredentialsHandleA AcquireCredentialsHandleW AddCredentialsA
            AddCredentialsW AddSecurityPackageA AddSecurityPackageW ApplyControlToken
            AuditComputeEffectivePolicyBySid AuditComputeEffectivePolicyByToken
            AuditEnumeratePerUserPolicy AuditLookupCategoryNameA AuditLookupSubCategoryNameA
            AuditLookupSubCategoryNameW AuditQueryGlobalSaclA AuditQueryGlobalSaclW
            AuditQueryPerUserPolicy AuditQuerySystemPolicy AuditSetGlobalSaclA AuditSetGlobalSaclW
            AuditSetPerUserPolicy AuditSetSystemPolicy ChangeAccountPasswordA ChangeAccountPasswordW
            CompleteAuthToken CredUnmarshalTargetInfo DecryptMessage DeleteSecurityContext
            DeleteSecurityPackageA DeleteSecurityPackageW EncryptMessage ExportSecurityContext
            FreeCredentialsHandle ImpersonateSecurityContext ImportSecurityContextA
            ImportSecurityContextW InitSecurityInterfaceA InitSecurityInterfaceW
            InitializeSecurityContextA InitializeSecurityContextW LsaAddAccountRights
            LsaCallAuthenticationPackage LsaClose LsaConnectUntrusted LsaCreateTrustedDomainEx
            LsaDeleteTrustedDomain LsaEnumerateAccountRights LsaEnumerateAccountsWithUserRight
            LsaEnumerateTrustedDomains LsaEnumerateTrustedDomainsEx LsaFreeMemory LsaGetAppliedCAPIDs
            LsaLogonUser LsaLookupNames LsaLookupNames2 LsaLookupSids LsaLookupSids2
            LsaNtStatusToWinError LsaQueryCAPs LsaQueryDomainInformationPolicy
            LsaQueryForestTrustInformation LsaQueryForestTrustInformation2 LsaQueryInformationPolicy
            LsaQueryTrustedDomainInfo LsaQueryTrustedDomainInfoByName
            LsaRegisterPolicyChangeNotification LsaRemoveAccountRights LsaRetrievePrivateData LsaSetCAPs
            LsaSetDomainInformationPolicy LsaSetForestTrustInformation LsaSetForestTrustInformation2
            LsaSetInformationPolicy LsaSetTrustedDomainInfoByName LsaSetTrustedDomainInformation
            LsaStorePrivateData LsaUnregisterPolicyChangeNotification MakeSignature
            QueryContextAttributesA QueryContextAttributesExA QueryContextAttributesExW
            QueryContextAttributesW QueryCredentialsAttributesA QueryCredentialsAttributesExA
            QueryCredentialsAttributesExW QueryCredentialsAttributesW QuerySecurityContextToken
            QuerySecurityPackageInfoA RevertSecurityContext SLAcquireGenuineTicket SLActivateProduct
            SLClose SLConsumeRight SLDepositOfflineConfirmationId SLDepositOfflineConfirmationIdEx
            SLFireEvent SLGenerateOfflineInstallationId SLGenerateOfflineInstallationIdEx
            SLGetApplicationInformation SLGetGenuineInformation SLGetInstalledProductKeyIds SLGetLicense
            SLGetLicenseFileId SLGetLicenseInformation SLGetLicensingStatusInformation SLGetPKeyId
            SLGetPKeyInformation SLGetPolicyInformation SLGetPolicyInformationDWORD
            SLGetProductSkuInformation SLGetReferralInformation SLGetSLIDList SLGetServerStatus
            SLGetServiceInformation SLGetWindowsInformation SLGetWindowsInformationDWORD
            SLInstallLicense SLInstallProofOfPurchase SLIsGenuineLocal SLOpen SLQueryLicenseValueFromApp
            SLRegisterEvent SLSetCurrentProductKey SLSetGenuineInformation SLUninstallLicense
            SLUninstallProofOfPurchase SLUnregisterEvent SaslAcceptSecurityContext SaslGetContextOption
            SaslGetProfilePackageA SaslGetProfilePackageW SaslInitializeSecurityContextA
            SaslInitializeSecurityContextW SaslSetContextOption SendSAS SetContextAttributesA
            SetContextAttributesW SetCredentialsAttributesA SetCredentialsAttributesW
            SslCrackCertificate SslDeserializeCertificateStore SslEmptyCacheA SslEmptyCacheW
            SslFreeCertificate SslGenerateRandomBits SslGetExtensions SslGetMaximumKeySize
            SslGetServerIdentity SspiCompareAuthIdentities SspiDecryptAuthIdentityEx
            SspiEncodeAuthIdentityAsStrings SspiEncodeStringsAsAuthIdentity SspiFreeAuthIdentity
            SspiIsPromptingNeeded SspiLocalFree SspiPromptForCredentialsA SspiPromptForCredentialsW
            SspiZeroAuthIdentity TokenBindingDeleteAllBindings TokenBindingGenerateBinding
            TokenBindingGenerateID TokenBindingGenerateIDForUri TokenBindingGenerateMessage
            TokenBindingGetHighestSupportedVersion TokenBindingVerifyMessage TranslateNameW
            VerifySignature
        """,
        "lsa_session_census_positive": """
            LsaEnumerateLogonSessions LsaFreeReturnBuffer LsaGetLogonSessionData
        """,
        "name_format_queries_positive_round_trips": """
            GetComputerObjectNameW GetUserNameExA GetUserNameExW
        """,
        "rtl_memory_functions_genuinely_absent": """
            RtlDecryptMemory RtlEncryptMemory RtlGenRandom
        """,
        "sspi_package_census_positive_round_trips": """
            EnumerateSecurityPackagesW FreeContextBuffer QuerySecurityPackageInfoW
        """,
    },
    "tests/windows_inputroot_api.rs": {
        "input_validation_surface_exact": """
            DefRawInputProc GetRawInputBuffer GetRawInputData GetRawInputDeviceInfoA
            GetRawInputDeviceInfoW GetRawInputDeviceList GetRegisteredRawInputDevices
        """,
        "input_validation_surface_positional": """
            GetCIMSSM GetCurrentInputMessageSource RegisterRawInputDevices
        """,
    },
    "tests/windows_iphelper_admin_api.rs": {
        "pure_conversions_execute": """
            ConvertIpv4MaskToLength ConvertLengthToIpv4Mask ConvertCompartmentGuidToId ConvertCompartmentIdToGuid
        """,
        "address_and_route_mutations_gate_honestly": """
            AddIPAddress DeleteIPAddress CreateUnicastIpAddressEntry DeleteUnicastIpAddressEntry
            SetUnicastIpAddressEntry CreateAnycastIpAddressEntry DeleteAnycastIpAddressEntry
            CreateIpForwardEntry2 DeleteIpForwardEntry2 SetIpForwardEntry2 CreateIpForwardEntry
            DeleteIpForwardEntry SetIpForwardEntry CreateIpNetEntry2 DeleteIpNetEntry2 SetIpNetEntry2
            CreateIpNetEntry DeleteIpNetEntry SetIpNetEntry SetIpInterfaceEntry SetIfEntry
            FlushIpNetTable FlushIpNetTable2 FlushIpPathTable IpReleaseAddress IpRenewAddress
            CreateProxyArpEntry DeleteProxyArpEntry
        """,
        "privileged_and_session_mutations_gate_honestly": """
            CreatePersistentTcpPortReservation DeletePersistentTcpPortReservation
            CreatePersistentUdpPortReservation DeletePersistentUdpPortReservation
            LookupPersistentTcpPortReservation LookupPersistentUdpPortReservation SetTcpEntry
            EnableRouter UnenableRouter DisableMediaSense RestoreMediaSense SetIpTTL SetIpStatistics
            SetIpStatisticsEx SetCurrentThreadCompartmentId SetCurrentThreadCompartmentScope
            SetSessionCompartmentId SetJobCompartmentId SetDnsSettings SetInterfaceDnsSettings
            SetNetworkInformation CreateSortedAddressPairs SetPerTcpConnectionEStats
            SetPerTcp6ConnectionEStats CancelIfTimestampConfigChange
        """,
        "deprecated_packet_filter_surface_reports_unimplemented": """
            PfCreateInterface PfDeleteInterface PfAddFiltersToInterface PfRemoveFiltersFromInterface
            PfRemoveFilterHandles PfAddGlobalFilterToInterface PfRemoveGlobalFilterFromInterface
            PfBindInterfaceToIPAddress PfBindInterfaceToIndex PfUnBindInterface PfRebindFilters
            PfGetInterfaceStatistics PfMakeLog PfDeleteLog PfSetLogBuffer PfTestPacket
        """,
        "sendarp_and_nhp_and_fl_execute": """
            SendARP NhpAllocateAndGetInterfaceInfoFromStack CreateFlVirtualInterface
            DeleteFlVirtualInterface SetFlVirtualInterface
        """,
    },
    "tests/windows_rpc_binding_api.rs": {
        "binding_lifecycle_and_object_roundtrips_execute": """
            RpcBindingCopy RpcBindingFree RpcBindingFromStringBindingA RpcBindingFromStringBindingW
            RpcBindingInqObject RpcBindingReset RpcBindingSetObject RpcBindingToStringBindingA
            RpcBindingToStringBindingW RpcStringFreeA RpcStringFreeW UuidCreate UuidEqual UuidIsNil
        """,
        "binding_options_create_template_and_misc_execute": """
            RpcBindingCreateA RpcBindingCreateW RpcBindingFree RpcBindingFromStringBindingA
            RpcBindingInqAuthInfoA RpcBindingInqAuthInfoW RpcBindingInqMaxCalls RpcBindingInqOption
            RpcBindingServerFromClient RpcBindingSetOption RpcBindingToStringBindingA RpcBindingVectorFree
            RpcServerInqBindings RpcStringFreeA
        """,
        "binding_bind_unbind_and_auth_ex_surface_execute": """
            RpcBindingBind RpcBindingFree RpcBindingFromStringBindingA RpcBindingInqAuthClientA
            RpcBindingInqAuthClientExA RpcBindingInqAuthClientExW RpcBindingInqAuthClientW
            RpcBindingSetAuthInfoA RpcBindingSetAuthInfoW RpcBindingUnbind
        """,
    },
    "tests/windows_rpc_extra_api.rs": {
        "context_handle_surface_validation_executes": """
            NDRCContextBinding NDRCContextMarshall NDRCContextUnmarshall NDRSContextMarshall
            NDRSContextMarshall2 NDRSContextMarshallEx NDRSContextUnmarshall NDRSContextUnmarshall2
            NDRSContextUnmarshallEx
        """,
        "mgmt_settings_and_authx_execute": """
            RpcBindingFree RpcBindingFromStringBindingA RpcBindingInqAuthInfoExA RpcBindingInqAuthInfoExW
            RpcBindingSetAuthInfoExA RpcBindingSetAuthInfoExW RpcMgmtSetCancelTimeout RpcMgmtSetComTimeout
            RpcMgmtSetServerStackSize
        """,
        "server_protseq_variants_execute": """
            RpcBindingFree RpcBindingFromStringBindingA RpcBindingToStringBindingW RpcServerUseAllProtseqs
            RpcServerUseAllProtseqsEx RpcServerUseAllProtseqsIf RpcServerUseAllProtseqsIfEx
            RpcServerUseProtseqEpExA RpcServerUseProtseqEpExW RpcServerUseProtseqIfA
            RpcServerUseProtseqIfExA RpcServerUseProtseqIfExW RpcServerUseProtseqIfW RpcStringBindingParseW
            RpcStringFreeW
        """,
    },
    "tests/windows_rpc_irpc_api.rs": {
        "irpc_allocator_and_status_mapping_execute": """
            I_RpcAllocate I_RpcExceptionFilter I_RpcFree I_RpcMapWin32Status
        """,
        "irpc_binding_creation_and_inquiry_execute": """
            I_RpcBindingCopy I_RpcBindingCreateNP I_RpcBindingInqClientTokenAttributes
            I_RpcBindingInqDynamicEndpointA I_RpcBindingInqDynamicEndpointW I_RpcBindingInqLocalClientPID
            I_RpcBindingInqMarshalledTargetInfo I_RpcBindingInqSecurityContext
            I_RpcBindingInqSecurityContextKeyInfo I_RpcBindingInqTransportType I_RpcBindingInqWireIdForSnego
            I_RpcBindingIsClientLocal I_RpcBindingIsServerLocal I_RpcBindingSetPrivateOption
            I_RpcBindingToStaticStringBindingW RpcBindingFree RpcStringFreeA RpcStringFreeW
        """,
        "irpc_server_surface_and_mutex_execute": """
            I_RpcClearMutex I_RpcDeleteMutex I_RpcMgmtEnableDedicatedThreadPool I_RpcPauseExecution
            I_RpcRequestMutex I_RpcServerGetAssociationID I_RpcServerInqAddressChangeFn
            I_RpcServerInqLocalConnAddress I_RpcServerInqRemoteConnAddress I_RpcServerInqTransportType
            I_RpcServerRegisterForwardFunction I_RpcServerSetAddressChangeFn I_RpcServerUseProtseq2A
            I_RpcServerUseProtseq2W I_RpcServerUseProtseqEp2A I_RpcServerUseProtseqEp2W
            I_RpcTurnOnEEInfoPropagation
        """,
        "irpc_buffer_and_ns_surface_execute": """
            I_RpcFreeBuffer I_RpcFreePipeBuffer I_RpcGetBuffer I_RpcGetCurrentCallHandle
            I_RpcNsBindingSetEntryNameA I_RpcNsBindingSetEntryNameW I_RpcNsGetBuffer
            I_RpcNsInterfaceExported I_RpcNsInterfaceUnexported I_RpcNsSendReceive I_RpcReallocPipeBuffer
            I_RpcSendReceive I_RpcSessionStrictContextHandle I_RpcSsDontSerializeContext RpcBindingFree
            RpcBindingFromStringBindingA
        """,
    },
    "tests/windows_rpc_marshall_api.rs": {
        "ndr_marshalling_surface_machine_truth": """
            Ndr64AsyncClientCall Ndr64AsyncServerCall64 Ndr64AsyncServerCallAll Ndr64DcomAsyncClientCall
            Ndr64DcomAsyncStubCall NdrAllocate NdrAsyncClientCall NdrAsyncServerCall
            NdrByteCountPointerBufferSize NdrByteCountPointerFree NdrByteCountPointerMarshall
            NdrByteCountPointerUnmarshall NdrClearOutParameters NdrClientCall2 NdrClientCall3
            NdrClientContextMarshall NdrClientContextUnmarshall NdrClientInitialize NdrClientInitializeNew
            NdrComplexArrayBufferSize NdrComplexArrayFree NdrComplexArrayMarshall NdrComplexArrayMemorySize
            NdrComplexArrayUnmarshall NdrComplexStructBufferSize NdrComplexStructFree
            NdrComplexStructMarshall NdrComplexStructMemorySize NdrComplexStructUnmarshall
            NdrConformantArrayBufferSize NdrConformantArrayFree NdrConformantArrayMarshall
            NdrConformantArrayMemorySize NdrConformantArrayUnmarshall NdrConformantStringBufferSize
            NdrConformantStringMarshall NdrConformantStringMemorySize NdrConformantStringUnmarshall
            NdrConformantStructBufferSize NdrConformantStructFree NdrConformantStructMarshall
            NdrConformantStructMemorySize NdrConformantStructUnmarshall NdrConformantVaryingArrayBufferSize
            NdrConformantVaryingArrayFree NdrConformantVaryingArrayMarshall
            NdrConformantVaryingArrayMemorySize NdrConformantVaryingArrayUnmarshall
            NdrConformantVaryingStructBufferSize NdrConformantVaryingStructFree
            NdrConformantVaryingStructMarshall NdrConformantVaryingStructMemorySize
            NdrConformantVaryingStructUnmarshall NdrContextHandleInitialize NdrContextHandleSize NdrConvert
            NdrConvert2 NdrCreateServerInterfaceFromStub NdrDcomAsyncClientCall NdrDcomAsyncStubCall
            NdrEncapsulatedUnionBufferSize NdrEncapsulatedUnionFree NdrEncapsulatedUnionMarshall
            NdrEncapsulatedUnionMemorySize NdrEncapsulatedUnionUnmarshall NdrFixedArrayBufferSize
            NdrFixedArrayFree NdrFixedArrayMarshall NdrFixedArrayMemorySize NdrFixedArrayUnmarshall
            NdrFullPointerXlatFree NdrFullPointerXlatInit NdrGetBuffer NdrInterfacePointerBufferSize
            NdrInterfacePointerFree NdrInterfacePointerMarshall NdrInterfacePointerMemorySize
            NdrInterfacePointerUnmarshall NdrMesProcEncodeDecode NdrMesProcEncodeDecode2
            NdrMesProcEncodeDecode3 NdrMesSimpleTypeAlignSize NdrMesSimpleTypeAlignSizeAll
            NdrMesSimpleTypeDecode NdrMesSimpleTypeDecodeAll NdrMesSimpleTypeEncode
            NdrMesSimpleTypeEncodeAll NdrMesTypeAlignSize NdrMesTypeAlignSize2 NdrMesTypeAlignSize3
            NdrMesTypeDecode NdrMesTypeDecode2 NdrMesTypeDecode3 NdrMesTypeEncode NdrMesTypeEncode2
            NdrMesTypeEncode3 NdrMesTypeFree2 NdrMesTypeFree3 NdrNonConformantStringBufferSize
            NdrNonConformantStringMarshall NdrNonConformantStringMemorySize NdrNonConformantStringUnmarshall
            NdrNonEncapsulatedUnionBufferSize NdrNonEncapsulatedUnionFree NdrNonEncapsulatedUnionMarshall
            NdrNonEncapsulatedUnionMemorySize NdrNonEncapsulatedUnionUnmarshall NdrNsGetBuffer
            NdrNsSendReceive NdrPartialIgnoreClientBufferSize NdrPartialIgnoreClientMarshall
            NdrPartialIgnoreServerInitialize NdrPartialIgnoreServerUnmarshall NdrPointerBufferSize
            NdrPointerFree NdrPointerMarshall NdrPointerMemorySize NdrPointerUnmarshall NdrRangeUnmarshall
            NdrSendReceive NdrServerCall2 NdrServerCallAll NdrServerCallNdr64 NdrServerContextMarshall
            NdrServerContextNewMarshall NdrServerContextNewUnmarshall NdrServerContextUnmarshall
            NdrServerInitialize NdrServerInitializeMarshall NdrServerInitializeNew
            NdrServerInitializePartial NdrServerInitializeUnmarshall NdrSimpleStructBufferSize
            NdrSimpleStructFree NdrSimpleStructMarshall NdrSimpleStructMemorySize NdrSimpleStructUnmarshall
            NdrStubCall2 NdrStubCall3 NdrUserMarshalBufferSize NdrUserMarshalFree NdrUserMarshalMarshall
            NdrUserMarshalMemorySize NdrUserMarshalSimpleTypeConvert NdrUserMarshalUnmarshall
            NdrVaryingArrayBufferSize NdrVaryingArrayFree NdrVaryingArrayMarshall NdrVaryingArrayMemorySize
            NdrVaryingArrayUnmarshall NdrXmitOrRepAsBufferSize NdrXmitOrRepAsFree NdrXmitOrRepAsMarshall
            NdrXmitOrRepAsMemorySize NdrXmitOrRepAsUnmarshall RpcErrorGetNextRecord RpcMgmtEpEltInqNextW
            RpcServerInterfaceGroupActivate RpcServerInterfaceGroupClose RpcServerInterfaceGroupCreateA
            RpcServerInterfaceGroupCreateW RpcServerInterfaceGroupDeactivate
            RpcServerInterfaceGroupInqBindings RpcServerRegisterIf3
        """,
    },
    "tests/windows_winsock_catalog_api.rs": {
        "catalog_mutation_validation_paths_execute_honestly": """
            WSACleanup WSAGetLastError WSARemoveServiceClass WSAStartup WSCDeinstallProvider
            WSCDeinstallProvider32 WSCEnableNSProvider WSCEnableNSProvider32 WSCGetApplicationCategory WSCInstallNameSpace
            WSCInstallNameSpace32 WSCInstallNameSpaceEx WSCInstallNameSpaceEx32 WSCInstallProvider WSCInstallProvider64_32
            WSCInstallProviderAndChains64_32 WSCSetApplicationCategory WSCUnInstallNameSpace WSCUnInstallNameSpace32 WSCUpdateProvider
            WSCUpdateProvider32 WSCWriteNameSpaceOrder WSCWriteNameSpaceOrder32 WSCWriteProviderOrder WSCWriteProviderOrder32
            """,
        "getaddrinfoex_and_registration_surface_execute": """
            FreeAddrInfoEx FreeAddrInfoExW GetAddrInfoExA GetAddrInfoExCancel GetAddrInfoExOverlappedResult
            GetAddrInfoExW SetAddrInfoExA SetAddrInfoExW WSACleanup WSAGetLastError
            """,
        "namespace_provider_enumeration_executes": """
            WSACleanup WSAEnumNameSpaceProvidersA WSAEnumNameSpaceProvidersExA WSAEnumNameSpaceProvidersExW WSAEnumNameSpaceProvidersW
            WSAGetLastError WSCEnumNameSpaceProviders32 WSCEnumNameSpaceProvidersEx32
            """,
        "protocol_catalog_wsc_enumeration_and_provider_info_execute": """
            WSACleanup WSCEnumProtocols WSCEnumProtocols32 WSCGetProviderInfo WSCGetProviderPath
            accept
            """,
        "service_class_and_lookup_machinery_execute": """
            WSACleanup WSAGetQOSByName WSAGetServiceClassInfoA WSAGetServiceClassInfoW WSAGetServiceClassNameByClassIdA
            WSAGetServiceClassNameByClassIdW WSAInstallServiceClassA WSAInstallServiceClassW WSALookupServiceBeginA WSALookupServiceBeginW
            WSALookupServiceEnd WSALookupServiceNextA WSALookupServiceNextW WSANSPIoctl WSASetServiceA
            WSASetServiceW closesocket socket
            """,
        "socket_security_validation_paths_execute": """
            SetSocketMediaStreamingMode WPUCompleteOverlappedRequest WSAAdvertiseProvider WSACleanup WSADeleteSocketPeerTargetName
            WSAGetLastError WSAImpersonateSocketPeer WSAProviderCompleteAsyncCall WSAProviderConfigChange WSAQuerySocketSecurity
            WSARevertImpersonation WSASetSocketPeerTargetName WSASetSocketSecurity WSAUnadvertiseProvider closesocket
            socket
            """,
    },
    "tests/windows_winsock_core_api.rs": {
        "byte_order_and_inet_conversions_roundtrip": """
            InetNtopW InetPtonW WSACleanup WSAHtonl WSAHtons
            WSANtohl WSANtohs WSAStartup closesocket htonl
            htons inet_addr inet_ntoa inet_ntop inet_pton
            listen ntohl ntohs socket
            """,
        "select_poll_ioctl_and_socket_options_execute": """
            WSACleanup WSAPoll accept closesocket connect
            getsockopt ioctlsocket select send setsockopt
            socket
            """,
        "startup_hostname_and_error_machinery_execute": """
            GetHostNameW WSACleanup WSAGetLastError WSASetLastError __WSAFDIsSet
            closesocket gethostname socket
            """,
        "tcp_loopback_roundtrip_executes_end_to_end": """
            WSACleanup WSAGetLastError accept closesocket connect
            getpeername ntohs recv send shutdown
            socket
            """,
        "udp_loopback_and_wsa_vector_io_execute": """
            WSACleanup WSARecvFrom WSASendTo WSASocketW bind
            closesocket getsockname htonl htons recvfrom
            sendto
            """,
    },
    "tests/windows_winsock_events_api.rs": {
        "duplicate_socket_and_disconnect_execute": """
            WSACleanup WSADuplicateSocketW WSAGetLastError WSARecvDisconnect WSASendDisconnect
            WSASocketW WSAStartup accept closesocket connect
            recv socket
            """,
        "event_lifecycle_and_wait_execute": """
            WSACleanup WSACloseEvent WSACreateEvent WSAResetEvent WSASetEvent
            WSAWaitForMultipleEvents
            """,
        "event_select_reports_connect_and_accept_events": """
            WSAAccept WSACleanup WSACloseEvent WSACreateEvent WSAEnumNetworkEvents
            WSAEventSelect WSAGetLastError WSAWaitForMultipleEvents accept closesocket
            connect select socket
            """,
        "extension_functions_resolve_and_acceptex_executes": """
            AcceptEx GetAcceptExSockaddrs TransmitFile WSACleanup WSACloseEvent
            WSACreateEvent WSAGetLastError WSAGetOverlappedResult WSAIoctl accept
            bind closesocket connect getsockname htonl
            listen ntohs socket
            """,
        "legacy_blocking_and_async_database_machinery_execute": """
            WSAAsyncGetHostByName WSAAsyncGetProtoByName WSAAsyncGetProtoByNumber WSAAsyncGetServByName WSAAsyncGetServByPort
            WSACancelAsyncRequest WSACancelBlockingCall WSACleanup WSAGetLastError WSAIsBlocking
            WSASetBlockingHook WSAUnhookBlockingHook htons
            """,
        "overlapped_recv_completes_through_wsa_getoverlappedresult": """
            WSACleanup WSACloseEvent WSACreateEvent WSAGetLastError WSAGetOverlappedResult
            WSARecv accept closesocket connect recv
            send socket
            """,
    },
    "tests/windows_winsock_misc_api.rs": {
        "async_select_and_duplicate_ansi_execute": """
            WSAAsyncSelect WSACleanup WSADuplicateSocketA WSAEventSelect WSAGetLastError
            WSAStartup closesocket htonl htons select
            send socket
            """,
        "connectbyname_ansi_and_async_hostbyaddr_execute": """
            WSAAsyncGetHostByAddr WSACancelAsyncRequest WSACleanup WSAConnectByNameA WSAGetLastError
            accept bind closesocket connect getsockname
            listen ntohs socket
            """,
        "legacy_mswsock_service_database_validation_executes": """
            GetAddressByNameA GetAddressByNameW GetNameByTypeA GetNameByTypeW GetServiceA
            GetServiceW GetTypeByNameA GetTypeByNameW SetServiceA SetServiceW
            WSACleanup WSAGetLastError
            """,
        "rtl_ansi_conversion_twins_roundtrip": """
            RtlEthernetAddressToStringA RtlEthernetStringToAddressA RtlIpv4AddressToStringA RtlIpv4AddressToStringExA RtlIpv4StringToAddressA
            RtlIpv4StringToAddressExA RtlIpv6AddressToStringA RtlIpv6AddressToStringExA RtlIpv6AddressToStringExW RtlIpv6StringToAddressA
            RtlIpv6StringToAddressExA RtlIpv6StringToAddressExW WSACleanup
            """,
        "socket_variants_and_sendmsg_execute": """
            WSACleanup WSAConnect WSAGetLastError WSAJoinLeaf WSARecvEx
            WSASend WSASendMsg WSASocketA accept bind
            closesocket connect getsockname listen ntohs
            recv socket
            """,
        "wsc_provider_info_variants_and_notification_surface_execute": """
            EnumProtocolsA ProcessSocketNotifications WSACleanup WSAGetLastError WSCEnumProtocols
            WSCGetProviderInfo32 WSCGetProviderPath32 WSCSetProviderInfo WSCSetProviderInfo32
            """,
    },
    "tests/windows_mf_core_api.rs": {
        "startup_time_and_muldiv_execute": """
MFAverageTimePerFrameToFrameRate
            MFFrameRateToAverageTimePerFrame MFGetSystemTime
            MFGetTimerPeriodicity MFHeapAlloc MFHeapFree MFShutdown
            MFllMulDiv MFStartup
            """,
        "attribute_store_and_serialization_roundtrip": """
MFCreateAttributes MFGetAttributesAsBlob
            MFGetAttributesAsBlobSize MFInitAttributesFromBlob MFShutdown
            """,
        "collections_samples_and_buffers_execute": """
MFCreateAlignedMemoryBuffer MFCreateCollection
            MFCreateMemoryBuffer MFCreateSample MFShutdown
            """,
        "event_queue_and_async_result_machinery_execute": """
MFCreateEventQueue MFCreateMediaEvent MFShutdown
            """,
        },
    "tests/windows_mf_format_api.rs": {
        "image_size_stride_and_plane_arithmetic_execute": """
MFCalculateBitmapImageSize MFCalculateImageSize MFGetPlaneSize
            MFGetStrideForBitmapInfoHeader MFShutdown
            """,
        "fp16_conversion_roundtrips_exactly": """
MFConvertFromFP16Array MFConvertToFP16Array MFShutdown
            """,
        "format_classification_and_dx_mapping_execute": """
MFGetUncompressedVideoFormat MFInitVideoFormat MFIsFormatYUV
            MFMapDX9FormatToDXGIFormat MFMapDXGIFormatToDX9Format
            MFShutdown
            """,
        "media_type_creation_and_conversion_execute": """
MFCompareFullToPartialMediaType MFCreateAudioMediaType
            MFCreateMediaType MFCreateVideoMediaType
            MFCreateVideoMediaTypeFromSubtype
            MFCreateWaveFormatExFromMFMediaType
            MFInitMediaTypeFromWaveFormatEx MFInitVideoFormat_RGB
            MFShutdown MFUnwrapMediaType MFWrapMediaType
            """,
        "video_format_init_and_validate_execute": """
MFConvertColorInfoFromDXVA MFConvertColorInfoToDXVA
            MFInitVideoFormat MFShutdown MFValidateMediaTypeSize
            """,
        },
    "tests/windows_mf_workqueue_api.rs": {
        "work_queue_allocation_and_callback_dispatch_execute": """
MFAllocateSerialWorkQueue MFAllocateWorkQueue MFLockWorkQueue
            MFPutWorkItem MFPutWorkItem2 MFShutdown MFUnlockWorkQueue
            """,
        "platform_locking_and_shared_queue_execute": """
MFLockPlatform MFLockSharedWorkQueue MFShutdown
            MFUnlockPlatform MFUnlockWorkQueue
            """,
        "mmcss_query_surface_executes_on_real_queues": """
MFAllocateWorkQueue MFGetWorkQueueMMCSSClass
            MFGetWorkQueueMMCSSPriority MFGetWorkQueueMMCSSTaskId
            MFLockWorkQueue MFRegisterPlatformWithMMCSS MFShutdown
            MFUnlockWorkQueue MFUnregisterPlatformFromMMCSS
            """,
        "periodic_callbacks_and_scheduled_work_execute": """
MFAddPeriodicCallback MFCancelWorkItem MFRemovePeriodicCallback
            MFScheduleWorkItem MFShutdown
            """,
        "async_result_and_invoke_callback_execute": """
MFAllocateWorkQueue MFCreateAsyncResult MFInvokeCallback
            MFPutWaitingWorkItem MFPutWorkItemEx MFPutWorkItemEx2
            MFScheduleWorkItemEx MFShutdown
            """,
        },
    "tests/windows_mf_topology_api.rs": {
        "mft_enumeration_reads_the_real_transform_catalog": """
MFShutdown MFTEnum MFTEnum2 MFTEnumEx MFTGetInfo
            """,
        "topology_and_node_construction_execute": """
MFCreateTopology MFCreateTopologyNode MFGetTopoNodeCurrentType
            MFShutdown
            """,
        "stream_and_presentation_descriptors_round_trip": """
MFCreateMediaType MFCreatePresentationDescriptor
            MFCreateSequencerSegmentOffset MFCreateStreamDescriptor
            MFDeserializePresentationDescriptor
            MFSerializePresentationDescriptor MFShutdown
            """,
        "transcode_and_mux_factories_execute": """
MFCreateCollection MFCreateMediaType
            MFCreateMuxStreamAttributes MFCreateMuxStreamMediaType
            MFCreateMuxStreamSample MFCreateSample
            MFCreateSimpleTypeHandler MFCreateSourceResolver
            MFCreateTranscodeProfile MFCreateTranscodeSinkActivate
            MFGetPluginControl MFGetSupportedMimeTypes
            MFGetSupportedSchemes MFShutdown
            """,
        "local_handler_registration_and_getservice_execute": """
MFCreateSequencerSource MFCreateTranscodeSinkActivate
            MFRegisterLocalByteStreamHandler MFRegisterLocalSchemeHandler
            MFShutdown
            """,
        },
    "tests/windows_mf_pipeline_api.rs": {
        "source_reader_genuinely_decodes_a_real_wav_file": """
MFCreateFile MFCreateSourceReaderFromURL MFShutdown
            """,
        "sink_writer_genuinely_encodes_wav_output": """
MFCreateMediaType MFCreateMemoryBuffer MFCreateSample
            MFCreateSinkWriterFromURL MFShutdown
            """,
        "media_session_and_renderer_activates_construct": """
MFCreateAudioRendererActivate MFCreateMediaSession
            MFCreatePresentationClock MFCreateSystemTimeSource
            MFCreateTrackedSample MFCreateVideoRendererActivate MFShutdown
            """,
        "media_sink_factories_construct_over_real_byte_streams": """
MFCreate3GPMediaSink MFCreateAC3MediaSink MFCreateADTSMediaSink
            MFCreateAVIMediaSink MFCreateFMPEG4MediaSink
            MFCreateMP3MediaSink MFCreateMPEG4MediaSink MFCreateMediaType
            MFCreateTempFile MFCreateWAVEMediaSink MFShutdown
            """,
        "buffer_wrappers_and_byte_stream_bridges_execute": """
MFCreateLegacyMediaBufferOnMFMediaBuffer
            MFCreateMFByteStreamOnStream MFCreateMediaBufferFromMediaType
            MFCreateMediaBufferWrapper MFCreateMediaType
            MFCreateMemoryBuffer MFCreateSample
            MFCreateStreamOnMFByteStream MFCreateTempFile MFShutdown
            """,
        },
    "tests/windows_mf_misc_api.rs": {
        "image_copy_and_2d_buffer_execute": """
MFCopyImage MFCreate2DMediaBuffer MFShutdown
            """,
        "sample_split_and_combine_execute": """
MFCombineSamples MFCreateMemoryBuffer MFCreateSample MFShutdown
            MFSplitSample
            """,
        "media_type_conversion_family_executes": """
MFCreateVideoMediaTypeFromBitMapInfoHeader MFShutdown
            MFTranscodeGetAudioOutputAvailableTypes
            """,
        "mft_register_unregister_round_trip_in_real_registry": """
MFShutdown MFTEnum MFTRegister MFTUnregister
            """,
        "system_objects_and_enumeration_execute": """
MFCreateAttributes MFCreateAudioRenderer
            MFCreateCredentialCache MFCreateMediaSession
            MFCreateRemoteDesktopPlugin MFCreateStandardQualityManager
            MFCreateTopoLoader MFEnumDeviceSources MFGetSystemId MFShutdown
            MFShutdownObject
            """,
        "property_and_serialization_bridges_execute": """
MFCreateAttributes MFCreateMFByteStreamOnStreamEx
            MFCreateMFByteStreamWrapper MFCreateStreamOnMFByteStream
            MFCreateTempFile MFSerializeAttributesToStream MFShutdown
            """,
        },
    "tests/windows_mf_factories_api.rs": {
        "asf_container_machinery_constructs_genuinely": """
MFCreateASFContentInfo MFCreateASFIndexer MFCreateASFMediaSink
            MFCreateASFMediaSinkActivate MFCreateASFMultiplexer
            MFCreateASFProfile MFCreateASFSplitter
            MFCreateASFStreamSelector MFCreateASFStreamingMediaSink
            MFCreateASFStreamingMediaSinkActivate
            MFCreatePresentationDescriptorFromASFProfile MFCreateTempFile
            MFCreateTranscodeSinkActivate MFShutdown
            """,
        "transcode_pipeline_constructs_over_real_media": """
MFCreateAttributes MFCreateMediaType MFCreateSourceResolver
            MFCreateTempFile MFCreateTranscodeProfile
            MFCreateTranscodeTopology
            MFCreateTranscodeTopologyFromByteStream MFShutdown
            """,
        "camera_sensor_and_device_factories_execute": """
MFCreateCameraControlMonitor
            MFCreateCameraOcclusionStateMonitor
            MFCreateExtendedCameraIntrinsics MFCreateRelativePanelWatcher
            MFCreateSensorActivityMonitor MFCreateSensorGroup
            MFCreateSensorProfileCollection MFIsVirtualCameraTypeSupported
            MFShutdown
            """,
        "content_protection_and_pmp_surface_execute": """
MFCreateContentProtectionDevice MFCreateMediaType
            MFCreatePMPMediaSession MFCreatePMPServer
            MFCreatePresentationDescriptor
            MFCreateProtectedEnvironmentAccess MFCreateStreamDescriptor
            MFGetContentProtectionSystemCLSID
            MFIsContentProtectionDeviceSupported
            MFRequireProtectedEnvironment MFShutdown
            """,
        "presentation_pipeline_objects_construct": """
MFCreateMediaType MFCreateNetSchemePlugin MFCreateProxyLocator
            MFCreateSampleCopierMFT MFCreateVideoMixer
            MFCreateVideoMixerAndPresenter MFCreateVideoPresenter
            MFCreateVideoSampleAllocator MFCreateVideoSampleAllocatorEx
            MFShutdown
            """,
        },
    "tests/windows_mf_init_api.rs": {
        "init_media_type_family_converts_real_format_structures": """
MFCreateAMMediaTypeFromMFMediaType
            MFCreateMFVideoFormatFromMFMediaType MFCreateMediaType
            MFCreateVideoMediaTypeFromBitMapInfoHeaderEx
            MFInitMediaTypeFromAMMediaType MFInitMediaTypeFromMFVideoFormat
            MFInitMediaTypeFromMPEG1VideoInfo
            MFInitMediaTypeFromMPEG2VideoInfo
            MFInitMediaTypeFromVideoInfoHeader
            MFInitMediaTypeFromVideoInfoHeader2 MFInitVideoFormat_RGB
            MFShutdown
            """,
        "dxgi_device_manager_lock_round_trip": """
MFCreateDXGIDeviceManager MFGetDXGIDeviceManageMode
            MFLockDXGIDeviceManager MFShutdown MFUnlockDXGIDeviceManager
            """,
        "opm_video_output_enumeration_executes": """
OPMGetVideoOutputsFromHMONITOR
            """,
        "async_file_creation_machinery_executes": """
MFBeginCreateFile MFCancelCreateFile MFShutdown
            """,
        "sample_grabber_and_transform_activates_construct": """
MFCreateDeviceSourceActivate MFCreateMediaExtensionActivate
            MFCreateMediaType MFCreateSampleGrabberSinkActivate
            MFCreateTransformActivate MFPCreateMediaPlayer MFShutdown
            """,
        },
    "tests/windows_mf_final_api.rs": {
        "source_reader_variants_decode_genuine_content": """
MFCreateAggregateSource MFCreateCollection
            MFCreateMFByteStreamOnStream MFCreateMediaType
            MFCreateSinkWriterFromMediaSink
            MFCreateSourceReaderFromByteStream
            MFCreateSourceReaderFromMediaSource MFCreateSourceResolver
            MFCreateTempFile MFCreateWAVEMediaSink MFShutdown
            """,
        "encoder_activates_and_local_mft_registration_execute": """
MFCreateMediaType MFCreateWMAEncoderActivate
            MFCreateWMVEncoderActivate MFShutdown MFTRegisterLocal
            MFTRegisterLocalByCLSID MFTUnregisterLocal
            MFTUnregisterLocalByCLSID
            """,
        "asf_pieces_and_mux_sink_construct": """
MFCreateASFIndexerByteStream
            MFCreateASFProfileFromPresentationDescriptor MFCreateAttributes
            MFCreateMediaType MFCreateMuxSink
            MFCreatePresentationDescriptor MFCreateStreamDescriptor
            MFCreateTempFile MFShutdown
            """,
        "signed_library_service_and_representation_surface_execute": """
MFCreateMediaSession MFCreateMediaType
            MFCreateMediaTypeFromRepresentation
            MFCreatePropertiesFromMediaType MFGetMFTMerit MFGetService
            MFInitAMMediaTypeFromMFMediaType MFLoadSignedLibrary MFShutdown
            MFTEnumEx
            """,
        "device_source_and_mmcs_async_pairs_execute": """
MFAllocateWorkQueueEx MFBeginRegisterWorkQueueWithMMCSS
            MFBeginRegisterWorkQueueWithMMCSSEx
            MFBeginUnregisterWorkQueueWithMMCSS MFCreateAttributes
            MFCreateDeviceSource MFEndCreateFile MFShutdown
            MFUnlockWorkQueue MFEndRegisterWorkQueueWithMMCSS
            """,
        "dxva_and_opm_surface_probe_execute": """
DXVA2CreateDirect3DDeviceManager9 DXVA2CreateVideoService
            DXVAHD_CreateDevice OPMGetVideoOutputForTarget
            OPMGetVideoOutputsFromHMONITOR
            OPMGetVideoOutputsFromIDirect3DDevice9Object OPMXboxEnableHDCP
            OPMXboxGetHDCPStatus OPMXboxGetHDCPStatusAndType
            """,
        },
    "tests/windows_mf_tail_api.rs": {
        "property_store_factories_and_buffer_surface_bridges_execute": """
CreateNamedPropertyStore CreatePropertyStore
            MFCreateD3D12SynchronizationObject
            MFCreateDXGICrossAdapterBuffer MFCreateDXGISurfaceBuffer
            MFCreateDXSurfaceBuffer MFCreateMediaTypeFromProperties
            MFCreateVideoSampleFromSurface MFCreateWICBitmapBuffer
            MFShutdown
            """,
        "camera_sensor_tail_and_extended_intrinsics_execute": """
MFCreateExtendedCameraIntrinsicModel MFCreateSensorProfile
            MFCreateSensorStream MFCreateVirtualCamera MFShutdown
            """,
        "content_decryptor_and_encrypted_store_execute": """
MFCreateContentDecryptorContext
            MFCreateEncryptedMediaExtensionsStoreActivate MFGetLocalId
            MFShutdown
            """,
        "stream_bridges_and_deserialization_tail_execute": """
MFCreateAttributes MFCreateStreamOnMFByteStreamEx
            MFCreateTempFile MFDeserializeAttributesFromStream
            MFSerializeAttributesToStream MFShutdown
            """,
        "video_renderer_and_mmcs_end_pairs_execute": """
MFAllocateWorkQueue MFBeginUnregisterWorkQueueWithMMCSS
            MFCreateVideoRenderer MFShutdown MFEndUnregisterWorkQueueWithMMCSS
            """,
        },
    "tests/windows_winsock_name_api.rs": {
        "getaddrinfo_localhost_resolves_in_all_widths": """
            FreeAddrInfoW GetAddrInfoW WSACleanup WSAStartup freeaddrinfo
            getaddrinfo htonl
            """,
        "legacy_hostent_and_service_databases_execute": """
            WSACleanup gethostbyaddr gethostbyname getprotobyname getprotobynumber
            getservbyname getservbyport htons ntohs
            """,
        "name_info_and_address_string_conversions_execute": """
            GetNameInfoW WSAAddressToStringA WSAAddressToStringW WSACleanup WSAGetLastError
            WSAStringToAddressA WSAStringToAddressW getnameinfo ntohs
            """,
        "protocol_enumeration_and_connectbyname_execute": """
            EnumProtocolsW WSACleanup WSAConnectByList WSAConnectByNameW WSAEnumProtocolsA
            WSAEnumProtocolsW WSAGetLastError accept bind closesocket
            connect getsockname listen ntohs socket
            """,
        "rtl_string_conversion_family_roundtrips": """
            RtlEthernetAddressToStringW RtlEthernetStringToAddressW RtlIpv4AddressToStringExW RtlIpv4AddressToStringW RtlIpv4StringToAddressExW
            RtlIpv4StringToAddressW RtlIpv6AddressToStringW RtlIpv6StringToAddressW WSACleanup
            """,
    },
    "tests/windows_wintrust_api.rs": {
        "wintrust_policy_census_positive": """
            WintrustGetDefaultForUsage WintrustGetRegPolicyFlags
        """,
        "wintrust_validation_surface_positional": """
            WTHelperGetProvCertFromChain WTHelperGetProvPrivateDataFromChain
            WTHelperGetProvSignerFromChain WTHelperProvDataFromStateData WintrustAddActionID
            WintrustAddDefaultForUsage WintrustLoadFunctionPointers WintrustRemoveActionID
            WintrustSetDefaultIncludePEPageHashes WintrustSetRegPolicyFlags
        """,
        "wt_shape_child": """
            OpenPersonalTrustDBDialog OpenPersonalTrustDBDialogEx WTHelperCertCheckValidSignature
            WTHelperCertIsSelfSigned WinVerifyTrust WinVerifyTrustEx
        """,
    },
    "tests/windows_wmf_api.rs": {
        "wmf_shape_child": """
            WMCreateSyncReader WMCreateWriter
        """,
        "wmf_validation_surface_exact": """
            WMCreateBackupRestorer WMCreateEditor WMCreateIndexer WMCreateProfileManager WMCreateReader
            WMCreateWriterFileSink WMCreateWriterNetworkSink WMCreateWriterPushSink WMIsContentProtected
        """,
    },
    "tests/windows_wnet_api.rs": {
        "wnet_enum_lifecycle_positive": """
            WNetCloseEnum WNetEnumResourceW WNetOpenEnumW
        """,
        "wnet_shape_child": """
            NPAddConnection4 NPCancelConnection2 NPGetConnection3 WNetGetLastErrorA WNetGetLastErrorW
        """,
        "wnet_validation_surface_exact": """
            MultinetGetConnectionPerformanceA MultinetGetConnectionPerformanceW NPAddConnection
            NPAddConnection3 NPCancelConnection NPEnumResource NPFormatNetworkName NPGetConnection
            NPGetConnectionPerformance NPGetPersistentUseOptionsForConnection NPGetResourceInformation
            NPGetResourceParent NPGetUniversalName NPGetUser NPOpenEnum WNetAddConnection2A
            WNetAddConnection2W WNetAddConnection3A WNetAddConnection3W WNetAddConnection4A
            WNetAddConnection4W WNetAddConnectionA WNetAddConnectionW WNetCancelConnection2A
            WNetCancelConnection2W WNetCancelConnectionA WNetCancelConnectionW WNetConnectionDialog
            WNetConnectionDialog1A WNetConnectionDialog1W WNetDisconnectDialog WNetDisconnectDialog1A
            WNetDisconnectDialog1W WNetEnumResourceA WNetGetConnectionA WNetGetConnectionW
            WNetGetNetworkInformationA WNetGetNetworkInformationW WNetGetProviderNameA
            WNetGetProviderNameW WNetGetResourceInformationA WNetGetResourceInformationW
            WNetGetResourceParentA WNetGetResourceParentW WNetGetUniversalNameA WNetGetUniversalNameW
            WNetGetUserA WNetGetUserW WNetOpenEnumA WNetUseConnection4A WNetUseConnection4W
            WNetUseConnectionA WNetUseConnectionW
        """,
        "wnet_zero_outcome_surface_positional": """
            NPCloseEnum NPGetCaps WNetSetLastErrorA WNetSetLastErrorW
        """,
    },
    "tests/windows_wsd_api.rs": {
        "wsd_shape_child": """
            WSDCreateDiscoveryProvider WSDCreateDiscoveryProvider2
        """,
        "wsd_validation_surface_exact": """
            WSDAllocateLinkedMemory WSDAttachLinkedMemory WSDCreateDeviceHost WSDCreateDeviceHost2
            WSDCreateDeviceHostAdvanced WSDCreateDeviceProxy WSDCreateDeviceProxy2
            WSDCreateDeviceProxyAdvanced WSDCreateDiscoveryPublisher WSDCreateDiscoveryPublisher2
            WSDCreateHttpAddress WSDCreateHttpMessageParameters WSDCreateOutboundAttachment
            WSDCreateUdpAddress WSDCreateUdpMessageParameters WSDDetachLinkedMemory WSDFreeLinkedMemory
            WSDGenerateFault WSDGenerateFaultEx WSDGetConfigurationOption WSDSetConfigurationOption
            WSDUriDecode WSDUriEncode WSDXMLAddChild WSDXMLAddSibling WSDXMLBuildAnyForSingleElement
            WSDXMLCleanupElement WSDXMLCreateContext WSDXMLGetNameFromBuiltinNamespace
            WSDXMLGetValueFromAny
        """,
    },
    "tests/windows_wsman_api.rs": {
        "wsman_client_lifecycle_positive": """
            WSManDeinitialize WSManGetErrorMessage WSManInitialize
        """,
        "wsman_validation_surface_exact": """
            WSManCloseCommand WSManCloseOperation WSManCloseSession WSManCloseShell WSManConnectShell
            WSManConnectShellCommand WSManCreateSession WSManCreateShell WSManCreateShellEx
            WSManDisconnectShell WSManGetSessionOptionAsDword WSManGetSessionOptionAsString
            WSManPluginAuthzOperationComplete WSManPluginAuthzQueryQuotaComplete
            WSManPluginAuthzUserComplete WSManPluginFreeRequestDetails WSManPluginGetConfiguration
            WSManPluginGetOperationParameters WSManPluginOperationComplete WSManPluginReceiveResult
            WSManPluginReportCompletion WSManPluginReportContext WSManReceiveShellOutput
            WSManReconnectShell WSManReconnectShellCommand WSManRunShellCommand WSManRunShellCommandEx
            WSManSendShellInput WSManSetSessionOption WSManSignalShell
        """,
    },
    "tests/windows_wsws_channel_api.rs": {
        "loopback_tcp_channels_exchange_genuine_soap_messages": """
            WsAcceptChannel WsCloseChannel WsCloseListener WsCreateChannel WsCreateChannelForListener WsCreateListener WsCreateMessageForChannel WsFreeChannel WsFreeError WsFreeListener WsFreeMessage WsGetChannelProperty WsGetMessageProperty WsInitializeMessage WsOpenChannel WsOpenListener WsReadMessageEnd WsReadMessageStart WsReadStartElement WsReadToStartElement WsReadValue WsShutdownSessionChannel WsWriteEndElement WsWriteMessageEnd WsWriteMessageStart WsWriteStartElement WsWriteValue
        """,
        "channel_creation_property_and_failure_machinery": """
            WsAbortChannel WsAbortListener WsCreateChannel WsCreateListener WsFreeChannel WsFreeError WsFreeListener WsGetChannelProperty WsOpenChannel WsResetChannel WsResetListener
        """,
        "fault_error_machinery_round_trips": """
            WsCreateFaultFromError WsFreeError WsFreeHeap WsGetFaultErrorDetail WsGetFaultErrorProperty WsSetFaultErrorDetail
        """,
    },
    "tests/windows_wsws_heap_api.rs": {
        "heap_allocations_with_exact_accounting": """
            WsAlloc WsCreateError WsFreeError WsFreeHeap WsGetHeapProperty WsResetHeap
        """,
        "heap_quota_enforcement_is_exact": """
            WsAlloc WsCreateHeap WsFreeError WsFreeHeap
        """,
        "error_object_string_table_machinery": """
            WsAddErrorString WsCopyError WsFreeError WsGetErrorProperty WsGetErrorString WsResetError WsSetErrorProperty
        """,
        "url_encode_decode_combine_with_exact_semantics": """
            WsCombineUrl WsDecodeUrl WsEncodeUrl WsFreeError WsFreeHeap
        """,
        "datetime_filetime_round_trips_exactly": """
            WsDateTimeToFileTime WsFileTimeToDateTime WsFreeError
        """,
    },
    "tests/windows_wsws_message_api.rs": {
        "soap_envelope_round_trip_through_memory": """
            WsCreateReader WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeMessage WsFreeReader WsFreeWriter WsInitializeMessage WsReadCharsUtf8 WsReadEndElement WsReadEnvelopeEnd WsReadEnvelopeStart WsReadStartElement WsReadToStartElement WsSetInput WsWriteEndElement WsWriteEnvelopeEnd WsWriteEnvelopeStart WsWriteStartElement WsWriteText
        """,
        "custom_headers_round_trip_through_header_table": """
            WsAddCustomHeader WsAddMappedHeader WsFreeError WsFreeHeap WsFreeMessage WsGetCustomHeader WsGetHeader WsGetMappedHeader WsRemoveCustomHeader WsRemoveHeader WsRemoveMappedHeader WsSetHeader
        """,
        "message_lifecycle_and_property_machinery": """
            WsFreeError WsFreeMessage WsGetMessageProperty WsInitializeMessage WsResetMessage
        """,
        "empty_envelope_variant_and_none_envelope_execute": """
            WsCreateMessage WsCreateWriter WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeMessage WsFreeWriter WsInitializeMessage WsSetOutputToBuffer WsWriteEndElement WsWriteEnvelopeEnd WsWriteEnvelopeStart WsWriteStartElement WsWriteXmlBufferToBytes
        """,
    },
    "tests/windows_wsws_misc_api.rs": {
        "metadata_objects_create_and_query_genuinely": """
            WsCreateMetadata WsFreeError WsFreeMetadata WsFreeReader WsGetMetadataEndpoints WsGetMetadataProperty WsGetMissingMetadataDocumentAddress WsReadMetadata WsResetMetadata WsSetInput
        """,
        "service_proxy_lifecycle_construction": """
            WsAbandonCall WsAbortServiceProxy WsCloseServiceProxy WsCreateServiceProxy WsFreeError WsFreeServiceProxy WsGetServiceProxyProperty WsOpenServiceProxy WsResetServiceProxy
        """,
        "service_host_construction_and_lifecycle": """
            WsAbortServiceHost WsCloseServiceHost WsCreateServiceHost WsFreeError WsFreeServiceHost WsGetServiceHostProperty WsOpenServiceHost WsResetServiceHost
        """,
        "security_token_creation_over_xml_buffers": """
            WsCreateXmlBuffer WsCreateXmlSecurityToken WsFlushWriter WsFreeError WsFreeHeap WsFreeSecurityToken WsFreeWriter WsGetSecurityTokenProperty WsRevokeSecurityContext WsSetOutputToBuffer WsWriteEndElement WsWriteStartElement
        """,
        "description_driven_element_and_attribute_io": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsReadElement WsReadStartElement WsReadToStartElement WsReadType WsSetInput WsSetOutputToBuffer WsWriteAttribute WsWriteElement WsWriteEndElement WsWriteStartElement WsWriteType WsWriteXmlBufferToBytes
        """,
        "body_io_and_message_header_state_machinery": """
            WsAddressMessage WsCheckMustUnderstandHeaders WsCreateMessage WsCreateXmlBuffer WsFillBody WsFlushBody WsFlushWriter WsFreeError WsFreeHeap WsFreeMessage WsFreeReader WsFreeWriter WsGetHeaderAttributes WsInitializeMessage WsReadBody WsReadEnvelopeEnd WsReadEnvelopeStart WsSetInput WsSetMessageProperty WsSetOutputToBuffer WsWriteBody WsWriteEnvelopeEnd WsWriteEnvelopeStart WsWriteXmlBufferToBytes
        """,
    },
    "tests/windows_wsws_tail_api.rs": {
        "writer_positions_and_node_removal_over_node_store": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeWriter WsGetWriterPosition WsMoveWriter WsRemoveNode WsSetOutputToBuffer WsSetWriterPosition WsWriteEndElement WsWriteStartElement WsWriteXmlBufferToBytes
        """,
        "node_level_read_write_and_qualified_names": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsGetReaderNode WsReadAttribute WsReadBytes WsReadNode WsReadQualifiedName WsReadStartElement WsReadToStartElement WsSetInput WsSetOutputToBuffer WsWriteNode WsWriteXmlBufferToBytes
        """,
        "byte_pump_callbacks_and_output_switching": """
            WsCreateXmlBuffer WsFillReader WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsPullBytes WsPushBytes WsSetInput WsSetOutput WsSetOutputToBuffer WsWriteEndElement WsWriteEndStartElement WsWriteStartElement WsWriteText WsWriteXmlBufferToBytes
        """,
        "reader_canonicalization_and_endpoint_extensions": """
            WsCreateMessage WsEndReaderCanonicalization WsFreeError WsFreeHeap WsFreeMessage WsFreeReader WsMarkHeaderAsUnderstood WsReadEndpointAddressExtension WsSetInput WsStartReaderCanonicalization
        """,
        "channel_operation_and_template_surface": """
            WsAbandonMessage WsAsyncExecute WsCall WsCreateChannel WsCreateListener WsCreateMessageForChannel WsCreateServiceEndpointFromTemplate WsCreateServiceProxyFromTemplate WsFreeChannel WsFreeError WsFreeListener WsFreeMessage WsGetListenerProperty WsGetOperationContextProperty WsGetPolicyAlternativeCount WsGetPolicyProperty WsGetSecurityContextProperty WsMatchPolicyAlternative WsReceiveMessage WsRegisterOperationForCancel WsRequestReply WsRequestSecurityToken WsSendFaultMessageForError WsSendMessage WsSendReplyMessage WsSetChannelProperty WsSetFaultErrorProperty WsSetListenerProperty WsShutdownSessionChannel
        """,
    },
    "tests/windows_mm_avi_api.rs": {
        "avi_authoring_and_readback_roundtrip": """
            AVIFileCreateStreamW AVIFileExit AVIFileGetStream AVIFileInit AVIFileOpenW AVIFileRelease AVIStreamInfoW AVIStreamLength AVIStreamRead AVIStreamReadFormat AVIStreamRelease AVIStreamSampleToTime AVIStreamSetFormat AVIStreamStart AVIStreamTimeToSample AVIStreamWrite
        """,
        "avi_openfromfile_writedata_and_failure_surface": """
            AVIFileAddRef AVIFileCreateStreamW AVIFileExit AVIFileGetStream AVIFileInfoW AVIFileInit AVIFileOpenW AVIFileReadData AVIFileRelease AVIFileWriteData AVIStreamAddRef AVIStreamOpenFromFileW AVIStreamReadData AVIStreamRelease AVIStreamSetFormat AVIStreamWrite AVIStreamWriteData
        """,
    },
    "tests/windows_mm_avistream_api.rs": {
        "editable_stream_cut_copy_paste_roundtrip": """
            AVIFileExit AVIFileGetStream AVIFileInit AVIFileOpenW AVIFileRelease AVIStreamInfoW AVIStreamLength AVIStreamRelease CreateEditableStream EditStreamClone EditStreamCopy EditStreamCut EditStreamPaste EditStreamSetInfoA EditStreamSetInfoW EditStreamSetNameA EditStreamSetNameW
        """,
        "getframe_streaming_window_and_find_machinery": """
            AVIFileExit AVIFileGetStream AVIFileInit AVIFileOpenW AVIFileRelease AVIStreamBeginStreaming AVIStreamEndStreaming AVIStreamFindSample AVIStreamGetFrame AVIStreamGetFrameClose AVIStreamGetFrameOpen AVIStreamRelease
        """,
        "compressed_stream_save_and_makefile_machinery": """
            AVIFileEndRecord AVIFileExit AVIFileGetStream AVIFileInit AVIFileOpenW AVIFileRelease AVIMakeCompressedStream AVIMakeFileFromStreams AVISaveA AVISaveOptionsFree AVISaveVA AVISaveVW AVISaveW AVIStreamCreate AVIStreamLength AVIStreamRelease
        """,
    },
    "tests/windows_mm_final_api.rs": {
        "drawdib_renders_pixels_onto_memory_dc": """
            DrawDibBegin DrawDibChangePalette DrawDibClose DrawDibDraw DrawDibEnd DrawDibGetBuffer DrawDibGetPalette DrawDibOpen DrawDibRealize DrawDibSetPalette DrawDibStart DrawDibStop
        """,
        "seqcompress_pipeline_with_genuine_codec": """
            ICClose ICDraw ICDrawBegin ICOpen ICSeqCompressFrame ICSeqCompressFrameEnd ICSeqCompressFrameStart
        """,
        "ansi_surface_variants_roundtrip": """
            AVIFileCreateStreamA AVIFileExit AVIFileInfoA AVIFileInit AVIFileOpenA AVIFileRelease AVIStreamInfoA AVIStreamLength AVIStreamOpenFromFileA AVIStreamRelease AVIStreamSetFormat AVIStreamWrite mciGetDeviceIDA mciGetErrorStringA mciSendStringA mmioClose mmioOpenA mmioRenameA mmioWrite
        """,
        "interactive_ui_surfaces_honest_execution": """
            AVISaveOptions GetOpenFileNamePreviewA GetOpenFileNamePreviewW GetSaveFileNamePreviewA GetSaveFileNamePreviewW ICCompressorChoose mmDrvInstall
        """,
    },
    "tests/windows_mm_mci_api.rs": {
        "mci_string_interface_genuine_device_lifecycle": """
            mciGetDeviceIDFromElementIDA mciGetDeviceIDFromElementIDW mciGetDeviceIDW mciGetErrorStringW mciSendStringA mciSendStringW
        """,
        "joystick_enumeration_and_honest_absence": """
            joyGetDevCapsA joyGetDevCapsW joyGetNumDevs joyGetPos joyGetPosEx joyGetThreshold joyReleaseCapture joySetCapture joySetThreshold
        """,
        "drawdib_and_codec_registry_surface": """
            DrawDibClose DrawDibEnd DrawDibOpen DrawDibProfileDisplay DrawDibTime ICClose ICGetInfo ICInfo ICLocate ICOpen ICOpenFunction ICSendMessage VideoForWindowsVersion
        """,
        "mm_task_and_misc_driver_surface": """
            CloseDriver DefDriverProc DriverCallback DrvGetModuleHandle GetDriverModuleHandle OpenDriver SendDriverMessage mmGetCurrentTask mmTaskBlock mmTaskCreate mmTaskSignal mmTaskYield sndOpenSound
        """,
    },
    "tests/windows_mm_mmio_api.rs": {
        "mmio_riff_write_and_parse_roundtrip": """
            mmioAscend mmioClose mmioCreateChunk mmioDescend mmioFlush mmioOpenW mmioRead mmioWrite
        """,
        "mmio_seek_info_buffer_and_rename_surface": """
            mmioAdvance mmioClose mmioGetInfo mmioOpenW mmioRenameW mmioSeek mmioSetBuffer mmioSetInfo mmioWrite
        """,
        "mmio_fourcc_string_and_ioproc_installation": """
            mmioClose mmioInstallIOProcA mmioInstallIOProcW mmioOpenW mmioSendMessage mmioStringToFOURCCA mmioStringToFOURCCW
        """,
    },
    "tests/windows_mm_tail_api.rs": {
        "clipboard_interchange_and_filter_building": """
            AVIBuildFilterA AVIBuildFilterW AVIClearClipboard AVIFileCreateStreamW AVIFileExit AVIFileInit AVIFileOpenW AVIFileRelease AVIGetFromClipboard AVIMakeStreamFromClipboard AVIPutFileOnClipboard AVIStreamRelease AVIStreamSetFormat AVIStreamWrite
        """,
        "codec_compress_decompress_roundtrip": """
            ICClose ICCompress ICCompressorFree ICDecompress ICGetDisplayFormat ICImageCompress ICImageDecompress ICInstall ICOpen ICRemove
        """,
        "mciwnd_and_capture_window_creation": """
            MCIWndCreateA MCIWndCreateW MCIWndRegisterClass capCreateCaptureWindowA capCreateCaptureWindowW capGetDriverDescriptionA capGetDriverDescriptionW
        """,
        "mci_driver_data_and_yield_plumbing": """
            mciDriverNotify mciDriverYield mciFreeCommandResource mciGetCreatorTask mciGetDeviceIDW mciGetDriverData mciGetYieldProc mciLoadCommandResource mciSendCommandA mciSendCommandW mciSendStringW mciSetDriverData mciSetYieldProc mmDrvInstall
        """,
    },
    "tests/windows_winhttp_api.rs": {
        "winhttp_session_lifecycle_positive": """
            WinHttpCloseHandle WinHttpConnect WinHttpOpen
        """,
        "winhttp_shape_child": """
            WinHttpGetDefaultProxyConfiguration WinHttpQueryHeadersEx
            WinHttpSetDefaultProxyConfiguration
        """,
        "winhttp_validation_surface_exact": """
            WinHttpAddRequestHeadersEx WinHttpCreateProxyResolver WinHttpFreeProxySettingsEx
            WinHttpGetProxyForUrlEx WinHttpGetProxyForUrlEx2 WinHttpGetProxyResult
            WinHttpGetProxyResultEx WinHttpGetProxySettingsEx WinHttpGetProxySettingsResultEx
            WinHttpGetProxySettingsVersion WinHttpQueryConnectionGroup WinHttpReadDataEx
            WinHttpReadProxySettings WinHttpRegisterProxyChangeNotification WinHttpResetAutoProxy
            WinHttpSetProxySettingsPerUser WinHttpSetStatusCallback
            WinHttpUnregisterProxyChangeNotification WinHttpWebSocketClose
            WinHttpWebSocketQueryCloseStatus WinHttpWebSocketReceive WinHttpWebSocketSend
            WinHttpWebSocketShutdown WinHttpWriteProxySettings
        """,
        "winhttp_validation_surface_positional": """
            WinHttpAddRequestHeaders WinHttpCheckPlatform WinHttpCrackUrl WinHttpCreateUrl
            WinHttpDetectAutoProxyConfigUrl WinHttpFreeProxyResult WinHttpFreeProxyResultEx
            WinHttpFreeProxySettings WinHttpFreeQueryConnectionGroupResult
            WinHttpGetIEProxyConfigForCurrentUser WinHttpGetProxyForUrl WinHttpOpenRequest
            WinHttpQueryAuthSchemes WinHttpQueryDataAvailable WinHttpQueryHeaders WinHttpQueryOption
            WinHttpReadData WinHttpReceiveResponse WinHttpSendRequest WinHttpSetCredentials
            WinHttpSetOption WinHttpSetTimeouts WinHttpTimeFromSystemTime WinHttpTimeToSystemTime
            WinHttpWebSocketCompleteUpgrade WinHttpWriteData
        """,
    },
    "tests/windows_wininet_cache2_api.rs": {
        "binary_blob_roundtrip_byte_exact": """
            CommitUrlCacheEntryBinaryBlob DeleteUrlCacheEntryW GetUrlCacheEntryBinaryBlob
        """,
        "cache_config_and_header_data_surface": """
            GetDiskInfoA GetUrlCacheConfigInfoA GetUrlCacheConfigInfoW GetUrlCacheHeaderData
            IncrementUrlCacheHeaderData LoadUrlCacheContent SetUrlCacheHeaderData
        """,
        "cache_container_enumeration_and_creation": """
            CreateUrlCacheContainerA CreateUrlCacheContainerW CreateUrlCacheGroup
            DeleteUrlCacheContainerA DeleteUrlCacheContainerW DeleteUrlCacheGroup FindCloseUrlCache
            FindFirstUrlCacheContainerA FindFirstUrlCacheContainerW FindFirstUrlCacheGroup
            FindNextUrlCacheContainerA FindNextUrlCacheContainerW FindNextUrlCacheGroup
            GetUrlCacheGroupAttributeA GetUrlCacheGroupAttributeW SetUrlCacheGroupAttributeW
        """,
        "cache_entry_ex_and_ansi_variants": """
            CreateUrlCacheEntryA CreateUrlCacheEntryExW DeleteUrlCacheEntry DeleteUrlCacheEntryA
            DeleteUrlCacheEntryW FindCloseUrlCache FindFirstUrlCacheEntryA FindFirstUrlCacheEntryExW
            FindNextUrlCacheEntryA FindNextUrlCacheEntryExW GetUrlCacheEntryInfoExA
            UrlCacheCheckEntriesExist
        """,
        "cache_space_and_notification_surface": """
            CommitUrlCacheEntryA DeleteUrlCacheEntryA FreeUrlCacheSpaceA FreeUrlCacheSpaceW
            InternetUnlockRequestFile RegisterUrlCacheNotification UpdateUrlCacheContentPath
        """,
    },
    "tests/windows_wininet_cache_api.rs": {
        "cache_entry_commit_retrieve_delete_roundtrip": """
            CommitUrlCacheEntryW DeleteUrlCacheEntryW GetUrlCacheEntryInfoW
            RetrieveUrlCacheEntryFileW UnlockUrlCacheEntryFileW
        """,
        "cache_entry_create_and_stream_machinery": """
            CreateUrlCacheEntryW DeleteUrlCacheEntryW GetUrlCacheEntryInfoExW GetUrlCacheEntryInfoW
            InternetReadFile RetrieveUrlCacheEntryStreamW SetUrlCacheEntryInfoW
            UnlockUrlCacheEntryStream
        """,
        "cache_enumeration_and_groups": """
            CommitUrlCacheEntryW CreateUrlCacheGroup DeleteUrlCacheEntryW DeleteUrlCacheGroup
            FindCloseUrlCache FindFirstUrlCacheEntryW FindFirstUrlCacheGroup FindNextUrlCacheEntryW
        """,
        "cookie_machinery_roundtrip": """
            InternetGetCookieA InternetGetCookieExW InternetGetCookieW InternetSetCookieA
            InternetSetCookieExW InternetSetCookieW
        """,
    },
    "tests/windows_wininet_final_api.rs": {
        "ansi_request_pipeline_against_dead_endpoint": """
            HttpAddRequestHeadersA HttpEndRequestA HttpOpenRequestA HttpQueryInfoA HttpSendRequestA
            HttpSendRequestExA HttpSendRequestExW HttpWebSocketQueryCloseStatus InternetCloseHandle
            InternetConnectA InternetOpenA InternetWriteFile InternetWriteFileExA
            InternetWriteFileExW
        """,
        "buffered_read_ex_and_file_url_endtoend": """
            InternetCloseHandle InternetOpenUrlW InternetOpenW InternetReadFileExA
            InternetReadFileExW
        """,
        "cache_maintenance_and_group_tail": """
            CommitUrlCacheEntryW CreateUrlCacheGroup DeleteIE3Cache DeleteUrlCacheEntryW
            DeleteUrlCacheGroup DeleteWpadCacheForNetworks FindCloseUrlCache
            FindFirstUrlCacheEntryExA FindNextUrlCacheEntryExA GetUrlCacheConfigInfoA
            GetUrlCacheConfigInfoW GetUrlCacheEntryInfoA GetUrlCacheGroupAttributeA HttpPushClose
            HttpPushWait PerformOperationOverUrlCacheA ReadUrlCacheEntryStream
            ReadUrlCacheEntryStreamEx ResumeSuspendedDownload RetrieveUrlCacheEntryFileA
            RetrieveUrlCacheEntryStreamA SetUrlCacheConfigInfoA SetUrlCacheConfigInfoW
            SetUrlCacheEntryGroup SetUrlCacheEntryGroupA SetUrlCacheEntryGroupW
            SetUrlCacheEntryInfoA SetUrlCacheGroupAttributeA ShowClientAuthCerts ShowSecurityInfo
            ShowX509EncodedCertificate UnlockUrlCacheEntryFile UnlockUrlCacheEntryFileA
            UnlockUrlCacheEntryStream
        """,
        "dependency_push_dav_and_hsts_plumbing": """
            HttpCheckDavComplianceA HttpCheckDavComplianceW HttpCloseDependencyHandle
            HttpDuplicateDependencyHandle HttpGetServerCredentials HttpIndicatePageLoadComplete
            HttpIsHostHstsEnabled HttpOpenDependencyHandle HttpOpenRequestW HttpPushEnable
            InternetCloseHandle InternetConnectW InternetFortezzaCommand InternetOpenW
            InternetQueryFortezzaStatus
        """,
        "extended_options_and_status_callback_variants": """
            InternalInternetGetCookie InternetCheckConnectionA InternetCloseHandle
            InternetConfirmZoneCrossing InternetConfirmZoneCrossingA InternetGetConnectedStateEx
            InternetGetConnectedStateExA InternetGetCookieExA InternetGetLastResponseInfoA
            InternetGetSecurityInfoByURL InternetGetSecurityInfoByURLA InternetGetSecurityInfoByURLW
            InternetGoOnline InternetGoOnlineA InternetGoOnlineW InternetOpenW InternetQueryOptionA
            InternetSetCookieExA InternetSetDialState InternetSetDialStateA InternetSetDialStateW
            InternetSetOptionA InternetSetOptionExA InternetSetOptionExW InternetSetStatusCallback
            InternetSetStatusCallbackA InternetTimeFromSystemTime InternetTimeToSystemTimeA
        """,
    },
    "tests/windows_wininet_ftpgopher_api.rs": {
        "ftp_dead_endpoint_full_operation_surface": """
            FtpCommandA FtpCommandW FtpCreateDirectoryA FtpCreateDirectoryW FtpDeleteFileA
            FtpDeleteFileW FtpFindFirstFileA FtpFindFirstFileW FtpGetCurrentDirectoryA
            FtpGetCurrentDirectoryW FtpGetFileA FtpGetFileEx FtpGetFileSize FtpGetFileW FtpOpenFileA
            FtpOpenFileW FtpPutFileA FtpPutFileEx FtpPutFileW FtpRemoveDirectoryA
            FtpRemoveDirectoryW FtpRenameFileA FtpRenameFileW FtpSetCurrentDirectoryA
            FtpSetCurrentDirectoryW InternetCloseHandle InternetConnectW InternetOpenW
        """,
        "gopher_dead_endpoint_operations": """
            GopherCreateLocatorA GopherCreateLocatorW GopherFindFirstFileA GopherFindFirstFileW
            GopherGetAttributeA GopherGetAttributeW GopherOpenFileA GopherOpenFileW
            InternetCloseHandle InternetConnectW InternetFindNextFileA InternetFindNextFileW
            InternetOpenW
        """,
        "gopher_locator_pure_local_machinery": """
            GopherCreateLocatorA GopherCreateLocatorW GopherGetLocatorTypeA GopherGetLocatorTypeW
        """,
    },
    "tests/windows_wininet_misc_api.rs": {
        "appcache_manifest_driven_lifecycle": """
            AppCacheCheckManifest AppCacheCloseHandle AppCacheCreateAndCommitFile
            AppCacheDeleteGroup AppCacheDeleteIEGroup AppCacheDuplicateHandle AppCacheFinalize
            AppCacheFreeDownloadList AppCacheFreeGroupList AppCacheFreeIESpace AppCacheFreeSpace
            AppCacheGetDownloadList AppCacheGetFallbackUrl AppCacheGetGroupList
            AppCacheGetIEGroupList AppCacheGetInfo AppCacheGetManifestUrl AppCacheLookup
        """,
        "persite_cookie_decisions_and_file_import_export": """
            ExportCookieFileA ExportCookieFileW ImportCookieFileA ImportCookieFileW
            InternetClearAllPerSiteCookieDecisions InternetGetPerSiteCookieDecisionA
            InternetGetPerSiteCookieDecisionW InternetSetPerSiteCookieDecisionA
            InternetSetPerSiteCookieDecisionW
        """,
        "proxy_detect_and_websocket_plumbing": """
            DetectAutoProxyUrl DoConnectoidsExist HttpWebSocketClose HttpWebSocketCompleteUpgrade
            HttpWebSocketReceive HttpWebSocketSend HttpWebSocketShutdown InternetAutodial
            InternetAutodialHangup InternetDial InternetDialA InternetDialW InternetErrorDlg
            InternetHangUp InternetSetDialStateW InternetShowSecurityInfoByURL
            InternetShowSecurityInfoByURLA InternetShowSecurityInfoByURLW
        """,
        "sso_hash_and_p3p_pure_machinery": """
            CreateMD5SSOHash FindP3PPolicySymbol ParseX509EncodedCertificateForListBoxEntry
        """,
    },
    "tests/windows_wininet_session_api.rs": {
        "dead_endpoint_fast_failure_and_connection_state": """
            HttpAddRequestHeadersW HttpEndRequestW HttpOpenRequestW HttpQueryInfoW HttpSendRequestW
            InternetAttemptConnect InternetCheckConnectionW InternetCloseHandle
            InternetConfirmZoneCrossingW InternetConnectW InternetGetConnectedState
            InternetGetConnectedStateExW InternetGetLastResponseInfoW InternetOpenW
        """,
        "file_url_true_local_endtoend": """
            InternetCloseHandle InternetLockRequestFile InternetOpenA InternetOpenUrlA
            InternetOpenUrlW InternetOpenW InternetQueryDataAvailable InternetReadFile
            InternetSetFilePointer InternetUnlockRequestFile
        """,
        "internet_open_option_roundtrip_and_close": """
            InternetCloseHandle InternetOpenA InternetOpenW InternetQueryOptionW InternetSetOptionW
            InternetSetStatusCallbackW
        """,
        "time_conversion_exact_roundtrip": """
            InternetTimeFromSystemTimeA InternetTimeFromSystemTimeW InternetTimeToSystemTime
            InternetTimeToSystemTimeW
        """,
    },
    "tests/windows_wininet_tail_api.rs": {
        "algid_and_protocol_string_machinery": """
            InternetAlgIdToStringA InternetAlgIdToStringW InternetSecurityProtocolToStringA
            InternetSecurityProtocolToStringW
        """,
        "cache_expiry_domain_and_persite_enumeration": """
            CommitUrlCacheEntryW DeleteUrlCacheEntryW InternetEnumPerSiteCookieDecisionA
            InternetEnumPerSiteCookieDecisionW IsDomainLegalCookieDomainA IsDomainLegalCookieDomainW
            IsHostInProxyBypassList IsProfilesEnabled IsUrlCacheEntryExpiredA
            IsUrlCacheEntryExpiredW
        """,
        "modern_urlcache_api_family": """
            CommitUrlCacheEntryW DeleteUrlCacheEntryW RunOnceUrlCache UrlCacheCloseEntryHandle
            UrlCacheContainerSetEntryMaximumAge UrlCacheCreateContainer UrlCacheFindFirstEntry
            UrlCacheFindNextEntry UrlCacheFreeEntryInfo UrlCacheFreeGlobalSpace
            UrlCacheGetContentPaths UrlCacheGetEntryInfo UrlCacheGetGlobalCacheSize
            UrlCacheGetGlobalLimit UrlCacheReadEntryStream UrlCacheReloadSettings
            UrlCacheRetrieveEntryFile UrlCacheRetrieveEntryStream UrlCacheServer
            UrlCacheSetGlobalLimit UrlCacheUpdateEntryExtraData
        """,
        "privacy_zone_preference_roundtrip": """
            PrivacyGetZonePreferenceW PrivacySetZonePreferenceW
        """,
        "proxy_and_wire_conversion_machinery": """
            InternetCloseHandle InternetConvertUrlFromWireToWideChar InternetFreeCookies
            InternetFreeProxyInfoList InternetGetCookieEx2 InternetGetProxyForUrl
            InternetInitializeAutoProxyDll InternetOpenW InternetSetCookieEx2 InternetSetCookieW
            ReadGuidsForConnectedNetworks
        """,
    },
    "tests/windows_wininet_url_api.rs": {
        "canonicalize_escape_decode_roundtrip": """
            InternetCanonicalizeUrlA InternetCanonicalizeUrlW
        """,
        "combine_and_create_url_roundtrip": """
            InternetCombineUrlA InternetCombineUrlW InternetCrackUrlW InternetCreateUrlA
            InternetCreateUrlW
        """,
        "crack_url_decomposes_genuine_urls": """
            InternetCrackUrlA InternetCrackUrlW
        """,
    },
    "tests/windows_wsws_xml_api.rs": {
        "xml_writer_produces_byte_exact_documents": """
            WsCreateXmlBuffer WsFreeError WsFreeHeap WsFreeWriter
        """,
        "xml_reader_parses_back_with_exact_navigation": """
            WsCreateXmlBuffer WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsReadCharsUtf8 WsReadEndAttribute WsReadEndElement WsReadStartAttribute WsReadStartElement WsReadToStartElement WsSetInput
        """,
        "typed_values_round_trip_through_value_machinery": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsReadStartElement WsReadToStartElement WsReadValue WsSetInput WsSetOutputToBuffer WsWriteEndElement WsWriteStartElement WsWriteValue
        """,
        "position_bookmarks_and_copy_node_execute": """
            WsCopyNode WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsGetReaderPosition WsReadStartElement WsReadToStartElement WsSetInputToBuffer WsSetOutputToBuffer WsSetReaderPosition WsSkipNode
        """,
        "cdata_ncname_and_whitespace_machinery_execute": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeWriter WsSetOutputToBuffer WsTrimXmlWhitespace WsVerifyXmlNCName WsWriteCharsUtf8 WsWriteEndCData WsWriteEndElement WsWriteStartCData WsWriteStartElement WsXmlStringEquals
        """,
        "xmlns_attributes_and_getxmlattribute_execute": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsGetXmlAttribute WsReadToStartElement WsSetInput WsSetOutputToBuffer WsWriteEndAttribute WsWriteEndElement WsWriteStartAttribute WsWriteStartElement WsWriteText WsWriteXmlnsAttribute
        """,
    },
    "tests/windows_wsws_xmladv_api.rs": {
        "typed_arrays_round_trip_element_by_element": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsReadArray WsReadStartElement WsReadToStartElement WsSetInput WsSetOutputToBuffer WsWriteArray WsWriteEndElement WsWriteStartElement
        """,
        "xml_buffer_node_store_read_write_as_units": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsReadToStartElement WsReadXmlBuffer WsReadXmlBufferFromBytes WsSetInputToBuffer WsSetOutputToBuffer WsWriteEndElement WsWriteStartElement WsWriteText WsWriteXmlBuffer
        """,
        "canonicalization_emits_genuine_c14n_bytes": """
            WsCreateXmlBuffer WsEndWriterCanonicalization WsFlushWriter WsFreeError WsFreeHeap WsFreeWriter WsSetOutputToBuffer WsStartWriterCanonicalization WsWriteEndAttribute WsWriteEndElement WsWriteStartAttribute WsWriteStartElement WsWriteText WsWriteXmlBuffer
        """,
        "move_navigation_and_node_machinery_execute": """
            WsCreateXmlBuffer WsFindAttribute WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsGetReaderNode WsGetReaderProperty WsGetWriterProperty WsMoveReader WsReadStartElement WsReadToStartElement WsSetInputToBuffer WsSetOutputToBuffer WsSkipNode WsWriteEndElement WsWriteStartElement
        """,
        "qualified_names_dictionaries_and_char_byte_variants": """
            WsCreateXmlBuffer WsFlushWriter WsFreeError WsFreeHeap WsFreeReader WsFreeWriter WsGetDictionary WsGetNamespaceFromPrefix WsGetPrefixFromNamespace WsReadChars WsReadStartElement WsReadToStartElement WsSetInput WsSetOutputToBuffer WsWriteBytes WsWriteChars WsWriteEndElement WsWriteQualifiedName WsWriteStartElement
        """,
    },
    "tests/windows_rpc_mgmt_api.rs": {
        "network_protseq_inquiry_executes_genuinely": """
            RpcNetworkInqProtseqsA RpcNetworkInqProtseqsW RpcNetworkIsProtseqValidA
            RpcNetworkIsProtseqValidW RpcProtseqVectorFreeA RpcProtseqVectorFreeW
        """,
        "object_type_mapping_roundtrips_execute": """
            RpcObjectInqType RpcObjectSetInqFn RpcObjectSetType UuidCreate UuidEqual
        """,
        "dce_error_text_decodes_genuine_strings": """
            DceErrorInqTextA DceErrorInqTextW
        """,
        "error_enumeration_state_machine_executes": """
            RpcErrorAddRecord RpcErrorClearInformation RpcErrorEndEnumeration RpcErrorGetNumberOfRecords
            RpcErrorLoadErrorInfo RpcErrorResetEnumeration RpcErrorSaveErrorInfo RpcErrorStartEnumeration
        """,
        "mgmt_inquiry_and_endpoint_map_surface_execute": """
            RpcBindingFree RpcBindingFromStringBindingA RpcIfIdVectorFree RpcMgmtEnableIdleCleanup
            RpcMgmtEpEltInqBegin RpcMgmtEpEltInqDone RpcMgmtEpEltInqNextA RpcMgmtEpUnregister
            RpcMgmtInqComTimeout RpcMgmtInqDefaultProtectLevel RpcMgmtInqIfIds RpcMgmtInqServerPrincNameA
            RpcMgmtInqServerPrincNameW RpcMgmtInqStats RpcMgmtSetAuthorizationFn RpcMgmtStatsVectorFree
            RpcStringFreeA RpcStringFreeW
        """,
    },
    "tests/windows_rpc_misc_api.rs": {
        "exception_raise_and_filter_execute_in_child_isolation": """
            RpcExceptionFilter RpcRaiseException
        """,
        "sm_ss_memory_management_execute": """
            NDRCContextBinding RpcBindingFree RpcBindingFromStringBindingA RpcRaiseException RpcSmAllocate
            RpcSmClientFree RpcSmDestroyClientContext RpcSmDisableAllocate RpcSmEnableAllocate RpcSmFree
            RpcSmGetThreadHandle RpcSmSetClientAllocFree RpcSmSetThreadHandle RpcSmSwapClientAllocFree
            RpcSsAllocate RpcSsContextLockExclusive RpcSsContextLockShared RpcSsDestroyClientContext
            RpcSsDisableAllocate RpcSsDontSerializeContext RpcSsEnableAllocate RpcSsFree
            RpcSsGetContextBinding RpcSsGetThreadHandle RpcSsSetClientAllocFree RpcSsSetThreadHandle
            RpcSsSwapClientAllocFree
        """,
        "async_handle_state_machine_executes": """
            RpcAsyncAbortCall RpcAsyncCancelCall RpcAsyncCompleteCall RpcAsyncGetCallStatus
            RpcAsyncInitializeHandle RpcAsyncRegisterInfo RpcCancelThread RpcCancelThreadEx
        """,
        "impersonation_and_cert_surface_execute": """
            RpcCertGeneratePrincipalNameA RpcCertGeneratePrincipalNameW RpcImpersonateClient
            RpcImpersonateClient2 RpcImpersonateClientContainer RpcRevertContainerImpersonation
            RpcRevertToSelf RpcRevertToSelfEx RpcTestCancel
        """,
        "endpoint_map_registration_execute_honestly": """
            RpcBindingFree RpcBindingFromStringBindingA RpcEpRegisterA RpcEpRegisterNoReplaceA
            RpcEpRegisterNoReplaceW RpcEpRegisterW RpcEpResolveBinding RpcEpUnregister
        """,
        "proxy_vector_and_memory_helpers_execute": """
            Windows.Win32.System.Rpc.IUnknown_QueryInterface_Proxy I_RpcAllocate I_UuidCreate RpcAsyncInitializeHandle
            RpcFreeAuthorizationContext RpcGetAuthorizationContextForClient RpcIfIdVectorFree RpcIfInqId
            RpcMgmtInqIfIds RpcNetworkInqProtseqsA RpcNetworkInqProtseqsW RpcProtseqVectorFreeA
            RpcProtseqVectorFreeW RpcUserFree
        """,
    },
    "tests/windows_rpc_ndr_api.rs": {
        "ndr_allocator_roundtrips_execute": """
            NdrOleAllocate NdrOleFree NdrRpcSmClientAllocate NdrRpcSmClientFree NdrRpcSmSetClientToOsf
            NdrRpcSsDefaultAllocate NdrRpcSsDefaultFree NdrRpcSsDisableAllocate NdrRpcSsEnableAllocate
        """,
        "mes_handle_lifecycles_execute": """
            MesBufferHandleReset MesDecodeBufferHandleCreate MesDecodeIncrementalHandleCreate
            MesEncodeDynBufferHandleCreate MesEncodeFixedBufferHandleCreate MesEncodeIncrementalHandleCreate
            MesHandleFree MesIncrementalHandleReset MesInqProcEncodingId
        """,
        "simple_type_marshall_unmarshall_roundtrips_execute": """
            NdrSimpleTypeMarshall NdrSimpleTypeUnmarshall
        """,
        "status_conversion_and_inquiry_execute": """
            NdrCorrelationFree NdrCorrelationInitialize NdrCorrelationPass NdrFreeBuffer
            NdrGetDcomProtocolVersion NdrGetUserMarshalInfo NdrMapCommAndFaultStatus
        """,
    },
    "tests/windows_rpc_ns_api.rs": {
        "expiration_age_management_executes_genuinely": """
            RpcNsMgmtHandleSetExpAge RpcNsMgmtInqExpAge RpcNsMgmtSetExpAge
        """,
        "entry_operations_fail_honestly_without_directory": """
            RpcIfIdVectorFree RpcNsEntryExpandNameA RpcNsEntryExpandNameW RpcNsEntryObjectInqBeginA
            RpcNsEntryObjectInqBeginW RpcNsEntryObjectInqDone RpcNsEntryObjectInqNext RpcNsMgmtEntryCreateA
            RpcNsMgmtEntryCreateW RpcNsMgmtEntryDeleteA RpcNsMgmtEntryDeleteW RpcNsMgmtEntryInqIfIdsA
            RpcNsMgmtEntryInqIfIdsW RpcStringFreeA RpcStringFreeW
        """,
        "binding_export_import_lookup_execute_honestly": """
            RpcBindingFree RpcBindingFromStringBindingA RpcBindingVectorFree RpcNsBindingExportA
            RpcNsBindingExportPnPA RpcNsBindingExportPnPW RpcNsBindingExportW RpcNsBindingImportBeginA
            RpcNsBindingImportBeginW RpcNsBindingImportDone RpcNsBindingImportNext RpcNsBindingInqEntryNameA
            RpcNsBindingInqEntryNameW RpcNsBindingLookupBeginA RpcNsBindingLookupBeginW
            RpcNsBindingLookupDone RpcNsBindingLookupNext RpcNsBindingSelect RpcNsBindingUnexportA
            RpcNsBindingUnexportPnPA RpcNsBindingUnexportPnPW RpcNsBindingUnexportW
            RpcNsMgmtBindingUnexportA RpcNsMgmtBindingUnexportW RpcStringFreeA RpcStringFreeW
        """,
        "profile_and_group_operations_execute_honestly": """
            RpcNsGroupDeleteA RpcNsGroupDeleteW RpcNsGroupMbrAddA RpcNsGroupMbrAddW RpcNsGroupMbrInqBeginA
            RpcNsGroupMbrInqBeginW RpcNsGroupMbrInqDone RpcNsGroupMbrInqNextA RpcNsGroupMbrInqNextW
            RpcNsGroupMbrRemoveA RpcNsGroupMbrRemoveW RpcNsProfileDeleteA RpcNsProfileDeleteW
            RpcNsProfileEltAddA RpcNsProfileEltAddW RpcNsProfileEltInqBeginA RpcNsProfileEltInqBeginW
            RpcNsProfileEltInqDone RpcNsProfileEltInqNextA RpcNsProfileEltInqNextW RpcNsProfileEltRemoveA
            RpcNsProfileEltRemoveW
        """,
    },
    "tests/windows_rpc_probe_api.rs": {
        "default_sd_and_extended_error_execute": """
            I_RpcAsyncAbortCall I_RpcAsyncSetHandle I_RpcBindingHandleToAsyncHandle I_RpcGetBufferWithObject
            I_RpcGetDefaultSD I_RpcGetExtendedError I_RpcIfInqTransferSyntaxes I_RpcNegotiateTransferSyntax
            I_RpcNsRaiseException I_RpcOpenClientProcess I_RpcReBindBuffer I_RpcReceive
            I_RpcRecordCalloutFailure I_RpcSend I_RpcServerCheckClientRestriction
            I_RpcServerDisableExceptionFilter I_RpcServerStartService
            I_RpcServerSubscribeForDisconnectNotification I_RpcServerSubscribeForDisconnectNotification2
            I_RpcServerUnsubscribeForDisconnectNotification I_RpcSystemHandleTypeSpecificWork
        """,
        "iunknown_proxy_entrypoints_documented": """
            Windows.Win32.System.Rpc.IUnknown_AddRef_Proxy Windows.Win32.System.Rpc.IUnknown_QueryInterface_Proxy Windows.Win32.System.Rpc.IUnknown_Release_Proxy
        """,
    },
    "tests/windows_rpc_server_api.rs": {
        "protseq_registration_and_binding_enumeration_execute": """
            RpcBindingToStringBindingW RpcBindingVectorFree RpcServerInqBindings RpcServerUseProtseqA
            RpcServerUseProtseqEpA RpcServerUseProtseqEpExW RpcServerUseProtseqEpW RpcServerUseProtseqExA
            RpcServerUseProtseqExW RpcServerUseProtseqW RpcStringFreeW
        """,
        "listen_lifecycle_executes_genuinely": """
            RpcMgmtIsServerListening RpcMgmtStopServerListening RpcMgmtWaitServerListen RpcServerListen
            RpcServerUseProtseqEpW
        """,
        "interface_registration_surface_executes_honestly": """
            RpcServerInqIf RpcServerRegisterIf RpcServerRegisterIf2 RpcServerRegisterIfEx
            RpcServerUnregisterIf RpcServerUnregisterIfEx
        """,
        "server_misc_inquiry_and_yield_execute": """
            RpcBindingVectorFree RpcServerCompleteSecurityCallback RpcServerInqBindingHandle
            RpcServerInqBindingsEx RpcServerInqCallAttributesA RpcServerInqCallAttributesW
            RpcServerInqDefaultPrincNameA RpcServerInqDefaultPrincNameW RpcServerRegisterAuthInfoA
            RpcServerRegisterAuthInfoW RpcServerSubscribeForNotification RpcServerTestCancel
            RpcServerUnsubscribeForNotification RpcServerYield RpcStringFreeA RpcStringFreeW
        """,
    },
    "tests/windows_rpc_uuid_api.rs": {
        "uuid_creation_and_string_roundtrips_execute": """
            RpcStringFreeA RpcStringFreeW UuidCompare UuidCreate UuidCreateNil UuidCreateSequential
            UuidEqual UuidFromStringA UuidFromStringW UuidHash UuidIsNil UuidToStringA UuidToStringW
        """,
        "string_binding_compose_parse_roundtrip_executes": """
            RpcStringBindingComposeA RpcStringBindingComposeW RpcStringBindingParseA RpcStringFreeA
            RpcStringFreeW UuidCreate UuidToStringA
        """,
    },
    "tests/windows_iphelper_query_api.rs": {
        "interface_conversion_roundtrips_execute": """
            ConvertInterfaceAliasToLuid ConvertInterfaceGuidToLuid ConvertInterfaceIndexToLuid
            ConvertInterfaceLuidToAlias ConvertInterfaceLuidToGuid ConvertInterfaceLuidToIndex
            ConvertInterfaceLuidToNameA ConvertInterfaceLuidToNameW ConvertInterfaceNameToLuidA
            ConvertInterfaceNameToLuidW if_indextoname if_nametoindex GetAdapterIndex
            GetFriendlyIfIndex GetBestInterface GetBestInterfaceEx
        """,
        "interface_tables_read_genuine_rows": """
            GetIfTable GetIfTable2 GetIfTable2Ex GetIfEntry GetIfEntry2 GetIfEntry2Ex
            GetIfStackTable GetInvertedIfStackTable GetInterfaceInfo GetNumberOfInterfaces FreeMibTable
        """,
        "ip_tables_and_routes_execute": """
            GetIpAddrTable GetIpForwardTable GetIpForwardTable2 GetIpForwardEntry2 GetBestRoute
            GetBestRoute2 GetIpNetTable GetIpNetTable2 GetIpNetEntry2 GetIpPathTable GetIpPathEntry
            GetIpInterfaceTable GetIpInterfaceEntry
        """,
        "adapter_and_address_tables_execute": """
            GetAdaptersAddresses GetAdaptersInfo GetPerAdapterInfo GetAdapterOrderMap GetNetworkParams
            GetUnicastIpAddressTable GetUnicastIpAddressEntry GetAnycastIpAddressTable GetAnycastIpAddressEntry
            GetMulticastIpAddressTable GetMulticastIpAddressEntry GetUniDirectionalAdapterInfo
            GetFlVirtualInterfaceTable GetFlVirtualInterface
        """,
        "tcp_udp_tables_and_statistics_execute": """
            GetTcpTable GetTcpTable2 GetTcp6Table GetTcp6Table2 GetExtendedTcpTable GetExtendedUdpTable
            GetUdpTable GetUdp6Table GetTcpStatistics GetTcpStatisticsEx GetTcpStatisticsEx2
            GetUdpStatistics GetUdpStatisticsEx GetUdpStatisticsEx2 GetIpStatistics GetIpStatisticsEx
            GetIcmpStatistics GetIcmpStatisticsEx
        """,
        "owner_modules_and_estats_execute": """
            GetOwnerModuleFromTcpEntry GetOwnerModuleFromTcp6Entry GetOwnerModuleFromUdpEntry
            GetOwnerModuleFromUdp6Entry GetOwnerModuleFromPidAndInfo GetPerTcpConnectionEStats
            GetPerTcp6ConnectionEStats
        """,
        "icmp_echo_roundtrip_executes": """
            IcmpCreateFile IcmpSendEcho IcmpSendEcho2 IcmpSendEcho2Ex IcmpParseReplies IcmpCloseHandle
            Icmp6CreateFile Icmp6SendEcho2 Icmp6ParseReplies
        """,
        "misc_queries_and_compartments_execute": """
            ParseNetworkString GetIpErrorString GetRTTAndHopCount GetNetworkConnectivityHint
            GetNetworkConnectivityHintForInterface GetTeredoPort GetCurrentThreadCompartmentId
            GetCurrentThreadCompartmentScope GetDefaultCompartmentId GetJobCompartmentId GetSessionCompartmentId
            GetInterfaceActiveTimestampCapabilities GetInterfaceCurrentTimestampCapabilities
            GetInterfaceHardwareTimestampCapabilities GetInterfaceSupportedTimestampCapabilities
            GetIpNetworkConnectionBandwidthEstimates GetDnsSettings FreeDnsSettings GetInterfaceDnsSettings
            FreeInterfaceDnsSettings GetNetworkInformation
        """,
        "neighbor_resolution_failure_paths_execute": """
            ResolveIpNetEntry2 ResolveNeighbor
        """,
    },
    "tests/windows_iphelper_notify_api.rs": {
        "mib_notification_roundtrips_execute": """
            NotifyIpInterfaceChange NotifyRouteChange2 NotifyUnicastIpAddressChange NotifyTeredoPortChange
            NotifyStableUnicastIpAddressTable NotifyAddrChange NotifyRouteChange NotifyNetworkConnectivityHintChange
            CancelMibChangeNotify2 CancelIPChangeNotify
        """,
        "timestamp_notifications_and_init_execute": """
            RegisterInterfaceTimestampConfigChange UnregisterInterfaceTimestampConfigChange
            NotifyIfTimestampConfigChange CaptureInterfaceHardwareCrossTimestamp InitializeIpInterfaceEntry
            InitializeIpForwardEntry InitializeUnicastIpAddressEntry InitializeFlVirtualInterfaceEntry
        """,
    },
    "tests/windows_cryptcat_api.rs": {
        "admin_context_and_hash_positive": """
            CryptCATAdminAcquireContext CryptCATAdminAcquireContext2 CryptCATAdminCalcHashFromFileHandle
            CryptCATAdminCalcHashFromFileHandle2 CryptCATAdminEnumCatalogFromHash
            CryptCATAdminReleaseCatalogContext CryptCATAdminReleaseContext
            CryptCATAdminResolveCatalogPath CryptCATCatalogInfoFromContext
        """,
        "catalog_enumeration_positive_round_trip": """
            CryptCATAllocSortedMemberInfo CryptCATClose CryptCATEnumerateAttr CryptCATEnumerateCatAttr
            CryptCATEnumerateMember CryptCATFreeSortedMemberInfo CryptCATGetAttrInfo
            CryptCATGetCatAttrInfo CryptCATGetMemberInfo CryptCATHandleFromStore CryptCATOpen
            CryptCATStoreFromHandle
        """,
        "catalog_validation_surface_exact": """
            CryptCATAdminAddCatalog CryptCATAdminPauseServiceForBackup CryptCATAdminRemoveCatalog
            CryptCATCDFClose CryptCATCDFEnumAttributesWithCDFTag CryptCATCDFEnumCatAttributes
            CryptCATCDFEnumMembers CryptCATCDFEnumMembersByCDFTagEx CryptCATCDFOpen CryptCATPersistStore
            CryptCATPutAttrInfo CryptCATPutCatAttrInfo CryptCATPutMemberInfo IsCatalogFile
        """,
        "cryptcat_crash_child": """
            CryptCATCDFEnumAttributes
        """,
    },
    "tests/windows_crypto_api.rs": {
        "bcrypt_aes_encrypt_decrypt_round_trips_byte_exactly": """
            BCryptDecrypt BCryptDeriveKey BCryptDeriveKeyPBKDF2 BCryptDestroyKey BCryptEncrypt BCryptExportKey
            BCryptGenerateSymmetricKey BCryptImportKey BCryptSetProperty CryptDecrypt CryptDeriveKey
            CryptDestroyKey CryptEncrypt CryptExportKey CryptImportKey Decrypt Encrypt
        """,
        "bcrypt_context_configuration_validation": """
            BCryptAddContextFunction BCryptAddContextFunctionProvider BCryptConfigureContext
            BCryptConfigureContextFunction BCryptCreateContext BCryptEnumContextFunctionProviders
            BCryptQueryContextFunctionConfiguration BCryptQueryContextFunctionProperty BCryptRegisterProvider
            BCryptRemoveContextFunction BCryptRemoveContextFunctionProvider BCryptSetContextFunctionProperty
        """,
        "bcrypt_ecdsa_sign_verify_round_trips_genuinely": """
            BCryptFinalizeKeyPair BCryptGenerateKeyPair BCryptImportKeyPair BCryptSignHash
            BCryptVerifySignature SignHash
        """,
        "bcrypt_hash_round_trips_against_known_answer_vectors": """
            BCryptCloseAlgorithmProvider BCryptCreateHash BCryptDestroyHash BCryptDuplicateHash
            BCryptEnumAlgorithms BCryptEnumProviders BCryptEnumRegisteredProviders BCryptFinishHash
            BCryptFreeBuffer BCryptGenRandom BCryptGetFipsAlgorithmMode BCryptGetProperty BCryptHash
            BCryptHashData BCryptOpenAlgorithmProvider CryptCreateHash CryptDestroyHash CryptDuplicateHash
            CryptGenRandom CryptHashData
        """,
        "bcrypt_multihash_ecdh_and_context_surface": """
            BCryptCreateMultiHash BCryptDeleteContext BCryptDeriveKeyCapi BCryptDestroySecret
            BCryptDuplicateKey BCryptEnumContextFunctions BCryptEnumContexts BCryptKeyDerivation
            BCryptProcessMultiOperations BCryptQueryContextConfiguration BCryptQueryProviderRegistration
            BCryptRegisterConfigChangeNotify BCryptResolveProviders BCryptSecretAgreement
            BCryptUnregisterConfigChangeNotify BCryptUnregisterProvider CryptDuplicateKey
        """,
        "cert_chain_engine_genuinely_builds": """
            CertCreateCertificateChainEngine CertDuplicateCertificateChain CertFreeCertificateChain
            CertFreeCertificateChainEngine CertFreeCertificateChainList CertGetCertificateChain
            CertResyncCertificateChainEngine CertSelectCertificateChains CertVerifyCertificateChainPolicy
        """,
        "cert_crl_ctl_and_misc_surface": """
            CertAddEncodedCRLToStore CertAddEncodedCTLToStore CertAddRefServerOcspResponse
            CertAddRefServerOcspResponseContext CertCloseServerOcspResponse CertCreateCRLContext
            CertCreateCTLContext CertCreateCTLEntryFromCertificateContextProperties CertCreateContext
            CertDeleteCRLFromStore CertDeleteCTLFromStore CertDuplicateCRLContext CertDuplicateCTLContext
            CertEnumCRLsInStore CertEnumCTLsInStore CertFindAttribute CertFindCRLInStore CertFindCTLInStore
            CertFindChainInStore CertFindSubjectInSortedCTL CertFreeCRLContext CertFreeCTLContext
            CertFreeServerOcspResponseContext CertGetServerOcspResponseContext CertOpenServerOcspResponse
            CertVerifyCRLRevocation CertVerifyCRLTimeValidity CertVerifyCTLUsage
        """,
        "cert_name_oid_and_string_machinery": """
            CertAlgIdToOID CertCompareIntegerBlob CertIsStrongHashToSign CertIsWeakHash CertNameToStrA
            CertNameToStrW CertOIDToAlgId CertRDNValueToStrA CertRDNValueToStrW CertStrToNameA CertStrToNameW
        """,
        "cert_store_selfsign_lifecycle_genuinely_executes": """
            CertAddCertificateContextToStore CertAddCertificateLinkToStore CertAddEncodedCertificateToStore
            CertAddEnhancedKeyUsageIdentifier CertAddSerializedElementToStore CertAddStoreToCollection
            CertCloseStore CertCompareCertificate CertCompareCertificateName CertComparePublicKeyInfo
            CertControlStore CertCreateCertificateContext CertCreateSelfSignCertificate
            CertDeleteCertificateFromStore CertDuplicateCertificateContext CertDuplicateStore
            CertEnumCertificateContextProperties CertEnumCertificatesInStore CertFindCertificateInStore
            CertFindExtension CertFreeCertificateContext CertGetCertificateContextProperty
            CertGetEnhancedKeyUsage CertGetIntendedKeyUsage CertGetIssuerCertificateFromStore
            CertGetNameStringA CertGetNameStringW CertGetPublicKeyLength CertGetStoreProperty
            CertGetSubjectCertificateFromStore CertGetValidUsages CertOpenStore
            CertRemoveEnhancedKeyUsageIdentifier CertRemoveStoreFromCollection CertSaveStore
            CertSerializeCertificateStoreElement CertSetCertificateContextProperty CertSetEnhancedKeyUsage
            CertVerifySubjectCertificateContext CertVerifyTimeValidity CertVerifyValidityNesting
        """,
        "cert_system_store_census_genuinely_executes": """
            CertAddEncodedCertificateToSystemStoreA CertAddEncodedCertificateToSystemStoreW
            CertEnumPhysicalStore CertEnumSystemStore CertEnumSystemStoreLocation CertOpenSystemStoreA
            CertOpenSystemStoreW CertRegisterPhysicalStore CertRegisterSystemStore CertUnregisterPhysicalStore
            CertUnregisterSystemStore
        """,
        "crash_child": """
            CertAddCRLContextToStore CertAddCRLLinkToStore CertAddCTLContextToStore CertAddCTLLinkToStore
            CertEnumCRLContextProperties CertEnumCTLContextProperties CertEnumSubjectInSortedCTL
            CertFindCertificateInCRL CertFindRDNAttr CertFindSubjectInCTL CertGetCRLContextProperty
            CertGetCRLFromStore CertGetCTLContextProperty CertIsRDNAttrsInCertificateName
            CertIsValidCRLForCertificate CertRetrieveLogoOrBiometricInfo CertSerializeCRLStoreElement
            CertSerializeCTLStoreElement CertSetCRLContextProperty CertSetCTLContextProperty
            CertSetCertificateContextPropertiesFromCTLEntry CertVerifyRevocation CryptXmlDigestReference
            SignerSign SignerSignEx SignerSignEx2 SignerSignEx3
        """,
        "crypt_msg_sign_verify_round_trips_genuinely": """
            CryptExportPublicKeyInfo CryptExportPublicKeyInfoEx CryptGetUserKey CryptHashCertificate
            CryptHashCertificate2 CryptHashMessage CryptHashPublicKeyInfo CryptHashSessionKey
            CryptHashToBeSigned CryptImportPublicKeyInfo CryptImportPublicKeyInfoEx CryptImportPublicKeyInfoEx2
            CryptMsgCalculateEncodedLength CryptMsgClose CryptMsgControl CryptMsgDuplicate CryptMsgGetParam
            CryptMsgOpenToDecode CryptMsgOpenToEncode CryptMsgUpdate CryptSetHashParam CryptSignCertificate
            CryptVerifyDetachedMessageHash CryptVerifyMessageHash
        """,
        "crypt_provider_keyid_and_async_surface": """
            CryptCloseAsyncHandle CryptCreateAsyncHandle CryptCreateKeyIdentifierFromCSP
            CryptEnumKeyIdentifierProperties CryptEnumProviderTypesA CryptEnumProvidersA
            CryptFindCertificateKeyProvInfo CryptFormatObject CryptGetAsyncParam CryptGetDefaultProviderA
            CryptGetKeyIdentifierProperty CryptGetObjectUrl CryptInstallCancelRetrieval
            CryptInstallDefaultContext CryptInstallOIDFunctionAddress CryptRegisterDefaultOIDFunction
            CryptRegisterOIDFunction CryptRegisterOIDInfo CryptRetrieveObjectByUrlA CryptRetrieveObjectByUrlW
            CryptRetrieveTimeStamp CryptSetAsyncParam CryptSetKeyIdentifierProperty CryptSetOIDFunctionValue
            CryptSetProviderA CryptSetProviderExA CryptSetProviderExW CryptSetProviderW
            CryptUninstallCancelRetrieval CryptUninstallDefaultContext CryptUnregisterDefaultOIDFunction
            CryptUnregisterOIDFunction CryptUnregisterOIDInfo CryptVerifyTimeStampSignature
        """,
        "crypt_sign_message_and_encrypt_surface": """
            CryptAcquireCertificatePrivateKey CryptDecodeMessage CryptDecryptAndVerifyMessageSignature
            CryptDecryptMessage CryptEncryptMessage CryptGetMessageCertificates CryptGetMessageSignerCount
            CryptMsgCountersign CryptMsgCountersignEncoded CryptMsgGetAndVerifySigner
            CryptMsgVerifyCountersignatureEncoded CryptMsgVerifyCountersignatureEncodedEx CryptQueryObject
            CryptSignAndEncodeCertificate CryptSignAndEncryptMessage CryptSignMessage CryptSignMessageWithKey
            CryptVerifyCertificateSignature CryptVerifyCertificateSignatureEx
            CryptVerifyDetachedMessageSignature CryptVerifyMessageSignature CryptVerifyMessageSignatureWithKey
        """,
        "cryptxml_skeleton_and_signer_surface": """
            CryptXmlAddObject CryptXmlClose CryptXmlCreateReference CryptXmlEncode CryptXmlEnumAlgorithmInfo
            CryptXmlFindAlgorithmInfo CryptXmlGetAlgorithmInfo CryptXmlGetDocContext CryptXmlGetReference
            CryptXmlGetSignature CryptXmlGetStatus CryptXmlGetTransforms CryptXmlImportPublicKey
            CryptXmlOpenToDecode CryptXmlOpenToEncode CryptXmlSetHMACSecret CryptXmlSign
            CryptXmlVerifySignature SignerFreeSignerContext SignerTimeStamp SignerTimeStampEx
            SignerTimeStampEx2 SignerTimeStampEx3
        """,
        "dpapi_memory_string_and_prng_positives": """
            CryptBinaryToStringA CryptBinaryToStringW CryptFindLocalizedName CryptMemAlloc CryptMemFree
            CryptMemRealloc CryptProtectData CryptProtectMemory CryptStringToBinaryA CryptStringToBinaryW
            CryptUnprotectData CryptUnprotectMemory CryptUpdateProtectedState GetAsymmetricEncryptionInterface
            GetCipherInterface GetHashInterface GetKeyDerivationInterface GetKeyStorageInterface
            GetRngInterface GetSChannelInterface GetSecretAgreementInterface GetSignatureInterface ProcessPrng
            SignError SystemPrng
        """,
        "infocard_dll_is_genuinely_absent": """
            CloseCryptoHandle FreeToken GenerateDerivedKey GetBrowserToken GetCryptoTransform GetKeyedHash
            GetToken HashCore HashFinal ImportInformationCard ManageCardSpace TransformBlock
            TransformFinalBlock VerifyHash
        """,
        "legacy_cryptoapi_round_trips_genuinely": """
            CryptAcquireContextA CryptAcquireContextW CryptEnumProviderTypesW CryptEnumProvidersW CryptGenKey
            CryptGetDefaultProviderW CryptGetHashParam CryptGetKeyParam CryptGetProvParam CryptReleaseContext
            CryptSignHashA CryptSignHashW CryptVerifySignatureA CryptVerifySignatureW
        """,
        "legacy_keyparam_pfx_and_store_misc_surface": """
            CertSetStoreProperty CryptContextAddRef CryptExportPKCS8
            CryptExportPublicKeyInfoFromBCryptKeyHandle CryptImportPKCS8 CryptMsgEncodeAndSignCTL
            CryptMsgSignCTL CryptSetKeyParam CryptSetProvParam FindCertsByIssuer PFXExportCertStore
            PFXExportCertStoreEx PFXImportCertStore PFXIsPFXBlob PFXVerifyPassword
        """,
        "ncrypt_claim_derivation_and_handle_surface": """
            NCryptCreateClaim NCryptDeriveKey NCryptKeyDerivation NCryptNotifyChangeKey
            NCryptRegisterProtectionDescriptorName NCryptSecretAgreement NCryptStreamOpenToUnprotectEx
            NCryptTranslateHandle NCryptVerifyClaim
        """,
        "ncrypt_protection_descriptor_round_trips_genuinely": """
            NCryptCloseProtectionDescriptor NCryptCreateProtectionDescriptor NCryptGetProtectionDescriptorInfo
            NCryptProtectSecret NCryptQueryProtectionDescriptorName NCryptStreamClose NCryptStreamOpenToProtect
            NCryptStreamOpenToUnprotect NCryptStreamUpdate NCryptUnprotectSecret
        """,
        "ncrypt_rsa_round_trips_and_provider_surface": """
            NCryptCreatePersistedKey NCryptDecrypt NCryptDeleteKey NCryptEncrypt NCryptEnumAlgorithms
            NCryptEnumKeys NCryptEnumStorageProviders NCryptExportKey NCryptFinalizeKey NCryptFreeBuffer
            NCryptFreeObject NCryptGetProperty NCryptImportKey NCryptIsAlgSupported NCryptIsKeyHandle
            NCryptOpenKey NCryptOpenStorageProvider NCryptSetProperty NCryptSignHash NCryptVerifySignature
        """,
        "oid_encode_decode_and_registry_surface": """
            CryptDecodeObject CryptDecodeObjectEx CryptEncodeObject CryptEncodeObjectEx CryptEnumOIDFunction
            CryptEnumOIDInfo CryptFindOIDInfo CryptFreeOIDFunctionAddress CryptGetDefaultOIDDllList
            CryptGetDefaultOIDFunctionAddress CryptGetOIDFunctionAddress CryptGetOIDFunctionValue
            CryptInitOIDFunctionSet
        """,
        "ssl_key_derivation_validation_surface": """
            SslComputeClientAuthHash SslComputeEapKeyBlock SslComputeFinishedHash SslDecryptPacket
            SslEncryptPacket SslExpandBinderKey SslExpandExporterMasterKey SslExpandPreSharedKey
            SslExpandResumptionMasterKey SslExpandTrafficKeys SslExpandWriteKey SslExportKey
            SslExportKeyingMaterial SslExtractEarlyKey SslExtractHandshakeKey SslExtractMasterKey
            SslGenerateMasterKey SslGeneratePreMasterKey SslGenerateSessionKeys SslGetKeyProperty SslImportKey
            SslImportMasterKey SslOpenPrivateKey SslSignHash SslVerifySignature
        """,
        "ssl_provider_enumeration_and_keying_surface": """
            SslChangeNotify SslComputeSessionHash SslCreateClientAuthHash SslCreateEphemeralKey
            SslCreateHandshakeHash SslDecrementProviderReferenceCount SslDuplicateTranscriptHash
            SslEnumCipherSuites SslEnumCipherSuitesEx SslEnumEccCurves SslEnumProtocolProviders SslFreeBuffer
            SslFreeObject SslGetCipherSuitePRFHashAlgorithm SslGetProviderProperty SslHashHandshake
            SslIncrementProviderReferenceCount SslLookupCipherLengths SslLookupCipherSuiteInfo SslOpenProvider
        """,
    },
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
    "tests/windows_mapi_api.rs": {
        "mapi_shape_child": """
            ChangeIdleRoutine CreateIProp EnableIdleRoutine FPropCompareProp FPropContainsProp
            FPropExists HrAddColumns HrAddColumnsEx HrGetOneProp HrSetOneProp LPropCompareProp
            MAPIDeinitIdle RTFSync ScCreateConversationIndex ScDupPropset SzFindSz UFromSz UlAddRef
            UlPropSize
        """,
        "mapi_validation_surface_exact": """
            BuildDisplayTable CreateTable HrAllocAdviseSink HrDispatchNotifications HrIStorageFromStream
            HrQueryAllRows HrThisThreadAdviseSink MAPIGetDefaultMalloc OpenStreamOnFile PropCopyMore
            ScLocalPathFromUNC ScRelocProps ScUNCFromLocalPath WrapCompressedRTFStream WrapStoreEntryID
        """,
        "mapi_validation_surface_positional": """
            DeinitMapiUtil DeregisterIdleRoutine FEqualNames FreePadrlist FreeProws FtAddFt FtMulDw
            FtMulDwDw FtNegFt FtSubFt FtgRegisterIdleRoutine LpValFindProp MAPIInitIdle PpropFindProp
            ScCopyNotifications ScCopyProps ScCountNotifications ScCountProps ScInitMapiUtil
            ScRelocNotifications SzFindCh SzFindLastCh UlRelease
        """,
    },
    "tests/windows_mdm_api.rs": {
        "mdm_registration_census_positive": """
            IsDeviceRegisteredWithManagement
        """,
        "mdm_shape_child": """
            IsMdmUxWithoutAadAllowed SetDeviceManagementConfigInfo
        """,
        "mdm_validation_surface_exact": """
            ApplyLocalManagementSyncML DiscoverManagementService DiscoverManagementServiceEx
            GetDeviceManagementConfigInfo GetDeviceRegistrationInfo GetManagementAppHyperlink
            IsManagementRegistrationAllowed RegisterDeviceWithLocalManagement
            RegisterDeviceWithManagement RegisterDeviceWithManagementUsingAADCredentials
            RegisterDeviceWithManagementUsingAADDeviceCredentials
            RegisterDeviceWithManagementUsingAADDeviceCredentials2 SetManagedExternally
            UnregisterDeviceWithLocalManagement UnregisterDeviceWithManagement
        """,
    },
    "tests/windows_media_reference_clock_api.rs": {
        "reference_clock_time_and_advisories_execute": """
            IReferenceClock_GetTime IReferenceClock_AdviseTime IReferenceClock_AdvisePeriodic
            IReferenceClock_Unadvise IReferenceClockTimerControl_GetDefaultTimerResolution
            IReferenceClockTimerControl_SetDefaultTimerResolution
        """,
    },
    "tests/windows_media_timer_api.rs": {
        "multimedia_timer_query_and_event_execute": """
            timeGetTime timeGetDevCaps timeGetSystemTime timeBeginPeriod timeEndPeriod timeSetEvent timeKillEvent
        """,
    },
    "tests/windows_dxmo_api.rs": {
        "dxmo_shape_child": """
            DMOGetName DMOGetTypes DMORegister DMOUnregister
        """,
        "dxmo_validation_surface_exact": """
            DMOEnum MoCopyMediaType MoCreateMediaType MoDeleteMediaType MoDuplicateMediaType
            MoFreeMediaType MoInitMediaType
        """,
    },
    "tests/windows_eap_api.rs": {
        "eap_method_enumeration_positive": """
            EapHostPeerFreeErrorMemory EapHostPeerFreeMemory EapHostPeerGetMethods
        """,
        "eap_validation_surface_exact": """
            EapHostPeerBeginSession EapHostPeerClearConnection EapHostPeerEndSession
            EapHostPeerFreeEapError EapHostPeerFreeRuntimeMemory EapHostPeerGetAuthStatus
            EapHostPeerGetDataToUnplumbCredentials EapHostPeerGetEncryptedPassword
            EapHostPeerGetIdentity EapHostPeerGetMethodProperties EapHostPeerGetResponseAttributes
            EapHostPeerGetResult EapHostPeerGetSendPacket EapHostPeerGetUIContext EapHostPeerInitialize
            EapHostPeerInvokeConfigUI EapHostPeerInvokeIdentityUI EapHostPeerInvokeInteractiveUI
            EapHostPeerProcessReceivedPacket EapHostPeerQueryInteractiveUIInputFields
            EapHostPeerQueryUIBlobFromInteractiveUIInputFields
            EapHostPeerQueryUserBlobFromCredentialInputFields EapHostPeerSetResponseAttributes
            EapHostPeerSetUIContext EapHostPeerUninitialize
        """,
        "query_credential_input_fields_shape_is_verified": """
            EapHostPeerQueryCredentialInputFields
        """,
    },
    "tests/windows_etw_api.rs": {
        "etw_crash_child": """
            QueryTraceProcessingHandle TdhCleanupPayloadEventFilterDescriptor TdhDeletePayloadFilter
            TraceMessageVa
        """,
        "manifest_load_round_trip_positive": """
            TdhEnumerateManifestProviderEvents TdhEnumerateProviderFieldInformation
            TdhEnumerateProviderFilters TdhGetEventInformation TdhGetManifestEventInformation
            TdhLoadManifest TdhLoadManifestFromBinary TdhLoadManifestFromMemory
            TdhQueryProviderFieldInformation TdhUnloadManifest TdhUnloadManifestFromMemory
        """,
        "provider_registration_lifecycle_positive": """
            EventActivityIdControl EventEnabled EventProviderEnabled EventRegister EventSetInformation
            EventUnregister EventWrite EventWriteEx EventWriteString EventWriteTransfer
        """,
        "sechost_hosted_surface_exact_machine_truths": """
            OpenTraceFromBufferStream OpenTraceFromFile OpenTraceFromRealTimeLogger
            OpenTraceFromRealTimeLoggerWithAllocationOptions ProcessTraceAddBufferToBufferStream
            ProcessTraceBufferDecrementReference ProcessTraceBufferIncrementReference
        """,
        "tdh_provider_census_positive": """
            TdhCloseDecodingHandle TdhEnumerateProviders TdhEnumerateProvidersForDecodingSource
            TdhOpenDecodingHandle
        """,
        "trace_query_genuine_invocations": """
            GetTraceEnableFlags GetTraceEnableLevel GetTraceLoggerHandle
        """,
        "trace_session_validation_surface_exact": """
            CloseTrace ControlTraceA ControlTraceW CreateTraceInstanceId CveEventWrite EnableTrace
            EnableTraceEx EnableTraceEx2 EnumerateTraceGuids EnumerateTraceGuidsEx EventAccessControl
            EventAccessQuery EventAccessRemove FlushTraceA FlushTraceW OpenTraceA OpenTraceW
            ProcessTrace QueryAllTracesA QueryAllTracesW QueryTraceA QueryTraceW RegisterTraceGuidsA
            RegisterTraceGuidsW RemoveTraceCallback SetTraceCallback StartTraceA StartTraceW StopTraceA
            StopTraceW TdhAggregatePayloadFilters TdhCreatePayloadFilter TdhFormatProperty
            TdhGetDecodingParameter TdhGetEventMapInformation TdhGetProperty TdhGetPropertySize
            TdhGetWppMessage TdhGetWppProperty TdhSetDecodingParameter TraceEvent TraceEventInstance
            TraceMessage TraceQueryInformation TraceSetInformation UnregisterTraceGuids UpdateTraceA
            UpdateTraceW
        """,
    },
    "tests/windows_eventcollector_api.rs": {
        "event_collector_subscription_enumeration_execute": """
            EcOpenSubscriptionEnum EcEnumNextSubscription EcClose EcOpenSubscription EcGetSubscriptionProperty
            EcGetSubscriptionRunTimeStatus EcSetSubscriptionProperty EcSaveSubscription EcRetrySubscription
            EcDeleteSubscription
        """,
        "event_collector_object_array_execute": """
            EcGetObjectArraySize EcInsertObjectArrayElement EcRemoveObjectArrayElement
            EcGetObjectArrayProperty EcSetObjectArrayProperty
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
    "tests/windows_js_api.rs": {
        "js_runtime_execution_positive": """
            JsCreateRuntime JsNumberToDouble JsRunScript JsSetCurrentContext
        """,
        "js_shape_child": """
            JsGetPropertyIdFromName JsParseScript JsSerializeScript
        """,
        "js_validation_surface_exact": """
            JsAddRef JsBoolToBoolean JsBooleanToBool JsCallFunction JsCollectGarbage JsConstructObject
            JsConvertValueToBoolean JsConvertValueToNumber JsConvertValueToObject JsConvertValueToString
            JsCreateArray JsCreateError JsCreateExternalObject JsCreateFunction JsCreateObject
            JsCreateRangeError JsCreateReferenceError JsCreateSyntaxError JsCreateTypeError
            JsCreateURIError JsDefineProperty JsDeleteIndexedProperty JsDeleteProperty
            JsDisableRuntimeExecution JsDisposeRuntime JsDoubleToNumber JsEnableRuntimeExecution
            JsEquals JsGetAndClearException JsGetCurrentContext JsGetExtensionAllowed JsGetExternalData
            JsGetFalseValue JsGetGlobalObject JsGetIndexedProperty JsGetNullValue
            JsGetOwnPropertyDescriptor JsGetOwnPropertyNames JsGetProperty JsGetPropertyNameFromId
            JsGetPrototype JsGetRuntime JsGetRuntimeMemoryLimit JsGetRuntimeMemoryUsage
            JsGetStringLength JsGetTrueValue JsGetUndefinedValue JsGetValueType JsHasException
            JsHasExternalData JsHasIndexedProperty JsHasProperty JsIdle JsIntToNumber
            JsIsEnumeratingHeap JsIsRuntimeExecutionDisabled JsParseSerializedScript JsPointerToString
            JsPreventExtension JsRelease JsRunSerializedScript JsSetException JsSetExternalData
            JsSetIndexedProperty JsSetProperty JsSetPrototype JsSetRuntimeBeforeCollectCallback
            JsSetRuntimeMemoryAllocationCallback JsSetRuntimeMemoryLimit JsStopProfiling JsStrictEquals
            JsStringToPointer JsValueToVariant JsVariantToValue
        """,
    },
    "tests/windows_keyboard_api.rs": {
        "input_census_positive_exact": """
            GetAsyncKeyState GetDoubleClickTime GetKBCodePage GetKeyNameTextW GetKeyState
            GetKeyboardLayout GetKeyboardLayoutList GetKeyboardState GetKeyboardType MapVirtualKeyA
            MapVirtualKeyExA MapVirtualKeyExW MapVirtualKeyW OemKeyScan ToAscii ToAsciiEx ToUnicode
            ToUnicodeEx VkKeyScanA VkKeyScanExA VkKeyScanExW VkKeyScanW
        """,
        "kbd_crash_child": """
            GetKeyNameTextA LoadKeyboardLayoutW
        """,
        "layout_name_and_load_validation": """
            GetKeyboardLayoutNameA GetKeyboardLayoutNameW LoadKeyboardLayoutA
        """,
        "session_mutating_surface_netzero": """
            ActivateKeyboardLayout BlockInput DragDetect EnableWindow IsWindowEnabled RegisterHotKey
            ReleaseCapture SendInput SetActiveWindow SetCapture SetDoubleClickTime SetFocus
            SetKeyboardState SwapMouseButton TrackMouseEvent UnloadKeyboardLayout UnregisterHotKey
            _TrackMouseEvent keybd_event mouse_event
        """,
        "window_focus_capture_census_positive": """
            GetActiveWindow GetCapture GetFocus GetLastInputInfo GetMouseMovePointsEx
        """,
    },
    "tests/windows_magnification_api.rs": {
        "magnification_lifecycle_and_windowed_transform_execute": """
            MagInitialize MagSetWindowSource MagGetWindowSource MagSetWindowTransform MagGetWindowTransform
            MagSetWindowFilterList MagGetWindowFilterList MagSetColorEffect MagGetColorEffect
            MagGetImageScalingCallback MagSetImageScalingCallback MagUninitialize
        """,
        "magnification_fullscreen_state_roundtrip_execute": """
            MagGetFullscreenTransform MagSetFullscreenTransform MagGetFullscreenColorEffect
            MagSetFullscreenColorEffect MagGetInputTransform MagSetInputTransform MagShowSystemCursor
        """,
    },
    "tests/windows_netshell_api.rs": {
        "netshell_hostabsent_census": """
            MatchEnumTag MatchToken PreprocessCommand PrintError PrintMessage PrintMessageFromModule
            RegisterContext RegisterHelper
        """,
    },
    "tests/windows_nonvolatile_memory_api.rs": {
        "nonvolatile_memory_token_lifecycle_execute": """
            RtlGetNonVolatileToken RtlWriteNonVolatileMemory RtlFillNonVolatileMemory RtlFlushNonVolatileMemory
            RtlFlushNonVolatileMemoryRanges RtlDrainNonVolatileFlush RtlFreeNonVolatileToken
        """,
    },
    "tests/windows_rras_api.rs": {
        "rras_shape_child": """
            MprAdminConnectionRemoveQuarantine MprConfigServerInstall RasDialDlgA RasDialDlgW
            RasEntryDlgA RasEntryDlgW RasGetAutodialAddressA RasPhonebookDlgA RasPhonebookDlgW
            RtmAddNextHop RtmAddRouteToDest RtmBlockMethods RtmCreateDestEnum RtmCreateNextHopEnum
            RtmCreateRouteEnum RtmCreateRouteList RtmCreateRouteListEnum RtmDeleteEnumHandle
            RtmDeleteNextHop RtmDeleteRouteList RtmDeleteRouteToDest RtmDeregisterEntity
            RtmDeregisterFromChangeNotification RtmFindNextHop RtmGetChangeStatus RtmGetChangedDests
            RtmGetDestInfo RtmGetEntityInfo RtmGetEntityMethods RtmGetEnumDests RtmGetEnumNextHops
            RtmGetEnumRoutes RtmGetExactMatchDestination RtmGetExactMatchRoute
            RtmGetLessSpecificDestination RtmGetListEnumRoutes RtmGetMostSpecificDestination
            RtmGetNextHopInfo RtmGetNextHopPointer RtmGetOpaqueInformationPointer
            RtmGetRegisteredEntities RtmGetRouteInfo RtmGetRoutePointer RtmHoldDestination
            RtmIgnoreChangedDests RtmInsertInRouteList RtmInvokeMethod RtmIsBestRoute
            RtmIsMarkedForChangeNotification RtmLockDestination RtmLockNextHop RtmLockRoute
            RtmMarkDestForChangeNotification RtmRegisterEntity RtmRegisterForChangeNotification
            RtmReleaseChangedDests RtmReleaseDestInfo RtmReleaseDests RtmReleaseNextHopInfo
            RtmReleaseNextHops RtmReleaseRouteInfo RtmReleaseRoutes RtmUpdateAndUnlockRoute
        """,
        "rras_validation_surface_exact": """
            MgmAddGroupMembershipEntry MgmDeRegisterMProtocol MgmDeleteGroupMembershipEntry
            MgmGetFirstMfe MgmGetFirstMfeStats MgmGetMfe MgmGetMfeStats MgmGetNextMfe MgmGetNextMfeStats
            MgmGetProtocolOnInterface MgmGroupEnumerationEnd MgmGroupEnumerationGetNext
            MgmGroupEnumerationStart MgmRegisterMProtocol MgmReleaseInterfaceOwnership
            MgmTakeInterfaceOwnership MprAdminBufferFree MprAdminConnectionClearStats
            MprAdminConnectionEnum MprAdminConnectionEnumEx MprAdminConnectionGetInfo
            MprAdminConnectionGetInfoEx MprAdminDeregisterConnectionNotification MprAdminDeviceEnum
            MprAdminEstablishDomainRasServer MprAdminGetErrorString MprAdminGetPDCServer
            MprAdminInterfaceConnect MprAdminInterfaceCreate MprAdminInterfaceDelete
            MprAdminInterfaceDeviceGetInfo MprAdminInterfaceDeviceSetInfo MprAdminInterfaceDisconnect
            MprAdminInterfaceEnum MprAdminInterfaceGetCredentials MprAdminInterfaceGetCredentialsEx
            MprAdminInterfaceGetCustomInfoEx MprAdminInterfaceGetHandle MprAdminInterfaceGetInfo
            MprAdminInterfaceQueryUpdateResult MprAdminInterfaceSetCredentials
            MprAdminInterfaceSetCredentialsEx MprAdminInterfaceSetCustomInfoEx MprAdminInterfaceSetInfo
            MprAdminInterfaceTransportAdd MprAdminInterfaceTransportGetInfo
            MprAdminInterfaceTransportRemove MprAdminInterfaceTransportSetInfo
            MprAdminInterfaceUpdatePhonebookInfo MprAdminInterfaceUpdateRoutes MprAdminIsDomainRasServer
            MprAdminIsServiceInitialized MprAdminMIBBufferFree MprAdminMIBEntryCreate
            MprAdminMIBEntryDelete MprAdminMIBEntryGet MprAdminMIBEntryGetFirst MprAdminMIBEntryGetNext
            MprAdminMIBEntrySet MprAdminMIBServerConnect MprAdminPortClearStats MprAdminPortDisconnect
            MprAdminPortEnum MprAdminPortGetInfo MprAdminPortReset
            MprAdminRegisterConnectionNotification MprAdminSendUserMessage MprAdminServerConnect
            MprAdminServerGetCredentials MprAdminServerGetInfo MprAdminServerGetInfoEx
            MprAdminServerSetCredentials MprAdminServerSetInfo MprAdminServerSetInfoEx
            MprAdminTransportCreate MprAdminTransportGetInfo MprAdminTransportSetInfo
            MprAdminUpdateConnection MprAdminUserGetInfo MprAdminUserSetInfo MprConfigFilterGetInfo
            MprConfigFilterSetInfo MprConfigGetFriendlyName MprConfigGetGuidName
            MprConfigInterfaceCreate MprConfigInterfaceDelete MprConfigInterfaceEnum
            MprConfigInterfaceGetCustomInfoEx MprConfigInterfaceGetHandle MprConfigInterfaceGetInfo
            MprConfigInterfaceSetCustomInfoEx MprConfigInterfaceSetInfo MprConfigInterfaceTransportAdd
            MprConfigInterfaceTransportEnum MprConfigInterfaceTransportGetHandle
            MprConfigInterfaceTransportGetInfo MprConfigInterfaceTransportRemove
            MprConfigInterfaceTransportSetInfo MprConfigServerBackup MprConfigServerConnect
            MprConfigServerGetInfo MprConfigServerGetInfoEx MprConfigServerRefresh
            MprConfigServerRestore MprConfigServerSetInfo MprConfigServerSetInfoEx
            MprConfigTransportCreate MprConfigTransportDelete MprConfigTransportEnum
            MprConfigTransportGetHandle MprConfigTransportGetInfo MprConfigTransportSetInfo
            MprInfoBlockAdd MprInfoBlockFind MprInfoBlockRemove MprInfoBlockSet MprInfoCreate
            MprInfoDelete MprInfoDuplicate MprInfoRemoveAll RasClearConnectionStatistics
            RasClearLinkStatistics RasConnectionNotificationA RasConnectionNotificationW
            RasCreatePhonebookEntryA RasCreatePhonebookEntryW RasDeleteEntryA RasDeleteEntryW
            RasDeleteSubEntryA RasDeleteSubEntryW RasDialA RasDialW RasEditPhonebookEntryA
            RasEditPhonebookEntryW RasEnumAutodialAddressesA RasEnumAutodialAddressesW
            RasEnumConnectionsA RasEnumConnectionsW RasEnumDevicesA RasEnumDevicesW RasEnumEntriesA
            RasEnumEntriesW RasGetAutodialAddressW RasGetAutodialEnableA RasGetAutodialEnableW
            RasGetAutodialParamA RasGetAutodialParamW RasGetConnectStatusA RasGetConnectStatusW
            RasGetConnectionStatistics RasGetCountryInfoA RasGetCountryInfoW RasGetCredentialsA
            RasGetCredentialsW RasGetCustomAuthDataA RasGetCustomAuthDataW RasGetEapUserDataA
            RasGetEapUserDataW RasGetEapUserIdentityA RasGetEapUserIdentityW RasGetEntryDialParamsA
            RasGetEntryDialParamsW RasGetEntryPropertiesA RasGetEntryPropertiesW RasGetErrorStringA
            RasGetErrorStringW RasGetLinkStatistics RasGetPCscf RasGetProjectionInfoA
            RasGetProjectionInfoEx RasGetProjectionInfoW RasGetSubEntryHandleA RasGetSubEntryHandleW
            RasGetSubEntryPropertiesA RasGetSubEntryPropertiesW RasHangUpA RasHangUpW RasInvokeEapUI
            RasRenameEntryA RasRenameEntryW RasSetAutodialAddressA RasSetAutodialAddressW
            RasSetAutodialParamA RasSetAutodialParamW RasSetCredentialsA RasSetCredentialsW
            RasSetCustomAuthDataA RasSetCustomAuthDataW RasSetEapUserDataA RasSetEapUserDataW
            RasSetEntryDialParamsA RasSetEntryDialParamsW RasSetEntryPropertiesA RasSetEntryPropertiesW
            RasSetSubEntryPropertiesA RasSetSubEntryPropertiesW RasUpdateConnection
            RasValidateEntryNameA RasValidateEntryNameW RtmConvertIpv6AddressAndLengthToNetAddress
            RtmConvertNetAddressToIpv6AddressAndLength
        """,
        "rras_validation_surface_positional": """
            MprAdminIsServiceRunning MprAdminMIBServerDisconnect MprAdminServerDisconnect
            MprConfigBufferFree MprConfigServerDisconnect MprInfoBlockQuerySize RasFreeEapUserIdentityA
            RasFreeEapUserIdentityW RasSetAutodialEnableA RasSetAutodialEnableW RtmReferenceHandles
            RtmReleaseEntities RtmReleaseEntityInfo
        """,
    },
    "tests/windows_search_api.rs": {
        "search_odbc_env_lifecycle_positive": """
            SQLAllocHandle SQLFreeHandle
        """,
        "search_shape_child": """
            bcp_readfmtA
        """,
        "search_validation_surface_exact": """
            ODBCGetTryWaitValue SQLAllocConnect SQLAllocEnv SQLAllocHandleStd SQLAllocStmt SQLBindCol
            SQLBindParam SQLBindParameter SQLBrowseConnect SQLBrowseConnectA SQLBrowseConnectW
            SQLBulkOperations SQLCancel SQLCancelHandle SQLCloseCursor SQLCloseEnumServers
            SQLColAttribute SQLColAttributeA SQLColAttributeW SQLColAttributes SQLColAttributesA
            SQLColAttributesW SQLColumnPrivileges SQLColumnPrivilegesA SQLColumnPrivilegesW SQLColumns
            SQLColumnsA SQLColumnsW SQLCompleteAsync SQLConnect SQLConnectA SQLConnectW SQLCopyDesc
            SQLDataSources SQLDataSourcesA SQLDataSourcesW SQLDescribeCol SQLDescribeColA
            SQLDescribeColW SQLDescribeParam SQLDisconnect SQLDriverConnect SQLDriverConnectA
            SQLDriverConnectW SQLDrivers SQLDriversA SQLDriversW SQLEndTran SQLError SQLErrorA SQLErrorW
            SQLExecDirect SQLExecDirectA SQLExecDirectW SQLExecute SQLExtendedFetch SQLFetch
            SQLFetchScroll SQLForeignKeys SQLForeignKeysA SQLForeignKeysW SQLFreeConnect SQLFreeEnv
            SQLFreeStmt SQLGetConnectAttr SQLGetConnectAttrA SQLGetConnectAttrW SQLGetConnectOption
            SQLGetConnectOptionA SQLGetConnectOptionW SQLGetCursorName SQLGetCursorNameA
            SQLGetCursorNameW SQLGetData SQLGetDescField SQLGetDescFieldA SQLGetDescFieldW SQLGetDescRec
            SQLGetDescRecA SQLGetDescRecW SQLGetDiagField SQLGetDiagFieldA SQLGetDiagFieldW
            SQLGetDiagRec SQLGetDiagRecA SQLGetDiagRecW SQLGetEnvAttr SQLGetFunctions SQLGetInfo
            SQLGetInfoA SQLGetInfoW SQLGetNextEnumeration SQLGetStmtAttr SQLGetStmtAttrA SQLGetStmtAttrW
            SQLGetStmtOption SQLGetTypeInfo SQLGetTypeInfoA SQLGetTypeInfoW SQLLinkedCatalogsA
            SQLLinkedCatalogsW SQLLinkedServers SQLMoreResults SQLNativeSql SQLNativeSqlA SQLNativeSqlW
            SQLNumParams SQLNumResultCols SQLParamData SQLParamOptions SQLPrepare SQLPrepareA
            SQLPrepareW SQLPrimaryKeys SQLPrimaryKeysA SQLPrimaryKeysW SQLProcedureColumns
            SQLProcedureColumnsA SQLProcedureColumnsW SQLProcedures SQLProceduresA SQLProceduresW
            SQLPutData SQLRowCount SQLSetConnectAttr SQLSetConnectAttrA SQLSetConnectAttrW
            SQLSetConnectOption SQLSetConnectOptionA SQLSetConnectOptionW SQLSetCursorName
            SQLSetCursorNameA SQLSetCursorNameW SQLSetDescField SQLSetDescFieldW SQLSetDescRec
            SQLSetEnvAttr SQLSetParam SQLSetPos SQLSetScrollOptions SQLSetStmtAttr SQLSetStmtAttrW
            SQLSetStmtOption SQLSpecialColumns SQLSpecialColumnsA SQLSpecialColumnsW SQLStatistics
            SQLStatisticsA SQLStatisticsW SQLTablePrivileges SQLTablePrivilegesA SQLTablePrivilegesW
            SQLTables SQLTablesA SQLTablesW SQLTransact bcp_done dbprtypeA dbprtypeW
        """,
        "search_validation_surface_positional": """
            ODBCSetTryWaitValue SQLInitEnumServers bcp_batch bcp_bind bcp_colfmt bcp_collen bcp_colptr
            bcp_columns bcp_control bcp_exec bcp_getcolfmt bcp_initA bcp_initW bcp_moretext bcp_readfmtW
            bcp_sendrow bcp_setcolfmt bcp_writefmtA bcp_writefmtW
        """,
    },
    "tests/windows_sec_api.rs": {
        "sec_shape_child": """
            AccessCheckAndAuditAlarmA AccessCheckAndAuditAlarmW AccessCheckByTypeAndAuditAlarmA
            AccessCheckByTypeAndAuditAlarmW AccessCheckByTypeResultListAndAuditAlarmA
            AccessCheckByTypeResultListAndAuditAlarmByHandleA
            AccessCheckByTypeResultListAndAuditAlarmByHandleW AccessCheckByTypeResultListAndAuditAlarmW
            AddConditionalAce ConvertToAutoInheritPrivateObjectSecurity CopySid
            CreatePrivateObjectSecurity CreatePrivateObjectSecurityEx
            CreatePrivateObjectSecurityWithMultipleInheritance DeriveCapabilitySidsFromName
            DestroyPrivateObjectSecurity EqualPrefixSid EqualSid FindFirstFreeAce GetAce
            GetAclInformation GetPrivateObjectSecurity GetSecurityDescriptorControl
            GetSecurityDescriptorDacl GetSecurityDescriptorGroup GetSecurityDescriptorLength
            GetSecurityDescriptorOwner GetSecurityDescriptorRMControl GetSecurityDescriptorSacl
            GetUserObjectSecurity ImpersonateSelf InitializeSid LogonUserA LogonUserW LookupAccountNameA
            LookupAccountNameW LookupAccountSidA LookupPrivilegeDisplayNameA LookupPrivilegeNameA
            LookupPrivilegeValueA LookupPrivilegeValueW MapGenericMask PrivilegeCheck
            QuerySecurityAccessMask RtlNormalizeSecurityDescriptor SetAclInformation
            SetPrivateObjectSecurity SetPrivateObjectSecurityEx SetSecurityAccessMask
            SetSecurityDescriptorControl SetSecurityDescriptorDacl SetSecurityDescriptorGroup
            SetSecurityDescriptorOwner SetSecurityDescriptorRMControl SetSecurityDescriptorSacl
            SetUserObjectSecurity
        """,
        "sec_validation_surface_positional": """
            AccessCheck AccessCheckByType AccessCheckByTypeResultList AddAccessAllowedAce
            AddAccessAllowedAceEx AddAccessAllowedObjectAce AddAccessDeniedAce AddAccessDeniedAceEx
            AddAccessDeniedObjectAce AddAce AddAuditAccessAce AddAuditAccessAceEx
            AddAuditAccessObjectAce AddMandatoryAce AddResourceAttributeAce AddScopedPolicyIDAce
            AdjustTokenGroups AdjustTokenPrivileges AllocateLocallyUniqueId AreAllAccessesGranted
            AreAnyAccessesGranted CheckTokenCapability CheckTokenMembership CheckTokenMembershipEx
            CreateRestrictedToken CreateWellKnownSid DeleteAce DuplicateToken DuplicateTokenEx
            EqualDomainSid GetAppContainerAce GetCachedSigningLevel GetFileSecurityA GetFileSecurityW
            GetKernelObjectSecurity GetSidIdentifierAuthority GetSidLengthRequired GetSidSubAuthority
            GetSidSubAuthorityCount GetTokenInformation GetWindowsAccountDomainSid
            ImpersonateAnonymousToken ImpersonateLoggedOnUser InitializeAcl InitializeSecurityDescriptor
            IsTokenRestricted IsValidAcl IsValidSecurityDescriptor IsWellKnownSid LogonUserExA
            LogonUserExW LookupAccountSidW LookupPrivilegeDisplayNameW LookupPrivilegeNameW
            MakeAbsoluteSD MakeSelfRelativeSD ObjectCloseAuditAlarmA ObjectCloseAuditAlarmW
            ObjectDeleteAuditAlarmA ObjectDeleteAuditAlarmW ObjectOpenAuditAlarmA ObjectOpenAuditAlarmW
            ObjectPrivilegeAuditAlarmA ObjectPrivilegeAuditAlarmW PrivilegedServiceAuditAlarmA
            PrivilegedServiceAuditAlarmW RevertToSelf RtlConvertSidToUnicodeString SetCachedSigningLevel
            SetFileSecurityA SetFileSecurityW SetKernelObjectSecurity SetTokenInformation
        """,
        "sid_machinery_positive": """
            AllocateAndInitializeSid FreeSid GetLengthSid IsValidSid
        """,
    },
    "tests/windows_sensors_api.rs": {
        "sens_shape_child": """
            CollectionsListAllocateBufferAndSerialize CollectionsListCopyAndMarshall
            CollectionsListMarshall GetPerformanceTime InitPropVariantFromCLSIDArray
            PropVariantGetInformation SensorCollectionGetAt SerializationBufferAllocate
        """,
        "sens_validation_surface_exact": """
            CollectionsListDeserializeFromBuffer CollectionsListSerializeToBuffer
            CollectionsListSortSubscribedActivitiesByConfidence CollectionsListUpdateMarshalledPointer
            InitPropVariantFromFloat IsGUIDPresentInList IsKeyPresentInCollectionList
            IsKeyPresentInPropertyList IsSensorSubscribed PropKeyFindKeyGetBool PropKeyFindKeyGetDouble
            PropKeyFindKeyGetFileTime PropKeyFindKeyGetFloat PropKeyFindKeyGetGuid
            PropKeyFindKeyGetInt32 PropKeyFindKeyGetInt64 PropKeyFindKeyGetNthInt64
            PropKeyFindKeyGetNthUlong PropKeyFindKeyGetNthUshort PropKeyFindKeyGetPropVariant
            PropKeyFindKeyGetUlong PropKeyFindKeyGetUshort PropKeyFindKeySetPropVariant
            PropertiesListCopy
        """,
        "sens_validation_surface_positional": """
            CollectionsListGetFillableCount CollectionsListGetMarshalledSize
            CollectionsListGetMarshalledSizeWithoutSerialization CollectionsListGetSerializedSize
            EvaluateActivityThresholds IsCollectionListSame PropertiesListGetFillableCount
            SerializationBufferFree
        """,
    },
    "tests/windows_serial_communication_api.rs": {
        "comdb_claim_release_and_usage_execute": """
            ComDBOpen ComDBClaimNextFreePort ComDBClaimPort ComDBReleasePort ComDBGetCurrentPortUsage
            ComDBResizeDatabase ComDBClose
        """,
    },
    "tests/windows_wcm_api.rs": {
        "wcm_shape_child": """
            GetInterfaceContextTableForHostName OnDemandGetRoutingHint OnDemandRegisterNotification
        """,
        "wcm_validation_surface_exact": """
            WcmGetProfileList WcmQueryProperty WcmSetProfileList WcmSetProperty
        """,
        "wcm_validation_surface_positional": """
            FreeInterfaceContextTable OnDemandUnRegisterNotification WcmFreeMemory
        """,
    },
    "tests/windows_wds_api.rs": {
        "wds_surface_unresolvable_consistent": """
            PxeAsyncRecvDone PxeDhcpAppendOption PxeDhcpAppendOptionRaw PxeDhcpGetOptionValue
            PxeDhcpGetVendorOptionValue PxeDhcpInitialize PxeDhcpIsValid PxeDhcpv6AppendOption
            PxeDhcpv6AppendOptionRaw PxeDhcpv6CreateRelayRepl PxeDhcpv6GetOptionValue
            PxeDhcpv6GetVendorOptionValue PxeDhcpv6Initialize PxeDhcpv6IsValid PxeDhcpv6ParseRelayForw
            PxeGetServerInfo PxeGetServerInfoEx PxePacketAllocate PxePacketFree PxeProviderEnumClose
            PxeProviderEnumFirst PxeProviderEnumNext PxeProviderFreeInfo PxeProviderQueryIndex
            PxeProviderRegister PxeProviderSetAttribute PxeProviderUnRegister PxeRegisterCallback
            PxeSendReply PxeTrace PxeTraceV WdsBpAddOption WdsBpCloseHandle WdsBpGetOptionBuffer
            WdsBpInitialize WdsBpParseInitialize WdsBpParseInitializev6 WdsBpQueryOption
            WdsCliAuthorizeSession WdsCliCancelTransfer WdsCliClose WdsCliCreateSession
            WdsCliFindFirstImage WdsCliFindNextImage WdsCliFreeStringArray WdsCliGetDriverQueryXml
            WdsCliGetEnumerationFlags WdsCliGetImageArchitecture WdsCliGetImageDescription
            WdsCliGetImageFiles WdsCliGetImageGroup WdsCliGetImageHalName
            WdsCliGetImageHandleFromFindHandle WdsCliGetImageHandleFromTransferHandle
            WdsCliGetImageIndex WdsCliGetImageLanguage WdsCliGetImageLanguages
            WdsCliGetImageLastModifiedTime WdsCliGetImageName WdsCliGetImageNamespace
            WdsCliGetImageParameter WdsCliGetImagePath WdsCliGetImageSize WdsCliGetImageType
            WdsCliGetImageVersion WdsCliGetTransferSize WdsCliInitializeLog WdsCliLog
            WdsCliObtainDriverPackages WdsCliObtainDriverPackagesEx WdsCliRegisterTrace
            WdsCliSetTransferBufferSize WdsCliTransferFile WdsCliTransferImage WdsCliWaitForTransfer
            WdsTransportClientAddRefBuffer WdsTransportClientCancelSession
            WdsTransportClientCancelSessionEx WdsTransportClientCloseSession
            WdsTransportClientCompleteReceive WdsTransportClientInitialize
            WdsTransportClientInitializeSession WdsTransportClientQueryStatus
            WdsTransportClientRegisterCallback WdsTransportClientReleaseBuffer
            WdsTransportClientShutdown WdsTransportClientStartSession
            WdsTransportClientWaitForCompletion WdsTransportServerAllocateBuffer
            WdsTransportServerCompleteRead WdsTransportServerFreeBuffer
            WdsTransportServerRegisterCallback WdsTransportServerTrace WdsTransportServerTraceV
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
        "tests/windows_shell_api.rs": {
        "shell_host_absence_census_verified": """
            GetWindowSubclass SHGlobalCounterDecrement SHGlobalCounterGetValue SHGlobalCounterIncrement
        """,
        "shell_path_machinery_positive": """
            PathAddBackslashA PathCanonicalizeA PathCombineA PathFileExistsA PathGetDriveNumberA
            PathIsDirectoryA PathIsRelativeA StrToIntA
        """,
        "shell_positional_shape_child": """
            AssocIsDangerous ChrCmpIA ChrCmpIW ColorAdjustLuma ColorHLSToRGB CommandLineToArgvW
            DAD_AutoScroll DAD_DragEnterEx DAD_DragEnterEx2 DAD_DragLeave DAD_DragMove DAD_SetDragImage
            DAD_ShowDragImage DefSubclassProc DeleteProfileA DeleteProfileW DoEnvironmentSubstA
            DoEnvironmentSubstW DragAcceptFiles DragFinish DragQueryFileA DragQueryFileW DragQueryPoint
            DriveType DuplicateIcon ExtractAssociatedIconA ExtractAssociatedIconExA ExtractIconA
            ExtractIconExA ExtractIconW GetAllUsersProfileDirectoryA GetAllUsersProfileDirectoryW
            GetDefaultUserProfileDirectoryA GetDefaultUserProfileDirectoryW GetFileNameFromBrowse
            GetMenuContextHelpId GetProfileType GetProfilesDirectoryA GetProfilesDirectoryW
            GetUserProfileDirectoryA GetUserProfileDirectoryW GetWindowContextHelpId HMONITOR_UserFree
            HMONITOR_UserFree64 HMONITOR_UserMarshal HMONITOR_UserMarshal64 HMONITOR_UserSize
            HMONITOR_UserSize64 ILClone ILCloneFirst ILCombine ILCreateFromPathW ILFindChild
            ILFindLastID ILFree ILGetNext ILGetSize ILIsEqual ILIsParent ILRemoveLastID
            Windows.Win32.UI.Shell.IUnknown_AtomicRelease ImportPrivacySettings InitNetworkAddressControl IntlStrEqWorkerA
            IntlStrEqWorkerW IsCharSpaceA IsCharSpaceW IsInternetESCEnabled IsLFNDriveA IsLFNDriveW
            IsNetDrive IsOS IsUserAnAdmin LoadUserProfileA LoadUserProfileW OpenRegStream
            PathAddBackslashW PathAddExtensionA PathAddExtensionW PathAppendA PathAppendW PathBuildRootA
            PathCanonicalizeW PathCchIsRoot PathCombineW PathCommonPrefixA PathCommonPrefixW
            PathCompactPathA PathCompactPathExA PathCompactPathExW PathCompactPathW PathFileExistsW
            PathFindExtensionA PathFindExtensionW PathFindFileNameA PathFindFileNameW
            PathFindNextComponentA PathFindNextComponentW PathFindOnPathA PathFindOnPathW
            PathFindSuffixArrayA PathFindSuffixArrayW PathGetArgsA PathGetArgsW PathGetCharTypeA
            PathGetCharTypeW PathGetShortPath PathIsContentTypeA PathIsContentTypeW
            PathIsDirectoryEmptyA PathIsDirectoryEmptyW PathIsDirectoryW PathIsExe PathIsFileSpecA
            PathIsFileSpecW PathIsLFNFileSpecA PathIsLFNFileSpecW PathIsNetworkPathA PathIsNetworkPathW
            PathIsPrefixA PathIsPrefixW PathIsRelativeW PathIsRootA PathIsRootW PathIsSameRootA
            PathIsSameRootW PathIsSlowA PathIsSlowW PathIsSystemFolderA PathIsSystemFolderW PathIsUNCA
            PathIsUNCServerA PathIsUNCServerShareA PathIsUNCServerShareW PathIsUNCServerW PathIsUNCW
            PathIsURLA PathIsURLW PathMakePrettyA PathMakePrettyW PathMakeSystemFolderA
            PathMakeSystemFolderW PathMakeUniqueName PathMatchSpecA PathMatchSpecExA PathMatchSpecExW
            PathMatchSpecW PathParseIconLocationA PathParseIconLocationW PathQuoteSpacesA
            PathQuoteSpacesW PathRelativePathToA PathRelativePathToW PathRemoveArgsA PathRemoveArgsW
            PathRemoveBackslashA PathRemoveBackslashW PathRemoveBlanksA PathRemoveBlanksW
            PathRemoveExtensionA PathRemoveExtensionW PathRemoveFileSpecA PathRemoveFileSpecW
            PathRenameExtensionA PathRenameExtensionW PathSearchAndQualifyA PathSearchAndQualifyW
            PathSetDlgItemPathA PathSetDlgItemPathW PathSkipRootA PathSkipRootW PathStripPathA
            PathStripPathW PathStripToRootA PathStripToRootW PathUnExpandEnvStringsA
            PathUnExpandEnvStringsW PathUndecorateA PathUndecorateW PathUnmakeSystemFolderA
            PathUnmakeSystemFolderW PathUnquoteSpacesA PathUnquoteSpacesW PathYetAnotherMakeUniqueName
            PickIconDlg ReadCabinetState RealDriveType RegisterAppConstrainedChangeNotification
            RemoveWindowSubclass SHAddToRecentDocs SHAlloc SHAnsiToAnsi SHAnsiToUnicode
            SHChangeNotification_Lock SHChangeNotification_Unlock SHChangeNotify
            SHChangeNotifyDeregister SHChangeNotifyRegister SHChangeNotifyRegisterThread
            SHCreateProcessAsUserW SHCreatePropSheetExtArray SHCreateShellPalette
            SHCreateThreadWithHandle SHFindFiles SHFlushSFCache SHFree SHFreeNameMappings SHFreeShared
            SHGetAttributesFromDataObject SHGetDiskFreeSpaceExA SHGetDiskFreeSpaceExW SHGetFileInfoA
            SHGetFileInfoW SHGetPathFromIDListEx SHGetSetSettings SHGetSettings SHGetSpecialFolderPathA
            SHGetSpecialFolderPathW SHInvokePrinterCommandA SHInvokePrinterCommandW SHIsLowMemoryMachine
            SHLoadNonloadedIconOverlayIdentifiers SHLockShared SHMultiFileProperties SHObjectProperties
            SHOpenRegStream2A SHOpenRegStream2W SHPathPrepareForWriteA SHRegDuplicateHKey
            SHRegGetBoolUSValueA SHRegGetIntW SHReleaseThreadRef SHRestricted SHSendMessageBroadcastA
            SHSendMessageBroadcastW SHSetInstanceExplorer SHSetThreadRef SHShellFolderView_Message
            SHSimpleIDListFromPath SHSkipJunction SHStartNetConnectionDialogW SHTestTokenMembership
            SHUnicodeToAnsi SHUnicodeToUnicode SHUpdateImageA SHUpdateImageW SetMenuContextHelpId
            SetWindowContextHelpId SetWindowSubclass ShellMessageBoxA ShellMessageBoxW
            Shell_GetImageLists Shell_MergeMenus Shell_NotifyIconA Shell_NotifyIconW SignalFileOpen
            StrCSpnA StrCSpnIA StrCSpnIW StrCSpnW StrCatBuffA StrCatBuffW StrCatChainW StrCatW StrChrA
            StrChrIA StrChrIW StrChrNIW StrChrNW StrChrW StrCmpNA StrCmpNCA StrCmpNCW StrCmpNICA
            StrCmpNICW StrCpyNW StrCpyW StrDupA StrDupW StrFormatByteSize64A StrFormatByteSizeA
            StrFormatByteSizeW StrFormatKBSizeA StrFormatKBSizeW StrFromTimeIntervalA
            StrFromTimeIntervalW StrIsIntlEqualA StrIsIntlEqualW StrNCatA StrNCatW StrPBrkA StrPBrkW
            StrRChrA StrRChrIA StrRChrIW StrRChrW StrRStrIA StrRStrIW StrSpnA StrSpnW StrStrA StrStrIA
            StrStrIW StrStrNIW StrStrNW StrStrW StrToInt64ExA StrToInt64ExW StrToIntW StrTrimA StrTrimW
            UnloadUserProfile UnregisterAppConstrainedChangeNotification UrlCompareA UrlGetLocationA
            UrlGetLocationW UrlIsA UrlIsNoHistoryA UrlIsNoHistoryW UrlIsOpaqueA UrlIsOpaqueW UrlIsW
            Win32DeleteFile WinHelpA WinHelpW WriteCabinetState
        """,
        "shell_shape_child": """
            AssocCreateForClasses AssocGetDetailsOfPropKey AssocGetPerceivedType AssocQueryKeyA
            AssocQueryKeyW CDefFolderMenu_Create2 CIDLData_CreateFromIDArray ColorRGBToHLS
            ExtractAssociatedIconExW ExtractAssociatedIconW ExtractIconExW FindExecutableA
            FindExecutableW GetCurrentProcessExplicitAppUserModelID GetScaleFactorForMonitor
            HMONITOR_UserUnmarshal HMONITOR_UserUnmarshal64 HlinkNavigate HlinkOnRenameDocument
            ILAppendID ILLoadFromStreamEx ILSaveToStream Windows.Win32.UI.Shell.IStream_Copy Windows.Win32.UI.Shell.IStream_Read Windows.Win32.UI.Shell.IStream_ReadPidl
            Windows.Win32.UI.Shell.IStream_ReadStr Windows.Win32.UI.Shell.IStream_Size Windows.Win32.UI.Shell.IStream_Write Windows.Win32.UI.Shell.IStream_WritePidl Windows.Win32.UI.Shell.IStream_WriteStr
            Windows.Win32.UI.Shell.IUnknown_GetSite Windows.Win32.UI.Shell.IUnknown_GetWindow Windows.Win32.UI.Shell.IUnknown_QueryService Windows.Win32.UI.Shell.IUnknown_Set
            InitPropVariantFromStrRet InitVariantFromStrRet PathBuildRootW PathCchAddBackslash
            PathCchAddBackslashEx PathCchFindExtension PathCchRemoveBackslash PathCchRemoveBackslashEx
            PathCleanupSpec PathCreateFromUrlAlloc PathIsUNCEx PathQualify PathResolve
            PropVariantToStrRet RegisterAppStateChangeNotification RegisterScaleChangeNotifications
            RestartDialog RestartDialogEx SHAddFromPropSheetExtArray SHAppBarMessage SHAssocEnumHandlers
            SHAssocEnumHandlersForProtocolByApplication SHBindToFolderIDListParent
            SHBindToFolderIDListParentEx SHBindToObject SHBindToParent SHBrowseForFolderA
            SHBrowseForFolderW SHCLSIDFromString SHCoCreateInstance SHCreateAssociationRegistration
            SHCreateDataObject SHCreateDefaultContextMenu SHCreateDefaultExtractIcon
            SHCreateDefaultPropertiesOp SHCreateFileExtractIconW SHCreateItemFromIDList
            SHCreateItemFromParsingName SHCreateItemFromRelativeName SHCreateItemInKnownFolder
            SHCreateItemWithParent SHCreateShellFolderView SHCreateShellFolderViewEx SHCreateShellItem
            SHCreateShellItemArray SHCreateShellItemArrayFromDataObject
            SHCreateShellItemArrayFromIDLists SHCreateShellItemArrayFromShellItem SHCreateStdEnumFmtEtc
            SHCreateThread SHDestroyPropSheetExtArray SHEmptyRecycleBinA SHEmptyRecycleBinW
            SHEvaluateSystemCommandTemplate SHFileOperationA SHFind_InitMenuPopup SHFormatDateTimeA
            SHFormatDateTimeW SHFormatDrive SHGetDesktopFolder SHGetIDListFromObject SHGetImageList
            SHGetInstanceExplorer SHGetItemFromDataObject SHGetItemFromObject SHGetKnownFolderItem
            SHGetKnownFolderPath SHGetMalloc SHGetNameFromIDList SHGetNewLinkInfoA SHGetNewLinkInfoW
            SHGetPathFromIDListA SHGetPathFromIDListW SHGetRealIDL SHGetTemporaryPropertyForItem
            SHGetThreadRef SHILCreateFromPath SHLimitInputEdit SHMapPIDLToSystemImageListIndex
            SHMessageBoxCheckA SHMessageBoxCheckW SHOpenPropSheetW SHOpenWithDialog SHParseDisplayName
            SHPathPrepareForWriteW SHRegGetBoolUSValueW SHRegGetUSValueW SHRegSetPathA SHRegSetPathW
            SHRegWriteUSValueA SHRegWriteUSValueW SHReplaceFromPropSheetExtArray SHSetKnownFolderPath
            SHSetTemporaryPropertyForItem SHShowManageLibraryUI SHStrDupA SHStrDupW SHStripMneumonicA
            SHStripMneumonicW SHUnlockShared SHValidateUNC ShellAboutA ShellAboutW ShellExecuteExA
            ShellExecuteExW Shell_GetCachedImageIndex Shell_GetCachedImageIndexW StgMakeUniqueName
            StrCmpCA StrCmpCW StrCmpICA StrCmpICW StrFormatByteSizeEx StrRetToBSTR StrRetToBufA
            StrRetToBufW StrRetToStrA StrRetToStrW StrToIntExA StrToIntExW
            UnregisterAppStateChangeNotification UrlFixupW VariantToStrRet
        """,
        "shell_validation_surface_exact": """
            AssocCreate AssocQueryStringA AssocQueryStringByKeyA AssocQueryStringByKeyW
            AssocQueryStringW ConnectToConnectionPoint CreateProfile GetAcceptLanguagesA
            GetAcceptLanguagesW GetDpiForShellUIComponent GetMenuPosFromID GetScaleFactorForDevice
            HashData HlinkClone HlinkCreateBrowseContext HlinkCreateExtensionServices
            HlinkCreateFromData HlinkCreateFromMoniker HlinkCreateFromString HlinkCreateShortcut
            HlinkCreateShortcutFromMoniker HlinkCreateShortcutFromString HlinkGetSpecialReference
            HlinkGetValueFromParams HlinkIsShortcut HlinkNavigateToStringReference HlinkOnNavigate
            HlinkParseDisplayName HlinkPreprocessMoniker HlinkQueryCreateFromData
            HlinkResolveMonikerForData HlinkResolveShortcut HlinkResolveShortcutToMoniker
            HlinkResolveShortcutToString HlinkResolveStringForData HlinkSetSpecialReference
            HlinkTranslateURL HlinkUpdateStackItem ILCreateFromPathA Windows.Win32.UI.Shell.IStream_Reset Windows.Win32.UI.Shell.IUnknown_SetSite
            OleSaveToStreamEx ParseURLA ParseURLW PathAllocCanonicalize PathAllocCombine
            PathCchAddExtension PathCchAppend PathCchAppendEx PathCchCanonicalize PathCchCanonicalizeEx
            PathCchCombine PathCchCombineEx PathCchRemoveExtension PathCchRemoveFileSpec
            PathCchRenameExtension PathCchSkipRoot PathCchStripPrefix PathCchStripToRoot
            PathCreateFromUrlA PathCreateFromUrlW PathGetDriveNumberW QISearch RegisterScaleChangeEvent
            RevokeScaleChangeNotifications SHAllocShared SHAutoComplete SHCloneSpecialIDList SHCopyKeyA
            SHCopyKeyW SHCreateDirectory SHCreateDirectoryExA SHCreateDirectoryExW SHCreateMemStream
            SHCreateQueryCancelAutoPlayMoniker SHCreateStreamOnFileA SHCreateStreamOnFileEx
            SHCreateStreamOnFileW SHCreateThreadRef SHDefExtractIconA SHDefExtractIconW
            SHDeleteEmptyKeyA SHDeleteEmptyKeyW SHDeleteKeyA SHDeleteKeyW SHDeleteValueA SHDeleteValueW
            SHDoDragDrop SHEnumKeyExA SHEnumKeyExW SHEnumValueA SHEnumValueW
            SHEnumerateUnreadMailAccountsW SHFileOperationW SHGetDataFromIDListA SHGetDataFromIDListW
            SHGetDriveMedia SHGetFolderLocation SHGetFolderPathA SHGetFolderPathAndSubDirA
            SHGetFolderPathAndSubDirW SHGetFolderPathW SHGetIconOverlayIndexA SHGetIconOverlayIndexW
            SHGetInverseCMAP SHGetKnownFolderIDList SHGetLocalizedName SHGetSetFolderCustomSettings
            SHGetSpecialFolderLocation SHGetStockIconInfo SHGetUnreadMailCountW SHGetValueA SHGetValueW
            SHGetViewStatePropertyBag SHHandleUpdateImage SHIsFileAvailableOffline SHLoadInProc
            SHLoadIndirectString SHOpenFolderAndSelectItems SHOpenRegStreamA SHOpenRegStreamW
            SHQueryInfoKeyA SHQueryInfoKeyW SHQueryRecycleBinA SHQueryRecycleBinW
            SHQueryUserNotificationState SHQueryValueExA SHQueryValueExW SHRegCloseUSKey
            SHRegCreateUSKeyA SHRegCreateUSKeyW SHRegDeleteEmptyUSKeyA SHRegDeleteEmptyUSKeyW
            SHRegDeleteUSValueA SHRegDeleteUSValueW SHRegEnumUSKeyA SHRegEnumUSKeyW SHRegEnumUSValueA
            SHRegEnumUSValueW SHRegGetPathA SHRegGetPathW SHRegGetUSValueA SHRegGetValueA
            SHRegGetValueFromHKCUHKLM SHRegGetValueW SHRegOpenUSKeyA SHRegOpenUSKeyW
            SHRegQueryInfoUSKeyA SHRegQueryInfoUSKeyW SHRegQueryUSValueA SHRegQueryUSValueW
            SHRegSetUSValueA SHRegSetUSValueW SHRemoveLocalizedName SHResolveLibrary
            SHSetDefaultProperties SHSetFolderPathA SHSetFolderPathW SHSetLocalizedName
            SHSetUnreadMailCountW SHSetValueA SHSetValueW SetCurrentProcessExplicitAppUserModelID
            ShellExecuteA ShellExecuteW Shell_GetCachedImageIndexA Shell_NotifyIconGetRect
            SoftwareUpdateMessageBox StrCmpIW StrCmpLogicalW StrCmpNIA StrCmpNIW StrCmpNW StrCmpW
            UnregisterScaleChangeEvent UrlApplySchemeA UrlApplySchemeW UrlCanonicalizeA UrlCanonicalizeW
            UrlCombineA UrlCombineW UrlCompareW UrlCreateFromPathA UrlCreateFromPathW UrlEscapeA
            UrlEscapeW UrlGetPartA UrlGetPartW UrlHashA UrlHashW UrlUnescapeA UrlUnescapeW WhichPlatform
            wnsprintfA wnsprintfW wvnsprintfA wvnsprintfW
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
    "tests/windows_restore_api.rs": {
        "restore_point_apis_reject_malformed_input_execute": """
            SRSetRestorePointW SRSetRestorePointA SRRemoveRestorePoint
        """,
        "restore_point_valid_struct_failure_path_execute": """
            SRSetRestorePointW
        """,
    },
    "tests/windows_mapi_api.rs": {
        "mapi_free_buffer_execute": """
            MAPIFreeBuffer
        """,
    },
    "tests/windows_p2p_api.rs": {
        "p2p_surface_unresolvable_census": """
            DrtClose DrtContinueSearch DrtCreateDerivedKey DrtCreateDerivedKeySecurityProvider
            DrtCreateDnsBootstrapResolver DrtCreateIpv6UdpTransport DrtCreateNullSecurityProvider
            DrtCreatePnrpBootstrapResolver DrtDeleteDerivedKeySecurityProvider
            DrtDeleteDnsBootstrapResolver DrtDeleteIpv6UdpTransport DrtDeleteNullSecurityProvider
            DrtDeletePnrpBootstrapResolver DrtEndSearch DrtGetEventData DrtGetEventDataSize
            DrtGetInstanceName DrtGetInstanceNameSize DrtGetSearchPath DrtGetSearchPathSize
            DrtGetSearchResult DrtGetSearchResultSize DrtOpen DrtRegisterKey DrtStartSearch
            DrtUnregisterKey DrtUpdateKey PeerCollabAddContact PeerCollabAsyncInviteContact
            PeerCollabAsyncInviteEndpoint PeerCollabCancelInvitation PeerCollabCloseHandle
            PeerCollabDeleteContact PeerCollabDeleteEndpointData PeerCollabDeleteObject
            PeerCollabEnumApplicationRegistrationInfo PeerCollabEnumApplications PeerCollabEnumContacts
            PeerCollabEnumEndpoints PeerCollabEnumObjects PeerCollabEnumPeopleNearMe
            PeerCollabExportContact PeerCollabGetAppLaunchInfo PeerCollabGetApplicationRegistrationInfo
            PeerCollabGetContact PeerCollabGetEndpointName PeerCollabGetEventData
            PeerCollabGetInvitationResponse PeerCollabGetPresenceInfo PeerCollabGetSigninOptions
            PeerCollabInviteContact PeerCollabInviteEndpoint PeerCollabParseContact
            PeerCollabQueryContactData PeerCollabRefreshEndpointData PeerCollabRegisterApplication
            PeerCollabRegisterEvent PeerCollabSetEndpointName PeerCollabSetObject
            PeerCollabSetPresenceInfo PeerCollabShutdown PeerCollabSignin PeerCollabSignout
            PeerCollabStartup PeerCollabSubscribeEndpointData PeerCollabUnregisterApplication
            PeerCollabUnregisterEvent PeerCollabUnsubscribeEndpointData PeerCollabUpdateContact
            PeerCreatePeerName PeerDistClientAddContentInformation PeerDistClientAddData
            PeerDistClientBlockRead PeerDistClientCancelAsyncOperation PeerDistClientCloseContent
            PeerDistClientCompleteContentInformation PeerDistClientFlushContent
            PeerDistClientGetInformationByHandle PeerDistClientOpenContent PeerDistClientStreamRead
            PeerDistGetOverlappedResult PeerDistGetStatus PeerDistGetStatusEx
            PeerDistRegisterForStatusChangeNotification PeerDistRegisterForStatusChangeNotificationEx
            PeerDistServerCancelAsyncOperation PeerDistServerCloseContentInformation
            PeerDistServerCloseStreamHandle PeerDistServerOpenContentInformation
            PeerDistServerOpenContentInformationEx PeerDistServerPublishAddToStream
            PeerDistServerPublishCompleteStream PeerDistServerPublishStream
            PeerDistServerRetrieveContentInformation PeerDistServerUnpublish PeerDistShutdown
            PeerDistStartup PeerDistUnregisterForStatusChangeNotification PeerEndEnumeration
            PeerEnumGroups PeerEnumIdentities PeerFreeData PeerGetItemCount PeerGetNextItem
            PeerGraphAddRecord PeerGraphClose PeerGraphCloseDirectConnection PeerGraphConnect
            PeerGraphCreate PeerGraphDelete PeerGraphDeleteRecord PeerGraphEndEnumeration
            PeerGraphEnumConnections PeerGraphEnumNodes PeerGraphEnumRecords PeerGraphExportDatabase
            PeerGraphFreeData PeerGraphGetEventData PeerGraphGetItemCount PeerGraphGetNextItem
            PeerGraphGetNodeInfo PeerGraphGetProperties PeerGraphGetRecord PeerGraphGetStatus
            PeerGraphImportDatabase PeerGraphListen PeerGraphOpen PeerGraphOpenDirectConnection
            PeerGraphPeerTimeToUniversalTime PeerGraphRegisterEvent PeerGraphSearchRecords
            PeerGraphSendData PeerGraphSetNodeAttributes PeerGraphSetPresence PeerGraphSetProperties
            PeerGraphShutdown PeerGraphStartup PeerGraphUniversalTimeToPeerTime PeerGraphUnregisterEvent
            PeerGraphUpdateRecord PeerGraphValidateDeferredRecords PeerGroupAddRecord PeerGroupClose
            PeerGroupCloseDirectConnection PeerGroupConnect PeerGroupConnectByAddress PeerGroupCreate
            PeerGroupCreateInvitation PeerGroupCreatePasswordInvitation PeerGroupDelete
            PeerGroupDeleteRecord PeerGroupEnumConnections PeerGroupEnumMembers PeerGroupEnumRecords
            PeerGroupExportConfig PeerGroupExportDatabase PeerGroupGetEventData PeerGroupGetProperties
            PeerGroupGetRecord PeerGroupGetStatus PeerGroupImportConfig PeerGroupImportDatabase
            PeerGroupIssueCredentials PeerGroupJoin PeerGroupOpen PeerGroupOpenDirectConnection
            PeerGroupParseInvitation PeerGroupPasswordJoin PeerGroupPeerTimeToUniversalTime
            PeerGroupRegisterEvent PeerGroupResumePasswordAuthentication PeerGroupSearchRecords
            PeerGroupSendData PeerGroupSetProperties PeerGroupShutdown PeerGroupStartup
            PeerGroupUniversalTimeToPeerTime PeerGroupUnregisterEvent PeerGroupUpdateRecord
            PeerHostNameToPeerName PeerIdentityCreate PeerIdentityDelete PeerIdentityExport
            PeerIdentityGetCryptKey PeerIdentityGetDefault PeerIdentityGetFriendlyName
            PeerIdentityGetXML PeerIdentityImport PeerIdentitySetFriendlyName PeerNameToPeerHostName
            PeerPnrpEndResolve PeerPnrpGetCloudInfo PeerPnrpGetEndpoint PeerPnrpRegister PeerPnrpResolve
            PeerPnrpShutdown PeerPnrpStartResolve PeerPnrpStartup PeerPnrpUnregister
            PeerPnrpUpdateRegistration
        """,
    },
    "tests/windows_password_management_api.rs": {
        "mschap_server_password_change_failure_paths_execute": """
            MSChapSrvChangePassword MSChapSrvChangePassword2
        """,
    },
    "tests/windows_ndf_api.rs": {
        "ndf_incident": """
            NdfCancelIncident NdfCloseIncident NdfCreateConnectivityIncident NdfCreateDNSIncident
            NdfCreateGroupingIncident NdfCreateIncident NdfCreateNetConnectionIncident
            NdfCreatePnrpIncident NdfCreateSharingIncident NdfCreateWebIncident NdfCreateWebIncidentEx
            NdfCreateWinSockIncident NdfDiagnoseIncident NdfExecuteDiagnosis NdfGetTraceFile
            NdfRepairIncident
        """,
    },
    "tests/windows_netbios_api.rs": {
        "netbios_reset_and_status_execute": """
            Netbios
        """,
    },
    "tests/windows_netmgmt_accounts_api.rs": {
        "display_information_enumeration_genuine": """
            NetApiBufferFree NetGetDisplayInformationIndex NetQueryDisplayInformation
        """,
        "mutation_surface_bogus_objects_only": """
            NetGroupAdd NetGroupAddUser NetGroupDel NetGroupDelUser NetGroupGetInfo NetGroupSetInfo
            NetGroupSetUsers NetLocalGroupAdd NetLocalGroupAddMember NetLocalGroupAddMembers
            NetLocalGroupDel NetLocalGroupDelMember NetLocalGroupDelMembers NetLocalGroupSetInfo
            NetLocalGroupSetMembers NetServerSetInfo NetUserAdd NetUserChangePassword NetUserDel
            NetUserModalsSet NetUserSetGroups NetUserSetInfo NetWkstaSetInfo NetWkstaUserSetInfo
        """,
        "user_modals_and_membership_genuine": """
            NetApiBufferFree NetGroupGetUsers NetLocalGroupGetMembers NetUserGetGroups
            NetUserGetLocalGroups NetUserModalsGet
        """,
    },
    "tests/windows_netmgmt_core_api.rs": {
        "apibuffer_allocator_roundtrip": """
            NetApiBufferAllocate NetApiBufferFree NetApiBufferReallocate NetApiBufferSize
        """,
        "server_info_and_sharesurface": """
            NetApiBufferFree NetServerEnum NetServerGetInfo
        """,
        "user_group_localgroup_genuine_enumeration": """
            NetApiBufferFree NetGroupEnum NetLocalGroupEnum NetLocalGroupGetInfo NetUserEnum
            NetUserGetInfo
        """,
        "wksta_info_genuine_machine_interrogation": """
            NetApiBufferFree NetWkstaGetInfo NetWkstaUserEnum
        """,
    },
    "tests/windows_netmgmt_misc_api.rs": {
        "dead_era_surfaces_honest_failures": """
            GetNetScheduleAccountInformation I_NetLogonControl2 NetAccessAdd NetAccessDel
            NetAccessEnum NetAccessGetInfo NetAccessGetUserPerms NetAccessSetInfo NetApiBufferFree
            NetMessageBufferSend NetMessageNameAdd NetMessageNameDel NetMessageNameEnum
            NetMessageNameGetInfo NetReplExportDirAdd NetReplExportDirDel NetReplExportDirEnum
            NetReplExportDirGetInfo NetReplExportDirLock NetReplExportDirSetInfo
            NetReplExportDirUnlock NetReplGetInfo NetReplImportDirAdd NetReplImportDirDel
            NetReplImportDirEnum NetReplImportDirGetInfo NetReplImportDirLock
            NetReplImportDirUnlock NetReplSetInfo NetScheduleJobAdd NetScheduleJobDel
            NetScheduleJobEnum NetScheduleJobGetInfo
        """,
        "provisioning_and_service_account_validation": """
            NetAddServiceAccount NetConfigSet NetCreateProvisioningPackage
            NetEnumerateServiceAccounts NetFreeAadJoinInformation NetGetAadJoinInformation
            NetIsServiceAccount NetIsServiceAccount2 NetProvisionComputerAccount
            NetQueryServiceAccount NetRemoveServiceAccount NetRequestOfflineDomainJoin
            NetRequestProvisioningPackageInstall NetUseAdd SetNetScheduleAccountInformation
        """,
        "remote_time_and_computer_names_genuine": """
            NetAddAlternateComputerName NetApiBufferFree NetEnumerateComputerNames
            NetRemoteComputerSupports NetRemoteTOD NetRemoveAlternateComputerName
            NetServerComputerNameAdd NetServerComputerNameDel NetSetPrimaryComputerName
            NetWkstaUserGetInfo
        """,
        "transport_and_disk_enumeration_genuine": """
            NetApiBufferFree NetServerDiskEnum NetServerTransportAdd NetServerTransportAddEx
            NetServerTransportDel NetServerTransportEnum NetWkstaTransportAdd NetWkstaTransportDel
            NetWkstaTransportEnum
        """,
    },
    "tests/windows_netmgmt_query_api.rs": {
        "config_errorlog_audit_surfaces": """
            NetAlertRaise NetAlertRaiseEx NetApiBufferFree NetAuditClear NetAuditRead NetAuditWrite
            NetConfigGet NetConfigGetAll NetErrorLogClear NetErrorLogRead NetErrorLogWrite
        """,
        "password_policy_validation_genuine": """
            NetApiBufferFree NetGetAnyDCName NetGetDCName NetGetJoinInformation NetGetJoinableOUs
            NetJoinDomain NetRenameMachineInDomain NetUnjoinDomain NetValidateName
            NetValidatePasswordPolicy NetValidatePasswordPolicyFree
        """,
        "use_and_service_enumeration_genuine": """
            NetApiBufferFree NetServiceControl NetServiceEnum NetServiceGetInfo NetServiceInstall
            NetUseDel NetUseEnum NetUseGetInfo
        """,
    },
    "tests/windows_netmgmt_router_api.rs": {
        "mpr_setup_protocol_machinery": """
            MprSetupProtocolEnum MprSetupProtocolFree
        """,
        "router_error_string_machinery": """
            RouterAssert RouterGetErrorStringA RouterGetErrorStringW
        """,
        "router_log_registration_lifecycle": """
            LogErrorA LogErrorW LogEventA LogEventW RouterLogDeregisterA RouterLogDeregisterW
            RouterLogEventA RouterLogEventDataA RouterLogEventDataW RouterLogEventExA
            RouterLogEventExW RouterLogEventStringA RouterLogEventStringW RouterLogEventValistExA
            RouterLogEventValistExW RouterLogEventW RouterLogRegisterA RouterLogRegisterW
        """,
        "trace_registration_and_console_machinery": """
            TraceDeregisterA TraceDeregisterExA TraceDeregisterExW TraceDeregisterW TraceDumpExA
            TraceDumpExW TraceGetConsoleA TraceGetConsoleW TracePrintfA TracePrintfExA
            TracePrintfExW TracePrintfW TracePutsExA TracePutsExW TraceRegisterExA TraceRegisterExW
            TraceVprintfExA TraceVprintfExW
        """,
    },
    "tests/windows_ie_api.rs": {
        "ie_mime_map_positive": """
            GetMaxMIMEIDBytes
        """,
        "ie_shape_child": """
            DitherTo8 IERegisterWritableRegistryKey IERegisterWritableRegistryValue
            IEUnregisterWritableRegistry
        """,
        "ie_validation_surface_exact": """
            ComputeInvCMAP CreateMIMEMap DecodeImage DecodeImageEx IECancelSaveFile
            IEGetProtectedModeCookie IEGetWriteableFolderPath IEIsProtectedModeProcess
            IEIsProtectedModeURL IERegCreateKeyEx IESaveFile IESetProtectedModeCookie
            IEShowOpenFileDialog IEShowSaveFileDialog IdentifyMIMEType RatingAccessDeniedDialog
            RatingAccessDeniedDialog2 RatingAccessDeniedDialog2W RatingAccessDeniedDialogW
            RatingAddToApprovedSites RatingCheckUserAccess RatingCheckUserAccessW
            RatingClickedOnPRFInternal RatingClickedOnRATInternal RatingEnable RatingEnableW
            RatingEnabledQuery RatingFreeDetails RatingInit RatingObtainCancel RatingObtainQuery
            RatingObtainQueryW RatingSetupUI RatingSetupUIW SniffStream
        """,
        "ie_zero_surface_positional": """
            IEAssociateThreadWithTab IECreateDirectory IECreateFile IEDeleteFile
            IEDisassociateThreadWithTab IEFindFirstFile IEGetFileAttributesEx
            IEInPrivateFilteringEnabled IEIsInPrivateBrowsing IELaunchURL IEMoveFileEx
            IERefreshElevationPolicy IERegSetValueEx IERemoveDirectory IETrackingProtectionEnabled
        """,
        "iegetwriteablelowhkcu_runtime_absent_machine_truth": """
            IEGetWriteableLowHKCU
        """,
    },
    "tests/windows_ifs_api.rs": {
        "ifs_shape_child": """
            FilterConnectCommunicationPort FilterCreate FilterFindFirst FilterFindNext FilterGetDosName
            FilterGetInformation FilterInstanceCreate FilterInstanceFindFirst FilterInstanceFindNext
            FilterInstanceGetInformation FilterSendMessage FilterVolumeFindFirst FilterVolumeFindNext
            FilterVolumeInstanceFindFirst FilterVolumeInstanceFindNext
        """,
        "ifs_validation_surface_exact": """
            FilterAttach FilterAttachAtAltitude FilterClose FilterDetach FilterFindClose
            FilterGetMessage FilterInstanceClose FilterInstanceFindClose FilterLoad FilterReplyMessage
            FilterUnload FilterVolumeFindClose FilterVolumeInstanceFindClose
        """,
    },
    "tests/windows_ime_api.rs": {
        "imcc_lifecycle_positive": """
            ImmCreateIMCC ImmDestroyIMCC ImmGetIMCCSize ImmLockIMCC ImmReSizeIMCC ImmUnlockIMCC
        """,
        "ime_census_positive": """
            ImmAssociateContext ImmAssociateContextEx ImmGetDefaultIMEWnd ImmGetDescriptionA
            ImmGetDescriptionW ImmGetHotKey ImmGetIMEFileNameA ImmGetIMEFileNameW ImmGetProperty
            ImmGetVirtualKey
        """,
        "ime_crash_child": """
            ImmEnumInputContext ImmInstallIMEA ImmSetCandidateWindow
        """,
        "ime_validation_surface_exact": """
            ImmConfigureIMEA ImmConfigureIMEW ImmCreateSoftKeyboard ImmDestroySoftKeyboard ImmDisableIME
            ImmDisableLegacyIME ImmDisableTextFrameService ImmEnumRegisterWordA ImmEnumRegisterWordW
            ImmEscapeA ImmEscapeW ImmGenerateMessage ImmGetContext ImmGetConversionListA
            ImmGetConversionListW ImmGetIMCCLockCount ImmGetIMCLockCount ImmGetImeMenuItemsA
            ImmGetImeMenuItemsW ImmGetRegisterWordStyleA ImmGetRegisterWordStyleW ImmInstallIMEW
            ImmIsIME ImmIsUIMessageA ImmIsUIMessageW ImmLockIMC ImmNotifyIME ImmRegisterWordA
            ImmRegisterWordW ImmReleaseContext ImmRequestMessageA ImmRequestMessageW
            ImmSetCompositionFontA ImmSetCompositionFontW ImmSetCompositionStringA
            ImmSetCompositionStringW ImmSetCompositionWindow ImmSetConversionStatus ImmSetHotKey
            ImmSetOpenStatus ImmSetStatusWindowPos ImmShowSoftKeyboard ImmSimulateHotKey ImmUnlockIMC
            ImmUnregisterWordA ImmUnregisterWordW
        """,
        "input_context_lifecycle_positive": """
            ImmCreateContext ImmDestroyContext ImmGetCandidateListA ImmGetCandidateListCountA
            ImmGetCandidateListCountW ImmGetCandidateListW ImmGetCandidateWindow ImmGetCompositionFontA
            ImmGetCompositionFontW ImmGetCompositionStringA ImmGetCompositionStringW
            ImmGetCompositionWindow ImmGetConversionStatus ImmGetGuideLineA ImmGetGuideLineW
            ImmGetOpenStatus ImmGetStatusWindowPos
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
    "tests/windows_qos_api.rs": {
        "qos_validation_surface_exact": """
            QOSAddSocketToFlow QOSCancel QOSEnumerateFlows QOSNotifyFlow QOSQueryFlow
            QOSRemoveSocketFromFlow QOSSetFlow QOSStopTrackingClient TcAddFilter TcAddFlow
            TcCloseInterface TcDeleteFilter TcDeleteFlow TcDeregisterClient TcEnumerateFlows
            TcEnumerateInterfaces TcGetFlowNameA TcGetFlowNameW TcModifyFlow TcOpenInterfaceA
            TcOpenInterfaceW TcQueryFlowA TcQueryFlowW TcQueryInterface TcRegisterClient TcSetFlowA
            TcSetFlowW TcSetInterface
        """,
        "qwave_handle_lifecycle_positive": """
            QOSCloseHandle QOSCreateHandle QOSStartTrackingClient
        """,
    },
    "tests/windows_projfs_api.rs": {
        "pfs_hostabsent_census": """
            PrjAllocateAlignedBuffer PrjClearNegativePathCache PrjCompleteCommand PrjDeleteFile
            PrjDoesNameContainWildCards PrjFileNameCompare PrjFileNameMatch PrjFillDirEntryBuffer
            PrjFillDirEntryBuffer2 PrjFreeAlignedBuffer PrjGetOnDiskFileState
            PrjGetVirtualizationInstanceInfo PrjMarkDirectoryAsPlaceholder PrjStartVirtualizing
            PrjStopVirtualizing PrjUpdateFileIfNeeded PrjWriteFileData PrjWritePlaceholderInfo
            PrjWritePlaceholderInfo2
        """,
    },
    "tests/windows_propsys_api.rs": {
        "memory_property_store_round_trip_positive": """
            PSCreateMemoryPropertyStore PSPropertyBag_Delete PSPropertyBag_ReadBOOL
            PSPropertyBag_ReadDWORD PSPropertyBag_ReadGUID PSPropertyBag_ReadInt PSPropertyBag_ReadType
            PSPropertyBag_WriteBOOL PSPropertyBag_WriteDWORD PSPropertyBag_WriteGUID
            PSPropertyBag_WriteInt
        """,
        "pif_manager_validation_exact": """
            PifMgr_CloseProperties PifMgr_GetProperties PifMgr_OpenProperties PifMgr_SetProperties
        """,
        "property_key_round_trip_positive": """
            PSGetNameFromPropertyKey PSGetPropertyKeyFromName PSPropertyKeyFromString
            PSStringFromPropertyKey
        """,
        "propsys_crash_child": """
            PSCoerceToCanonicalValue PSCreateDelayedMultiplexPropertyStore
            PSCreateMultiplexPropertyStore PSCreatePropertyChangeArray PSCreateSimplePropertyChange
            PSFormatForDisplayAlloc PSFormatPropertyValue PSGetImageReferenceForValue
            PSGetPropertyDescriptionListFromString PSGetPropertySystem PSGetPropertyValue
            PSPropertyBag_ReadPropertyKey PSPropertyBag_ReadStrAlloc PSSetPropertyValue
            SHGetPropertyStoreFromIDList SHGetPropertyStoreFromParsingName SHPropStgCreate
            SHPropStgReadMultiple SHPropStgWriteMultiple
        """,
        "propsys_validation_surface_exact": """
            PSCreateAdapterFromPropertyStore PSCreatePropertyStoreFromObject
            PSCreatePropertyStoreFromPropertySetStorage PSFormatForDisplay PSGetItemPropertyHandler
            PSGetItemPropertyHandlerWithCreateObject PSGetNamedPropertyFromPropertyStorage
            PSGetPropertyFromPropertyStorage PSLookupPropertyHandlerCLSID PSPropertyBag_ReadBSTR
            PSPropertyBag_ReadLONG PSPropertyBag_ReadPOINTL PSPropertyBag_ReadPOINTS
            PSPropertyBag_ReadRECTL PSPropertyBag_ReadSHORT PSPropertyBag_ReadStr
            PSPropertyBag_ReadStream PSPropertyBag_ReadULONGLONG PSPropertyBag_ReadUnknown
            PSPropertyBag_WriteBSTR PSPropertyBag_WriteLONG PSPropertyBag_WritePOINTL
            PSPropertyBag_WritePOINTS PSPropertyBag_WritePropertyKey PSPropertyBag_WriteRECTL
            PSPropertyBag_WriteSHORT PSPropertyBag_WriteStr PSPropertyBag_WriteStream
            PSPropertyBag_WriteULONGLONG PSPropertyBag_WriteUnknown PSRegisterPropertySchema
            PSUnregisterPropertySchema SHAddDefaultPropertiesByExt SHGetPropertyStoreForWindow
        """,
        "schema_census_positive": """
            PSEnumeratePropertyDescriptions PSGetPropertyDescription PSGetPropertyDescriptionByName
            PSRefreshPropertySchema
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
    "tests/windows_fax_api.rs": {
        "fax_hosts": """
            StiCreateInstanceW
        """,
        "fax_surface_unresolvable_consistent": """
            CanSendToFaxRecipient FaxAbort FaxAccessCheck FaxClose FaxCompleteJobParamsA
            FaxCompleteJobParamsW FaxConnectFaxServerA FaxConnectFaxServerW FaxEnableRoutingMethodA
            FaxEnableRoutingMethodW FaxEnumGlobalRoutingInfoA FaxEnumGlobalRoutingInfoW FaxEnumJobsA
            FaxEnumJobsW FaxEnumPortsA FaxEnumPortsW FaxEnumRoutingMethodsA FaxEnumRoutingMethodsW
            FaxFreeBuffer FaxGetConfigurationA FaxGetConfigurationW FaxGetDeviceStatusA
            FaxGetDeviceStatusW FaxGetJobA FaxGetJobW FaxGetLoggingCategoriesA FaxGetLoggingCategoriesW
            FaxGetPageData FaxGetPortA FaxGetPortW FaxGetRoutingInfoA FaxGetRoutingInfoW
            FaxInitializeEventQueue FaxOpenPort FaxPrintCoverPageA FaxPrintCoverPageW
            FaxRegisterRoutingExtensionW FaxRegisterServiceProviderW FaxSendDocumentA
            FaxSendDocumentForBroadcastA FaxSendDocumentForBroadcastW FaxSendDocumentW
            FaxSetConfigurationA FaxSetConfigurationW FaxSetGlobalRoutingInfoA FaxSetGlobalRoutingInfoW
            FaxSetJobA FaxSetJobW FaxSetLoggingCategoriesA FaxSetLoggingCategoriesW FaxSetPortA
            FaxSetPortW FaxSetRoutingInfoA FaxSetRoutingInfoW FaxStartPrintJobA FaxStartPrintJobW
            FaxUnregisterServiceProviderW SendToFaxRecipient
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
    "tests/windows_snmp_api.rs": {
        "snmp_memory_machinery_positive": """
            SnmpUtilMemAlloc SnmpUtilMemFree SnmpUtilOidToA
        """,
        "snmp_shape_child": """
            SnmpUtilAsnAnyCpy SnmpUtilAsnAnyFree SnmpUtilOctetsCmp SnmpUtilOidCmp SnmpUtilVarBindListCpy
            SnmpUtilVarBindListFree
        """,
        "snmp_validation_surface_positional": """
            SnmpCancelMsg SnmpCleanup SnmpCleanupEx SnmpClose SnmpContextToStr SnmpCountVbl
            SnmpCreatePdu SnmpCreateSession SnmpCreateVbl SnmpDecodeMsg SnmpDeleteVb SnmpDuplicatePdu
            SnmpDuplicateVbl SnmpEncodeMsg SnmpEntityToStr SnmpFreeContext SnmpFreeDescriptor
            SnmpFreeEntity SnmpFreePdu SnmpFreeVbl SnmpGetLastError SnmpGetPduData SnmpGetRetransmitMode
            SnmpGetRetry SnmpGetTimeout SnmpGetTranslateMode SnmpGetVb SnmpGetVendorInfo SnmpListen
            SnmpListenEx SnmpMgrClose SnmpMgrCtl SnmpMgrGetTrap SnmpMgrGetTrapEx SnmpMgrOidToStr
            SnmpMgrOpen SnmpMgrRequest SnmpMgrStrToOid SnmpMgrTrapListen SnmpOidCompare SnmpOidCopy
            SnmpOidToStr SnmpOpen SnmpRecvMsg SnmpRegister SnmpSendMsg SnmpSetPduData SnmpSetPort
            SnmpSetRetransmitMode SnmpSetRetry SnmpSetTimeout SnmpSetTranslateMode SnmpSetVb SnmpStartup
            SnmpStartupEx SnmpStrToContext SnmpStrToEntity SnmpStrToOid SnmpSvcGetUptime
            SnmpSvcSetLogLevel SnmpSvcSetLogType SnmpUtilDbgPrint SnmpUtilIdsToA SnmpUtilMemReAlloc
            SnmpUtilOctetsCpy SnmpUtilOctetsFree SnmpUtilOctetsNCmp SnmpUtilOidAppend SnmpUtilOidCpy
            SnmpUtilOidFree SnmpUtilOidNCmp SnmpUtilPrintAsnAny SnmpUtilPrintOid SnmpUtilVarBindCpy
            SnmpUtilVarBindFree
        """,
    },
    "tests/windows_stations_desktops_api.rs": {
        "window_station_and_desktop_enumeration_execute": """
            EnumWindowStationsW EnumWindowStationsA GetProcessWindowStation EnumDesktopsW EnumDesktopsA
            GetThreadDesktop OpenWindowStationW CloseWindowStation OpenWindowStationA OpenDesktopW
            CloseDesktop OpenDesktopA OpenInputDesktop
        """,
        "created_desktop_information_and_thread_assignment_execute": """
            CreateDesktopW GetUserObjectInformationW CreateDesktopA GetUserObjectInformationA
            CreateDesktopExW CreateDesktopExA EnumDesktopWindows SetThreadDesktop SwitchDesktop
            SetProcessWindowStation SetUserObjectInformationW SetUserObjectInformationA CloseDesktop
        """,
        "created_window_station_and_broadcast_execute": """
            CreateWindowStationW CreateWindowStationA CloseWindowStation
            BroadcastSystemMessageW BroadcastSystemMessageA BroadcastSystemMessageExW BroadcastSystemMessageExA
        """,
    },
    "tests/windows_grouppolicy_api.rs": {
        "gp_crash_child": """
            BrowseForGPO GetAppliedGPOListW GetLocalManagedApplicationData GetLocalManagedApplications
        """,
        "gp_validation_surface_exact": """
            CommandLineFromMsiDescriptor CreateGPOLink DeleteAllGPOLinks DeleteGPOLink
            EnterCriticalPolicySection ExportRSoPData FreeGPOListA FreeGPOListW GenerateGPNotification
            GetAppliedGPOListA GetGPOListA GetGPOListW GetManagedApplicationCategories
            GetManagedApplications ImportRSoPData InstallApplication LeaveCriticalPolicySection
            ProcessGroupPolicyCompleted ProcessGroupPolicyCompletedEx RefreshPolicy RefreshPolicyEx
            RegisterGPNotification RsopAccessCheckByType RsopFileAccessCheck
            RsopResetPolicySettingStatus RsopSetPolicySettingStatus UninstallApplication
            UnregisterGPNotification
        """,
    },
    "tests/windows_httpserver_api.rs": {
        "hs_initialize_terminate_positive": """
            HttpInitialize HttpTerminate
        """,
        "hs_shape_child": """
            HttpSendHttpResponse
        """,
        "hs_validation_surface_exact": """
            HttpAddFragmentToCache HttpAddUrl HttpAddUrlToUrlGroup HttpCancelHttpRequest
            HttpCloseRequestQueue HttpCloseServerSession HttpCloseUrlGroup HttpCreateHttpHandle
            HttpCreateRequestQueue HttpCreateServerSession HttpCreateUrlGroup HttpDeclarePush
            HttpDelegateRequestEx HttpDeleteServiceConfiguration HttpFindUrlGroupId
            HttpFlushResponseCache HttpGetExtension HttpPrepareUrl HttpQueryRequestQueueProperty
            HttpQueryServerSessionProperty HttpQueryServiceConfiguration HttpQueryUrlGroupProperty
            HttpReadFragmentFromCache HttpReceiveClientCertificate HttpReceiveHttpRequest
            HttpReceiveRequestEntityBody HttpRemoveUrl HttpRemoveUrlFromUrlGroup
            HttpSendResponseEntityBody HttpSetRequestProperty HttpSetRequestQueueProperty
            HttpSetServerSessionProperty HttpSetServiceConfiguration HttpSetUrlGroupProperty
            HttpShutdownRequestQueue HttpUpdateServiceConfiguration HttpWaitForDemandStart
            HttpWaitForDisconnect HttpWaitForDisconnectEx
        """,
        "hs_validation_surface_positional": """
            HttpIsFeatureSupported
        """,
    },
    "tests/windows_hv_api.rs": {
        "hv_hostabsent_census_coverage": """
            ApplyGuestMemoryFix ApplyPendingSavedStateFileReplayLog CallStackUnwind
            FindSavedStateSymbolFieldInType ForceActiveVirtualTrustLevel ForceArchitecture
            ForceNestedHostMode ForcePagingMode GetActiveVirtualTrustLevel GetArchitecture
            GetEnabledVirtualTrustLevels GetGuestEnabledVirtualTrustLevels GetGuestOsInfo
            GetGuestPhysicalMemoryChunks GetGuestRawSavedMemorySize GetMemoryBlockCacheLimit
            GetNestedVirtualizationMode GetPagingMode GetRegisterValue GetSavedStateSymbolFieldInfo
            GetSavedStateSymbolProviderHandle GetSavedStateSymbolTypeSize GetVpCount
            GuestPhysicalAddressToRawSavedMemoryOffset GuestVirtualAddressToPhysicalAddress
            InKernelSpace IsActiveVirtualTrustLevelEnabled IsNestedVirtualizationEnabled
            LoadSavedStateFile LoadSavedStateFiles LoadSavedStateModuleSymbols
            LoadSavedStateModuleSymbolsEx LoadSavedStateSymbolProvider LocateSavedStateFiles
            ReadGuestPhysicalAddress ReadGuestRawSavedMemory ReadSavedStateGlobalVariable
            ReleaseSavedStateFiles ReleaseSavedStateSymbolProvider
            ResolveSavedStateGlobalVariableAddress ScanMemoryForDosImages SetMemoryBlockCacheLimit
            SetSavedStateSymbolProviderDebugInfoCallback
        """,
        "hv_shape_child": """
            WHvEmulatorCreateEmulator
        """,
        "hv_validation_surface_exact": """
            HdvCreateDeviceInstance HdvCreateGuestMemoryAperture HdvCreateSectionBackedMmioRange
            HdvDeliverGuestInterrupt HdvDestroyGuestMemoryAperture HdvDestroySectionBackedMmioRange
            HdvInitializeDeviceHost HdvInitializeDeviceHostEx HdvReadGuestMemory HdvRegisterDoorbell
            HdvTeardownDeviceHost HdvUnregisterDoorbell HdvWriteGuestMemory WHvAcceptPartitionMigration
            WHvAdviseGpaRange WHvAllocateVpciResource WHvCancelPartitionMigration
            WHvCancelRunVirtualProcessor WHvCompletePartitionMigration WHvCreateNotificationPort
            WHvCreateTrigger WHvCreateVirtualProcessor WHvCreateVirtualProcessor2 WHvCreateVpciDevice
            WHvDeleteNotificationPort WHvDeleteTrigger WHvDeleteVirtualProcessor WHvDeleteVpciDevice
            WHvEmulatorDestroyEmulator WHvEmulatorTryIoEmulation WHvEmulatorTryMmioEmulation
            WHvGetInterruptTargetVpSet WHvGetPartitionCounters WHvGetPartitionProperty
            WHvGetVirtualProcessorCounters WHvGetVirtualProcessorCpuidOutput
            WHvGetVirtualProcessorInterruptControllerState
            WHvGetVirtualProcessorInterruptControllerState2 WHvGetVirtualProcessorRegisters
            WHvGetVirtualProcessorState WHvGetVirtualProcessorXsaveState WHvGetVpciDeviceInterruptTarget
            WHvGetVpciDeviceNotification WHvGetVpciDeviceProperty WHvMapGpaRange WHvMapGpaRange2
            WHvMapVpciDeviceInterrupt WHvMapVpciDeviceMmioRanges WHvPostVirtualProcessorSynicMessage
            WHvQueryGpaRangeDirtyBitmap WHvReadGpaRange WHvReadVpciDeviceRegister
            WHvRegisterPartitionDoorbellEvent WHvRequestInterrupt WHvRequestVpciDeviceInterrupt
            WHvResetPartition WHvResumePartitionTime WHvRetargetVpciDeviceInterrupt
            WHvRunVirtualProcessor WHvSetNotificationPortProperty WHvSetPartitionProperty
            WHvSetVirtualProcessorInterruptControllerState
            WHvSetVirtualProcessorInterruptControllerState2 WHvSetVirtualProcessorRegisters
            WHvSetVirtualProcessorState WHvSetVirtualProcessorXsaveState WHvSetVpciDevicePowerState
            WHvSetupPartition WHvSignalVirtualProcessorSynicEvent WHvStartPartitionMigration
            WHvSuspendPartitionTime WHvTranslateGva WHvUnmapGpaRange WHvUnmapVpciDeviceInterrupt
            WHvUnmapVpciDeviceMmioRanges WHvUnregisterPartitionDoorbellEvent WHvUpdateTriggerParameters
            WHvWriteGpaRange WHvWriteVpciDeviceRegister
        """,
        "hypervisor_partition_lifecycle_positive": """
            WHvCreatePartition WHvDeletePartition WHvGetCapability
        """,
    },
    "tests/windows_icx_api.rs": {
        "icx_validation_surface_exact": """
            AddPointerInteractionContext BufferPointerPacketsInteractionContext
            GetCrossSlideParameterInteractionContext GetHoldParameterInteractionContext
            GetInertiaParameterInteractionContext GetInteractionConfigurationInteractionContext
            GetMouseWheelParameterInteractionContext GetPropertyInteractionContext
            GetStateInteractionContext GetTapParameterInteractionContext
            GetTranslationParameterInteractionContext ProcessBufferedPacketsInteractionContext
            ProcessInertiaInteractionContext ProcessPointerFramesInteractionContext
            RegisterOutputCallbackInteractionContext RegisterOutputCallbackInteractionContext2
            RemovePointerInteractionContext ResetInteractionContext
            SetCrossSlideParametersInteractionContext SetHoldParameterInteractionContext
            SetInertiaParameterInteractionContext SetInteractionConfigurationInteractionContext
            SetMouseWheelParameterInteractionContext SetPivotInteractionContext
            SetPropertyInteractionContext SetTapParameterInteractionContext
            SetTranslationParameterInteractionContext StopInteractionContext
        """,
        "interaction_context_lifecycle_positive": """
            CreateInteractionContext DestroyInteractionContext
        """,
    },
    "tests/windows_hcn_api.rs": {
        "hcn_validation_surface_exact": """
            HcnCloseEndpoint HcnCloseGuestNetworkService HcnCloseLoadBalancer HcnCloseNamespace
            HcnCloseNetwork HcnCreateEndpoint HcnCreateGuestNetworkService HcnCreateLoadBalancer
            HcnCreateNamespace HcnCreateNetwork HcnDeleteEndpoint HcnDeleteGuestNetworkService
            HcnDeleteLoadBalancer HcnDeleteNamespace HcnDeleteNetwork HcnEnumerateEndpoints
            HcnEnumerateGuestNetworkPortReservations HcnEnumerateLoadBalancers HcnEnumerateNamespaces
            HcnEnumerateNetworks HcnModifyEndpoint HcnModifyGuestNetworkService HcnModifyLoadBalancer
            HcnModifyNamespace HcnModifyNetwork HcnOpenEndpoint HcnOpenLoadBalancer HcnOpenNamespace
            HcnOpenNetwork HcnQueryEndpointAddresses HcnQueryEndpointProperties HcnQueryEndpointStats
            HcnQueryLoadBalancerProperties HcnQueryNamespaceProperties HcnQueryNetworkProperties
            HcnRegisterGuestNetworkServiceCallback HcnRegisterServiceCallback
            HcnReleaseGuestNetworkServicePortReservationHandle HcnReserveGuestNetworkServicePort
            HcnReserveGuestNetworkServicePortRange HcnUnregisterGuestNetworkServiceCallback
            HcnUnregisterServiceCallback
        """,
        "hcn_validation_surface_positional": """
            HcnFreeGuestNetworkPortReservations
        """,
    },
    "tests/windows_hcs_api.rs": {
        "hcs_shape_child": """
            HcsAddResourceToOperation HcsAttachLayerStorageFilter HcsCancelOperation HcsCloseOperation
            HcsCrashComputeSystem HcsCreateComputeSystemInNamespace HcsDetachLayerStorageFilter
            HcsEnumerateComputeSystems HcsExportLegacyWritableLayer HcsGetComputeSystemFromOperation
            HcsGetComputeSystemProperties HcsGetOperationContext HcsGetOperationId HcsGetOperationResult
            HcsGetOperationResultAndProcessInfo HcsGetOperationType HcsGetProcessFromOperation
            HcsGetServiceProperties HcsInitializeLegacyWritableLayer HcsInitializeWritableLayer
            HcsModifyComputeSystem HcsOpenProcess HcsPauseComputeSystem HcsResumeComputeSystem
            HcsSaveComputeSystem HcsSetComputeSystemCallback HcsSetOperationCallback
            HcsSetOperationContext HcsSetProcessCallback HcsSetupBaseOSLayer HcsShutDownComputeSystem
            HcsStartComputeSystem HcsTerminateComputeSystem HcsWaitForComputeSystemExit
            HcsWaitForOperationResult HcsWaitForOperationResultAndProcessInfo HcsWaitForProcessExit
        """,
        "hcs_validation_surface_exact": """
            HcsCloseComputeSystem HcsCloseProcess HcsCreateComputeSystem HcsCreateEmptyGuestStateFile
            HcsCreateEmptyRuntimeStateFile HcsCreateProcess HcsEnumerateComputeSystemsInNamespace
            HcsExportLayer HcsFormatWritableLayerVhd HcsGetLayerVhdMountPath HcsGetProcessInfo
            HcsGetProcessProperties HcsGetProcessorCompatibilityFromSavedState HcsGrantVmAccess
            HcsGrantVmGroupAccess HcsImportLayer HcsModifyProcess HcsModifyServiceSettings
            HcsOpenComputeSystem HcsOpenComputeSystemInNamespace HcsRevokeVmAccess
            HcsRevokeVmGroupAccess HcsSetupBaseOSVolume HcsSignalProcess HcsSubmitWerReport
            HcsTerminateProcess
        """,
        "hcs_validation_surface_positional": """
            HcsCreateOperation HcsCreateOperationWithNotifications HcsDestroyLayer
        """,
    },
    "tests/windows_hid_api.rs": {
        "hid_shape_child": """
            DirectInput8Create HidD_FreePreparsedData HidD_GetHidGuid HidD_SetConfiguration
            HidP_MaxDataListLength HidP_MaxUsageListLength
        """,
        "hid_validation_surface_exact": """
            HidP_GetButtonArray HidP_GetButtonCaps HidP_GetCaps HidP_GetData HidP_GetExtendedAttributes
            HidP_GetLinkCollectionNodes HidP_GetScaledUsageValue HidP_GetSpecificButtonCaps
            HidP_GetSpecificValueCaps HidP_GetUsageValue HidP_GetUsageValueArray HidP_GetUsages
            HidP_GetUsagesEx HidP_GetValueCaps HidP_InitializeReportForID HidP_SetButtonArray
            HidP_SetData HidP_SetScaledUsageValue HidP_SetUsageValue HidP_SetUsageValueArray
            HidP_SetUsages HidP_UnsetUsages
        """,
        "hid_validation_surface_positional": """
            HidD_FlushQueue HidD_GetAttributes HidD_GetConfiguration HidD_GetFeature
            HidD_GetIndexedString HidD_GetInputReport HidD_GetManufacturerString
            HidD_GetMsGenreDescriptor HidD_GetNumInputBuffers HidD_GetPhysicalDescriptor
            HidD_GetPreparsedData HidD_GetProductString HidD_GetSerialNumberString HidD_SetFeature
            HidD_SetNumInputBuffers HidD_SetOutputReport HidP_TranslateUsagesToI8042ScanCodes
            HidP_UsageListDifference joyConfigChanged
        """,
    },
    "tests/windows_hidpi_api.rs": {
        "dpi_awareness_context_queries_and_thread_override_execute": """
            IsValidDpiAwarenessContext GetDpiAwarenessContextForProcess GetThreadDpiAwarenessContext
            AreDpiAwarenessContextsEqual GetAwarenessFromDpiAwarenessContext GetDpiFromDpiAwarenessContext
            GetThreadDpiHostingBehavior SetThreadDpiHostingBehavior SetThreadDpiAwarenessContext
        """,
        "window_monitor_and_system_dpi_queries_execute": """
            GetDpiForSystem GetDpiForWindow GetSystemDpiForProcess GetWindowDpiAwarenessContext
            GetWindowDpiHostingBehavior GetDpiForMonitor GetSystemMetricsForDpi AdjustWindowRectExForDpi
            SystemParametersInfoForDpi LogicalToPhysicalPointForPerMonitorDPI PhysicalToLogicalPointForPerMonitorDPI
            OpenThemeDataForDpi EnableNonClientDpiScaling GetDialogControlDpiChangeBehavior GetDialogDpiChangeBehavior
            SetDialogControlDpiChangeBehavior SetDialogDpiChangeBehavior GetProcessDpiAwareness
            SetProcessDpiAwareness SetProcessDpiAwarenessContext
        """,
    },
    "tests/windows_dhcp_client_api.rs": {
        "capi_lifecycle_genuine": """
            DhcpCApiCleanup DhcpCApiInitialize
        """,
        "hlpr_policy_machinery_genuine_local": """
            DhcpHlprAddV4PolicyCondition DhcpHlprAddV4PolicyRange DhcpHlprCreateV4Policy
            DhcpHlprCreateV4PolicyEx DhcpHlprFreeV4Policy DhcpHlprFreeV4PolicyArray
            DhcpHlprFreeV4PolicyEx
        """,
        "param_change_registration_lifecycle": """
            DhcpDeRegisterParamChange DhcpRegisterParamChange DhcpUndoRequestParams
        """,
        "real_adapter_interrogation": """
            DhcpCApiCleanup DhcpCApiInitialize DhcpGetOriginalSubnetMask DhcpRequestParams
        """,
    },
    "tests/windows_dhcp_final_api.rs": {
        "failover_surfaces_honest_failures": """
            DhcpRpcFreeMemory DhcpV4FailoverAddScopeToRelationship DhcpV4FailoverCreateRelationship
            DhcpV4FailoverDeleteRelationship DhcpV4FailoverDeleteScopeFromRelationship
            DhcpV4FailoverEnumRelationship DhcpV4FailoverGetAddressStatus
            DhcpV4FailoverGetClientInfo DhcpV4FailoverGetRelationship
            DhcpV4FailoverGetScopeRelationship DhcpV4FailoverGetScopeStatistics
            DhcpV4FailoverGetSystemTime DhcpV4FailoverSetRelationship
            DhcpV4FailoverTriggerAddrAllocation
        """,
        "hlpr_validation_machinery_genuine": """
            DhcpHlprAddV4PolicyExpr DhcpHlprCreateV4Policy DhcpHlprFindV4DhcpProperty
            DhcpHlprFreeV4DhcpProperty DhcpHlprFreeV4DhcpPropertyArray DhcpHlprFreeV4Policy
            DhcpHlprFreeV4PolicyExArray DhcpHlprIsV4PolicySingleUC DhcpHlprIsV4PolicyValid
            DhcpHlprIsV4PolicyWellFormed DhcpHlprModifyV4PolicyExpr DhcpHlprResetV4PolicyExpr
        """,
        "policy_filter_and_enum_management": """
            DhcpAddFilterV4 DhcpCreateOptionV6 DhcpDeleteFilterV4 DhcpEnumFilterV4
            DhcpEnumSubnetClients DhcpEnumSubnetClientsFilterStatusInfo DhcpEnumSubnetClientsV4
            DhcpEnumSubnetClientsV5 DhcpEnumSubnetClientsV6 DhcpEnumSubnetClientsVQ
            DhcpEnumSubnetElementsV4 DhcpEnumSubnetsV6 DhcpGetFilterV4 DhcpGetOptionInfoV6
            DhcpGetSubnetDelayOffer DhcpGetSubnetInfoV6 DhcpGetSubnetInfoVQ DhcpModifyClass
            DhcpModifyClassV6 DhcpRemoveOptionV6 DhcpRemoveSubnetElementV4 DhcpRpcFreeMemory
            DhcpSetFilterV4 DhcpSetOptionInfo DhcpSetOptionInfoV5 DhcpSetOptionInfoV6
            DhcpSetOptionValues DhcpSetOptionValuesV5 DhcpSetSubnetDelayOffer DhcpSetSubnetInfoV6
            DhcpSetSubnetInfoVQ DhcpSetSuperScopeV4 DhcpV4AddPolicyRange DhcpV4CreatePolicy
            DhcpV4CreatePolicyEx DhcpV4DeletePolicy DhcpV4EnumPolicies DhcpV4EnumPoliciesEx
            DhcpV4EnumSubnetClients DhcpV4EnumSubnetClientsEx DhcpV4EnumSubnetReservations
            DhcpV4GetAllOptionValues DhcpV4GetOptionValue DhcpV4GetPolicy DhcpV4GetPolicyEx
            DhcpV4QueryPolicyEnforcement DhcpV4RemoveOptionValue DhcpV4RemovePolicyRange
            DhcpV4SetOptionValue DhcpV4SetOptionValues DhcpV4SetPolicy DhcpV4SetPolicyEnforcement
            DhcpV4SetPolicyEx DhcpV6GetStatelessStatistics DhcpV6GetStatelessStoreParams
            DhcpV6SetStatelessStoreParams
        """,
        "v6_client_api_genuine": """
            Dhcpv6CApiCleanup Dhcpv6CApiInitialize Dhcpv6ReleasePrefix Dhcpv6RenewPrefix
            Dhcpv6RequestParams Dhcpv6RequestPrefix
        """,
    },
    "tests/windows_dhcp_server2_api.rs": {
        "client_info_surfaces_honest_failures": """
            DhcpCreateClientInfo DhcpCreateClientInfoV4 DhcpCreateClientInfoVQ DhcpDeleteClientInfo
            DhcpDeleteClientInfoV6 DhcpGetClientInfo DhcpGetClientInfoV4 DhcpGetClientInfoV6
            DhcpGetClientInfoVQ DhcpGetClientOptions DhcpRpcFreeMemory DhcpSetClientInfo
            DhcpSetClientInfoV4 DhcpSetClientInfoV6 DhcpSetClientInfoVQ DhcpV4CreateClientInfo
            DhcpV4CreateClientInfoEx DhcpV4GetClientInfo DhcpV4GetClientInfoEx
            DhcpV4GetFreeIPAddress DhcpV6CreateClientInfo DhcpV6GetFreeIPAddress
        """,
        "server_config_and_mib_surfaces": """
            DhcpAddSecurityGroup DhcpAddServer DhcpDeleteServer DhcpEnumServers DhcpGetMibInfo
            DhcpGetMibInfoV5 DhcpGetMibInfoV6 DhcpGetServerBindingInfo DhcpGetServerBindingInfoV6
            DhcpGetServerSpecificStrings DhcpGetThreadOptions DhcpRemoveDNSRegistrations
            DhcpRpcFreeMemory DhcpServerAuditlogParamsFree DhcpServerBackupDatabase
            DhcpServerGetConfig DhcpServerGetConfigV4 DhcpServerGetConfigV6 DhcpServerGetConfigVQ
            DhcpServerQueryAttribute DhcpServerQueryAttributes DhcpServerQueryDnsRegCredentials
            DhcpServerRedoAuthorization DhcpServerRestoreDatabase DhcpServerSetConfig
            DhcpServerSetConfigV4 DhcpServerSetConfigV6 DhcpServerSetConfigVQ
            DhcpServerSetDnsRegCredentials DhcpServerSetDnsRegCredentialsV5
            DhcpSetServerBindingInfo DhcpSetServerBindingInfoV6 DhcpSetThreadOptions
        """,
    },
    "tests/windows_dhcp_server_api.rs": {
        "class_and_option_management_honest_failures": """
            DhcpCreateClass DhcpCreateClassV6 DhcpCreateOption DhcpCreateOptionV5 DhcpDeleteClass
            DhcpDeleteClassV6 DhcpEnumClasses DhcpEnumClassesV6 DhcpEnumOptions DhcpEnumOptionsV5
            DhcpEnumOptionsV6 DhcpGetClassInfo DhcpGetOptionInfo DhcpGetOptionInfoV5
            DhcpRemoveOption DhcpRemoveOptionV5 DhcpRpcFreeMemory
        """,
        "ds_lifecycle_and_version_plumbing": """
            DhcpDsCleanup DhcpDsInit DhcpGetVersion DhcpRpcFreeMemory
        """,
        "option_value_and_audit_surfaces": """
            DhcpAuditLogGetParams DhcpAuditLogSetParams DhcpEnumOptionValues DhcpEnumOptionValuesV5
            DhcpEnumOptionValuesV6 DhcpGetAllOptionValues DhcpGetAllOptionValuesV6
            DhcpGetAllOptions DhcpGetAllOptionsV6 DhcpGetOptionValue DhcpGetOptionValueV5
            DhcpGetOptionValueV6 DhcpRemoveOptionValue DhcpRemoveOptionValueV5
            DhcpRemoveOptionValueV6 DhcpRpcFreeMemory DhcpSetOptionValue DhcpSetOptionValueV5
            DhcpSetOptionValueV6
        """,
        "subnet_management_honest_failures": """
            DhcpAddSubnetElement DhcpAddSubnetElementV4 DhcpAddSubnetElementV5
            DhcpAddSubnetElementV6 DhcpCreateSubnet DhcpCreateSubnetV6 DhcpCreateSubnetVQ
            DhcpDeleteSubnet DhcpDeleteSubnetV6 DhcpDeleteSuperScopeV4 DhcpEnumSubnetElements
            DhcpEnumSubnetElementsV5 DhcpEnumSubnetElementsV6 DhcpEnumSubnets DhcpGetSubnetInfo
            DhcpGetSuperScopeInfoV4 DhcpRemoveSubnetElement DhcpRemoveSubnetElementV5
            DhcpRemoveSubnetElementV6 DhcpRpcFreeMemory DhcpScanDatabase DhcpSetSubnetInfo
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
    "tests/windows_edp_api.rs": {
        "edp_validation_surface_exact": """
            ProtectFileToEnterpriseIdentity SrpCloseThreadNetworkContext SrpCreateThreadNetworkContext
            SrpDisablePermissiveModeFileEncryption SrpDoesPolicyAllowAppExecution
            SrpEnablePermissiveModeFileEncryption SrpGetEnterpriseIds SrpGetEnterprisePolicy
            SrpIsTokenService SrpSetTokenEnterpriseId UnprotectFile
        """,
        "edp_validation_surface_positional": """
            SrpHostingInitialize SrpHostingTerminate
        """,
    },
    "tests/windows_environment_api.rs": {
        "environment_variables_strings_and_expansion_roundtrip": """
            SetEnvironmentVariableA SetEnvironmentVariableW GetEnvironmentVariableA GetEnvironmentVariableW
            ExpandEnvironmentStringsA ExpandEnvironmentStringsW ExpandEnvironmentStringsForUserA ExpandEnvironmentStringsForUserW
            CreateEnvironmentBlock DestroyEnvironmentBlock GetEnvironmentStrings GetEnvironmentStringsW
            FreeEnvironmentStringsA FreeEnvironmentStringsW GetCommandLineA GetCommandLineW SetEnvironmentStringsW
        """,
        "current_directory_queries_and_updates_execute": """
            GetCurrentDirectoryA GetCurrentDirectoryW SetCurrentDirectoryA SetCurrentDirectoryW
            NeedCurrentDirectoryForExePathA NeedCurrentDirectoryForExePathW
        """,
        "enclave_apis_fail_closed_without_hardware_or_valid_enclave": """
            IsEnclaveTypeSupported CreateEnclave InitializeEnclave LoadEnclaveData LoadEnclaveImageA LoadEnclaveImageW
            DeleteEnclave TerminateEnclave CallEnclave EnclaveGetEnclaveInformation EnclaveGetAttestationReport
            EnclaveVerifyAttestationReport EnclaveSealData EnclaveUnsealData EnclaveCopyIntoEnclave EnclaveCopyOutOfEnclave
            EnclaveEncryptDataForTrustlet EnclaveRestrictContainingProcessAccess EnclaveUsesAttestedKeys
        """,
    },
    "tests/windows_ks_api.rs": {
        "ks_shape_child": """
            KsCreateAllocator KsCreateAllocator2 KsCreateClock KsCreateClock2 KsCreatePin KsCreatePin2
            KsCreateTopologyNode KsCreateTopologyNode2 KsResolveRequiredAttributes
        """,
        "ks_validation_surface_exact": """
            KsGetMediaTypeCount KsGetMultiplePinFactoryItems KsOpenDefaultDevice
            KsSynchronousDeviceControl
        """,
    },
    "tests/windows_ldap_ber_api.rs": {
        "ber_encode_decode_genuine_roundtrip": """
            ber_alloc_t ber_bvdup ber_bvfree ber_first_element ber_flatten ber_free ber_init
            ber_peek_tag ber_printf ber_scanf ldap_memfree
        """,
        "ber_vector_and_message_machinery": """
            ber_bvecfree ber_free ber_init ber_skip_tag
        """,
        "error_machinery_and_filter_escape": """
            LdapGetLastError LdapMapErrorToWin32 ldap_check_filterW ldap_err2stringW
            ldap_escape_filter_element ldap_escape_filter_elementA ldap_initW ldap_unbind
        """,
        "utf_conversion_roundtrip_exact": """
            LdapUTF8ToUnicode LdapUnicodeToUTF8
        """,
    },
    "tests/windows_ldap_conn_api.rs": {
        "dead_endpoint_error_plumbing_genuine": """
            ldap_abandon ldap_bindW ldap_bind_sW ldap_close_extended_op ldap_connect ldap_initW
            ldap_msgfree ldap_parse_resultW ldap_result ldap_result2error ldap_searchW
            ldap_search_extW ldap_search_ext_sW ldap_search_sW ldap_search_stW ldap_simple_bindW
            ldap_simple_bind_sW ldap_unbind
        """,
        "dn_machinery_pure_local": """
            ldap_count_values ldap_count_valuesA ldap_count_valuesW ldap_dn2ufn ldap_dn2ufnA
            ldap_dn2ufnW ldap_explode_dnA ldap_explode_dnW ldap_memfreeA ldap_memfreeW ldap_ufn2dn
            ldap_ufn2dnA ldap_ufn2dnW ldap_value_freeA ldap_value_freeW
        """,
        "handle_lifecycle_and_options_genuine": """
            cldap_open cldap_openA cldap_openW ldap_conn_from_msg ldap_get_optionW ldap_init
            ldap_initW ldap_open ldap_openW ldap_set_optionW ldap_sslinit ldap_sslinitW ldap_unbind
            ldap_unbind_s
        """,
        "mutation_surface_honest_failures": """
            ldap_addW ldap_add_extW ldap_add_sW ldap_compareW ldap_compare_extW ldap_compare_sW
            ldap_connect ldap_deleteW ldap_delete_extW ldap_delete_sW ldap_extended_operationW
            ldap_initW ldap_modifyW ldap_modify_extW ldap_modify_sW ldap_modrdn ldap_modrdn2
            ldap_msgfree ldap_rename_extW ldap_start_tls_sA ldap_start_tls_sW ldap_stop_tls_s
            ldap_unbind
        """,
    },
    "tests/windows_ldap_controls_api.rs": {
        "page_control_encoding_genuine": """
            ldap_control_free ldap_control_freeA ldap_control_freeW ldap_controls_free
            ldap_controls_freeA ldap_controls_freeW ldap_create_page_control
            ldap_create_page_controlA ldap_create_page_controlW ldap_free_controls
            ldap_free_controlsA ldap_free_controlsW ldap_initW ldap_parse_page_control
            ldap_parse_page_controlA ldap_parse_page_controlW ldap_unbind
        """,
        "sort_control_encoding_genuine_local": """
            ldap_control_free ldap_control_freeA ldap_control_freeW ldap_create_sort_control
            ldap_create_sort_controlA ldap_create_sort_controlW ldap_encode_sort_controlA
            ldap_encode_sort_controlW ldap_initW ldap_parse_sort_control ldap_parse_sort_controlA
            ldap_parse_sort_controlW ldap_unbind
        """,
        "vlv_control_and_extended_surfaces": """
            ldap_control_freeA ldap_control_freeW ldap_create_vlv_controlA ldap_create_vlv_controlW
            ldap_extended_operation ldap_extended_operationA ldap_extended_operation_sA
            ldap_extended_operation_sW ldap_initW ldap_parse_extended_resultA
            ldap_parse_extended_resultW ldap_parse_reference ldap_parse_referenceA
            ldap_parse_referenceW ldap_parse_result ldap_parse_resultA ldap_parse_vlv_controlA
            ldap_parse_vlv_controlW ldap_unbind
        """,
    },
    "tests/windows_ldap_paged_api.rs": {
        "ber_next_element_iteration_genuine": """
            ber_alloc_t ber_bvfree ber_first_element ber_flatten ber_free ber_init ber_next_element
            ber_printf ber_scanf
        """,
        "legacy_dn_explosion": """
            ldap_count_values ldap_explode_dn ldap_value_free
        """,
        "paged_search_machinery": """
            ldap_connect ldap_get_next_page ldap_get_next_page_s ldap_get_paged_count ldap_initW
            ldap_search_abandon_page ldap_search_init_page ldap_search_init_pageA
            ldap_search_init_pageW ldap_unbind
        """,
    },
    "tests/windows_ldap_variants_api.rs": {
        "ansi_bind_and_operation_variants": """
            ldap_bind ldap_bindA ldap_bind_s ldap_bind_sA ldap_check_filterA ldap_msgfree
            ldap_search ldap_searchA ldap_search_ext ldap_search_extA ldap_search_ext_s
            ldap_search_ext_sA ldap_search_s ldap_search_sA ldap_search_st ldap_search_stA
            ldap_simple_bind ldap_simple_bindA ldap_simple_bind_s ldap_simple_bind_sA ldap_unbind
        """,
        "ansi_mutation_variants": """
            ldap_add ldap_addA ldap_add_ext ldap_add_extA ldap_add_ext_s ldap_add_ext_sA
            ldap_add_ext_sW ldap_add_s ldap_add_sA ldap_compare ldap_compareA ldap_compare_ext
            ldap_compare_extA ldap_compare_ext_s ldap_compare_ext_sA ldap_compare_ext_sW
            ldap_compare_s ldap_compare_sA ldap_delete ldap_deleteA ldap_delete_ext
            ldap_delete_extA ldap_delete_ext_s ldap_delete_ext_sA ldap_delete_ext_sW ldap_delete_s
            ldap_delete_sA ldap_modify ldap_modifyA ldap_modify_ext ldap_modify_extA
            ldap_modify_ext_s ldap_modify_ext_sA ldap_modify_ext_sW ldap_modify_s ldap_modify_sA
            ldap_modrdn2A ldap_modrdn2W ldap_modrdn2_s ldap_modrdn2_sA ldap_modrdn2_sW ldap_modrdnA
            ldap_modrdnW ldap_modrdn_s ldap_modrdn_sA ldap_modrdn_sW ldap_rename_ext
            ldap_rename_extA ldap_rename_ext_s ldap_rename_ext_sA ldap_rename_ext_sW ldap_unbind
        """,
        "attribute_walking_and_memory_validation": """
            ldap_count_entries ldap_count_references ldap_count_values_len ldap_err2string
            ldap_err2stringA ldap_escape_filter_elementW ldap_first_attribute ldap_first_attributeA
            ldap_first_attributeW ldap_first_entry ldap_first_reference ldap_get_dn ldap_get_dnA
            ldap_get_dnW ldap_get_option ldap_get_values ldap_get_valuesA ldap_get_valuesW
            ldap_get_values_len ldap_get_values_lenA ldap_get_values_lenW ldap_memfree
            ldap_next_attribute ldap_next_attributeA ldap_next_attributeW ldap_next_entry
            ldap_next_reference ldap_set_option ldap_unbind ldap_value_free ldap_value_free_len
        """,
        "startup_debug_and_sasl_surfaces": """
            ldap_cleanup ldap_initA ldap_openA ldap_perror ldap_sasl_bindA ldap_sasl_bindW
            ldap_sasl_bind_sA ldap_sasl_bind_sW ldap_set_dbg_flags ldap_set_dbg_routine
            ldap_sslinitA ldap_startup ldap_unbind
        """,
    },
    "tests/windows_library_loader_api.rs": {
        "dll_directories_and_module_handles_execute": """
            AddDllDirectory RemoveDllDirectory SetDllDirectoryA SetDllDirectoryW GetDllDirectoryA GetDllDirectoryW
            SetDefaultDllDirectories GetModuleHandleA GetModuleHandleW GetModuleHandleExA GetModuleHandleExW
            GetModuleFileNameA GetModuleFileNameW LoadLibraryA LoadLibraryW GetProcAddress DisableThreadLibraryCalls
            FreeLibrary LoadLibraryExA LoadLibraryExW QueryOptionalDelayLoadedAPI LoadPackagedLibrary
        """,
        "resource_update_enumeration_and_loading_roundtrip": """
            BeginUpdateResourceA BeginUpdateResourceW UpdateResourceA UpdateResourceW EndUpdateResourceA EndUpdateResourceW
            FindResourceA FindResourceW FindResourceExA FindResourceExW SizeofResource LoadResource LockResource FreeResource
            EnumResourceTypesA EnumResourceTypesW EnumResourceTypesExA EnumResourceTypesExW
            EnumResourceNamesA EnumResourceNamesW EnumResourceNamesExA EnumResourceNamesExW
            EnumResourceLanguagesA EnumResourceLanguagesW EnumResourceLanguagesExA EnumResourceLanguagesExW
        """,
        "free_library_and_exit_thread_exits_thread_and_legacy_loadmodule_executes": """
            FreeLibraryAndExitThread LoadModule
        """,
    },
    "tests/windows_stgstore_api.rs": {
        "dflayout_host_genuinely_absent": """
            StgOpenLayoutDocfile
        """,
        "docfile_lifecycle_positive_round_trip": """
            GetConvertStg ReadClassStg ReadFmtUserTypeStg SetConvertStg StgCreateDocfile
            StgCreatePropStg StgIsStorageFile StgOpenPropStg StgOpenStorage StgSetTimes WriteClassStg
            WriteFmtUserTypeStg
        """,
        "fill_lockbytes_and_storage_ex_positive": """
            StgCreatePropSetStg StgGetIFillLockBytesOnFile StgGetIFillLockBytesOnILockBytes
            StgOpenAsyncDocfileOnIFillLockBytes StgOpenStorageEx
        """,
        "layout_and_conversion_validation_surfaces": """
            CoGetInstanceFromFile CoGetInterfaceAndReleaseStream OleConvertIStorageToOLESTREAM
            OleConvertIStorageToOLESTREAMEx OleConvertOLESTREAMToIStorage
            OleConvertOLESTREAMToIStorageEx
        """,
        "propstg_name_machinery_positive_round_trip": """
            FmtIdToPropStgName PropStgNameToFmtId
        """,
        "propvariant_copy_compare_serialize_changetype": """
            ClearPropVariantArray FreePropVariantArray InitPropVariantFromPropVariantVectorElem
            InitPropVariantVectorFromPropVariant PropVariantChangeType PropVariantCompareEx
            PropVariantCopy PropVariantToString PropVariantToStringWithDefault PropVariantToVariant
            StgDeserializePropVariant StgSerializePropVariant
        """,
        "propvariant_scalar_extraction_round_trips_exact": """
            PropVariantClear PropVariantGetBooleanElem PropVariantGetDoubleElem PropVariantGetInt16Elem
            PropVariantGetInt32Elem PropVariantGetInt64Elem PropVariantGetUInt16Elem
            PropVariantGetUInt32Elem PropVariantGetUInt64Elem PropVariantToBoolean
            PropVariantToBooleanWithDefault PropVariantToDouble PropVariantToDoubleWithDefault
            PropVariantToInt16 PropVariantToInt16WithDefault PropVariantToInt32
            PropVariantToInt32WithDefault PropVariantToInt64 PropVariantToInt64WithDefault
            PropVariantToUInt16 PropVariantToUInt16WithDefault PropVariantToUInt32
            PropVariantToUInt32WithDefault PropVariantToUInt64 PropVariantToUInt64WithDefault
            VariantToPropVariant
        """,
        "propvariant_string_guid_filetime_buffer_round_trips": """
            InitPropVariantFromBuffer InitPropVariantFromCLSID InitPropVariantFromFileTime
            InitPropVariantFromGUIDAsString InitPropVariantFromResource PropVariantGetFileTimeElem
            PropVariantToBSTR PropVariantToBuffer PropVariantToFileTime PropVariantToGUID
            PropVariantToStringAlloc
        """,
        "propvariant_vector_round_trips_exact": """
            InitPropVariantFromBooleanVector InitPropVariantFromFileTimeVector
            InitPropVariantFromInt32Vector InitPropVariantFromStringAsVector
            InitPropVariantFromStringVector PropVariantGetElementCount PropVariantGetStringElem
            PropVariantToBooleanVector PropVariantToBooleanVectorAlloc PropVariantToFileTimeVector
            PropVariantToFileTimeVectorAlloc PropVariantToInt32Vector PropVariantToStringVector
            PropVariantToStringVectorAlloc
            InitPropVariantFromDoubleVector InitPropVariantFromInt16Vector
            InitPropVariantFromInt64Vector InitPropVariantFromUInt16Vector
            InitPropVariantFromUInt32Vector InitPropVariantFromUInt64Vector PropVariantToDoubleVector
            PropVariantToDoubleVectorAlloc PropVariantToInt16Vector PropVariantToInt16VectorAlloc
            PropVariantToInt32VectorAlloc PropVariantToInt64Vector PropVariantToInt64VectorAlloc
            PropVariantToUInt16Vector PropVariantToUInt16VectorAlloc PropVariantToUInt32Vector
            PropVariantToUInt32VectorAlloc PropVariantToUInt64Vector PropVariantToUInt64VectorAlloc
        """,
        "stgstore_crash_child": """
            CoGetInstanceFromIStorage PropVariantToWinRTPropertyValue StgConvertPropertyToVariant
            WinRTPropertyValueToPropVariant
        """,
        "stream_and_lockbytes_machinery_positive": """
            CreateILockBytesOnHGlobal CreateStreamOnHGlobal GetHGlobalFromILockBytes
            GetHGlobalFromStream ReadClassStm StgCreateDocfileOnILockBytes StgCreateStorageEx
            StgIsStorageILockBytes StgOpenStorageOnILockBytes WriteClassStm
        """,
        "variant_property_conversion_round_trip": """
            StgConvertVariantToProperty StgPropertyLengthAsVariant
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
    "tests/windows_process_status_api.rs": {
        "process_and_module_enumeration_queries_execute_for_psapi_and_k32": """
            EnumProcesses K32EnumProcesses EnumProcessModules EnumProcessModulesEx
            K32EnumProcessModules K32EnumProcessModulesEx GetModuleBaseNameA GetModuleBaseNameW
            GetModuleFileNameExA GetModuleFileNameExW GetModuleInformation K32GetModuleBaseNameA
            K32GetModuleBaseNameW K32GetModuleFileNameExA K32GetModuleFileNameExW K32GetModuleInformation
            GetProcessImageFileNameA GetProcessImageFileNameW K32GetProcessImageFileNameA
            K32GetProcessImageFileNameW GetMappedFileNameA GetMappedFileNameW K32GetMappedFileNameA
            K32GetMappedFileNameW GetProcessMemoryInfo K32GetProcessMemoryInfo GetPerformanceInfo
            K32GetPerformanceInfo QueryWorkingSet K32QueryWorkingSet QueryWorkingSetEx K32QueryWorkingSetEx
        """,
        "drivers_pagefiles_ws_watch_and_working_set_trim_execute": """
            EnumDeviceDrivers K32EnumDeviceDrivers GetDeviceDriverBaseNameA GetDeviceDriverBaseNameW
            GetDeviceDriverFileNameA GetDeviceDriverFileNameW K32GetDeviceDriverBaseNameA
            K32GetDeviceDriverBaseNameW K32GetDeviceDriverFileNameA K32GetDeviceDriverFileNameW
            EnumPageFilesA EnumPageFilesW K32EnumPageFilesA K32EnumPageFilesW
            InitializeProcessForWsWatch K32InitializeProcessForWsWatch GetWsChanges K32GetWsChanges
            GetWsChangesEx K32GetWsChangesEx EmptyWorkingSet K32EmptyWorkingSet
        """,
    },
    "tests/windows_ams_api.rs": {
        "ams_shape_child": """
            AmsiCloseSession
        """,
        "ams_validation_surface_exact": """
            AmsiInitialize AmsiNotifyOperation AmsiOpenSession AmsiScanBuffer AmsiScanString
        """,
        "ams_validation_surface_positional": """
            AmsiUninitialize InstallELAMCertificateInfo
        """,
    },
    "tests/windows_applocker_api.rs": {
        "applocker_validation_surface_positional": """
            SaferCloseLevel SaferComputeTokenFromLevel SaferCreateLevel SaferGetLevelInformation
            SaferGetPolicyInformation SaferIdentifyLevel SaferRecordEventLogEntry
            SaferSetLevelInformation SaferSetPolicyInformation SaferiIsExecutableFileType
        """,
    },
    "tests/windows_appx_api.rs": {
        "appx_crash_child": """
            CreatePackageVirtualizationContext DeactivatePackageVirtualizationContext
            ReleasePackageVirtualizationContext
        """,
        "appx_validation_surface_exact": """
            ActivatePackageVirtualizationContext AddPackageDependency AppPolicyGetClrCompat
            AppPolicyGetCreateFileAccess AppPolicyGetLifecycleManagement
            AppPolicyGetMediaFoundationCodecLoading AppPolicyGetProcessTerminationMethod
            AppPolicyGetShowDeveloperDiagnostic AppPolicyGetThreadInitializationType
            AppPolicyGetWindowingModel ClosePackageInfo DeletePackageDependency
            DuplicatePackageVirtualizationContext FindPackagesByPackageFamily
            FormatApplicationUserModelId GetApplicationUserModelId GetApplicationUserModelIdFromToken
            GetCurrentApplicationUserModelId GetCurrentPackageInfo GetCurrentPackageInfo2
            GetCurrentPackagePath GetCurrentPackagePath2 GetIdForPackageDependencyContext
            GetPackageApplicationIds GetPackageFamilyName GetPackageFamilyNameFromToken
            GetPackageFullName GetPackageFullNameFromToken GetPackageId GetPackageInfo GetPackageInfo2
            GetPackagePath GetPackagePathByFullName GetPackagePathByFullName2 GetPackagesByPackageFamily
            GetProcessesInVirtualizationContext GetResolvedPackageFullNameForPackageDependency
            GetStagedPackageOrigin GetStagedPackagePathByFullName GetStagedPackagePathByFullName2
            OpenPackageInfoByFullName OpenPackageInfoByFullNameForUser PackageFamilyNameFromFullName
            PackageFamilyNameFromId PackageFullNameFromId PackageIdFromFullName
            PackageNameAndPublisherIdFromFamilyName ParseApplicationUserModelId RemovePackageDependency
            TryCreatePackageDependency VerifyApplicationUserModelId VerifyPackageFamilyName
            VerifyPackageFullName VerifyPackageId VerifyPackageRelativeApplicationId
        """,
        "newer_surface_runtime_resolved": """
            CheckIsMSIXPackage GetCurrentPackageInfo3
        """,
        "unpackaged_census_exact": """
            GetCurrentPackageFamilyName GetCurrentPackageFullName GetCurrentPackageId
            GetCurrentPackageVirtualizationContext GetPackageGraphRevisionId
        """,
    },
    "tests/windows_authz_api.rs": {
        "authz_resource_manager_lifecycle_positive": """
            AuthzFreeResourceManager AuthzInitializeResourceManager
        """,
        "authz_shape_child": """
            AuthzEnumerateSecurityEventSources BuildExplicitAccessWithNameA BuildExplicitAccessWithNameW
            BuildImpersonateExplicitAccessWithNameA BuildImpersonateExplicitAccessWithNameW
            BuildImpersonateTrusteeA BuildImpersonateTrusteeW BuildSecurityDescriptorA
            BuildSecurityDescriptorW BuildTrusteeWithNameA BuildTrusteeWithNameW
            BuildTrusteeWithObjectsAndNameA BuildTrusteeWithObjectsAndNameW
            BuildTrusteeWithObjectsAndSidA BuildTrusteeWithObjectsAndSidW BuildTrusteeWithSidA
            BuildTrusteeWithSidW GetAuditedPermissionsFromAclW GetEffectiveRightsFromAclW
            GetTrusteeNameA GetTrusteeNameW
        """,
        "authz_validation_surface_exact": """
            GetAuditedPermissionsFromAclA GetEffectiveRightsFromAclA GetExplicitEntriesFromAclA
            GetExplicitEntriesFromAclW GetInheritanceSourceA GetInheritanceSourceW GetNamedSecurityInfoA
            GetNamedSecurityInfoW GetSecurityInfo GetTrusteeFormA GetTrusteeFormW SetEntriesInAclA
            SetEntriesInAclW SetNamedSecurityInfoA SetNamedSecurityInfoW SetSecurityInfo
            TreeResetNamedSecurityInfoA TreeResetNamedSecurityInfoW TreeSetNamedSecurityInfoA
            TreeSetNamedSecurityInfoW
        """,
        "authz_validation_surface_positional": """
            AuthzAccessCheck AuthzAddSidsToContext AuthzCachedAccessCheck AuthzEvaluateSacl
            AuthzFreeAuditEvent AuthzFreeCentralAccessPolicyCache AuthzFreeContext AuthzFreeHandle
            AuthzGetInformationFromContext AuthzInitializeCompoundContext
            AuthzInitializeContextFromAuthzContext AuthzInitializeContextFromSid
            AuthzInitializeContextFromToken AuthzInitializeObjectAccessAuditEvent
            AuthzInitializeObjectAccessAuditEvent2 AuthzInitializeRemoteResourceManager
            AuthzInitializeResourceManagerEx AuthzInstallSecurityEventSource AuthzModifyClaims
            AuthzModifySecurityAttributes AuthzModifySids AuthzOpenObjectAudit
            AuthzRegisterCapChangeNotification AuthzRegisterSecurityEventSource AuthzReportSecurityEvent
            AuthzReportSecurityEventFromParams AuthzSetAppContainerInformation
            AuthzUninstallSecurityEventSource AuthzUnregisterCapChangeNotification
            AuthzUnregisterSecurityEventSource ConvertSecurityDescriptorToStringSecurityDescriptorA
            ConvertSecurityDescriptorToStringSecurityDescriptorW ConvertSidToStringSidA
            ConvertSidToStringSidW ConvertStringSecurityDescriptorToSecurityDescriptorA
            ConvertStringSecurityDescriptorToSecurityDescriptorW ConvertStringSidToSidA
            ConvertStringSidToSidW FreeInheritedFromArray GetMultipleTrusteeA
            GetMultipleTrusteeOperationA GetMultipleTrusteeOperationW GetMultipleTrusteeW
            GetTrusteeTypeA GetTrusteeTypeW LookupSecurityDescriptorPartsA
            LookupSecurityDescriptorPartsW
        """,
    },
    "tests/windows_bio_api.rs": {
        "bio_shape_child": """
            WinBioGetCredentialState WinBioGetDomainLogonSetting WinBioGetEnabledSetting
            WinBioGetEnrolledFactors WinBioGetLogonSetting WinBioRemoveCredential
        """,
        "bio_validation_surface_exact": """
            WinBioAcquireFocus WinBioAsyncEnumBiometricUnits WinBioAsyncEnumDatabases
            WinBioAsyncEnumServiceProviders WinBioAsyncMonitorFrameworkChanges WinBioAsyncOpenFramework
            WinBioAsyncOpenSession WinBioCancel WinBioCaptureSample WinBioCaptureSampleWithCallback
            WinBioCloseFramework WinBioCloseSession WinBioControlUnit WinBioControlUnitPrivileged
            WinBioDeleteTemplate WinBioEnrollBegin WinBioEnrollCapture WinBioEnrollCaptureWithCallback
            WinBioEnrollCommit WinBioEnrollDiscard WinBioEnrollSelect WinBioEnumBiometricUnits
            WinBioEnumDatabases WinBioEnumEnrollments WinBioEnumServiceProviders WinBioGetProperty
            WinBioIdentify WinBioIdentifyWithCallback WinBioImproveBegin WinBioImproveEnd
            WinBioLocateSensor WinBioLocateSensorWithCallback WinBioLockUnit WinBioLogonIdentifiedUser
            WinBioMonitorPresence WinBioOpenSession WinBioRegisterEventMonitor WinBioReleaseFocus
            WinBioRemoveAllCredentials WinBioRemoveAllDomainCredentials WinBioSetCredential
            WinBioSetProperty WinBioUnlockUnit WinBioUnregisterEventMonitor WinBioVerify
            WinBioVerifyWithCallback WinBioWait
        """,
        "bio_validation_surface_positional": """
            WinBioFree
        """,
    },
    "tests/windows_bluetooth_api.rs": {
        "bt_radio_census_positive": """
            BluetoothFindFirstRadio BluetoothFindRadioClose BluetoothGetRadioInfo
        """,
        "bt_shape_child": """
            BluetoothDisplayDeviceProperties BluetoothEnumerateInstalledServices
            BluetoothGATTBeginReliableWrite BluetoothRemoveDevice BluetoothSelectDevicesFree
            BluetoothSendAuthenticationResponse BluetoothSetLocalServiceInfo BluetoothSetServiceState
        """,
        "bt_validation_surface_exact": """
            BluetoothAuthenticateDevice BluetoothAuthenticateDeviceEx
            BluetoothAuthenticateMultipleDevices BluetoothGATTAbortReliableWrite
            BluetoothGATTEndReliableWrite BluetoothGATTGetCharacteristicValue
            BluetoothGATTGetCharacteristics BluetoothGATTGetDescriptorValue BluetoothGATTGetDescriptors
            BluetoothGATTGetIncludedServices BluetoothGATTGetServices BluetoothGATTRegisterEvent
            BluetoothGATTSetCharacteristicValue BluetoothGATTSetDescriptorValue
            BluetoothGATTUnregisterEvent BluetoothGetDeviceInfo BluetoothRegisterForAuthentication
            BluetoothRegisterForAuthenticationEx BluetoothSdpGetAttributeValue
            BluetoothSdpGetContainerElementData BluetoothSdpGetElementData BluetoothSdpGetString
            BluetoothSendAuthenticationResponseEx BluetoothUpdateDeviceRecord
        """,
        "bt_validation_surface_positional": """
            BluetoothEnableDiscovery BluetoothEnableIncomingConnections BluetoothFindDeviceClose
            BluetoothFindFirstDevice BluetoothFindNextDevice BluetoothFindNextRadio
            BluetoothIsConnectable BluetoothIsDiscoverable BluetoothIsVersionAvailable
            BluetoothSdpEnumAttributes BluetoothSelectDevices BluetoothUnregisterAuthentication
        """,
    },
    "tests/windows_cabinets_api.rs": {
        "fci_fdi_create_copy_and_truncate_roundtrip": """
            FCIAddFile FCICreate FCIDestroy FCIFlushCabinet FCIFlushFolder
            FDICopy FDICreate FDIDestroy FDIIsCabinet FDITruncateCabinet
        """,
    },
    "tests/windows_restart_manager_api.rs": {
        "empty_session_shutdown_restart_cancel_and_join_execute": """
            RmStartSession RmJoinSession RmEndSession RmCancelCurrentTask RmShutdown RmRestart
        """,
        "file_resources_getlist_and_file_filters_roundtrip": """
            RmRegisterResources RmGetList RmAddFilter RmGetFilterList RmRemoveFilter
        """,
    },
    "tests/windows_websocket_api.rs": {
        "websocket_handshake_messages_actions_abort_and_delete_execute": """
            WebSocketAbortHandle WebSocketBeginClientHandshake WebSocketBeginServerHandshake
            WebSocketCompleteAction WebSocketCreateClientHandle WebSocketCreateServerHandle
            WebSocketDeleteHandle WebSocketEndClientHandshake WebSocketEndServerHandshake
            WebSocketGetAction WebSocketGetGlobalProperty WebSocketReceive WebSocketSend
        """,
    },
    "tests/windows_process_snapshotting_api.rs": {
        "snapshot_capture_query_walk_duplicate_and_free_execute": """
            PssCaptureSnapshot PssDuplicateSnapshot PssFreeSnapshot PssQuerySnapshot
            PssWalkMarkerCreate PssWalkMarkerFree PssWalkMarkerGetPosition
            PssWalkMarkerSeekToBeginning PssWalkMarkerSetPosition PssWalkSnapshot
        """,
    },
    "tests/windows_system_pipes_api.rs": {
        "anonymous_pipe_create_write_peek_and_read_roundtrip": """
            CreatePipe PeekNamedPipe
        """,
        "named_pipe_connection_queries_state_ids_impersonation_and_transaction_execute": """
            CreateNamedPipeW ConnectNamedPipe WaitNamedPipeA WaitNamedPipeW GetNamedPipeInfo
            GetNamedPipeHandleStateW GetNamedPipeHandleStateA SetNamedPipeHandleState
            GetNamedPipeClientProcessId GetNamedPipeServerProcessId GetNamedPipeClientSessionId
            GetNamedPipeServerSessionId GetNamedPipeClientComputerNameA GetNamedPipeClientComputerNameW
            ImpersonateNamedPipeClient PeekNamedPipe TransactNamedPipe DisconnectNamedPipe
        """,
        "call_named_pipe_wide_and_ascii_complete_message_transactions": """
            CreateNamedPipeA ConnectNamedPipe DisconnectNamedPipe CallNamedPipeW CallNamedPipeA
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
    "tests/windows_tapi_api.rs": {
        "tapi_validation_surface_exact": """
            GetTnefStreamCodepage OpenTnefStream OpenTnefStreamEx lineAccept lineAddProvider
            lineAddProviderA lineAddProviderW lineAddToConference lineAgentSpecific lineAnswer
            lineBlindTransfer lineBlindTransferA lineBlindTransferW lineClose lineCompleteCall
            lineCompleteTransfer lineConfigDialog lineConfigDialogA lineConfigDialogEdit
            lineConfigDialogEditA lineConfigDialogEditW lineConfigDialogW lineConfigProvider
            lineCreateAgentA lineCreateAgentSessionA lineCreateAgentSessionW lineCreateAgentW
            lineDeallocateCall lineDevSpecific lineDevSpecificFeature lineDial lineDialA lineDialW
            lineDrop lineForward lineForwardA lineForwardW lineGatherDigits lineGatherDigitsA
            lineGatherDigitsW lineGenerateDigits lineGenerateDigitsA lineGenerateDigitsW
            lineGenerateTone lineGetAddressCaps lineGetAddressCapsA lineGetAddressCapsW lineGetAddressID
            lineGetAddressIDA lineGetAddressIDW lineGetAddressStatus lineGetAddressStatusA
            lineGetAddressStatusW lineGetAgentActivityListA lineGetAgentActivityListW lineGetAgentCapsA
            lineGetAgentCapsW lineGetAgentGroupListA lineGetAgentGroupListW lineGetAgentInfo
            lineGetAgentSessionInfo lineGetAgentSessionList lineGetAgentStatusA lineGetAgentStatusW
            lineGetAppPriority lineGetAppPriorityA lineGetAppPriorityW lineGetCallInfo lineGetCallInfoA
            lineGetCallInfoW lineGetCallStatus lineGetConfRelatedCalls lineGetCountry lineGetCountryA
            lineGetCountryW lineGetDevCaps lineGetDevCapsA lineGetDevCapsW lineGetDevConfig
            lineGetDevConfigA lineGetDevConfigW lineGetGroupListA lineGetGroupListW lineGetID lineGetIDA
            lineGetIDW lineGetIcon lineGetIconA lineGetIconW lineGetLineDevStatus lineGetLineDevStatusA
            lineGetLineDevStatusW lineGetMessage lineGetNewCalls lineGetNumRings lineGetProviderList
            lineGetProviderListA lineGetProviderListW lineGetProxyStatus lineGetQueueInfo
            lineGetQueueListA lineGetQueueListW lineGetRequest lineGetRequestA lineGetRequestW
            lineGetStatusMessages lineGetTranslateCaps lineGetTranslateCapsA lineGetTranslateCapsW
            lineHandoff lineHandoffA lineHandoffW lineHold lineInitialize lineInitializeExA
            lineInitializeExW lineMakeCall lineMakeCallA lineMakeCallW lineMonitorDigits
            lineMonitorMedia lineMonitorTones lineNegotiateAPIVersion lineNegotiateExtVersion lineOpen
            lineOpenA lineOpenW linePark lineParkA lineParkW linePickup linePickupA linePickupW
            linePrepareAddToConference linePrepareAddToConferenceA linePrepareAddToConferenceW
            lineProxyMessage lineProxyResponse lineRedirect lineRedirectA lineRedirectW
            lineRegisterRequestRecipient lineReleaseUserUserInfo lineRemoveFromConference
            lineRemoveProvider lineSecureCall lineSendUserUserInfo lineSetAgentActivity
            lineSetAgentGroup lineSetAgentMeasurementPeriod lineSetAgentSessionState lineSetAgentState
            lineSetAgentStateEx lineSetAppPriority lineSetAppPriorityA lineSetAppPriorityW
            lineSetAppSpecific lineSetCallData lineSetCallParams lineSetCallPrivilege
            lineSetCallQualityOfService lineSetCallTreatment lineSetCurrentLocation lineSetDevConfig
            lineSetDevConfigA lineSetDevConfigW lineSetLineDevStatus lineSetMediaControl
            lineSetMediaMode lineSetNumRings lineSetQueueMeasurementPeriod lineSetStatusMessages
            lineSetTerminal lineSetTollList lineSetTollListA lineSetTollListW lineSetupConference
            lineSetupConferenceA lineSetupConferenceW lineSetupTransfer lineSetupTransferA
            lineSetupTransferW lineShutdown lineSwapHold lineTranslateAddress lineTranslateAddressA
            lineTranslateAddressW lineTranslateDialog lineTranslateDialogA lineTranslateDialogW
            lineUncompleteCall lineUnhold lineUnpark lineUnparkA lineUnparkW phoneClose
            phoneConfigDialog phoneConfigDialogA phoneConfigDialogW phoneDevSpecific phoneGetButtonInfo
            phoneGetButtonInfoA phoneGetButtonInfoW phoneGetData phoneGetDevCaps phoneGetDevCapsA
            phoneGetDevCapsW phoneGetDisplay phoneGetGain phoneGetHookSwitch phoneGetID phoneGetIDA
            phoneGetIDW phoneGetIcon phoneGetIconA phoneGetIconW phoneGetLamp phoneGetMessage
            phoneGetRing phoneGetStatus phoneGetStatusA phoneGetStatusMessages phoneGetStatusW
            phoneGetVolume phoneInitialize phoneInitializeExA phoneInitializeExW
            phoneNegotiateAPIVersion phoneNegotiateExtVersion phoneOpen phoneSetButtonInfo
            phoneSetButtonInfoA phoneSetButtonInfoW phoneSetData phoneSetDisplay phoneSetGain
            phoneSetHookSwitch phoneSetLamp phoneSetRing phoneSetStatusMessages phoneSetVolume
            phoneShutdown tapiGetLocationInfo tapiGetLocationInfoA tapiGetLocationInfoW tapiRequestDrop
            tapiRequestMakeCall tapiRequestMakeCallA tapiRequestMakeCallW tapiRequestMediaCall
            tapiRequestMediaCallA tapiRequestMediaCallW
        """,
    },
    "tests/windows_tbs_api.rs": {
        "tbs_tpm_presence_positive": """
            Tbsi_Is_Tpm_Present
        """,
        "tbs_validation_surface_exact": """
            Windows.Win32.System.TpmBaseServices.GetDeviceID Tbsi_Context_Create Tbsi_Create_Windows_Key Tbsi_GetDeviceInfo
            Tbsi_Get_OwnerAuth Tbsi_Get_TCG_Log Tbsi_Get_TCG_Log_Ex Tbsi_Physical_Presence_Command
            Tbsi_Revoke_Attestation Tbsip_Cancel_Commands Tbsip_Context_Close Tbsip_Submit_Command
        """,
        "tbs_validation_surface_positional": """
            GetDeviceIDString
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
    "tests/windows_comsvc_api.rs": {
        "comsvc_shape_child": """
            CoGetDefaultContext GetManagedExtensions MTSCreateActivity
        """,
        "comsvc_validation_surface_exact": """
            CoCreateActivity CoEnterServiceDomain GetDispenserManager RecycleSurrogate
        """,
        "comsvc_validation_surface_positional": """
            CoLeaveServiceDomain SafeRef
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
    "tests/windows_globalization_api.rs": {
        "globalization_icu_break_search_and_transliteration_surface": """
            u_stringHasBinaryProperty ubrk_close ubrk_countAvailable ubrk_current
            ubrk_first ubrk_following ubrk_getAvailable ubrk_getBinaryRules
            ubrk_getLocaleByType ubrk_getRuleStatus ubrk_getRuleStatusVec ubrk_isBoundary
            ubrk_last ubrk_next ubrk_open ubrk_openBinaryRules
            ubrk_openRules ubrk_preceding ubrk_previous ubrk_refreshUText
            ubrk_safeClone ubrk_setText ubrk_setUText uenum_openCharStringsEnumeration
            uenum_openUCharStringsEnumeration uenum_reset uenum_unext usearch_close
            usearch_first usearch_following usearch_getAttribute usearch_getBreakIterator
            usearch_getCollator usearch_getMatchedLength usearch_getMatchedStart usearch_getMatchedText
            usearch_getOffset usearch_getPattern usearch_getText usearch_last
            usearch_next usearch_open usearch_openFromCollator usearch_preceding
            usearch_previous usearch_reset usearch_setAttribute usearch_setCollator
            usearch_setOffset usearch_setPattern usearch_setText usprep_close
            usprep_open usprep_openByType usprep_prepare utrans_clone
            utrans_close utrans_countAvailableIDs utrans_getSourceSet utrans_getUnicodeID
            utrans_openIDs utrans_openInverse utrans_openU utrans_register
            utrans_setFilter utrans_toRules utrans_trans utrans_transIncremental
            utrans_transIncrementalUChars utrans_transUChars utrans_unregisterID
        """,
        "globalization_icu_calendar_and_dateformat_surface": """
            ucal_add ucal_clear ucal_clearField ucal_clone
            ucal_close ucal_countAvailable ucal_get ucal_getAttribute
            ucal_getAvailable ucal_getCanonicalTimeZoneID ucal_getDSTSavings ucal_getDayOfWeekType
            ucal_getDefaultTimeZone ucal_getFieldDifference ucal_getGregorianChange ucal_getHostTimeZone
            ucal_getKeywordValuesForLocale ucal_getLimit ucal_getMillis ucal_getNow
            ucal_getTZDataVersion ucal_getTimeZoneDisplayName ucal_getTimeZoneID ucal_getTimeZoneIDForWindowsID
            ucal_getType ucal_getWeekendTransition ucal_getWindowsTimeZoneID ucal_inDaylightTime
            ucal_isSet ucal_isWeekend ucal_open ucal_openCountryTimeZones
            ucal_openTimeZoneIDEnumeration ucal_openTimeZones ucal_roll ucal_set
            ucal_setAttribute ucal_setDate ucal_setDateTime ucal_setGregorianChange
            ucal_setMillis ucal_setTimeZone udat_applyPattern udat_close
            udat_countAvailable udat_countSymbols udat_format udat_formatCalendar
            udat_get2DigitYearStart udat_getAvailable udat_getCalendar udat_getNumberFormat
            udat_getSymbols udat_isLenient udat_open udat_parse
            udat_parseCalendar udat_set2DigitYearStart udat_setLenient udat_toCalendarDateField
            udat_toPattern
        """,
        "globalization_icu_calendar_remainder_and_interval_relative_formatting": """
            ucal_equivalentTo ucal_getLocaleByType ucal_getTimeZoneTransitionDate ucal_setDefaultTimeZone
            ucnv_clone udat_adoptNumberFormat udat_adoptNumberFormatForFields udat_clone
            udat_formatCalendarForFields udat_formatForFields udat_getBooleanAttribute udat_getContext
            udat_getLocaleByType udat_setBooleanAttribute udat_setCalendar udat_setContext
            udat_setSymbols udtitvfmt_close udtitvfmt_closeResult udtitvfmt_open
            udtitvfmt_openResult udtitvfmt_resultAsValue ureldatefmt_close ureldatefmt_closeResult
            ureldatefmt_combineDateAndTime ureldatefmt_format ureldatefmt_formatNumeric ureldatefmt_formatNumericToResult
            ureldatefmt_formatToResult ureldatefmt_open ureldatefmt_openResult ureldatefmt_resultAsValue
        """,
        "globalization_icu_casemap_pluralrules_gender_and_formattable": """
            ucasemap_close ucasemap_getBreakIterator ucasemap_getLocale ucasemap_getOptions
            ucasemap_open ucasemap_setBreakIterator ucasemap_setLocale ucasemap_setOptions
            ucasemap_toTitle ucasemap_utf8FoldCase ucasemap_utf8ToLower ucasemap_utf8ToTitle
            ucasemap_utf8ToUpper ucfpos_close ucfpos_open ufmt_close
            ufmt_getArrayItemByIndex ufmt_getArrayLength ufmt_getDate ufmt_getDecNumChars
            ufmt_getDouble ufmt_getInt64 ufmt_getLong ufmt_getObject
            ufmt_getType ufmt_getUChars ufmt_isNumeric ufmt_open
            ufmtval_getString ufmtval_nextPosition ugender_getInstance ugender_getListGender
            uplrules_close uplrules_getKeywords uplrules_open uplrules_openForType
            uplrules_select
        """,
        "globalization_icu_collation_surface": """
            ucol_clone ucol_cloneBinary ucol_close ucol_countAvailable
            ucol_getAttribute ucol_getAvailable ucol_getBound ucol_getContractionsAndExpansions
            ucol_getDisplayName ucol_getEquivalentReorderCodes ucol_getFunctionalEquivalent ucol_getKeywordValues
            ucol_getKeywordValuesForLocale ucol_getLocaleByType ucol_getReorderCodes ucol_getRules
            ucol_getRulesEx ucol_getSortKey ucol_getStrength ucol_getTailoredSet
            ucol_getVariableTop ucol_getVersion ucol_mergeSortkeys ucol_open
            ucol_openAvailableLocales ucol_openRules ucol_safeClone ucol_setAttribute
            ucol_setReorderCodes ucol_setStrength ucol_strcoll ucol_strcollUTF8
        """,
        "globalization_icu_converter_and_collation_mopup": """
            ucnv_getDisplayName ucnv_getFromUCallBack ucnv_getInvalidUChars ucnv_getToUCallBack
            ucnv_getUnicodeSet ucnv_isAmbiguous ucnv_openPackage ucnv_openStandardNames
            ucnv_safeClone ucnv_setSubstString ucnvsel_openFromSerialized ucol_setText
            ucol_strcollIter ucol_tertiaryOrder udat_getNumberFormatForField udat_setNumberFormat
        """,
        "globalization_icu_converter_extended_and_collation_extended_surface": """
            UCNV_FROM_U_CALLBACK_ESCAPE UCNV_FROM_U_CALLBACK_SKIP UCNV_FROM_U_CALLBACK_STOP UCNV_FROM_U_CALLBACK_SUBSTITUTE
            UCNV_TO_U_CALLBACK_ESCAPE UCNV_TO_U_CALLBACK_SKIP UCNV_TO_U_CALLBACK_STOP UCNV_TO_U_CALLBACK_SUBSTITUTE
            u_strCompareIter ubidi_setClassCallback ucnv_cbFromUWriteBytes ucnv_cbFromUWriteSub
            ucnv_cbFromUWriteUChars ucnv_cbToUWriteSub ucnv_cbToUWriteUChars ucnv_compareNames
            ucnv_detectUnicodeSignature ucnv_flushCache ucnv_fromAlgorithmic ucnv_fromUChars
            ucnv_getCanonicalName ucnv_setFromUCallBack ucnv_setToUCallBack ucnv_toAlgorithmic
            ucnv_toUChars ucol_closeElements ucol_equal ucol_getKeywords
            ucol_getMaxExpansion ucol_getMaxVariable ucol_getOffset ucol_getUCAVersion
            ucol_greater ucol_greaterOrEqual ucol_keyHashCode ucol_next
            ucol_nextSortKeyPart ucol_openBinary ucol_openElements ucol_previous
            ucol_primaryOrder ucol_reset ucol_secondaryOrder ucol_setMaxVariable
            ucol_setOffset unorm2_getInstance uregex_find64 uregex_groupNumberFromCName
            uregex_groupNumberFromName uregex_openUText uregex_reset64 ures_getBinary
            ures_getInt ures_getIntVector ures_getUInt ures_getUTF8String
            ures_getUTF8StringByIndex ures_getUTF8StringByKey usearch_setBreakIterator uset_applyPattern
            uset_containsAllCodePoints uspoof_getAllowedLocales
        """,
        "globalization_icu_converter_surface": """
            ucnv_close ucnv_convert ucnv_convertEx ucnv_countAliases
            ucnv_countAvailable ucnv_countStandards ucnv_fixFileSeparator ucnv_fromUCountPending
            ucnv_fromUnicode ucnv_getAlias ucnv_getAliases ucnv_getAvailableName
            ucnv_getCCSID ucnv_getDefaultName ucnv_getInvalidChars ucnv_getMaxCharSize
            ucnv_getMinCharSize ucnv_getName ucnv_getNextUChar ucnv_getPlatform
            ucnv_getStandard ucnv_getStandardName ucnv_getStarters ucnv_getSubstChars
            ucnv_getType ucnv_isFixedWidth ucnv_open ucnv_openAllNames
            ucnv_openCCSID ucnv_openU ucnv_reset ucnv_resetFromUnicode
            ucnv_resetToUnicode ucnv_setDefaultName ucnv_setFallback ucnv_setSubstChars
            ucnv_toUCountPending ucnv_toUnicode ucnv_usesFallback ucnvsel_close
            ucnvsel_open ucnvsel_selectForString ucnvsel_selectForUTF8 ucnvsel_serialize
            uenum_close uenum_count uenum_next
        """,
        "globalization_icu_datetime_pattern_generator_and_field_positions": """
            ucfpos_constrainCategory ucfpos_constrainField ucfpos_getCategory ucfpos_getField
            ucfpos_getIndexes ucfpos_getInt64IterationContext ucfpos_matchesField ucfpos_reset
            ucfpos_setInt64IterationContext ucfpos_setState udatpg_addPattern udatpg_clone
            udatpg_close udatpg_getAppendItemFormat udatpg_getAppendItemName udatpg_getBaseSkeleton
            udatpg_getBestPattern udatpg_getBestPatternWithOptions udatpg_getDateTimeFormat udatpg_getDecimal
            udatpg_getFieldDisplayName udatpg_getPatternForSkeleton udatpg_getSkeleton udatpg_open
            udatpg_openBaseSkeletons udatpg_openEmpty udatpg_openSkeletons udatpg_replaceFieldTypes
            udatpg_replaceFieldTypesWithOptions udatpg_setAppendItemFormat udatpg_setAppendItemName udatpg_setDateTimeFormat
            udatpg_setDecimal
        """,
        "globalization_icu_fluent_number_and_range_surface": """
            ufieldpositer_close ufieldpositer_next ufieldpositer_open unum_formatDoubleForFields
            unum_formatUFormattable unum_parseToUFormattable unumf_close unumf_closeResult
            unumf_formatDecimal unumf_formatDouble unumf_formatInt unumf_openForSkeletonAndLocale
            unumf_openForSkeletonAndLocaleWithError unumf_openResult unumf_resultAsValue unumf_resultGetAllFieldPositions
            unumf_resultNextFieldPosition unumf_resultToString
        """,
        "globalization_icu_locale_displaynames_and_regions": """
            uldn_close uldn_getContext uldn_getDialectHandling uldn_getLocale
            uldn_keyDisplayName uldn_keyValueDisplayName uldn_languageDisplayName uldn_localeDisplayName
            uldn_open uldn_openForContext uldn_regionDisplayName uldn_scriptCodeDisplayName
            uldn_scriptDisplayName uldn_variantDisplayName uloc_acceptLanguage uloc_acceptLanguageFromHTTP
            uloc_addLikelySubtags uloc_canonicalize uloc_countAvailable uloc_forLanguageTag
            uloc_getAvailable uloc_getBaseName uloc_getCharacterOrientation uloc_getCountry
            uloc_getDefault uloc_getDisplayCountry uloc_getDisplayKeyword uloc_getDisplayKeywordValue
            uloc_getDisplayLanguage uloc_getDisplayName uloc_getDisplayScript uloc_getDisplayVariant
            uloc_getISO3Country uloc_getISO3Language uloc_getISOCountries uloc_getISOLanguages
            uloc_getKeywordValue uloc_getLCID uloc_getLanguage uloc_getLineOrientation
            uloc_getLocaleForLCID uloc_getName uloc_getParent uloc_getScript
            uloc_getVariant uloc_isRightToLeft uloc_minimizeSubtags uloc_openAvailableByType
            uloc_openKeywords uloc_setDefault uloc_setKeywordValue uloc_toLanguageTag
            uloc_toLegacyKey uloc_toLegacyType uloc_toUnicodeLocaleKey uloc_toUnicodeLocaleType
            uregion_areEqual uregion_contains uregion_getAvailable uregion_getContainedRegions
            uregion_getContainedRegionsOfType uregion_getContainingRegion uregion_getContainingRegionOfType uregion_getNumericCode
            uregion_getPreferredValues uregion_getRegionCode uregion_getRegionFromCode uregion_getRegionFromNumericCode
            uregion_getType
        """,
        "globalization_icu_message_catalog_properties_and_timescales": """
            u_UCharsToChars u_austrcpy u_austrncpy u_catclose
            u_catgets u_catopen u_forDigit u_formatMessage
            u_formatMessageWithError u_getBinaryPropertySet u_getDataVersion u_getFC_NFKC_Closure
            u_getIntPropertyMap u_getUnicodeVersion u_parseMessage u_shapeArabic
            u_uastrcpy u_uastrncpy u_versionFromUString u_vformatMessage
            u_vparseMessage ucpmap_get ucpmap_getRange uiter_current32
            uiter_getState uiter_next32 uiter_previous32 uiter_setState
            uiter_setString uiter_setUTF16BE uiter_setUTF8 umsg_applyPattern
            umsg_autoQuoteApostrophe umsg_clone umsg_close umsg_format
            umsg_getLocale umsg_open umsg_parse umsg_setLocale
            umsg_toPattern utmscale_fromInt64 utmscale_getTimeScaleValue utmscale_toInt64
        """,
        "globalization_icu_normalization_and_bidi_surface": """
            ubidi_close ubidi_countParagraphs ubidi_countRuns ubidi_getBaseDirection
            ubidi_getClassCallback ubidi_getCustomizedClass ubidi_getDirection ubidi_getLength
            ubidi_getLevelAt ubidi_getLevels ubidi_getLogicalIndex ubidi_getLogicalMap
            ubidi_getLogicalRun ubidi_getParaLevel ubidi_getParagraph ubidi_getParagraphByIndex
            ubidi_getProcessedLength ubidi_getReorderingMode ubidi_getReorderingOptions ubidi_getResultLength
            ubidi_getText ubidi_getVisualIndex ubidi_getVisualMap ubidi_getVisualRun
            ubidi_invertMap ubidi_isInverse ubidi_isOrderParagraphsLTR ubidi_open
            ubidi_openSized ubidi_orderParagraphsLTR ubidi_reorderLogical ubidi_reorderVisual
            ubidi_setContext ubidi_setInverse ubidi_setLine ubidi_setPara
            ubidi_setReorderingMode ubidi_setReorderingOptions ubidi_writeReordered ubidi_writeReverse
            ubiditransform_close ubiditransform_open ubiditransform_transform unorm2_append
            unorm2_close unorm2_composePair unorm2_getCombiningClass unorm2_getDecomposition
            unorm2_getNFCInstance unorm2_getNFDInstance unorm2_getNFKCCasefoldInstance unorm2_getNFKCInstance
            unorm2_getNFKDInstance unorm2_getRawDecomposition unorm2_hasBoundaryAfter unorm2_hasBoundaryBefore
            unorm2_isInert unorm2_isNormalized unorm2_normalize unorm2_normalizeSecondAndAppend
            unorm2_openFiltered unorm2_quickCheck unorm2_spanQuickCheckYes unorm_compare
            uset_complement uset_complementAll uset_complementAllCodePoints uset_complementRange
            uset_complementString uset_getRangeCount uset_hasStrings uset_open
            uset_remove uset_removeAll uset_removeAllCodePoints uset_retain
            uset_retainAll uset_retainAllCodePoints uset_retainString
        """,
        "globalization_icu_number_format_surface": """
            ucurr_countCurrencies ucurr_forLocale ucurr_forLocaleAndDate ucurr_getDefaultFractionDigits
            ucurr_getDefaultFractionDigitsForUsage ucurr_getKeywordValuesForLocale ucurr_getName ucurr_getNumericCode
            ucurr_getPluralName ucurr_getRoundingIncrement ucurr_getRoundingIncrementForUsage ucurr_isAvailable
            ucurr_openISOCurrencies ucurr_register ucurr_unregister unum_applyPattern
            unum_clone unum_close unum_countAvailable unum_format
            unum_formatDecimal unum_formatDouble unum_formatDoubleCurrency unum_formatInt64
            unum_getAttribute unum_getAvailable unum_getContext unum_getDoubleAttribute
            unum_getLocaleByType unum_getSymbol unum_getTextAttribute unum_open
            unum_parse unum_parseDecimal unum_parseDouble unum_parseDoubleCurrency
            unum_parseInt64 unum_setAttribute unum_setContext unum_setDoubleAttribute
            unum_setSymbol unum_setTextAttribute unum_toPattern unumf_resultToDecimalNumber
            unumrf_close unumrf_closeResult unumrf_formatDecimalRange unumrf_formatDoubleRange
            unumrf_openForSkeletonWithCollapseAndIdentityFallback unumrf_openResult unumrf_resultAsValue unumrf_resultGetFirstDecimalNumber
            unumrf_resultGetIdentityResult unumrf_resultGetSecondDecimalNumber unumsys_close unumsys_getDescription
            unumsys_getName unumsys_getRadix unumsys_isAlgorithmic unumsys_open
            unumsys_openAvailableNames unumsys_openByName
        """,
        "globalization_icu_regex_surface": """
            uregex_appendReplacement uregex_appendTail uregex_clone uregex_close
            uregex_end uregex_end64 uregex_find uregex_findNext
            uregex_flags uregex_getFindProgressCallback uregex_getMatchCallback uregex_getStackLimit
            uregex_getText uregex_getTimeLimit uregex_getUText uregex_group
            uregex_groupCount uregex_hasAnchoringBounds uregex_hasTransparentBounds uregex_hitEnd
            uregex_lookingAt uregex_lookingAt64 uregex_matches uregex_matches64
            uregex_open uregex_openC uregex_pattern uregex_regionEnd
            uregex_regionEnd64 uregex_regionStart uregex_regionStart64 uregex_replaceAll
            uregex_replaceFirst uregex_requireEnd uregex_reset uregex_setFindProgressCallback
            uregex_setMatchCallback uregex_setRegion uregex_setRegion64 uregex_setRegionAndStart
            uregex_setStackLimit uregex_setText uregex_setTimeLimit uregex_split
            uregex_start uregex_start64 uregex_useAnchoringBounds uregex_useTransparentBounds
            utext_close
        """,
        "globalization_icu_resources_localedata_and_listfmt": """
            ulistfmt_close ulistfmt_closeResult ulistfmt_format ulistfmt_formatStringsToResult
            ulistfmt_open ulistfmt_openForType ulistfmt_openResult ulistfmt_resultAsValue
            ulocdata_close ulocdata_getCLDRVersion ulocdata_getDelimiter ulocdata_getExemplarSet
            ulocdata_getLocaleDisplayPattern ulocdata_getLocaleSeparator ulocdata_getMeasurementSystem ulocdata_getNoSubstitute
            ulocdata_getPaperSize ulocdata_open ulocdata_setNoSubstitute ures_close
            ures_getByIndex ures_getByKey ures_getKey ures_getLocaleByType
            ures_getNextResource ures_getNextString ures_getSize ures_getString
            ures_getStringByIndex ures_getStringByKey ures_getType ures_getVersion
            ures_hasNext ures_open ures_openAvailableLocales ures_openDirect
            ures_openU ures_resetIterator uset_close uset_contains
            uset_size
        """,
        "globalization_icu_spoof_idna_and_utext_regex_surface": """
            ubrk_clone uidna_close uidna_labelToASCII uidna_labelToASCII_UTF8
            uidna_labelToUnicode uidna_labelToUnicodeUTF8 uidna_nameToASCII uidna_nameToASCII_UTF8
            uidna_nameToUnicode uidna_nameToUnicodeUTF8 uidna_openUTS46 uregex_appendReplacementUText
            uregex_appendTailUText uregex_groupUText uregex_patternUText uregex_refreshUText
            uregex_replaceAllUText uregex_replaceFirstUText uregex_setUText uregex_splitUText
            uspoof_areConfusable uspoof_areConfusableUTF8 uspoof_check uspoof_check2
            uspoof_check2UTF8 uspoof_checkUTF8 uspoof_clone uspoof_close
            uspoof_closeCheckResult uspoof_getAllowedChars uspoof_getCheckResultChecks uspoof_getCheckResultNumerics
            uspoof_getCheckResultRestrictionLevel uspoof_getChecks uspoof_getInclusionSet uspoof_getRecommendedSet
            uspoof_getRestrictionLevel uspoof_getSkeleton uspoof_getSkeletonUTF8 uspoof_open
            uspoof_openCheckResult uspoof_openFromSerialized uspoof_openFromSource uspoof_serialize
            uspoof_setAllowedChars uspoof_setAllowedLocales uspoof_setChecks uspoof_setRestrictionLevel
        """,
        "globalization_icu_string_and_memory_surface": """
            u_charAge u_charDigitValue u_charDirection u_charFromName
            u_charName u_charType u_cleanup u_countChar32
            u_digit u_errorName u_foldCase u_getBidiPairedBracket
            u_getCombiningClass u_getIntPropertyMaxValue u_getIntPropertyMinValue u_getIntPropertyValue
            u_getNumericValue u_getPropertyEnum u_getPropertyName u_getPropertyValueEnum
            u_getPropertyValueName u_getVersion u_hasBinaryProperty u_init
            u_isIDIgnorable u_isIDPart u_isIDStart u_isJavaIDPart
            u_isJavaIDStart u_isMirrored u_isUAlphabetic u_isWhitespace
            u_isalnum u_isalpha u_isbase u_isblank
            u_iscntrl u_isdefined u_isdigit u_isgraph
            u_islower u_isprint u_ispunct u_isspace
            u_isupper u_isxdigit u_memcasecmp u_memchr
            u_memcmp u_memcmpCodePointOrder u_memcpy u_memmove
            u_memrchr u_memset u_strCaseCompare u_strCompare
            u_strFindFirst u_strFindLast u_strFoldCase u_strFromUTF32
            u_strFromUTF8 u_strHasMoreChar32Than u_strToLower u_strToTitle
            u_strToUTF32 u_strToUTF8 u_strToUpper u_strcasecmp
            u_strcat u_strchr u_strchr32 u_strcmp
            u_strcmpCodePointOrder u_strcpy u_strcspn u_strlen
            u_strncasecmp u_strncat u_strncmp u_strncpy
            u_strpbrk u_strrchr u_strrchr32 u_strrstr
            u_strspn u_strstr u_strtok_r u_tolower
            u_totitle u_toupper u_versionFromString u_versionToString
        """,
        "globalization_icu_string_extended_and_bytelevel_surface": """
            u_charMirror u_charsToUChars u_enumCharNames u_enumCharTypes
            u_isISOControl u_isJavaSpaceChar u_isULowercase u_isUUppercase
            u_isUWhiteSpace u_istitle u_memchr32 u_memrchr32
            u_setMemoryFunctions u_strFromJavaModifiedUTF8WithSub u_strFromUTF32WithSub u_strFromUTF8Lenient
            u_strFromUTF8WithSub u_strFromWCS u_strToJavaModifiedUTF8 u_strToUTF32WithSub
            u_strToUTF8WithSub u_strToWCS u_strncmpCodePointOrder u_unescape
            u_unescapeAt utf8_appendCharSafeBody utf8_back1SafeBody utf8_nextCharSafeBody
            utf8_prevCharSafeBody
        """,
        "globalization_icu_uset_script_and_detection_surface": """
            ublock_getCode ucptrie_close ucptrie_get ucptrie_getRange
            ucptrie_getType ucptrie_getValueWidth ucptrie_internalSmallIndex ucptrie_internalSmallU8Index
            ucptrie_internalU8PrevIndex ucptrie_openFromBinary ucptrie_toBinary ucsdet_close
            ucsdet_detect ucsdet_detectAll ucsdet_enableInputFilter ucsdet_getAllDetectableCharsets
            ucsdet_getConfidence ucsdet_getLanguage ucsdet_getName ucsdet_getUChars
            ucsdet_isInputFilterEnabled ucsdet_open ucsdet_setDeclaredEncoding ucsdet_setText
            umutablecptrie_buildImmutable umutablecptrie_clone umutablecptrie_close umutablecptrie_fromUCPMap
            umutablecptrie_fromUCPTrie umutablecptrie_get umutablecptrie_getRange umutablecptrie_open
            umutablecptrie_set umutablecptrie_setRange uscript_breaksBetweenLetters uscript_getCode
            uscript_getName uscript_getSampleString uscript_getScript uscript_getScriptExtensions
            uscript_getShortName uscript_getUsage uscript_hasScript uscript_isCased
            uscript_isRightToLeft uset_add uset_addAll uset_addAllCodePoints
            uset_addRange uset_addString uset_applyIntPropertyValue uset_applyPropertyAlias
            uset_charAt uset_clear uset_clone uset_cloneAsThawed
            uset_closeOver uset_compact uset_containsAll uset_containsNone
            uset_containsRange uset_containsSome uset_containsString uset_equals
            uset_freeze uset_getItem uset_getItemCount uset_getSerializedRange
            uset_getSerializedRangeCount uset_getSerializedSet uset_indexOf uset_isEmpty
            uset_isFrozen uset_openEmpty uset_openPattern uset_openPatternOptions
            uset_removeAllStrings uset_removeRange uset_removeString uset_resemblesPattern
            uset_serialize uset_serializedContains uset_set uset_setSerializedToOne
            uset_span uset_spanBack uset_spanBackUTF8 uset_spanUTF8
            uset_toPattern
        """,
        "globalization_icu_utext_full_surface": """
            utext_char32At utext_clone utext_copy utext_current32
            utext_equals utext_extract utext_freeze utext_getNativeIndex
            utext_getPreviousNativeIndex utext_hasMetaData utext_isLengthExpensive utext_isWritable
            utext_moveIndex32 utext_nativeLength utext_next32 utext_next32From
            utext_openUChars utext_openUTF8 utext_previous32 utext_previous32From
            utext_replace utext_setNativeIndex utext_setup
        """,
        "globalization_nls_calendar_geo_and_enums": """
            AdjustCalendarDate ConvertCalDateTimeToSystemTime ConvertSystemTimeToCalDateTime EnumCalendarInfoA
            EnumCalendarInfoExA EnumCalendarInfoExEx EnumCalendarInfoExW EnumCalendarInfoW
            EnumDateFormatsA EnumDateFormatsExA EnumDateFormatsExEx EnumDateFormatsExW
            EnumDateFormatsW EnumLanguageGroupLocalesA EnumLanguageGroupLocalesW EnumSystemCodePagesA
            EnumSystemCodePagesW EnumSystemGeoID EnumSystemGeoNames EnumSystemLanguageGroupsA
            EnumSystemLanguageGroupsW EnumSystemLocalesA EnumSystemLocalesEx EnumSystemLocalesW
            EnumTimeFormatsA EnumTimeFormatsEx EnumTimeFormatsW EnumUILanguagesA
            EnumUILanguagesW GetCalendarDateFormatEx GetCalendarInfoA GetCalendarInfoEx
            GetCalendarInfoW GetCalendarSupportedDateRange GetGeoInfoA GetGeoInfoEx
            GetGeoInfoW GetUserDefaultGeoName GetUserGeoID IsCalendarLeapYear
            IsValidLanguageGroup RestoreThreadPreferredUILanguages SetCalendarInfoA SetCalendarInfoW
            SetUserGeoID SetUserGeoName UpdateCalendarDayOfWeek
        """,
        "globalization_nls_codepages_and_conversion": """
            GetACP GetCPInfo GetCPInfoExA GetCPInfoExW
            GetOEMCP IsDBCSLeadByte IsDBCSLeadByteEx IsValidCodePage
            MultiByteToWideChar TranslateCharsetInfo WideCharToMultiByte
        """,
        "globalization_nls_comparison_mapping_and_string_types": """
            CompareStringA CompareStringEx CompareStringOrdinal CompareStringW
            FindNLSString FindNLSStringEx FindStringOrdinal FoldStringW
            GetStringTypeA GetStringTypeExA GetStringTypeExW GetStringTypeW
            IsNLSDefinedString IsNormalizedString LCMapStringA LCMapStringEx
            LCMapStringW NormalizeString
        """,
        "globalization_nls_formatting_surface": """
            GetCurrencyFormatA GetCurrencyFormatEx GetCurrencyFormatW GetDateFormatA
            GetDateFormatEx GetDateFormatW GetDurationFormat GetDurationFormatEx
            GetNumberFormatA GetNumberFormatEx GetNumberFormatW GetTimeFormatA
            GetTimeFormatEx GetTimeFormatW
        """,
        "globalization_nls_locale_identity_and_info": """
            ConvertDefaultLocale GetLocaleInfoA GetLocaleInfoEx GetLocaleInfoW
            GetSystemDefaultLCID GetSystemDefaultLangID GetSystemDefaultLocaleName GetSystemDefaultUILanguage
            GetThreadLocale GetThreadUILanguage GetUserDefaultLCID GetUserDefaultLangID
            GetUserDefaultLocaleName GetUserDefaultUILanguage IsValidLocale IsValidLocaleName
            LCIDToLocaleName LocaleNameToLCID ResolveLocaleName SetLocaleInfoA
            SetLocaleInfoW SetThreadLocale SetThreadUILanguage
        """,
        "globalization_nls_trace_valist_and_hdc_remainder": """
            GetTextCharset GetTextCharsetInfo u_parseMessageWithError u_vformatMessageWithError
            u_vparseMessageWithError ucal_getTimeZoneOffsetFromLocal udatpg_getDefaultHourCycle udtitvfmt_format
            udtitvfmt_formatToResult udtitvfmt_getContext udtitvfmt_setContext umsg_vformat
            umsg_vparse uplrules_selectFormatted utrace_format utrace_functionName
            utrace_getFunctions utrace_getLevel utrace_setFunctions utrace_setLevel
            utrace_vformat
        """,
        "globalization_nls_uilanguages_versions_scripts_and_misc_win32": """
            FoldStringA GetDistanceOfClosestLanguageInList GetFileMUIInfo GetFileMUIPath
            GetNLSVersion GetNLSVersionEx GetProcessPreferredUILanguages GetStringScripts
            GetSystemPreferredUILanguages GetThreadPreferredUILanguages GetUILanguageInfo GetUserPreferredUILanguages
            IdnToAscii IdnToNameprepUnicode IdnToUnicode IsTextUnicode
            IsValidNLSVersion IsWellFormedTag MappingDoAction MappingFreePropertyBag
            MappingFreeServices MappingGetServices MappingRecognizeText NotifyUILanguageChange
            SetProcessPreferredUILanguages SetThreadPreferredUILanguages SetThreadPreferredUILanguages2 VerifyScripts
            lstrcatA lstrcatW lstrcmpA lstrcmpW
            lstrcmpiA lstrcmpiW lstrcpyA lstrcpyW
            lstrcpynA lstrcpynW lstrlenA lstrlenW
        """,
        "globalization_uniscribe_core_shaping_pipeline": """
            ScriptApplyDigitSubstitution ScriptApplyLogicalWidth ScriptBreak ScriptCPtoX
            ScriptCacheGetHeight ScriptFreeCache ScriptGetCMap ScriptGetFontAlternateGlyphs
            ScriptGetFontFeatureTags ScriptGetFontLanguageTags ScriptGetFontProperties ScriptGetFontScriptTags
            ScriptGetGlyphABCWidth ScriptGetLogicalWidths ScriptGetProperties ScriptIsComplex
            ScriptItemize ScriptItemizeOpenType ScriptJustify ScriptLayout
            ScriptPlace ScriptPlaceOpenType ScriptPositionSingleGlyph ScriptRecordDigitSubstitution
            ScriptShape ScriptShapeOpenType ScriptSubstituteSingleGlyph ScriptTextOut
            ScriptXtoCP
        """,
        "globalization_uniscribe_scriptstring_pipeline": """
            ScriptStringAnalyse ScriptStringCPtoX ScriptStringFree ScriptStringGetLogicalWidths
            ScriptStringGetOrder ScriptStringOut ScriptStringValidate ScriptStringXtoCP
            ScriptString_pLogAttr ScriptString_pSize ScriptString_pcOutChars
        """,
    },
    "tests/windows_debug_api.rs": {
        "debug_context_capture_and_xstate_surface": """
            CopyContext GetEnabledXStateFeatures GetThreadContext GetXStateFeaturesMask
            InitializeContext InitializeContext2 LocateXStateFeature RtlCaptureContext
            RtlCaptureContext2 RtlCaptureStackBackTrace RtlLookupFunctionEntry RtlPcToFileHeader
            SetThreadContext SetXStateFeaturesMask Wow64GetThreadContext Wow64SetThreadContext
        """,
        "debug_enum_tree_userdump_and_image_mutation_surface": """
            DbgHelpCreateUserDump DbgHelpCreateUserDumpW EnumDirTree EnumDirTreeW
            EnumerateLoadedModules EnumerateLoadedModules64 EnumerateLoadedModulesEx
            EnumerateLoadedModulesExW EnumerateLoadedModulesW64 ImageAddCertificate
            ImageRemoveCertificate SetImageConfigInformation UpdateDebugInfoFileEx
        """,
        "debug_file_search_checksum_and_misc_surface": """
            FindDebugInfoFile FindDebugInfoFileEx FindDebugInfoFileExW FindExecutableImage
            FindExecutableImageEx FindExecutableImageExW FindFileInPath FindFileInSearchPath
            MakeSureDirectoryPathExists MapFileAndCheckSumA MapFileAndCheckSumW
            RangeMapAddPeImageSections RangeMapCreate RangeMapFree RangeMapRead RangeMapRemove
            RangeMapWrite RemoveInvalidModuleList ReportSymbolLoadSummary SearchTreeForFile
            SearchTreeForFileW SetCheckUserInterruptShared TerminateProcessOnMemoryExhaustion
        """,
        "debug_genuine_debug_event_loop_on_a_child_process": """
            ContinueDebugEvent DebugActiveProcess DebugActiveProcessStop DebugBreak
            DebugBreakProcess DebugSetProcessKillOnExit WaitForDebugEvent WaitForDebugEventEx
        """,
        "debug_imagehlp_loaded_image_and_certificate_surface": """
            BindImage BindImageEx CheckSumMappedFile GetImageConfigInformation
            GetImageUnusedHeaderBytes ImageDirectoryEntryToData ImageDirectoryEntryToDataEx
            ImageEnumerateCertificates ImageGetCertificateData ImageGetCertificateHeader
            ImageGetDigestStream ImageLoad ImageNtHeader ImageRvaToSection ImageRvaToVa ImageUnload
            ImagehlpApiVersion ImagehlpApiVersionEx MapAndLoad ReBaseImage ReBaseImage64
            TouchFileTimes UnMapAndLoad UpdateDebugInfoFile
        """,
        "debug_minidump_stackwalk_and_enum_surface": """
            MiniDumpReadDumpStream MiniDumpWriteDump StackWalk StackWalk2 StackWalk64 StackWalkEx
        """,
        "debug_output_error_modes_and_misc_machine_reads": """
            Beep CheckRemoteDebuggerPresent FlushInstructionCache FormatMessageA FormatMessageW
            GetErrorMode GetThreadErrorMode GetTimestampForLoadedLibrary IsDebuggerPresent
            MessageBeep OutputDebugStringA OutputDebugStringW ReadProcessMemory SetErrorMode
            SetThreadErrorMode SetUnhandledExceptionFilter UnhandledExceptionFilter
            WriteProcessMemory
        """,
        "debug_rtl_pointer_encoding_and_function_tables": """
            DecodePointer DecodeRemotePointer DecodeSystemPointer EncodePointer EncodeRemotePointer
            EncodeSystemPointer RtlAddFunctionTable RtlAddGrowableFunctionTable
            RtlDeleteFunctionTable RtlDeleteGrowableFunctionTable RtlGrowFunctionTable
            RtlInstallFunctionTableCallback
        """,
        "debug_rtl_unwind_and_termination_surface": """
            FatalAppExitA FatalAppExitW FatalExit RaiseFailFastException RtlRestoreContext RtlUnwind
            RtlUnwindEx RtlVirtualUnwind RtlVirtualUnwind2
        """,
        "debug_sym_source_srv_and_misc_surface": """
            SymAddSourceStream SymAddSourceStreamW SymEnumLines SymEnumLinesW SymEnumProcesses
            SymEnumSourceFileTokens SymEnumSourceFiles SymEnumSourceFilesW SymEnumSourceLines
            SymEnumSourceLinesW SymEnumerateModulesW64 SymGetFileLineOffsets64 SymGetHomeDirectory
            SymGetHomeDirectoryW SymGetSourceFile SymGetSourceFileFromToken
            SymGetSourceFileFromTokenW SymGetSourceFileToken SymGetSourceFileW
            SymGetSourceVarFromToken SymGetSourceVarFromTokenW SymSetHomeDirectory
            SymSetHomeDirectoryW SymSrvDeltaName SymSrvDeltaNameW SymSrvGetFileIndexInfo
            SymSrvGetFileIndexInfoW SymSrvGetFileIndexString SymSrvGetFileIndexStringW
            SymSrvGetFileIndexes SymSrvGetFileIndexesW SymSrvGetSupplement SymSrvGetSupplementW
            SymSrvIsStore SymSrvIsStoreW SymSrvStoreFile SymSrvStoreFileW SymSrvStoreSupplement
            SymSrvStoreSupplementW SymUnDName SymUnDName64
        """,
        "debug_sym_symbol_enum_and_lookup_surface": """
            SymAddSymbol SymAddSymbolW SymAddrIncludeInlineTrace SymCompareInlineTrace
            SymDeleteSymbol SymDeleteSymbolW SymEnumSym SymEnumSymbols SymEnumSymbolsEx
            SymEnumSymbolsExW SymEnumSymbolsForAddr SymEnumSymbolsForAddrW SymEnumSymbolsW
            SymEnumTypes SymEnumTypesByName SymEnumTypesByNameW SymFromAddr SymFromAddrW SymFromName
            SymGetLineFromAddr SymGetLineFromAddr64 SymGetLineFromName SymGetLineFromName64
            SymGetLineNext SymGetLineNext64 SymGetLinePrev SymGetLinePrev64 SymGetTypeFromName
            SymGetTypeInfo SymMatchString SymMatchStringW SymQueryInlineTrace SymSearch SymSearchW
        """,
        "debug_sym_wide_variants_and_scope_surface": """
            SymAddSourceStreamA SymEnumTypesW SymEnumerateSymbols SymEnumerateSymbols64
            SymEnumerateSymbolsW SymEnumerateSymbolsW64 SymFindDebugInfoFile SymFindDebugInfoFileW
            SymFindExecutableImage SymFindExecutableImageW SymFindFileInPath SymFindFileInPathW
            SymFromIndex SymFromIndexW SymFromInlineContext SymFromInlineContextW SymFromNameW
            SymFromToken SymFromTokenW SymFunctionTableAccess SymFunctionTableAccess64
            SymFunctionTableAccess64AccessRoutines SymGetExtendedOption SymGetLineFromAddrW64
            SymGetLineFromInlineContext SymGetLineFromInlineContextW SymGetLineFromNameW64
            SymGetLineNextW64 SymGetLinePrevW64 SymGetModuleInfoW SymGetModuleInfoW64 SymGetOmaps
            SymGetParentWindow SymGetScope SymGetScopeW SymGetSearchPathW SymGetSourceFileChecksum
            SymGetSourceFileChecksumW SymGetSourceFileFromTokenByTokenName
            SymGetSourceFileFromTokenByTokenNameW SymGetSourceFileTokenByTokenName
            SymGetSourceFileTokenByTokenNameW SymGetSourceFileTokenW SymGetSymFromAddr
            SymGetSymFromAddr64 SymGetSymFromName SymGetSymFromName64 SymGetSymNext SymGetSymNext64
            SymGetSymPrev SymGetSymPrev64 SymGetSymbolFile SymGetSymbolFileW SymGetTypeFromNameW
            SymGetTypeInfoEx SymGetUnwindInfo SymInitializeW SymLoadModule64 SymLoadModuleExW
            SymMatchFileName SymMatchFileNameW SymMatchStringA SymNext SymNextW SymPrev SymPrevW
            SymRefreshModuleList SymRegisterCallback SymRegisterCallback64 SymRegisterCallbackW64
            SymRegisterFunctionEntryCallback SymRegisterFunctionEntryCallback64 SymSetContext
            SymSetExtendedOption SymSetParentWindow SymSetScopeFromAddr SymSetScopeFromIndex
            SymSetScopeFromInlineContext SymSetSearchPathW
        """,
        "debug_syminitialize_lifecycle_and_module_surface": """
            SymCleanup SymEnumerateModules SymEnumerateModules64 SymGetModuleBase SymGetModuleBase64
            SymGetModuleInfo SymGetModuleInfo64 SymGetOptions SymGetSearchPath SymInitialize
            SymLoadModule SymLoadModuleEx SymSetOptions SymSetSearchPath SymUnloadModule
            SymUnloadModule64
        """,
        "debug_vectored_handlers_genuinely_catch_raised_exceptions": """
            AddVectoredContinueHandler AddVectoredExceptionHandler RaiseException
            RemoveVectoredContinueHandler RemoveVectoredExceptionHandler RtlRaiseException
        """,
        "debug_waitchain_and_selector_and_symloaderror_surface": """
            CloseThreadWaitChainSession GetSymLoadError GetThreadSelectorEntry GetThreadWaitChain
            OpenThreadWaitChainSession RegisterWaitChainCOMCallback SetSymLoadError
            UnDecorateSymbolName UnDecorateSymbolNameW Wow64GetThreadSelectorEntry
        """,
    },
    "tests/windows_controls_api.rs": {
        "ctl_dsa_roundtrip_positive": """
            DSA_Create DSA_Destroy DSA_GetItem DSA_InsertItem
        """,
        "ctl_shape_child": """
            CreatePropertySheetPageA CreatePropertySheetPageW DPA_Clone DPA_Search DPA_Sort
            DSA_DeleteAllItems DSA_DeleteItem DSA_GetItemPtr DSA_SetItem DestroyPropertySheetPage
            DrawStatusTextA DrawStatusTextW DrawThemeIcon GetEffectiveClientRect
            PackTouchHitTestingProximityEvaluation PropertySheetA PropertySheetW ShowHideMenuCtl
            Str_SetPtrW
        """,
        "ctl_theme_lifecycle_positive": """
            CloseThemeData OpenThemeData
        """,
        "ctl_v6only_surface_machine_truth": """
            DPA_GetSize DSA_Clone DSA_GetSize DSA_Sort DrawShadowText HIMAGELIST_QueryInterface
            ImageList_CoCreateInstance ImageList_ReadEx ImageList_WriteEx LoadIconMetric
            LoadIconWithScaleDown TaskDialog TaskDialogIndirect
        """,
        "ctl_validation_surface_exact": """
            BufferedPaintClear BufferedPaintSetAlpha BufferedPaintStopAllAnimations BufferedPaintUnInit
            DPA_GetPtrIndex DPA_InsertPtr DPA_LoadStream DPA_SaveStream DrawThemeBackground
            DrawThemeBackgroundEx DrawThemeEdge DrawThemeParentBackground DrawThemeParentBackgroundEx
            DrawThemeText DrawThemeTextEx EnableThemeDialogTexture EndBufferedAnimation EndBufferedPaint
            GetBufferedPaintBits GetBufferedPaintTargetRect GetThemeAnimationProperty
            GetThemeAnimationTransform GetThemeAppProperties GetThemeBackgroundContentRect
            GetThemeBackgroundExtent GetThemeBackgroundRegion GetThemeBitmap GetThemeBool GetThemeColor
            GetThemeDocumentationProperty GetThemeEnumValue GetThemeFilename GetThemeFont GetThemeInt
            GetThemeIntList GetThemeMargins GetThemeMetric GetThemePartSize GetThemePosition
            GetThemePropertyOrigin GetThemeRect GetThemeStream GetThemeString GetThemeSysFont
            GetThemeSysInt GetThemeSysSize GetThemeSysString GetThemeTextExtent GetThemeTextMetrics
            GetThemeTimingFunction GetThemeTransitionDuration HitTestThemeBackground ImageList_Add
            ImageList_AddMasked ImageList_ReplaceIcon LBItemFromPt SetWindowTheme
            SetWindowThemeAttribute
        """,
        "ctl_validation_surface_positional": """
            BeginBufferedAnimation BeginBufferedPaint BeginPanningFeedback BufferedPaintInit
            BufferedPaintRenderAnimation CheckDlgButton CheckRadioButton CreateMappedBitmap
            CreateStatusWindowA CreateStatusWindowW CreateSyntheticPointerDevice CreateToolbarEx
            CreateUpDownControl DPA_Create DPA_CreateEx DPA_DeleteAllPtrs DPA_DeletePtr DPA_Destroy
            DPA_DestroyCallback DPA_EnumCallback DPA_GetPtr DPA_Grow DPA_Merge DPA_SetPtr
            DSA_DestroyCallback DSA_EnumCallback DestroySyntheticPointerDevice DlgDirListA
            DlgDirListComboBoxA DlgDirListComboBoxW DlgDirListW DlgDirSelectComboBoxExA
            DlgDirSelectComboBoxExW DlgDirSelectExA DlgDirSelectExW DrawInsert EnableScrollBar
            EnableTheming EndPanningFeedback EvaluateProximityToPolygon EvaluateProximityToRect
            FlatSB_EnableScrollBar FlatSB_GetScrollInfo FlatSB_GetScrollPos FlatSB_GetScrollProp
            FlatSB_GetScrollRange FlatSB_SetScrollInfo FlatSB_SetScrollPos FlatSB_SetScrollProp
            FlatSB_SetScrollRange FlatSB_ShowScrollBar GetBufferedPaintDC GetBufferedPaintTargetDC
            GetComboBoxInfo GetCurrentThemeName GetListBoxInfo GetMUILanguage GetThemeSysBool
            GetThemeSysColor GetThemeSysColorBrush GetWindowFeedbackSetting GetWindowTheme
            ImageList_BeginDrag ImageList_Copy ImageList_Create ImageList_Destroy ImageList_DragEnter
            ImageList_DragLeave ImageList_DragMove ImageList_DragShowNolock ImageList_Draw
            ImageList_DrawEx ImageList_DrawIndirect ImageList_Duplicate ImageList_EndDrag
            ImageList_GetBkColor ImageList_GetDragImage ImageList_GetIcon ImageList_GetIconSize
            ImageList_GetImageCount ImageList_GetImageInfo ImageList_LoadImageA ImageList_LoadImageW
            ImageList_Merge ImageList_Read ImageList_Remove ImageList_Replace ImageList_SetBkColor
            ImageList_SetDragCursorImage ImageList_SetIconSize ImageList_SetImageCount
            ImageList_SetOverlayImage ImageList_Write InitCommonControls InitCommonControlsEx
            InitMUILanguage InitializeFlatSB IsAppThemed IsCharLowerW IsCompositionActive
            IsDlgButtonChecked IsThemeActive IsThemeBackgroundPartiallyTransparent
            IsThemeDialogTextureEnabled IsThemePartDefined MakeDragList MenuHelp OpenThemeDataEx
            RegisterPointerDeviceNotifications RegisterTouchHitTestingWindow SetScrollInfo SetScrollPos
            SetScrollRange SetThemeAppProperties SetWindowFeedbackSetting ShowScrollBar
            UninitializeFlatSB UpdatePanningFeedback
        """,
    },
    "tests/windows_credentials_api.rs": {
        "cred_domain_target_info_and_sso_surface": """
            CredGetTargetInfoA CredGetTargetInfoW CredReadDomainCredentialsA CredReadDomainCredentialsW CredUICmdLinePromptForCredentialsA
            CredUICmdLinePromptForCredentialsW CredUIConfirmCredentialsA CredUIConfirmCredentialsW CredUIReadSSOCredW CredUIStoreSSOCredW
            CredWriteDomainCredentialsA CredWriteDomainCredentialsW
        """,
        "cred_marshal_protect_pack_and_parse_round_trips": """
            CredGetSessionTypes CredIsMarshaledCredentialA CredIsMarshaledCredentialW CredIsProtectedA CredIsProtectedW
            CredMarshalCredentialA CredMarshalCredentialW CredPackAuthenticationBufferA CredPackAuthenticationBufferW CredProtectA
            CredProtectW CredUIParseUserNameA CredUIParseUserNameW CredUnPackAuthenticationBufferA CredUnPackAuthenticationBufferW
            CredUnmarshalCredentialA CredUnmarshalCredentialW CredUnprotectA CredUnprotectW
        """,
        "cred_store_write_read_rename_delete_round_trips_genuinely": """
            CredDeleteA CredDeleteW CredEnumerateA CredEnumerateW CredFindBestCredentialA
            CredFindBestCredentialW CredFree CredReadA CredReadW CredRenameA
            CredRenameW CredWriteA CredWriteW
        """,
        "credui_dialog_validation_truths": """
            CredUIPromptForCredentialsA CredUIPromptForCredentialsW CredUIPromptForWindowsCredentialsA CredUIPromptForWindowsCredentialsW
        """,
        "key_credential_manager_information_queries": """
            KeyCredentialManagerFreeInformation KeyCredentialManagerGetInformation KeyCredentialManagerGetOperationErrorStates KeyCredentialManagerShowUIOperation
        """,
        "scard_dialog_validation_surface": """
            GetOpenCardNameA GetOpenCardNameW SCardDlgExtendedError SCardUIDlgSelectCardA SCardUIDlgSelectCardW
        """,
        "scard_no_service_validation_truths": """
            SCardAccessStartedEvent SCardAddReaderToGroupA SCardAddReaderToGroupW SCardAudit SCardBeginTransaction
            SCardCancel SCardConnectA SCardConnectW SCardControl SCardDisconnect
            SCardEndTransaction SCardEstablishContext SCardForgetCardTypeA SCardForgetCardTypeW SCardForgetReaderA
            SCardForgetReaderGroupA SCardForgetReaderGroupW SCardForgetReaderW SCardFreeMemory SCardGetAttrib
            SCardGetCardTypeProviderNameA SCardGetCardTypeProviderNameW SCardGetDeviceTypeIdA SCardGetDeviceTypeIdW SCardGetProviderIdA
            SCardGetProviderIdW SCardGetReaderDeviceInstanceIdA SCardGetReaderDeviceInstanceIdW SCardGetReaderIconA SCardGetReaderIconW
            SCardGetStatusChangeA SCardGetStatusChangeW SCardGetTransmitCount SCardIntroduceCardTypeA SCardIntroduceCardTypeW
            SCardIntroduceReaderA SCardIntroduceReaderGroupA SCardIntroduceReaderGroupW SCardIntroduceReaderW SCardIsValidContext
            SCardListCardsA SCardListCardsW SCardListInterfacesA SCardListInterfacesW SCardListReaderGroupsA
            SCardListReaderGroupsW SCardListReadersA SCardListReadersW SCardListReadersWithDeviceInstanceIdA SCardListReadersWithDeviceInstanceIdW
            SCardLocateCardsA SCardLocateCardsByATRA SCardLocateCardsByATRW SCardLocateCardsW SCardReadCacheA
            SCardReadCacheW SCardReconnect SCardReleaseContext SCardReleaseStartedEvent SCardRemoveReaderFromGroupA
            SCardRemoveReaderFromGroupW SCardSetAttrib SCardSetCardTypeProviderNameA SCardSetCardTypeProviderNameW SCardState
            SCardStatusA SCardStatusW SCardTransmit SCardWriteCacheA SCardWriteCacheW
        """,
    },
    "tests/windows_pnp_api.rs": {
        "pnp_shape_child": """
            SwDeviceClose SwDeviceCreate SwDeviceGetLifetime SwDeviceInterfacePropertySet
            SwDeviceInterfaceRegister SwDeviceInterfaceSetState SwDevicePropertySet SwDeviceSetLifetime
        """,
        "pnp_validation_surface_positional": """
            SwMemFree
        """,
    },
    "tests/windows_pointer_api.rs": {
        "pointer_census_and_injection_positive": """
            EnableMouseInPointer GetPointerDevices GetPointerType GetUnpredictedMessagePos
            InitializeTouchInjection InjectSyntheticPointerInput InjectTouchInput
            IsMouseInPointerEnabled
        """,
        "pointer_validation_surface_exact": """
            GetPointerCursorId GetPointerDevice GetPointerDeviceCursors GetPointerDeviceProperties
            GetPointerDeviceRects GetPointerFrameInfo GetPointerFrameInfoHistory GetPointerFramePenInfo
            GetPointerFramePenInfoHistory GetPointerFrameTouchInfo GetPointerFrameTouchInfoHistory
            GetPointerInfo GetPointerInfoHistory GetPointerInputTransform GetPointerPenInfo
            GetPointerPenInfoHistory GetPointerTouchInfo GetPointerTouchInfoHistory
            GetRawPointerDeviceData SkipPointerFrameMessages
        """,
    },
    "tests/windows_msmq_api.rs": {
        "msmq_surface_is_genuinely_absent_on_this_machine": """
            MQADsPathToFormatName MQBeginTransaction MQCloseCursor MQCloseQueue MQCreateCursor
            MQCreateQueue MQDeleteQueue MQFreeMemory MQFreeSecurityContext MQGetMachineProperties
            MQGetOverlappedResult MQGetPrivateComputerInformation MQGetQueueProperties MQGetQueueSecurity MQGetSecurityContext
            MQGetSecurityContextEx MQHandleToFormatName MQInstanceToFormatName MQLocateBegin MQLocateEnd
            MQLocateNext MQMarkMessageRejected MQMgmtAction MQMgmtGetInfo MQMoveMessage
            MQOpenQueue MQPathNameToFormatName MQPurgeQueue MQReceiveMessage MQReceiveMessageByLookupId
            MQRegisterCertificate MQSendMessage MQSetQueueProperties MQSetQueueSecurity
        """,
    },
    "tests/windows_performance_api.rs": {
        "loadperf_and_registry_mutation_surface_validation": """
            BackupPerfRegistryToFileW InstallPerfDllA InstallPerfDllW LoadPerfCounterTextStringsA LoadPerfCounterTextStringsW
            PdhSetDefaultRealTimeDataSource RestorePerfRegistryFromFileW SetServiceAsTrustedA SetServiceAsTrustedW UnloadPerfCounterTextStringsA
            UnloadPerfCounterTextStringsW UpdatePerfNameFilesA UpdatePerfNameFilesW
        """,
        "pdh_dialog_and_selectdatasource_validation_surface": """
            PdhBrowseCountersA PdhBrowseCountersHA PdhBrowseCountersHW PdhBrowseCountersW PdhSelectDataSourceA
            PdhSelectDataSourceW
        """,
        "pdh_enumeration_and_collection_variants_genuinely_execute": """
            PdhAddCounterA PdhAddCounterW PdhAddEnglishCounterA PdhCalculateCounterFromRawValue PdhCollectQueryDataEx
            PdhCollectQueryDataWithTime PdhComputeCounterStatistics PdhConnectMachineA PdhConnectMachineW PdhEnumMachinesA
            PdhEnumMachinesW PdhEnumObjectItemsA PdhEnumObjectItemsW PdhEnumObjectsA PdhEnumObjectsW
            PdhFormatFromRawValue PdhSetQueryTimeRange
        """,
        "pdh_log_write_read_round_trip_genuinely_executes": """
            PdhBindInputDataSourceA PdhBindInputDataSourceW PdhCloseLog PdhEnumMachinesHA PdhEnumMachinesHW
            PdhEnumObjectItemsHA PdhEnumObjectItemsHW PdhEnumObjectsHA PdhEnumObjectsHW PdhExpandWildCardPathHA
            PdhExpandWildCardPathHW PdhGetDataSourceTimeRangeH PdhGetDefaultPerfCounterHA PdhGetDefaultPerfCounterHW PdhGetDefaultPerfObjectHA
            PdhGetDefaultPerfObjectHW PdhGetLogFileSize PdhGetLogSetGUID PdhOpenLogA PdhOpenLogW
            PdhOpenQueryH PdhReadRawLogRecord PdhSetLogSetRunID PdhUpdateLogA PdhUpdateLogFileCatalog
            PdhUpdateLogW
        """,
        "pdh_misc_defaults_arrays_and_validation_surface": """
            PdhCreateSQLTablesA PdhCreateSQLTablesW PdhEnumLogSetNamesA PdhEnumLogSetNamesW PdhExpandCounterPathA
            PdhExpandWildCardPathA PdhExpandWildCardPathW PdhGetCounterInfoA PdhGetCounterTimeBase PdhGetDataSourceTimeRangeA
            PdhGetDataSourceTimeRangeW PdhGetDefaultPerfCounterA PdhGetDefaultPerfCounterW PdhGetDefaultPerfObjectA PdhGetDefaultPerfObjectW
            PdhGetFormattedCounterArrayA PdhGetFormattedCounterArrayW PdhGetRawCounterArrayA PdhGetRawCounterArrayW PdhLookupPerfIndexByNameA
            PdhLookupPerfNameByIndexA PdhMakeCounterPathA PdhParseCounterPathA PdhParseInstanceNameA PdhParseInstanceNameW
            PdhSetCounterScaleFactor PdhValidatePathA PdhValidatePathExA PdhValidatePathExW PdhVerifySQLDBA
            PdhVerifySQLDBW
        """,
        "pdh_path_and_lookup_machinery_genuinely_executes": """
            PdhExpandCounterPathW PdhGetDllVersion PdhLookupPerfIndexByNameW PdhLookupPerfNameByIndexW PdhMakeCounterPathW
            PdhParseCounterPathW PdhValidatePathW
        """,
        "pdh_query_collects_live_counter_data_genuinely": """
            PdhAddEnglishCounterW PdhCloseQuery PdhCollectQueryData PdhGetCounterInfoW PdhGetFormattedCounterValue
            PdhGetRawCounterValue PdhIsRealTimeQuery PdhOpenQueryA PdhOpenQueryW PdhRemoveCounter
        """,
        "perf_provider_consumer_round_trip_genuinely_executes": """
            PerfAddCounters PerfCloseQueryHandle PerfCreateInstance PerfDecrementULongCounterValue PerfDecrementULongLongCounterValue
            PerfDeleteCounters PerfDeleteInstance PerfEnumerateCounterSet PerfEnumerateCounterSetInstances PerfIncrementULongCounterValue
            PerfIncrementULongLongCounterValue PerfOpenQueryHandle PerfQueryCounterData PerfQueryCounterInfo PerfQueryCounterSetRegistrationInfo
            PerfQueryInstance PerfSetCounterRefValue PerfSetCounterSetInfo PerfSetULongCounterValue PerfSetULongLongCounterValue
            PerfStartProvider PerfStartProviderEx PerfStopProvider
        """,
        "qpc_qpf_genuinely_count": """
            QueryPerformanceCounter QueryPerformanceFrequency
        """,
    },
    "tests/windows_errorreporting_api.rs": {
        "wer_fault_and_hang_validation_paths_genuinely_execute": """
            ReportFault WerReportHang
        """,
        "wer_flags_and_store_queries_genuinely_execute": """
            WerFreeString WerGetFlags WerSetFlags WerStoreClose WerStoreGetFirstReportKey
            WerStoreGetNextReportKey WerStoreGetReportCount WerStoreGetSizeOnDisk WerStoreOpen
            WerStorePurge WerStoreQueryReportMetadataV1 WerStoreQueryReportMetadataV2
            WerStoreQueryReportMetadataV3 WerStoreUploadReport
        """,
        "wer_registration_lifecycle_is_genuinely_reversible": """
            AddERExcludedApplicationA AddERExcludedApplicationW WerAddExcludedApplication
            WerRegisterAdditionalProcess WerRegisterAppLocalDump WerRegisterCustomMetadata
            WerRegisterExcludedMemoryBlock WerRegisterFile WerRegisterMemoryBlock
            WerRegisterRuntimeExceptionModule WerRemoveExcludedApplication
            WerUnregisterAdditionalProcess WerUnregisterAppLocalDump WerUnregisterCustomMetadata
            WerUnregisterExcludedMemoryBlock WerUnregisterFile WerUnregisterMemoryBlock
            WerUnregisterRuntimeExceptionModule
        """,
        "wer_report_lifecycle_genuinely_executes": """
            WerReportAddDump WerReportAddFile WerReportCloseHandle WerReportCreate
            WerReportSetParameter WerReportSetUIOption WerReportSubmit
        """,
    },
    "tests/windows_xps_api.rs": {
        "xps_validation_surface_exact": """
            AbortDoc DeviceCapabilitiesA DeviceCapabilitiesW EndDoc EndPage SetAbortProc StartDocA
            StartDocW StartPage
        """,
        "xps_validation_surface_positional": """
            Escape ExtEscape PrintWindow
        """,
    },
    "tests/windows_wsl_api.rs": {
        "wsl_validation_surface_exact": """
            WslConfigureDistribution WslGetDistributionConfiguration WslLaunch WslLaunchInteractive
            WslRegisterDistribution WslUnregisterDistribution
        """,
        "wsl_validation_surface_positional": """
            WslIsDistributionRegistered
        """,
    },
    "tests/windows_fh_api.rs": {
        "fh_shape_child": """
            FhServiceOpenPipe
        """,
        "fh_validation_surface_exact": """
            FhServiceBlockBackup FhServiceClosePipe FhServiceReloadConfiguration FhServiceStartBackup
            FhServiceStopBackup FhServiceUnblockBackup
        """,
    },
    "tests/windows_wsc_api.rs": {
        "wsc_validation_surface_exact": """
            WscGetAntiMalwareUri WscGetSecurityProviderHealth WscQueryAntiMalwareUri
            WscRegisterForChanges WscUnRegisterChanges
        """,
        "wsc_validation_surface_positional": """
            WscRegisterForUserNotifications
        """,
    },
    "tests/windows_imapi_api.rs": {
        "imapi_shape_child": """
            SetAttribIMsgOnIStg
        """,
        "imapi_validation_surface_exact": """
            GetAttribIMsgOnIStg OpenIMsgOnIStg OpenIMsgSession
        """,
        "imapi_validation_surface_positional": """
            CloseIMsgSession MapStorageSCode
        """,
    },
    "tests/windows_dbgext_api.rs": {
        "dbgext_shape_child": """
            CreateDataModelManager DebugCreate DebugCreateEx
        """,
        "dbgext_validation_surface_exact": """
            DebugConnect DebugConnectWide
        """,
    },
    "tests/windows_ual_api.rs": {
        "ual_hostabsent_census": """
            UalInstrument UalRegisterProduct UalStart UalStop
        """,
    },
    "tests/windows_iis_api.rs": {
        "iis_hostabsent_census": """
            GetExtensionVersion GetFilterVersion HttpExtensionProc HttpFilterProc
        """,
    },
    "tests/windows_dtc_api.rs": {
        "dtc_validation_surface_exact": """
            DtcGetTransactionManager DtcGetTransactionManagerC DtcGetTransactionManagerExA
            DtcGetTransactionManagerExW
        """,
    },
    "tests/windows_offfiles_api.rs": {
        "offfiles_validation_surface_exact": """
            OfflineFilesEnable OfflineFilesStart
        """,
        "offfiles_validation_surface_positional": """
            OfflineFilesQueryStatus OfflineFilesQueryStatusEx
        """,
    },
    "tests/windows_idxsrv_api.rs": {
        "idxsrv_validation_surface_exact": """
            BindIFilterFromStorage BindIFilterFromStream LoadIFilter LoadIFilterEx
        """,
    },
    "tests/windows_tsf_api.rs": {
        "tsf_validation_surface_positional": """
            DoMsCtfMonitor InitLocalMsCtfMonitor UninitLocalMsCtfMonitor
        """,
    },
    "tests/windows_oobe_api.rs": {
        "oobe_validation_surface_positional": """
            OOBEComplete RegisterWaitUntilOOBECompleted UnregisterWaitUntilOOBECompleted
        """,
    },
    "tests/windows_sens_api.rs": {
        "sens_validation_surface_positional": """
            IsDestinationReachableA IsDestinationReachableW IsNetworkAlive
        """,
    },
    "tests/windows_devlic_api.rs": {
        "devlic_shape_child": """
            AcquireDeveloperLicense CheckDeveloperLicense
        """,
        "devlic_validation_surface_positional": """
            RemoveDeveloperLicense
        """,
    },
    "tests/windows_licprot_api.rs": {
        "licprot_validation_surface_exact": """
            RegisterLicenseKeyWithExpiration ValidateLicenseKeyProtection
        """,
    },
    "tests/windows_dssec_api.rs": {
        "dssec_validation_surface_exact": """
            DSCreateSecurityPage DSEditSecurity
        """,
    },
    "tests/windows_wnv_api.rs": {
        "wnv_hostabsent_census": """
            WnvOpen WnvRequestNotification
        """,
    },
    "tests/windows_htmlhelp_api.rs": {
        "htmlhelp_shape_child": """
            HtmlHelpA HtmlHelpW
        """,
    },
    "tests/windows_wmimisc_api.rs": {
        "wmi_validation_surface_exact": """
            MI_Application_InitializeV1
        """,
    },
    "tests/windows_appverif_api.rs": {
        "appverif_validation_surface_exact": """
            VerifierEnumerateResource
        """,
    },
    "tests/windows_pddev_api.rs": {
        "pddev_validation_surface": """
            DMProcessConfigXMLFiltered
        """,
    },
    "tests/windows_wdkss_api.rs": {
        "wdkss_crash_candidates_verified": """
            ClfsCloseAndResetLogFile ClfsCloseLogFileObject ClfsCreateLogFile ClfsFinalize
            ClfsInitialize
        """,
        "wdkss_exportabsent_census": """
            HalAcquireDisplayOwnership HalAllocateAdapterChannel HalAllocateCommonBuffer
            HalAllocateCrashDumpRegisters HalAllocateHardwareCounters HalAssignSlotResources
            HalBugCheckSystem HalDmaAllocateCrashDumpRegistersEx HalDmaFreeCrashDumpRegistersEx
            HalFreeCommonBuffer HalFreeHardwareCounters HalGetAdapter HalGetBusData
            HalGetBusDataByOffset HalGetInterruptVector HalMakeBeep HalReadDmaCounter HalSetBusData
            HalSetBusDataByOffset HalTranslateBusAddress IoFlushAdapterBuffers IoFreeAdapterChannel
            IoFreeMapRegisters IoMapTransfer KeFlushWriteBuffer KeQueryPerformanceCounter
            KeStallExecutionProcessor
        """,
        "wdkss_hostabsent_census": """
            PshedAllocateMemory PshedFreeMemory PshedIsSystemWheaEnabled PshedRegisterPlugin
            PshedSynchronizeExecution PshedUnregisterPlugin
        """,
        "wdkss_positional_child": """
            CmGetBoundTransaction CmGetCallbackVersion DbgPrintEx DbgPrintReturnControlC
            DbgQueryDebugFilterState EtwEventEnabled EtwProviderEnabled ExAllocatePool2
            ExCleanupRundownProtectionCacheAware ExGetFirmwareType
            ExInitializeRundownProtectionCacheAwareEx ExIsManufacturingModeEnabled ExIsSoftBoot
            ExNotifyCallback ExSecurePoolValidate FsRtlIsTotalDeviceFailure IoAllocateErrorLogEntry
            IoGetConfigurationInformation IoGetDmaAdapter IoGetFileObjectGenericMapping
            IoGetSfioStreamIdentifier IoInitializeRemoveLockEx IoIsValidIrpStatus
            IoIsWdmVersionAvailable IoRaiseInformationalHardError IoSetStartIoAttributes IoSizeOfIrpEx
            IoTransferActivityId KdRefreshDebuggerNotPresent KeFlushIoBuffers KeQueryActiveGroupCount
            KeQueryActiveProcessorCount KeQueryActiveProcessorCountEx KeQueryActiveProcessors
            KeQueryGroupAffinity KeQueryHighestNodeNumber KeQueryMaximumGroupCount
            KeQueryMaximumProcessorCount KeQueryMaximumProcessorCountEx KeQueryTimeIncrement
            KeSetHardwareCounterConfiguration KeSetTargetProcessorDpc
            MmAllocateContiguousMemorySpecifyCache MmAllocateContiguousMemorySpecifyCacheNode
            MmAllocateContiguousNodeMemory MmIsDriverSuspectForVerifier MmIsDriverVerifying
            MmIsDriverVerifyingByAddress MmIsNonPagedSystemAddressValid MmIsThisAnNtAsSystem
            MmMapIoSpace MmMapIoSpaceEx MmMapVideoDisplay MmSecureVirtualMemoryEx ObGetFilterVersion
            ObReleaseObjectSecurity PcwCloseInstance PcwUnregister PoFxNotifySurprisePowerOn
            PoStartNextPowerIrp PoUnregisterSystemState ProbeForRead ProbeForWrite
            PsAcquireSiloHardReference PsGetEffectiveServerSilo PsGetHostSilo PsGetParentSilo
            PsGetSiloContainerId PsGetVersion PsIsHostSilo PsReleaseSiloHardReference
            PsTerminateServerSilo RtlAppendUnicodeToString RtlAssert RtlClearBits
            RtlCompareUnicodeStrings RtlCreateHashTableEx RtlDowncaseUnicodeChar
            RtlEndStrongEnumerationHashTable RtlFindLeastSignificantBit RtlFindMostSignificantBit
            RtlGetActiveConsoleId RtlGetConsoleSessionForegroundProcessId RtlGetEnabledExtendedFeatures
            RtlGetNtSystemRoot RtlIsMultiSessionSku RtlIsMultiUsersInSessionSku
            RtlIsNtDdiVersionAvailable RtlIsServicePackVersionInstalled RtlIsStateSeparationEnabled
            RtlNumberOfSetBitsUlongPtr RtlPrefetchMemoryNonTemporal RtlQueryValidationRunlevel
            RtlSetBits RtlUpcaseUnicodeChar RtlUpperChar RtlValidRelativeSecurityDescriptor
            RtlValidSecurityDescriptor RtlWalkFrameChain SeValidSecurityDescriptor TmGetTransactionId
            TmIsTransactionActive WheaGetNotifyAllOfflinesPolicy WheaHighIrqlLogSelEventHandlerRegister
            WheaHighIrqlLogSelEventHandlerUnregister WheaRemoveErrorSource
            WheaRemoveErrorSourceDeviceDriver vDbgPrintEx
        """,
        "wdkss_shape_child": """
            CmCallbackGetKeyObjectID CmCallbackGetKeyObjectIDEx CmCallbackReleaseKeyObjectIDEx
            CmRegisterCallback CmSetCallbackObjectContext CmUnRegisterCallback DbgBreakPointWithStatus
            DbgPrompt EtwActivityIdControl EtwRegister ExAcquireFastMutex ExAcquireFastMutexUnsafe
            ExAcquirePushLockExclusiveEx ExAcquirePushLockSharedEx ExAcquireResourceExclusiveLite
            ExAcquireResourceSharedLite ExAcquireRundownProtection ExAcquireRundownProtectionCacheAware
            ExAcquireRundownProtectionCacheAwareEx ExAcquireRundownProtectionEx
            ExAcquireSharedStarveExclusive ExAcquireSharedWaitForExclusive ExAcquireSpinLockExclusive
            ExAcquireSpinLockExclusiveAtDpcLevel ExAcquireSpinLockShared
            ExAcquireSpinLockSharedAtDpcLevel ExAllocateCacheAwareRundownProtection ExAllocatePool
            ExAllocatePool3 ExAllocatePoolWithQuota ExAllocatePoolWithQuotaTag ExAllocatePoolWithTag
            ExAllocatePoolWithTagPriority ExAllocateTimer ExCancelTimer ExConvertExclusiveToSharedLite
            ExCreateCallback ExDeleteResourceLite ExDeleteTimer ExDestroyPool
            ExEnterCriticalRegionAndAcquireResourceExclusive
            ExEnterCriticalRegionAndAcquireResourceShared
            ExEnterCriticalRegionAndAcquireSharedWaitForExclusive ExEnumerateSystemFirmwareTables
            ExExtendZone ExFreeCacheAwareRundownProtection ExFreePool ExFreePool2 ExFreePoolWithTag
            ExGetExclusiveWaiterCount ExGetPreviousMode ExGetSharedWaiterCount ExGetSystemFirmwareTable
            ExInitializePushLock ExInitializeResourceLite ExInitializeRundownProtection
            ExInitializeRundownProtectionCacheAware ExInitializeZone ExInterlockedAddLargeInteger
            ExInterlockedExtendZone ExIsProcessorFeaturePresent ExIsResourceAcquiredExclusiveLite
            ExIsResourceAcquiredSharedLite ExLocalTimeToSystemTime ExQueryTimerResolution
            ExQueueWorkItem ExRaiseAccessViolation ExRaiseDatatypeMisalignment ExRaiseStatus
            ExReInitializeRundownProtection ExReInitializeRundownProtectionCacheAware ExRegisterCallback
            ExReinitializeResourceLite ExReleaseFastMutex ExReleaseFastMutexUnsafe
            ExReleasePushLockExclusiveEx ExReleasePushLockSharedEx
            ExReleaseResourceAndLeaveCriticalRegion ExReleaseResourceForThreadLite ExReleaseResourceLite
            ExReleaseRundownProtection ExReleaseRundownProtectionCacheAware
            ExReleaseRundownProtectionCacheAwareEx ExReleaseRundownProtectionEx
            ExReleaseSpinLockExclusive ExReleaseSpinLockExclusiveFromDpcLevel ExReleaseSpinLockShared
            ExReleaseSpinLockSharedFromDpcLevel ExRundownCompleted ExRundownCompletedCacheAware
            ExSetResourceOwnerPointer ExSetResourceOwnerPointerEx ExSetTimer ExSetTimerResolution
            ExSystemTimeToLocalTime ExTryAcquireSpinLockExclusiveAtDpcLevel
            ExTryAcquireSpinLockSharedAtDpcLevel ExTryConvertSharedSpinLockExclusive
            ExTryToAcquireFastMutex ExUnregisterCallback ExUuidCreate ExVerifySuite
            ExWaitForRundownProtectionRelease ExWaitForRundownProtectionReleaseCacheAware HalExamineMBR
            IoAcquireCancelSpinLock IoAcquireKsrPersistentMemory IoAcquireKsrPersistentMemoryEx
            IoAcquireRemoveLockEx IoAllocateAdapterChannel IoAllocateController
            IoAllocateDriverObjectExtension IoAllocateIrp IoAllocateIrpEx IoAllocateMdl
            IoAllocateWorkItem IoAssignResources IoAttachDevice IoAttachDeviceByPointer
            IoAttachDeviceToDeviceStack IoAttachDeviceToDeviceStackSafe IoBuildAsynchronousFsdRequest
            IoBuildDeviceIoControlRequest IoBuildPartialMdl IoBuildSynchronousFsdRequest
            IoCancelFileOpen IoCancelIrp IoCleanupIrp IoClearActivityIdThread
            IoClearIrpExtraCreateParameter IoConnectInterrupt IoConnectInterruptEx IoCreateController
            IoCreateDevice IoCreateDisk IoCreateFile IoCreateFileEx IoCreateFileSpecifyDeviceObjectHint
            IoCreateNotificationEvent IoCreateSymbolicLink IoCreateSynchronizationEvent
            IoCreateSystemThread IoCreateUnprotectedSymbolicLink IoCsqInitialize IoCsqInitializeEx
            IoCsqInsertIrp IoCsqInsertIrpEx IoCsqRemoveIrp IoCsqRemoveNextIrp IoDecrementKeepAliveCount
            IoDeleteController IoDeleteDevice IoDeleteSymbolicLink IoDetachDevice IoDisconnectInterrupt
            IoDisconnectInterruptEx IoEnumerateKsrPersistentMemoryEx IoForwardIrpSynchronously
            IoFreeController IoFreeErrorLogEntry IoFreeIrp IoFreeKsrPersistentMemory IoFreeMdl
            IoFreeSfioStreamIdentifier IoFreeWorkItem IoGetActivityIdIrp IoGetActivityIdThread
            IoGetAffinityInterrupt IoGetAttachedDeviceReference IoGetBootDiskInformationLite
            IoGetCurrentProcess IoGetDeviceInterfaces IoGetDeviceObjectPointer IoGetDeviceProperty
            IoGetDevicePropertyData IoGetDriverObjectExtension IoGetFsZeroingOffset IoGetInitialStack
            IoGetInitiatorProcess IoGetIoAttributionHandle IoGetIoPriorityHint IoGetIommuInterface
            IoGetIommuInterfaceEx IoGetIrpExtraCreateParameter IoGetPagingIoPriority
            IoGetRelatedDeviceObject IoGetSilo IoGetSiloParameters IoGetStackLimits IoGetTopLevelIrp
            IoGetTransactionParameterBlock IoIncrementKeepAliveCount IoInitializeIrp IoInitializeIrpEx
            IoInitializeTimer IoInitializeWorkItem IoInvalidateDeviceRelations IoInvalidateDeviceState
            IoIs32bitProcess IoIsFileObjectIgnoringSharing IoIsFileOriginRemote
            IoIsInitiator32bitProcess IoMakeAssociatedIrp IoMakeAssociatedIrpEx
            IoPropagateActivityIdToThread IoQueryFullDriverPath IoQueryInformationByName
            IoQueryKsrPersistentMemorySize IoQueryKsrPersistentMemorySizeEx IoQueueWorkItem
            IoQueueWorkItemEx IoRaiseHardError IoReadDiskSignature IoReadPartitionTable
            IoReadPartitionTableEx IoRecordIoAttribution IoRegisterBootDriverCallback
            IoRegisterBootDriverReinitialization IoRegisterDeviceInterface
            IoRegisterDriverReinitialization IoRegisterLastChanceShutdownNotification
            IoRegisterPlugPlayNotification IoRegisterShutdownNotification IoReleaseCancelSpinLock
            IoReleaseRemoveLockAndWaitEx IoReleaseRemoveLockEx IoRemoveLinkShareAccess
            IoRemoveLinkShareAccessEx IoRemoveShareAccess IoReplacePartitionUnit IoReportDetectedDevice
            IoReportInterruptActive IoReportInterruptInactive IoReportResourceForDetection
            IoReportResourceUsage IoReportRootDevice IoReportTargetDeviceChange
            IoReportTargetDeviceChangeAsynchronous IoRequestDeviceEject IoRequestDeviceEjectEx
            IoReserveKsrPersistentMemory IoReserveKsrPersistentMemoryEx IoReuseIrp IoSetActivityIdIrp
            IoSetActivityIdThread IoSetDeviceInterfaceState IoSetDevicePropertyData
            IoSetFileObjectIgnoreSharing IoSetFileOrigin IoSetFsZeroingOffset
            IoSetFsZeroingOffsetRequired IoSetHardErrorOrVerifyDevice IoSetIoPriorityHint
            IoSetIrpExtraCreateParameter IoSetLinkShareAccess IoSetMasterIrpStatus
            IoSetPartitionInformation IoSetPartitionInformationEx IoSetShareAccess IoSetShareAccessEx
            IoSetSystemPartition IoSetThreadHardErrorMode IoSetTopLevelIrp IoStartNextPacket
            IoStartNextPacketByKey IoStartPacket IoStartTimer IoStopTimer IoSynchronousCallDriver
            IoTranslateBusAddress IoTryQueueWorkItem IoUninitializeWorkItem
            IoUnregisterBootDriverCallback IoUnregisterContainerNotification
            IoUnregisterPlugPlayNotification IoUnregisterPlugPlayNotificationEx
            IoUnregisterShutdownNotification IoUpdateLinkShareAccess IoUpdateLinkShareAccessEx
            IoUpdateShareAccess IoVerifyPartitionTable IoVolumeDeviceNameToGuid
            IoVolumeDeviceNameToGuidPath IoVolumeDeviceToDosName IoVolumeDeviceToGuid
            IoVolumeDeviceToGuidPath IoWMIDeviceObjectToInstanceName IoWMIExecuteMethod
            IoWMIHandleToInstanceName IoWMIOpenBlock IoWMIQueryAllData IoWMIQuerySingleInstance
            IoWMISetNotificationCallback IoWMISetSingleInstance IoWMISetSingleItem IoWithinStackLimits
            IoWriteErrorLogEntry IoWriteKsrPersistentMemory IoWritePartitionTable
            IoWritePartitionTableEx IofCallDriver IofCompleteRequest KeAcquireGuardedMutex
            KeAcquireGuardedMutexUnsafe KeAcquireInStackQueuedSpinLock
            KeAcquireInStackQueuedSpinLockAtDpcLevel KeAcquireInStackQueuedSpinLockForDpc
            KeAcquireInterruptSpinLock KeAcquireSpinLockForDpc KeAreAllApcsDisabled KeAreApcsDisabled
            KeBugCheck KeBugCheckEx KeCancelTimer KeClearEvent
            KeConvertAuxiliaryCounterToPerformanceCounter KeConvertPerformanceCounterToAuxiliaryCounter
            KeDelayExecutionThread KeDeregisterBoundCallback KeDeregisterBugCheckCallback
            KeDeregisterBugCheckReasonCallback KeDeregisterNmiCallback
            KeDeregisterProcessorChangeCallback KeEnterCriticalRegion KeEnterGuardedRegion
            KeExpandKernelStackAndCallout KeExpandKernelStackAndCalloutEx KeFlushQueuedDpcs
            KeGetCurrentIrql KeGetCurrentNodeNumber KeGetCurrentProcessorNumberEx
            KeGetProcessorIndexFromNumber KeGetProcessorNumberFromIndex KeInitializeDeviceQueue
            KeInitializeDpc KeInitializeEvent KeInitializeGuardedMutex KeInitializeMutex
            KeInitializeSemaphore KeInitializeSpinLock KeInitializeThreadedDpc KeInitializeTimer
            KeInitializeTimerEx KeInsertByKeyDeviceQueue KeInsertDeviceQueue KeInsertQueueDpc
            KeInvalidateAllCaches KeInvalidateRangeAllCaches KeIpiGenericCall KeIsExecutingDpc
            KeLeaveCriticalRegion KeLeaveGuardedRegion KePulseEvent KeQueryAuxiliaryCounterFrequency
            KeQueryDpcWatchdogInformation KeQueryHardwareCounterConfiguration
            KeQueryInterruptTimePrecise KeQueryLogicalProcessorRelationship KeQueryNodeActiveAffinity
            KeQueryNodeActiveAffinity2 KeQueryNodeActiveProcessorCount KeQueryNodeMaximumProcessorCount
            KeQueryPriorityThread KeQueryRuntimeThread KeQuerySystemTimePrecise
            KeQueryTotalCycleTimeThread KeQueryUnbiasedInterruptTime KeQueryUnbiasedInterruptTimePrecise
            KeReadStateEvent KeReadStateMutex KeReadStateSemaphore KeReadStateTimer
            KeRegisterBoundCallback KeRegisterBugCheckCallback KeRegisterBugCheckReasonCallback
            KeRegisterNmiCallback KeRegisterProcessorChangeCallback KeReleaseGuardedMutex
            KeReleaseGuardedMutexUnsafe KeReleaseInStackQueuedSpinLock
            KeReleaseInStackQueuedSpinLockForDpc KeReleaseInStackQueuedSpinLockFromDpcLevel
            KeReleaseInterruptSpinLock KeReleaseMutex KeReleaseSemaphore KeReleaseSpinLockForDpc
            KeRemoveByKeyDeviceQueue KeRemoveByKeyDeviceQueueIfBusy KeRemoveDeviceQueue
            KeRemoveEntryDeviceQueue KeRemoveQueueDpc KeRemoveQueueDpcEx KeResetEvent
            KeRestoreExtendedProcessorState KeRevertToUserAffinityThread KeRevertToUserAffinityThreadEx
            KeRevertToUserGroupAffinityThread KeSaveExtendedProcessorState KeSetBasePriorityThread
            KeSetCoalescableTimer KeSetEvent KeSetImportanceDpc KeSetPriorityThread
            KeSetSystemAffinityThread KeSetSystemAffinityThreadEx KeSetSystemGroupAffinityThread
            KeSetTargetProcessorDpcEx KeSetTimer KeSetTimerEx KeShouldYieldProcessor
            KeSynchronizeExecution KeTestSpinLock KeTryToAcquireGuardedMutex
            KeTryToAcquireSpinLockAtDpcLevel KeWaitForMultipleObjects KeWaitForSingleObject KfRaiseIrql
            MmAddPhysicalMemory MmAdvanceMdl MmAllocateContiguousMemory MmAllocateContiguousMemoryEx
            MmAllocateMappingAddress MmAllocateMappingAddressEx MmAllocateMdlForIoSpace
            MmAllocateNodePagesForMdlEx MmAllocateNonCachedMemory MmAllocatePagesForMdl
            MmAllocatePagesForMdlEx MmAllocatePartitionNodePagesForMdlEx MmAreMdlPagesCached
            MmBuildMdlForNonPagedPool MmCopyMemory MmCreateMdl MmCreateMirror MmFreeContiguousMemory
            MmFreeContiguousMemorySpecifyCache MmFreeMappingAddress MmFreeNonCachedMemory
            MmFreePagesFromMdl MmFreePagesFromMdlEx MmGetCacheAttribute MmGetCacheAttributeEx
            MmGetPhysicalAddress MmGetPhysicalMemoryRanges MmGetPhysicalMemoryRangesEx
            MmGetPhysicalMemoryRangesEx2 MmGetSystemRoutineAddress MmGetVirtualForPhysical
            MmIsAddressValid MmIsIoSpaceActive MmLockPagableDataSection MmLockPagableSectionByHandle
            MmMapLockedPages MmMapLockedPagesSpecifyCache MmMapLockedPagesWithReservedMapping
            MmMapMemoryDumpMdlEx MmMapViewInSessionSpace MmMapViewInSessionSpaceEx
            MmMapViewInSystemSpace MmMapViewInSystemSpaceEx MmMdlPageContentsState MmPageEntireDriver
            MmProbeAndLockPages MmProbeAndLockProcessPages MmProbeAndLockSelectedPages
            MmProtectMdlSystemAddress MmRemovePhysicalMemory MmResetDriverPaging MmRotatePhysicalView
            MmSecureVirtualMemory MmSetPermanentCacheAttribute MmUnlockPagableImageSection MmUnlockPages
            MmUnmapIoSpace MmUnmapLockedPages MmUnmapReservedMapping MmUnmapVideoDisplay
            MmUnmapViewInSessionSpace MmUnmapViewInSystemSpace MmUnsecureVirtualMemory ObCloseHandle
            ObDereferenceObjectDeferDelete ObDereferenceObjectDeferDeleteWithTag ObGetObjectSecurity
            ObReferenceObjectByHandle ObReferenceObjectByHandleWithTag ObReferenceObjectByPointer
            ObReferenceObjectByPointerWithTag ObReferenceObjectSafe ObReferenceObjectSafeWithTag
            ObRegisterCallbacks ObUnRegisterCallbacks ObfDereferenceObject ObfDereferenceObjectWithTag
            ObfReferenceObject ObfReferenceObjectWithTag PcwAddInstance PcwCreateInstance PcwRegister
            PoCallDriver PoClearPowerRequest PoCreatePowerRequest PoCreateThermalRequest
            PoDeletePowerRequest PoDeleteThermalRequest PoEndDeviceBusy PoFxActivateComponent
            PoFxCompleteDevicePowerNotRequired PoFxCompleteDirectedPowerDown PoFxCompleteIdleCondition
            PoFxCompleteIdleState PoFxIdleComponent PoFxIssueComponentPerfStateChange
            PoFxIssueComponentPerfStateChangeMultiple PoFxPowerControl
            PoFxQueryCurrentComponentPerfState PoFxRegisterComponentPerfStates
            PoFxRegisterDripsWatchdogCallback PoFxReportDevicePoweredOn PoFxSetComponentLatency
            PoFxSetComponentResidency PoFxSetComponentWake PoFxSetDeviceIdleTimeout
            PoFxStartDevicePowerManagement PoFxUnregisterDevice PoGetSystemWake
            PoGetThermalRequestSupport PoQueryWatchdogTime PoRegisterDeviceForIdleDetection
            PoRegisterPowerSettingCallback PoRegisterSystemState PoRequestPowerIrp PoSetDeviceBusyEx
            PoSetHiberRange PoSetPowerRequest PoSetPowerState PoSetSystemState PoSetSystemWake
            PoSetSystemWakeDevice PoSetThermalActiveCooling PoSetThermalPassiveCooling PoStartDeviceBusy
            PsAllocSiloContextSlot PsAllocateAffinityToken PsAttachSiloToCurrentThread
            PsCreateSystemThread PsDereferenceSiloContext PsDetachSiloFromCurrentThread
            PsFreeAffinityToken PsFreeSiloContextSlot PsGetCurrentProcessId PsGetCurrentServerSilo
            PsGetCurrentServerSiloName PsGetCurrentSilo PsGetCurrentThreadId PsGetCurrentThreadTeb
            PsGetJobServerSilo PsGetPermanentSiloContext PsGetProcessCreateTimeQuadPart
            PsGetProcessExitStatus PsGetProcessId PsGetProcessStartKey PsGetServerSiloServiceSessionId
            PsGetSiloContext PsGetSiloMonitorContextSlot PsGetThreadCreateTime PsGetThreadExitStatus
            PsGetThreadId PsGetThreadProcessId PsGetThreadProperty PsGetThreadServerSilo
            PsInsertPermanentSiloContext PsInsertSiloContext PsIsCurrentThreadInServerSilo
            PsIsCurrentThreadPrefetching PsMakeSiloContextPermanent PsQueryTotalCycleTimeProcess
            PsReferenceSiloContext PsRegisterSiloMonitor PsRemoveCreateThreadNotifyRoutine
            PsRemoveLoadImageNotifyRoutine PsRemoveSiloContext PsReplaceSiloContext
            PsRevertToUserMultipleGroupAffinityThread PsSetCreateProcessNotifyRoutine
            PsSetCreateProcessNotifyRoutineEx PsSetCreateProcessNotifyRoutineEx2
            PsSetCreateThreadNotifyRoutine PsSetCreateThreadNotifyRoutineEx
            PsSetCurrentThreadPrefetching PsSetLoadImageNotifyRoutine PsSetLoadImageNotifyRoutineEx
            PsSetSystemMultipleGroupAffinityThread PsStartSiloMonitor PsTerminateSystemThread
            PsUnregisterSiloMonitor PsWrapApcWow64Thread RtlAppendUnicodeStringToString RtlAreBitsClear
            RtlAreBitsSet RtlClearAllBits RtlClearBit RtlCmDecodeMemIoResource RtlCompareString
            RtlCompareUnicodeString RtlContractHashTable RtlCopyBitMap RtlCopyString
            RtlCopyUnicodeString RtlCreateHashTable RtlDeleteElementGenericTable
            RtlDeleteElementGenericTableAvl RtlDeleteElementGenericTableAvlEx RtlDeleteHashTable
            RtlDeleteNoSplay RtlEndEnumerationHashTable RtlEndWeakEnumerationHashTable
            RtlEnumerateEntryHashTable RtlEnumerateGenericTable RtlEnumerateGenericTableAvl
            RtlEnumerateGenericTableLikeADirectory RtlEnumerateGenericTableWithoutSplaying
            RtlEnumerateGenericTableWithoutSplayingAvl RtlEqualString RtlEqualUnicodeString
            RtlExpandHashTable RtlExtractBitMap RtlFindClearBits RtlFindClearBitsAndSet RtlFindClearRuns
            RtlFindClosestEncodableLength RtlFindFirstRunClear RtlFindLastBackwardRunClear
            RtlFindLongestRunClear RtlFindNextForwardRunClear RtlFindSetBits RtlFindSetBitsAndClear
            RtlFreeUTF8String RtlGUIDFromString RtlGetCallersAddress RtlGetElementGenericTable
            RtlGetElementGenericTableAvl RtlGetNextEntryHashTable RtlGetNtProductType RtlGetVersion
            RtlInitEnumerationHashTable RtlInitStrongEnumerationHashTable RtlInitUTF8String
            RtlInitUTF8StringEx RtlInitWeakEnumerationHashTable RtlInitializeBitMap
            RtlInitializeGenericTable RtlInitializeGenericTableAvl RtlInsertElementGenericTable
            RtlInsertElementGenericTableAvl RtlInsertElementGenericTableFull
            RtlInsertElementGenericTableFullAvl RtlInsertEntryHashTable RtlInt64ToUnicodeString
            RtlIntegerToUnicodeString RtlIoDecodeMemIoResource RtlIsApiSetImplemented
            RtlIsGenericTableEmpty RtlIsGenericTableEmptyAvl RtlIsUntrustedObject
            RtlLengthSecurityDescriptor RtlLookupElementGenericTable RtlLookupElementGenericTableAvl
            RtlLookupElementGenericTableFull RtlLookupElementGenericTableFullAvl RtlLookupEntryHashTable
            RtlLookupFirstMatchingElementGenericTableAvl RtlMapGenericMask RtlNumberGenericTableElements
            RtlNumberGenericTableElementsAvl RtlNumberOfClearBits RtlNumberOfClearBitsInRange
            RtlNumberOfSetBits RtlNumberOfSetBitsInRange RtlPrefixUnicodeString RtlRealPredecessor
            RtlRealSuccessor RtlRemoveEntryHashTable RtlRunOnceBeginInitialize RtlRunOnceComplete
            RtlRunOnceExecuteOnce RtlRunOnceInitialize RtlSetAllBits RtlSetBit
            RtlSetDaclSecurityDescriptor RtlSplay RtlStringFromGUID RtlStronglyEnumerateEntryHashTable
            RtlSubtreePredecessor RtlSubtreeSuccessor RtlSuffixUnicodeString RtlTestBit
            RtlTimeFieldsToTime RtlTimeToTimeFields RtlUTF8StringToUnicodeString RtlUnicodeStringToInt64
            RtlUnicodeStringToInteger RtlUnicodeStringToUTF8String RtlUpcaseUnicodeString RtlUpperString
            RtlVolumeDeviceToDosName RtlWeaklyEnumerateEntryHashTable RtlxAnsiStringToUnicodeSize
            RtlxUnicodeStringToAnsiSize SeAccessCheck SeAssignSecurity SeAssignSecurityEx
            SeCaptureSubjectContext SeComputeAutoInheritByObjectType SeDeassignSecurity
            SeLockSubjectContext SeReleaseSubjectContext SeSinglePrivilegeCheck SeUnlockSubjectContext
            SeUnregisterImageVerificationCallback VslCreateSecureSection WheaAddErrorSource
            WheaAddErrorSourceDeviceDriver WheaAddErrorSourceDeviceDriverV1 WheaConfigureErrorSource
            WheaCreateHwErrorReportDeviceDriver WheaInitializeRecordHeader WheaIsCriticalState
            WheaLogInternalEvent WheaReportHwError WheaReportHwErrorDeviceDriver
            WheaUnconfigureErrorSource WmiQueryTraceInformation
        """,
        "wdkss_validation_surface_exact": """
            CmRegisterCallbackEx DbgPrint DbgSetDebugFilterState DbgSetDebugPrintCallback
            EtwSetInformation EtwUnregister EtwWrite EtwWriteEx EtwWriteString EtwWriteTransfer
            ExCreatePool ExGetFirmwareEnvironmentVariable ExSecurePoolUpdate
            ExSetFirmwareEnvironmentVariable ExSizeOfRundownProtectionCacheAware
            HvlRegisterWheaErrorNotification HvlUnregisterWheaErrorNotification
            IoAllocateSfioStreamIdentifier IoCheckLinkShareAccess IoCheckShareAccess
            IoCheckShareAccessEx IoGetBootDiskInformation IoGetContainerInformation IoGetDeviceDirectory
            IoGetDeviceInterfaceAlias IoGetDeviceInterfacePropertyData IoGetDeviceNumaNode
            IoGetDriverDirectory IoOpenDeviceInterfaceRegistryKey IoOpenDeviceRegistryKey
            IoOpenDriverRegistryKey IoQueryDeviceDescription IoRegisterContainerNotification
            IoSetCompletionRoutineEx IoSetDeviceInterfacePropertyData IoSetIoAttributionIrp
            IoSizeofWorkItem IoValidateDeviceIoControlAccess IoWMIAllocateInstanceIds
            IoWMIQueryAllDataMultiple IoWMIQuerySingleInstanceMultiple IoWMIRegistrationControl
            IoWMISuggestInstanceName IoWMIWriteEvent KdChangeOption KdDisableDebugger KdEnableDebugger
            KeAddTriageDumpDataBlock KeGetRecommendedSharedDataAlignment KeInitializeCrashDumpHeader
            KeInitializeTriageDumpDataArray MmAddVerifierSpecialThunks MmAddVerifierThunks
            MmIsVerifierEnabled MmMapMdl MmMapUserAddressesToPage MmProtectDriverSection
            MmQuerySystemSize MmSizeOfMdl NtAllocateLocallyUniqueId NtCommitComplete NtCommitEnlistment
            NtCommitTransaction NtCreateEnlistment NtCreateResourceManager NtCreateTransaction
            NtCreateTransactionManager NtDisplayString NtEnumerateTransactionObject
            NtGetNotificationResourceManager NtLoadDriver NtMakeTemporaryObject NtManagePartition
            NtOpenEnlistment NtOpenResourceManager NtOpenTransaction NtOpenTransactionManager
            NtPrePrepareComplete NtPrePrepareEnlistment NtPrepareComplete NtPrepareEnlistment
            NtPropagationComplete NtPropagationFailed NtQueryInformationEnlistment
            NtQueryInformationResourceManager NtQueryInformationTransaction
            NtQueryInformationTransactionManager NtReadOnlyEnlistment NtRecoverEnlistment
            NtRecoverResourceManager NtRecoverTransactionManager NtRegisterProtocolAddressInformation
            NtRenameTransactionManager NtRollbackComplete NtRollbackEnlistment NtRollbackTransaction
            NtRollforwardTransactionManager NtSetInformationEnlistment NtSetInformationResourceManager
            NtSetInformationTransaction NtSetInformationTransactionManager NtSinglePhaseReject
            NtUnloadDriver PoFxPowerOnCrashdumpDevice PoFxRegisterCrashdumpDevice PoFxRegisterDevice
            PoFxSetTargetDripsDevicePowerState PoUnregisterPowerSettingCallback PsCreateSiloContext
            PsGetJobSilo RtlCheckRegistryKey RtlCmEncodeMemIoResource RtlCreateRegistryKey
            RtlCreateSecurityDescriptor RtlDelete RtlDeleteRegistryValue RtlGenerateClass5Guid
            RtlGetPersistedStateLocation RtlGetSuiteMask RtlHashUnicodeString RtlIoEncodeMemIoResource
            RtlQueryRegistryValueWithFallback RtlQueryRegistryValues RtlSetSystemGlobalData
            RtlUTF8ToUnicodeN RtlUnicodeToUTF8N RtlVerifyVersionInfo RtlWriteRegistryValue
            SeEtwWriteKMCveEvent SeRegisterImageVerificationCallback SeReportSecurityEvent
            SeSetAuditParameter TmCommitComplete TmCommitEnlistment TmCommitTransaction
            TmCreateEnlistment TmDereferenceEnlistmentKey TmEnableCallbacks
            TmInitializeTransactionManager TmPrePrepareComplete TmPrePrepareEnlistment TmPrepareComplete
            TmPrepareEnlistment TmPropagationComplete TmPropagationFailed TmReadOnlyEnlistment
            TmRecoverEnlistment TmRecoverResourceManager TmRecoverTransactionManager
            TmReferenceEnlistmentKey TmRenameTransactionManager TmRequestOutcomeEnlistment
            TmRollbackComplete TmRollbackEnlistment TmRollbackTransaction TmSinglePhaseReject
            VslDeleteSecureSection WheaAddHwErrorReportSectionDeviceDriver WheaErrorSourceGetState
            WheaHwErrorReportAbandonDeviceDriver WheaHwErrorReportSetSectionNameDeviceDriver
            WheaHwErrorReportSetSeverityDeviceDriver WheaHwErrorReportSubmitDeviceDriver
            WheaRegisterInUsePageOfflineNotification WheaUnregisterInUsePageOfflineNotification
            ZwAllocateLocallyUniqueId ZwClose ZwCommitComplete ZwCommitEnlistment ZwCommitTransaction
            ZwCreateEnlistment ZwCreateFile ZwCreateResourceManager ZwCreateSection ZwCreateTransaction
            ZwCreateTransactionManager ZwDeviceIoControlFile ZwDisplayString
            ZwEnumerateTransactionObject ZwGetNotificationResourceManager ZwLoadDriver
            ZwMakeTemporaryObject ZwManagePartition ZwOpenEnlistment ZwOpenFile ZwOpenResourceManager
            ZwOpenSymbolicLinkObject ZwOpenTransaction ZwOpenTransactionManager ZwPowerInformation
            ZwPrePrepareComplete ZwPrePrepareEnlistment ZwPrepareComplete ZwPrepareEnlistment
            ZwPropagationComplete ZwPropagationFailed ZwQueryInformationByName
            ZwQueryInformationEnlistment ZwQueryInformationFile ZwQueryInformationResourceManager
            ZwQueryInformationTransaction ZwQueryInformationTransactionManager ZwQuerySymbolicLinkObject
            ZwReadFile ZwReadOnlyEnlistment ZwRecoverEnlistment ZwRecoverResourceManager
            ZwRecoverTransactionManager ZwRegisterProtocolAddressInformation ZwRenameTransactionManager
            ZwRollbackComplete ZwRollbackEnlistment ZwRollbackTransaction
            ZwRollforwardTransactionManager ZwSetInformationEnlistment ZwSetInformationFile
            ZwSetInformationResourceManager ZwSetInformationTransaction
            ZwSetInformationTransactionManager ZwSinglePhaseReject ZwUnloadDriver ZwWriteFile
            vDbgPrintExWithPrefix
        """,
        "wdkss_validation_surface_positional": """
            ClfsAddLogContainer ClfsAddLogContainerSet ClfsAdvanceLogBase ClfsAlignReservedLog
            ClfsAllocReservedLog ClfsCreateMarshallingArea ClfsCreateMarshallingAreaEx
            ClfsCreateScanContext ClfsDeleteLogByPointer ClfsDeleteLogFile ClfsDeleteMarshallingArea
            ClfsEarlierLsn ClfsFlushBuffers ClfsFlushToLsn ClfsFreeReservedLog ClfsGetContainerName
            ClfsGetIoStatistics ClfsGetLogFileInformation ClfsLaterLsn ClfsLsnBlockOffset
            ClfsLsnContainer ClfsLsnCreate ClfsLsnDifference ClfsLsnEqual ClfsLsnGreater ClfsLsnInvalid
            ClfsLsnLess ClfsLsnNull ClfsLsnRecordSequence ClfsMgmtDeregisterManagedClient
            ClfsMgmtHandleLogFileFull ClfsMgmtInstallPolicy ClfsMgmtQueryPolicy
            ClfsMgmtRegisterManagedClient ClfsMgmtRemovePolicy ClfsMgmtSetLogFileSize
            ClfsMgmtSetLogFileSizeAsClient ClfsMgmtTailAdvanceFailure ClfsQueryLogFileInformation
            ClfsReadLogRecord ClfsReadNextLogRecord ClfsReadPreviousRestartArea ClfsReadRestartArea
            ClfsRemoveLogContainer ClfsRemoveLogContainerSet ClfsReserveAndAppendLog
            ClfsReserveAndAppendLogAligned ClfsScanLogContainers ClfsSetArchiveTail ClfsSetEndOfLog
            ClfsSetLogFileInformation ClfsTerminateReadLog ClfsWriteRestartArea
        """,
    },
    "tests/windows_wdkfs_api.rs": {
        "wdkfs_hostabsent_census": """
            MapSecurityError SecLookupAccountName SecLookupAccountSid SecLookupWellKnownSid SecMakeSPN
            SecMakeSPNEx SecMakeSPNEx2 SspiAcceptSecurityContextAsync SspiAcquireCredentialsHandleAsyncA
            SspiAcquireCredentialsHandleAsyncW SspiCreateAsyncContext SspiDeleteSecurityContextAsync
            SspiFreeAsyncContext SspiFreeCredentialsHandleAsync SspiGetAsyncCallStatus
            SspiInitializeSecurityContextAsyncA SspiInitializeSecurityContextAsyncW
            SspiReinitAsyncContext SspiSetAsyncNotifyCallback
        """,
        "wdkfs_positional_child": """
            CcIsCacheManagerCallbackNeeded FsRtlAddBaseMcbEntry FsRtlAllocateResource
            FsRtlAreThereWaitingFileLocks FsRtlAreVolumeStartupApplicationsComplete
            FsRtlDeregisterUncProvider FsRtlInitializeOplock FsRtlIsFatDbcsLegal FsRtlIsHpfsDbcsLegal
            FsRtlIsMobileOS FsRtlIsNonEmptyDirectoryReparsePointAllowed FsRtlIsNtstatusExpected
            FsRtlLookupPerFileObjectContext FsRtlMdlReadCompleteDev FsRtlNormalizeNtstatus
            FsRtlOplockGetAnyBreakOwnerProcess FsRtlOplockKeysEqual FsRtlRemovePerFileObjectContext
            FsRtlRemovePerStreamContext FsRtlSetDriverBacking FsRtlUpdateDiskCounters
            IoCheckFunctionAccess MmGetMaximumFileSectionSize NtCloseObjectAuditAlarm
            NtDeleteObjectAuditAlarm ObIsKernelHandle PsChargePoolQuota PsChargeProcessPoolQuota
            PsDereferenceImpersonationToken PsIsDiskCountersEnabled PsReturnPoolQuota
            RtlCompareMemoryUlong RtlCreateHeap RtlCustomCPToUnicodeN RtlDestroyHeap RtlFreeHeap
            RtlFreeSid RtlIdentifierAuthoritySid RtlIsCloudFilesPlaceholder RtlIsDosDeviceName_U
            RtlIsNonEmptyDirectoryReparsePointAllowed RtlIsPartialPlaceholder RtlIsSandboxedToken
            RtlMultiByteToUnicodeN RtlNtStatusToDosErrorNoTeb RtlOemToUnicodeN
            RtlQueryProcessPlaceholderCompatibilityMode RtlQueryThreadPlaceholderCompatibilityMode
            RtlSetProcessPlaceholderCompatibilityMode RtlSetThreadPlaceholderCompatibilityMode
            RtlSubAuthorityCountSid RtlSubAuthoritySid RtlUnicodeToCustomCPN RtlUnicodeToMultiByteN
            RtlUnicodeToOemN RtlUpcaseUnicodeToMultiByteN RtlUpcaseUnicodeToOemN RtlValidSid
            RtlValidateUnicodeString SeAuditingAnyFileEventsWithContext
            SeAuditingAnyFileEventsWithContextEx SeAuditingFileEvents SeAuditingFileEventsWithContext
            SeAuditingFileEventsWithContextEx SeOpenObjectAuditAlarm
            SeOpenObjectAuditAlarmWithTransaction SeOpenObjectForDeleteAuditAlarm
            SeOpenObjectForDeleteAuditAlarmWithTransaction SePrivilegeCheck ZwCloseObjectAuditAlarm
            ZwDeleteObjectAuditAlarm
        """,
        "wdkfs_shape_child": """
            CcAsyncCopyRead CcCanIWrite CcCoherencyFlushAndPurgeCache CcCopyRead CcCopyReadEx
            CcCopyWrite CcCopyWriteEx CcCopyWriteWontFlush CcDeferWrite CcErrorCallbackRoutine
            CcFastCopyRead CcFastCopyWrite CcFlushCache CcGetDirtyPages CcGetFileObjectFromBcb
            CcGetFileObjectFromSectionPtrs CcGetFileObjectFromSectionPtrsRef CcGetFlushedValidData
            CcInitializeCacheMap CcInitializeCacheMapEx CcIsThereDirtyData CcIsThereDirtyDataEx
            CcMapData CcMdlRead CcMdlReadComplete CcMdlWriteAbort CcMdlWriteComplete CcPinMappedData
            CcPinRead CcPrepareMdlWrite CcPreparePinWrite CcPurgeCacheSection CcRemapBcb CcRepinBcb
            CcScheduleReadAhead CcScheduleReadAheadEx CcSetAdditionalCacheAttributes
            CcSetAdditionalCacheAttributesEx CcSetBcbOwnerPointer CcSetDirtyPageThreshold
            CcSetDirtyPinnedData CcSetFileSizes CcSetFileSizesEx CcSetLogHandleForFile
            CcSetParallelFlushFile CcSetReadAheadGranularity CcUninitializeCacheMap CcUnpinData
            CcUnpinDataForThread CcUnpinRepinnedBcb CcWaitForCurrentLazyWriterActivity CcZeroData
            ExDisableResourceBoostLite ExQueryPoolBlockSize FsRtlAcknowledgeEcp
            FsRtlAcquireFileExclusive FsRtlAddLargeMcbEntry FsRtlAddMcbEntry FsRtlAddToTunnelCache
            FsRtlAddToTunnelCacheEx FsRtlAllocateAePushLock FsRtlAllocateExtraCreateParameter
            FsRtlAllocateExtraCreateParameterFromLookasideList FsRtlAllocateExtraCreateParameterList
            FsRtlAllocateFileLock FsRtlAreNamesEqual FsRtlAreThereCurrentOrInProgressFileLocks
            FsRtlBalanceReads FsRtlCancellableWaitForMultipleObjects FsRtlCancellableWaitForSingleObject
            FsRtlChangeBackingFileObject FsRtlCheckLockForOplockRequest FsRtlCheckLockForReadAccess
            FsRtlCheckLockForWriteAccess FsRtlCheckOplock FsRtlCheckOplockEx FsRtlCheckOplockEx2
            FsRtlCheckUpperOplock FsRtlCopyRead FsRtlCopyWrite FsRtlCurrentBatchOplock
            FsRtlCurrentOplock FsRtlCurrentOplockH FsRtlDeleteExtraCreateParameterLookasideList
            FsRtlDeleteKeyFromTunnelCache FsRtlDeleteTunnelCache FsRtlDismountComplete FsRtlDissectDbcs
            FsRtlDissectName FsRtlDoesDbcsContainWildCards FsRtlDoesNameContainWildCards
            FsRtlFastCheckLockForRead FsRtlFastCheckLockForWrite FsRtlFastUnlockAll
            FsRtlFastUnlockAllByKey FsRtlFastUnlockSingle FsRtlFindExtraCreateParameter
            FsRtlFindInTunnelCache FsRtlFindInTunnelCacheEx FsRtlFreeAePushLock
            FsRtlFreeExtraCreateParameter FsRtlFreeExtraCreateParameterList FsRtlFreeFileLock
            FsRtlGetCurrentProcessLoaderList FsRtlGetEcpListFromIrp FsRtlGetFileSize
            FsRtlGetNextBaseMcbEntry FsRtlGetNextExtraCreateParameter FsRtlGetNextFileLock
            FsRtlGetNextLargeMcbEntry FsRtlGetNextMcbEntry FsRtlGetSectorSizeInformation
            FsRtlGetSupportedFeatures FsRtlGetVirtualDiskNestingLevel FsRtlIncrementCcFastMdlReadWait
            FsRtlIncrementCcFastReadNoWait FsRtlIncrementCcFastReadNotPossible
            FsRtlIncrementCcFastReadResourceMiss FsRtlIncrementCcFastReadWait
            FsRtlInitExtraCreateParameterLookasideList FsRtlInitializeBaseMcb FsRtlInitializeBaseMcbEx
            FsRtlInitializeExtraCreateParameter FsRtlInitializeFileLock FsRtlInitializeLargeMcb
            FsRtlInitializeMcb FsRtlInitializeTunnelCache FsRtlInsertExtraCreateParameter
            FsRtlIs32BitProcess FsRtlIsDaxVolume FsRtlIsDbcsInExpression FsRtlIsEcpAcknowledged
            FsRtlIsEcpFromUserMode FsRtlIsExtentDangling FsRtlIsNameInExpression
            FsRtlIsNameInUnUpcasedExpression FsRtlIsPagingFile FsRtlIsSystemPagingFile
            FsRtlIssueDeviceIoControl FsRtlKernelFsControlFile FsRtlLogCcFlushError
            FsRtlLookupBaseMcbEntry FsRtlLookupLargeMcbEntry FsRtlLookupLastBaseMcbEntry
            FsRtlLookupLastBaseMcbEntryAndIndex FsRtlLookupLastLargeMcbEntry
            FsRtlLookupLastLargeMcbEntryAndIndex FsRtlLookupLastMcbEntry FsRtlLookupMcbEntry
            FsRtlLookupPerFileContext FsRtlLookupPerStreamContextInternal FsRtlMdlReadDev FsRtlMdlReadEx
            FsRtlMdlWriteCompleteDev FsRtlNotifyCleanup FsRtlNotifyCleanupAll
            FsRtlNotifyFilterChangeDirectory FsRtlNotifyFilterReportChange
            FsRtlNotifyFullChangeDirectory FsRtlNotifyFullReportChange FsRtlNotifyInitializeSync
            FsRtlNotifyUninitializeSync FsRtlNotifyVolumeEvent FsRtlNotifyVolumeEventEx
            FsRtlNumberOfRunsInBaseMcb FsRtlNumberOfRunsInLargeMcb FsRtlNumberOfRunsInMcb
            FsRtlOplockBreakH FsRtlOplockBreakH2 FsRtlOplockBreakToNone FsRtlOplockBreakToNoneEx
            FsRtlOplockFsctrl FsRtlOplockFsctrlEx FsRtlOplockIsFastIoPossible FsRtlOplockIsSharedRequest
            FsRtlPostPagingFileStackOverflow FsRtlPostStackOverflow FsRtlPrepareMdlWriteDev
            FsRtlPrepareMdlWriteEx FsRtlPrepareToReuseEcp FsRtlPrivateLock FsRtlProcessFileLock
            FsRtlQueryCachedVdl FsRtlQueryInformationFile FsRtlQueryKernelEaFile
            FsRtlQueryMaximumVirtualDiskNestingLevel FsRtlRegisterUncProvider FsRtlRegisterUncProviderEx
            FsRtlRegisterUncProviderEx2 FsRtlReleaseFile FsRtlRemoveBaseMcbEntry FsRtlRemoveDotsFromPath
            FsRtlRemoveExtraCreateParameter FsRtlRemoveLargeMcbEntry FsRtlRemoveMcbEntry
            FsRtlRemovePerFileContext FsRtlResetBaseMcb FsRtlResetLargeMcb FsRtlSetEcpListIntoIrp
            FsRtlSetKernelEaFile FsRtlSplitBaseMcb FsRtlSplitLargeMcb FsRtlTeardownPerFileContexts
            FsRtlTeardownPerStreamContexts FsRtlTruncateBaseMcb FsRtlTruncateLargeMcb FsRtlTruncateMcb
            FsRtlUninitializeBaseMcb FsRtlUninitializeFileLock FsRtlUninitializeLargeMcb
            FsRtlUninitializeMcb FsRtlUninitializeOplock FsRtlUpperOplockFsctrl
            FsRtlVolumeDeviceToCorrelationId GetSecurityUserInfo IoAcquireVpbSpinLock
            IoApplyPriorityInfoThread IoCheckDesiredAccess IoCheckEaBufferValidity
            IoCheckQuotaBufferValidity IoClearFsTrackOffsetState IoCreateStreamFileObject
            IoCreateStreamFileObjectEx IoCreateStreamFileObjectEx2 IoCreateStreamFileObjectLite
            IoEnumerateDeviceObjectList IoEnumerateRegisteredFiltersList IoFastQueryNetworkAttributes
            IoGetAttachedDevice IoGetBaseFileSystemDeviceObject IoGetDeviceAttachmentBaseRef
            IoGetDeviceToVerify IoGetDiskDeviceObject IoGetFsTrackOffsetState IoGetLowerDeviceObject
            IoGetOplockKeyContext IoGetOplockKeyContextEx IoGetRequestorProcess IoGetRequestorProcessId
            IoGetRequestorSessionId IoIrpHasFsTrackOffsetExtensionType IoIsOperationSynchronous
            IoIsSystemThread IoIsValidNameGraftingBuffer IoPageRead IoQueryFileDosDeviceName
            IoQueryFileInformation IoQueryVolumeInformation IoQueueThreadIrp IoRegisterFileSystem
            IoRegisterFsRegistrationChange IoRegisterFsRegistrationChangeMountAware IoReleaseVpbSpinLock
            IoReplaceFileObjectName IoRequestDeviceRemovalForReset IoRetrievePriorityInfo
            IoSetDeviceToVerify IoSetFsTrackOffsetState IoSetInformation IoSynchronousPageWrite
            IoThreadToProcess IoUnregisterFileSystem IoUnregisterFsRegistrationChange IoVerifyVolume
            KeAcquireQueuedSpinLock KeAcquireSpinLockRaiseToSynch KeAttachProcess KeDetachProcess
            KeInitializeMutant KeInitializeQueue KeInsertHeadQueue KeInsertQueue KeReadStateMutant
            KeReadStateQueue KeReleaseMutant KeReleaseQueuedSpinLock KeRemoveQueue KeRemoveQueueEx
            KeRundownQueue KeSetIdealProcessorThread KeSetKernelStackSwapEnable KeStackAttachProcess
            KeTryToAcquireQueuedSpinLock KeUnstackDetachProcess MmCanFileBeTruncated
            MmDoesFileHaveUserWritableReferences MmFlushImageSection MmForceSectionClosed
            MmForceSectionClosedEx MmIsRecursiveIoFault MmMdlPagesAreZero MmPrefetchPages
            MmSetAddressRangeModified ObInsertObject ObMakeTemporaryObject ObOpenObjectByPointer
            ObOpenObjectByPointerWithTag ObQueryNameString ObQueryObjectAuditingByHandle PfxFindPrefix
            PfxInitialize PfxInsertPrefix PfxRemovePrefix PoQueueShutdownWorkItem
            PsAssignImpersonationToken PsDereferencePrimaryToken PsDisableImpersonation
            PsGetProcessExitTime PsGetThreadProcess PsImpersonateClient PsIsSystemThread
            PsIsThreadTerminating PsLookupProcessByProcessId PsLookupThreadByThreadId
            PsReferenceImpersonationToken PsReferencePrimaryToken PsRestoreImpersonation PsRevertToSelf
            PsUpdateDiskCounters RtlAbsoluteToSelfRelativeSD RtlAllocateAndInitializeSid
            RtlAllocateAndInitializeSidEx RtlAllocateHeap RtlAppendStringToString RtlCompareAltitudes
            RtlCompressChunks RtlCopyLuid RtlCopySid RtlCreateSystemVolumeInformationFolder
            RtlCreateUnicodeString RtlDecompressChunks RtlDowncaseUnicodeString RtlEqualPrefixSid
            RtlEqualSid RtlFindUnicodePrefix RtlGenerate8dot3Name RtlGetAce RtlGetDaclSecurityDescriptor
            RtlGetGroupSecurityDescriptor RtlGetOwnerSecurityDescriptor RtlGetSaclSecurityDescriptor
            RtlInitCodePageTable RtlInitUnicodeStringEx RtlInitializeSid RtlInitializeSidEx
            RtlInitializeUnicodePrefix RtlInsertUnicodePrefix RtlIsValidOemCharacter RtlLengthSid
            RtlMultiByteToUnicodeSize RtlNextUnicodePrefix RtlOemStringToCountedUnicodeString
            RtlOemStringToUnicodeString RtlPrefixString RtlRandom RtlRandomEx RtlRemoveUnicodePrefix
            RtlReplaceSidInSd RtlSecondsSince1970ToTime RtlSecondsSince1980ToTime
            RtlSelfRelativeToAbsoluteSD RtlSetGroupSecurityDescriptor RtlSetOwnerSecurityDescriptor
            RtlTimeToSecondsSince1980 RtlUnicodeStringToCountedOemString
            RtlUpcaseUnicodeStringToCountedOemString RtlUpcaseUnicodeStringToOemString
            RtlUpcaseUnicodeToCustomCPN RtlxOemStringToUnicodeSize RtlxUnicodeStringToOemSize
            SeAccessCheckFromState SeAccessCheckFromStateEx SeAdjustAccessStateForAccessConstraints
            SeAdjustAccessStateForTrustLabel SeAppendPrivileges SeAuditFipsCryptoSelftests
            SeAuditHardLinkCreation SeAuditHardLinkCreationWithTransaction SeAuditTransactionStateChange
            SeAuditingFileOrGlobalEvents SeAuditingHardLinkEvents SeAuditingHardLinkEventsWithContext
            SeCaptureSubjectContextEx SeCheckForCriticalAceRemoval SeCreateClientSecurity
            SeCreateClientSecurityFromSubjectContext SeDeleteClientSecurity SeDeleteObjectAuditAlarm
            SeDeleteObjectAuditAlarmWithTransaction SeExamineSacl SeFilterToken SeFreePrivileges
            SeImpersonateClient SeImpersonateClientEx SeLocateProcessImageName
            SeMarkLogonSessionForTerminationNotification SeMarkLogonSessionForTerminationNotificationEx
            SeQueryAuthenticationIdToken SeQuerySecurityDescriptorInfo SeQueryServerSiloToken
            SeQuerySessionIdToken SeQuerySessionIdTokenEx SeSetAccessStateGenericMapping
            SeSetSecurityDescriptorInfo SeSetSecurityDescriptorInfoEx
            SeShouldCheckForAccessRightsFromParent SeTokenFromAccessInformation SeTokenIsAdmin
            SeTokenIsRestricted SeTokenIsWriteRestricted SeTokenType
        """,
        "wdkfs_validation_surface_exact": """
            FsRtlAddBaseMcbEntryEx FsRtlCreateSectionForDataScan FsRtlInitializeExtraCreateParameterList
            FsRtlInsertPerFileContext FsRtlInsertPerFileObjectContext FsRtlInsertPerStreamContext
            FsRtlMupGetProviderIdFromName FsRtlMupGetProviderInfoFromFileObject
            FsRtlRegisterFileSystemFilterCallbacks FsRtlValidateReparsePointBuffer
            IoCheckQuerySetFileInformation IoCheckQuerySetVolumeInformation MmIsFileSectionActive
            NtAccessCheckAndAuditAlarm NtAccessCheckByTypeAndAuditAlarm
            NtAccessCheckByTypeResultListAndAuditAlarm
            NtAccessCheckByTypeResultListAndAuditAlarmByHandle NtAdjustGroupsToken
            NtAdjustPrivilegesToken NtAllocateVirtualMemory NtAllocateVirtualMemoryEx NtCancelIoFileEx
            NtCreateDirectoryObject NtCreateEvent NtCreateFile NtCreateSection NtCreateSectionEx
            NtDeleteFile NtDuplicateObject NtDuplicateToken NtFilterToken NtFlushBuffersFile
            NtFlushBuffersFileEx NtFlushVirtualMemory NtFreeVirtualMemory NtFsControlFile
            NtImpersonateAnonymousToken NtLockFile NtNotifyChangeKey NtOpenDirectoryObject NtOpenFile
            NtOpenObjectAuditAlarm NtOpenProcessToken NtOpenProcessTokenEx NtOpenSymbolicLinkObject
            NtOpenThreadToken NtOpenThreadTokenEx NtPrivilegeCheck NtPrivilegeObjectAuditAlarm
            NtPrivilegedServiceAuditAlarm NtQueryDirectoryFile NtQueryDirectoryFileEx
            NtQueryDirectoryObject NtQueryEaFile NtQueryFullAttributesFile NtQueryInformationByName
            NtQueryInformationFile NtQueryInformationToken NtQueryQuotaInformationFile
            NtQuerySecurityObject NtQuerySymbolicLinkObject NtQueryVirtualMemory
            NtQueryVolumeInformationFile NtReadFile NtSetEaFile NtSetEvent NtSetInformationFile
            NtSetInformationToken NtSetInformationVirtualMemory NtSetQuotaInformationFile
            NtSetSecurityObject NtSetVolumeInformationFile NtUnlockFile NtWriteFile
            RtlAddAccessAllowedAce RtlAddAccessAllowedAceEx RtlAddAce RtlCompressBuffer RtlCreateAcl
            RtlCreateServiceSid RtlCreateVirtualAccountSid RtlDecompressBuffer RtlDecompressBufferEx
            RtlDecompressBufferEx2 RtlDecompressFragment RtlDecompressFragmentEx RtlDeleteAce
            RtlDescribeChunk RtlDosPathNameToNtPathName_U_WithStatus RtlDuplicateUnicodeString
            RtlGetCompressionWorkSpaceSize RtlIdnToAscii RtlIdnToNameprepUnicode RtlIdnToUnicode
            RtlIsNormalizedString RtlIsPartialPlaceholderFileHandle RtlIsPartialPlaceholderFileInfo
            RtlLengthRequiredSid RtlNormalizeString RtlQueryPackageIdentity RtlQueryPackageIdentityEx
            RtlReserveChunk SeAdjustObjectSecurity SeQueryInformationToken
            SeRegisterLogonSessionTerminatedRoutine SeRegisterLogonSessionTerminatedRoutineEx
            SeReportSecurityEventWithSubCategory SeUnregisterLogonSessionTerminatedRoutine
            SeUnregisterLogonSessionTerminatedRoutineEx ZwAccessCheckAndAuditAlarm
            ZwAccessCheckByTypeAndAuditAlarm ZwAccessCheckByTypeResultListAndAuditAlarm
            ZwAccessCheckByTypeResultListAndAuditAlarmByHandle ZwAdjustGroupsToken
            ZwAdjustPrivilegesToken ZwAllocateVirtualMemory ZwAllocateVirtualMemoryEx ZwCancelIoFileEx
            ZwCreateDirectoryObject ZwCreateEvent ZwCreateSectionEx ZwDeleteFile ZwDuplicateObject
            ZwDuplicateToken ZwFilterToken ZwFlushBuffersFile ZwFlushBuffersFileEx ZwFlushVirtualMemory
            ZwFreeVirtualMemory ZwFsControlFile ZwImpersonateAnonymousToken ZwLockFile ZwNotifyChangeKey
            ZwOpenDirectoryObject ZwOpenObjectAuditAlarm ZwOpenProcessToken ZwOpenProcessTokenEx
            ZwOpenThreadToken ZwOpenThreadTokenEx ZwPrivilegeCheck ZwPrivilegeObjectAuditAlarm
            ZwPrivilegedServiceAuditAlarm ZwQueryDirectoryFile ZwQueryDirectoryFileEx
            ZwQueryDirectoryObject ZwQueryEaFile ZwQueryFullAttributesFile ZwQueryInformationToken
            ZwQueryObject ZwQueryQuotaInformationFile ZwQuerySecurityObject ZwQueryVirtualMemory
            ZwQueryVolumeInformationFile ZwSetEaFile ZwSetEvent ZwSetInformationToken
            ZwSetInformationVirtualMemory ZwSetQuotaInformationFile ZwSetSecurityObject
            ZwSetVolumeInformationFile ZwUnlockFile
        """,
    },
    "tests/windows_wdkflt_api.rs": {
        "wdkflt_hostabsent_census": """
            FltAcknowledgeEcp FltAcquirePushLockExclusive FltAcquirePushLockExclusiveEx
            FltAcquirePushLockShared FltAcquirePushLockSharedEx FltAcquireResourceExclusive
            FltAcquireResourceShared FltAddOpenReparseEntry FltAdjustDeviceStackSizeForIoRedirection
            FltAllocateCallbackData FltAllocateCallbackDataEx FltAllocateContext
            FltAllocateDeferredIoWorkItem FltAllocateExtraCreateParameter
            FltAllocateExtraCreateParameterFromLookasideList FltAllocateExtraCreateParameterList
            FltAllocateFileLock FltAllocateGenericWorkItem FltAllocatePoolAlignedWithTag
            FltApplyPriorityInfoThread FltAttachVolume FltAttachVolumeAtAltitude
            FltBuildDefaultSecurityDescriptor FltCancelFileOpen FltCancelIo
            FltCancellableWaitForMultipleObjects FltCancellableWaitForSingleObject FltCbdqDisable
            FltCbdqEnable FltCbdqInitialize FltCbdqInsertIo FltCbdqRemoveIo FltCbdqRemoveNextIo
            FltCheckAndGrowNameControl FltCheckLockForReadAccess FltCheckLockForWriteAccess
            FltCheckOplock FltCheckOplockEx FltClearCallbackDataDirty FltClearCancelCompletion FltClose
            FltCloseClientPort FltCloseCommunicationPort FltCloseSectionForDataScan FltCommitComplete
            FltCommitFinalizeComplete FltCompareInstanceAltitudes FltCompletePendedPostOperation
            FltCompletePendedPreOperation FltCopyOpenReparseList FltCreateCommunicationPort
            FltCreateFile FltCreateFileEx FltCreateFileEx2 FltCreateMailslotFile FltCreateNamedPipeFile
            FltCreateSectionForDataScan FltCreateSystemVolumeInformationFolder FltCurrentBatchOplock
            FltCurrentOplock FltCurrentOplockH FltDecodeParameters FltDeleteContext
            FltDeleteExtraCreateParameterLookasideList FltDeleteFileContext FltDeleteInstanceContext
            FltDeletePushLock FltDeleteStreamContext FltDeleteStreamHandleContext
            FltDeleteTransactionContext FltDeleteVolumeContext FltDetachVolume FltDeviceIoControlFile
            FltDoCompletionProcessingWhenSafe FltEnlistInTransaction FltEnumerateFilterInformation
            FltEnumerateFilters FltEnumerateInstanceInformationByDeviceObject
            FltEnumerateInstanceInformationByFilter FltEnumerateInstanceInformationByVolume
            FltEnumerateInstanceInformationByVolumeName FltEnumerateInstances
            FltEnumerateVolumeInformation FltEnumerateVolumes FltFastIoMdlRead FltFastIoMdlReadComplete
            FltFastIoMdlWriteComplete FltFastIoPrepareMdlWrite FltFindExtraCreateParameter
            FltFlushBuffers FltFlushBuffers2 FltFreeCallbackData FltFreeDeferredIoWorkItem
            FltFreeExtraCreateParameter FltFreeExtraCreateParameterList FltFreeFileLock
            FltFreeGenericWorkItem FltFreeOpenReparseList FltFreePoolAlignedWithTag
            FltFreeSecurityDescriptor FltFsControlFile FltGetActivityIdCallbackData FltGetBottomInstance
            FltGetContexts FltGetContextsEx FltGetDestinationFileNameInformation FltGetDeviceObject
            FltGetDiskDeviceObject FltGetEcpListFromCallbackData FltGetFileContext
            FltGetFileNameInformation FltGetFileNameInformationUnsafe FltGetFileSystemType
            FltGetFilterFromInstance FltGetFilterFromName FltGetFilterInformation FltGetFsZeroingOffset
            FltGetInstanceContext FltGetInstanceInformation FltGetIoAttributionHandleFromCallbackData
            FltGetIoPriorityHint FltGetIoPriorityHintFromCallbackData FltGetIoPriorityHintFromFileObject
            FltGetIoPriorityHintFromThread FltGetIrpName FltGetLowerInstance
            FltGetNewSystemBufferAddress FltGetNextExtraCreateParameter FltGetRequestorProcess
            FltGetRequestorProcessId FltGetRequestorProcessIdEx FltGetRequestorSessionId
            FltGetRoutineAddress FltGetSectionContext FltGetStreamContext FltGetStreamHandleContext
            FltGetSwappedBufferMdlAddress FltGetTopInstance FltGetTransactionContext FltGetTunneledName
            FltGetUpperInstance FltGetVolumeContext FltGetVolumeFromDeviceObject
            FltGetVolumeFromFileObject FltGetVolumeFromInstance FltGetVolumeFromName
            FltGetVolumeGuidName FltGetVolumeInformation FltGetVolumeInstanceFromName FltGetVolumeName
            FltGetVolumeProperties FltInitExtraCreateParameterLookasideList FltInitializeFileLock
            FltInitializeOplock FltInitializePushLock FltInsertExtraCreateParameter FltIs32bitProcess
            FltIsCallbackDataDirty FltIsDirectory FltIsEcpAcknowledged FltIsEcpFromUserMode
            FltIsFltMgrVolumeDeviceObject FltIsIoCanceled FltIsIoRedirectionAllowed
            FltIsIoRedirectionAllowedForOperation FltIsOperationSynchronous FltIsVolumeSnapshot
            FltIsVolumeWritable FltLoadFilter FltLockUserBuffer FltNotifyFilterChangeDirectory
            FltObjectDereference FltObjectReference FltOpenVolume FltOplockBreakH FltOplockBreakToNone
            FltOplockBreakToNoneEx FltOplockFsctrl FltOplockFsctrlEx FltOplockIsFastIoPossible
            FltOplockIsSharedRequest FltOplockKeysEqual FltParseFileName FltParseFileNameInformation
            FltPerformAsynchronousIo FltPerformSynchronousIo FltPrePrepareComplete FltPrepareComplete
            FltPrepareToReuseEcp FltProcessFileLock FltPropagateActivityIdToThread
            FltPropagateIrpExtension FltPurgeFileNameInformationCache FltQueryDirectoryFile
            FltQueryDirectoryFileEx FltQueryEaFile FltQueryInformationByName FltQueryInformationFile
            FltQueryQuotaInformationFile FltQuerySecurityObject FltQueryVolumeInformation
            FltQueryVolumeInformationFile FltQueueDeferredIoWorkItem FltQueueGenericWorkItem FltReadFile
            FltReadFileEx FltReferenceContext FltReferenceFileNameInformation FltRegisterFilter
            FltRegisterForDataScan FltReissueSynchronousIo FltReleaseContext FltReleaseContexts
            FltReleaseContextsEx FltReleaseFileNameInformation FltReleasePushLock FltReleasePushLockEx
            FltReleaseResource FltRemoveExtraCreateParameter FltRemoveOpenReparseEntry
            FltRequestFileInfoOnCreateCompletion FltRequestOperationStatusCallback
            FltRetainSwappedBufferMdlAddress FltRetrieveFileInfoOnCreateCompletion
            FltRetrieveFileInfoOnCreateCompletionEx FltRetrieveIoPriorityInfo FltReuseCallbackData
            FltRollbackComplete FltRollbackEnlistment FltSendMessage FltSetActivityIdCallbackData
            FltSetCallbackDataDirty FltSetCancelCompletion FltSetEaFile FltSetEcpListIntoCallbackData
            FltSetFileContext FltSetFsZeroingOffset FltSetFsZeroingOffsetRequired FltSetInformationFile
            FltSetInstanceContext FltSetIoPriorityHintIntoCallbackData
            FltSetIoPriorityHintIntoFileObject FltSetIoPriorityHintIntoThread FltSetQuotaInformationFile
            FltSetSecurityObject FltSetStreamContext FltSetStreamHandleContext FltSetTransactionContext
            FltSetVolumeContext FltSetVolumeInformation FltStartFiltering FltSupportsFileContexts
            FltSupportsFileContextsEx FltSupportsStreamContexts FltSupportsStreamHandleContexts
            FltTagFile FltTagFileEx FltUninitializeFileLock FltUninitializeOplock FltUnloadFilter
            FltUnregisterFilter FltUntagFile FltVetoBypassIo FltWriteFile FltWriteFileEx
            FltpTraceRedirectedFileIo
        """,
    },
    "tests/windows_wdkd3d_api.rs": {
        "wdkd3d_exportabsent_census": """
            D3DKMTChangeSurfacePointer
        """,
        "wdkd3d_positional_child": """
            D3DKMTCheckExclusiveOwnership
        """,
        "wdkd3d_shape_child": """
            D3DKMTCreateAllocation D3DKMTOpenAdapterFromHdc D3DKMTRegisterTrimNotification
            D3DKMTSetVidPnSourceOwner D3DKMTSetVidPnSourceOwner1 D3DKMTUnregisterTrimNotification
        """,
        "wdkd3d_validation_surface_exact": """
            D3DKMTAcquireKeyedMutex D3DKMTAcquireKeyedMutex2 D3DKMTAdjustFullscreenGamma
            D3DKMTCancelPresents D3DKMTChangeVideoMemoryReservation D3DKMTCheckMonitorPowerState
            D3DKMTCheckMultiPlaneOverlaySupport D3DKMTCheckMultiPlaneOverlaySupport2
            D3DKMTCheckMultiPlaneOverlaySupport3 D3DKMTCheckOcclusion D3DKMTCheckSharedResourceAccess
            D3DKMTCheckVidPnExclusiveOwnership D3DKMTCloseAdapter D3DKMTConfigureSharedResource
            D3DKMTCreateAllocation2 D3DKMTCreateContext D3DKMTCreateContextVirtual
            D3DKMTCreateDCFromMemory D3DKMTCreateDevice D3DKMTCreateHwContext D3DKMTCreateHwQueue
            D3DKMTCreateKeyedMutex D3DKMTCreateKeyedMutex2 D3DKMTCreateOutputDupl D3DKMTCreateOverlay
            D3DKMTCreatePagingQueue D3DKMTCreateProtectedSession D3DKMTCreateSynchronizationObject
            D3DKMTCreateSynchronizationObject2 D3DKMTDestroyAllocation D3DKMTDestroyAllocation2
            D3DKMTDestroyContext D3DKMTDestroyDCFromMemory D3DKMTDestroyDevice D3DKMTDestroyHwContext
            D3DKMTDestroyHwQueue D3DKMTDestroyKeyedMutex D3DKMTDestroyOutputDupl D3DKMTDestroyOverlay
            D3DKMTDestroyPagingQueue D3DKMTDestroyProtectedSession D3DKMTDestroySynchronizationObject
            D3DKMTEnumAdapters D3DKMTEnumAdapters2 D3DKMTEnumAdapters3 D3DKMTEscape D3DKMTEvict
            D3DKMTFlipOverlay D3DKMTFlushHeapTransitions D3DKMTFreeGpuVirtualAddress
            D3DKMTGetAllocationPriority D3DKMTGetContextInProcessSchedulingPriority
            D3DKMTGetContextSchedulingPriority D3DKMTGetDWMVerticalBlankEvent D3DKMTGetDeviceState
            D3DKMTGetDisplayModeList D3DKMTGetMultiPlaneOverlayCaps D3DKMTGetMultisampleMethodList
            D3DKMTGetOverlayState D3DKMTGetPostCompositionCaps D3DKMTGetPresentHistory
            D3DKMTGetPresentQueueEvent D3DKMTGetProcessDeviceRemovalSupport
            D3DKMTGetProcessSchedulingPriorityClass D3DKMTGetResourcePresentPrivateDriverData
            D3DKMTGetRuntimeData D3DKMTGetScanLine D3DKMTGetSharedPrimaryHandle
            D3DKMTGetSharedResourceAdapterLuid D3DKMTInvalidateActiveVidPn D3DKMTInvalidateCache
            D3DKMTLock D3DKMTLock2 D3DKMTMakeResident D3DKMTMapGpuVirtualAddress D3DKMTMarkDeviceAsError
            D3DKMTOfferAllocations D3DKMTOpenAdapterFromDeviceName D3DKMTOpenAdapterFromGdiDisplayName
            D3DKMTOpenAdapterFromLuid D3DKMTOpenKeyedMutex D3DKMTOpenKeyedMutex2
            D3DKMTOpenKeyedMutexFromNtHandle D3DKMTOpenNtHandleFromName
            D3DKMTOpenProtectedSessionFromNtHandle D3DKMTOpenResource D3DKMTOpenResource2
            D3DKMTOpenResourceFromNtHandle D3DKMTOpenSyncObjectFromNtHandle
            D3DKMTOpenSyncObjectFromNtHandle2 D3DKMTOpenSyncObjectNtHandleFromName
            D3DKMTOpenSynchronizationObject D3DKMTOutputDuplGetFrameInfo D3DKMTOutputDuplGetMetaData
            D3DKMTOutputDuplGetPointerShapeData D3DKMTOutputDuplPresent D3DKMTOutputDuplPresentToHwQueue
            D3DKMTOutputDuplReleaseFrame D3DKMTPollDisplayChildren D3DKMTPresent
            D3DKMTPresentMultiPlaneOverlay D3DKMTPresentMultiPlaneOverlay2
            D3DKMTPresentMultiPlaneOverlay3 D3DKMTPresentRedirected D3DKMTQueryAdapterInfo
            D3DKMTQueryAllocationResidency D3DKMTQueryClockCalibration D3DKMTQueryFSEBlock
            D3DKMTQueryProcessOfferInfo D3DKMTQueryProtectedSessionInfoFromNtHandle
            D3DKMTQueryProtectedSessionStatus D3DKMTQueryRemoteVidPnSourceFromGdiDisplayName
            D3DKMTQueryResourceInfo D3DKMTQueryResourceInfoFromNtHandle D3DKMTQueryStatistics
            D3DKMTQueryVidPnExclusiveOwnership D3DKMTQueryVideoMemoryInfo D3DKMTReclaimAllocations
            D3DKMTReclaimAllocations2 D3DKMTRegisterVailProcess D3DKMTReleaseKeyedMutex
            D3DKMTReleaseKeyedMutex2 D3DKMTReleaseProcessVidPnSourceOwners D3DKMTRender
            D3DKMTReserveGpuVirtualAddress D3DKMTSetAllocationPriority
            D3DKMTSetContextInProcessSchedulingPriority D3DKMTSetContextSchedulingPriority
            D3DKMTSetDisplayMode D3DKMTSetDisplayPrivateDriverFormat D3DKMTSetFSEBlock
            D3DKMTSetGammaRamp D3DKMTSetHwProtectionTeardownRecovery D3DKMTSetMonitorColorSpaceTransform
            D3DKMTSetProcessSchedulingPriorityClass D3DKMTSetQueuedLimit D3DKMTSetStablePowerState
            D3DKMTSetSyncRefreshCountWaitTarget D3DKMTSetVidPnSourceHwProtection
            D3DKMTSetVidPnSourceOwner2 D3DKMTShareObjects D3DKMTSharedPrimaryLockNotification
            D3DKMTSharedPrimaryUnLockNotification D3DKMTSignalSynchronizationObject
            D3DKMTSignalSynchronizationObject2 D3DKMTSignalSynchronizationObjectFromCpu
            D3DKMTSignalSynchronizationObjectFromGpu D3DKMTSignalSynchronizationObjectFromGpu2
            D3DKMTSubmitCommand D3DKMTSubmitCommandToHwQueue D3DKMTSubmitPresentBltToHwQueue
            D3DKMTSubmitPresentToHwQueue D3DKMTSubmitSignalSyncObjectsToHwQueue
            D3DKMTSubmitWaitForSyncObjectsToHwQueue D3DKMTTrimProcessCommitment D3DKMTUnlock
            D3DKMTUnlock2 D3DKMTUpdateAllocationProperty D3DKMTUpdateGpuVirtualAddress
            D3DKMTUpdateOverlay D3DKMTWaitForIdle D3DKMTWaitForSynchronizationObject
            D3DKMTWaitForSynchronizationObject2 D3DKMTWaitForSynchronizationObjectFromCpu
            D3DKMTWaitForSynchronizationObjectFromGpu D3DKMTWaitForVerticalBlankEvent
            D3DKMTWaitForVerticalBlankEvent2
        """,
    },
    "tests/windows_wdkndis_api.rs": {
        "wdkndis_crash_candidates_verified": """
            NdisAcquireReadWriteLock NdisAllocateMemoryWithTag NdisCancelTimer NdisClAddParty
            NdisClCloseAddressFamily NdisClCloseCall NdisClDeregisterSap
            NdisClGetProtocolVcContextFromTapiCallId NdisClIncomingCallComplete NdisClMakeCall
            NdisClModifyCallQoS NdisClRegisterSap NdisCloseConfiguration NdisCloseFile NdisCmActivateVc
            NdisCmAddPartyComplete NdisCmCloseAddressFamilyComplete NdisCmCloseCallComplete
            NdisCmDeactivateVc NdisCmDeregisterSapComplete NdisCmDispatchCallConnected
            NdisCmDispatchIncomingCall NdisCmDispatchIncomingCallQoSChange
            NdisCmDispatchIncomingCloseCall NdisCmDispatchIncomingDropParty NdisCmDropPartyComplete
            NdisCmMakeCallComplete NdisCmModifyCallQoSComplete NdisCmOpenAddressFamilyComplete
            NdisCmRegisterSapComplete NdisCoCreateVc NdisCoDeleteVc NdisCoGetTapiCallId
            NdisCompleteDmaTransfer NdisCopyBuffer NdisFreeMemory NdisGetCurrentProcessorCounts
            NdisGetCurrentProcessorCpuUsage NdisGetRoutineAddress NdisGetSharedDataAlignment
            NdisIMAssociateMiniport NdisIMCancelInitializeDeviceInstance
            NdisIMDeInitializeDeviceInstance NdisIMGetBindingContext NdisIMInitializeDeviceInstanceEx
            NdisInitializeEvent NdisInitializeReadWriteLock NdisInitializeTimer
            NdisMAllocateSharedMemory NdisMAllocateSharedMemoryAsync NdisMCancelTimer NdisMCloseLog
            NdisMCmActivateVc NdisMCmDeactivateVc NdisMCmDeleteVc NdisMCmRegisterAddressFamily
            NdisMCoActivateVcComplete NdisMCoDeactivateVcComplete NdisMCreateLog
            NdisMDeregisterDmaChannel NdisMFlushLog NdisMFreeSharedMemory NdisMGetDeviceProperty
            NdisMGetDmaAlignment NdisMInitializeTimer NdisMMapIoSpace NdisMQueryAdapterInstanceName
            NdisMReadDmaCounter NdisMRegisterDmaChannel NdisMRegisterIoPortRange NdisMRemoveMiniport
            NdisMSetPeriodicTimer NdisMSleep NdisMUnmapIoSpace NdisMWriteLogData NdisMapFile
            NdisOpenConfigurationKeyByIndex NdisOpenConfigurationKeyByName NdisOpenFile
            NdisQueryAdapterInstanceName NdisQueryBindInstanceName NdisReEnumerateProtocolBindings
            NdisReadConfiguration NdisReadNetworkAddress NdisReleaseReadWriteLock NdisResetEvent
            NdisSetEvent NdisSetPeriodicTimer NdisSetTimer NdisSetTimerEx NdisSetupDmaTransfer
            NdisSystemProcessorCount NdisUnmapFile NdisWaitEvent NdisWriteConfiguration
            NdisWriteEventLogEntry
        """,
        "wdkndis_validation_surface_positional": """
            NdisClDropParty NdisCoAssignInstanceName NdisDeregisterTdiCallBack
            NdisGeneratePartialCancelId NdisGetVersion NdisInitializeString NdisMCmCreateVc
            NdisMDeregisterIoPortRange NdisRegisterTdiCallBack NdisUpdateSharedMemory
            NdisWriteErrorLogEntry
        """,
    },
    "tests/windows_wdkreg_api.rs": {
        "wdkreg_validation_surface_exact": """
            NtCommitRegistryTransaction NtCreateKey NtCreateKeyTransacted NtCreateRegistryTransaction
            NtDeleteKey NtDeleteValueKey NtEnumerateKey NtEnumerateValueKey NtFlushKey
            NtNotifyChangeMultipleKeys NtOpenKey NtOpenKeyEx NtOpenKeyTransacted NtOpenKeyTransactedEx
            NtOpenRegistryTransaction NtQueryKey NtQueryMultipleValueKey NtQueryValueKey NtRenameKey
            NtRestoreKey NtRollbackRegistryTransaction NtSaveKey NtSaveKeyEx NtSetInformationKey
            NtSetValueKey ZwCommitRegistryTransaction ZwCreateKey ZwCreateKeyTransacted
            ZwCreateRegistryTransaction ZwDeleteKey ZwDeleteValueKey ZwEnumerateKey ZwEnumerateValueKey
            ZwFlushKey ZwNotifyChangeMultipleKeys ZwOpenKey ZwOpenKeyEx ZwOpenKeyTransacted
            ZwOpenKeyTransactedEx ZwOpenRegistryTransaction ZwQueryKey ZwQueryMultipleValueKey
            ZwQueryValueKey ZwRenameKey ZwRestoreKey ZwRollbackRegistryTransaction ZwSaveKey ZwSaveKeyEx
            ZwSetInformationKey ZwSetValueKey
        """,
    },
    "tests/windows_wdkth_api.rs": {
        "wdkth_positional_child": """
            NtTerminateProcess ZwTerminateProcess
        """,
        "wdkth_validation_surface_exact": """
            NtCancelTimer NtCreateTimer NtOpenEvent NtOpenProcess NtOpenTimer NtQueryInformationProcess
            NtQueryInformationThread NtSetInformationThread NtSetTimer NtSetTimerEx
            NtWaitForSingleObject ZwCancelTimer ZwCreateTimer ZwOpenEvent ZwOpenProcess ZwOpenTimer
            ZwQueryInformationProcess ZwQueryInformationThread ZwSetInformationThread ZwSetTimer
            ZwSetTimerEx ZwWaitForSingleObject
        """,
    },
    "tests/windows_wdkoffreg_api.rs": {
        "wdkoffreg_exportabsent_census": """
            ORShutdown ORStart
        """,
        "wdkoffreg_shape_child": """
            ORCloseHive ORCloseKey ORCreateHive ORCreateKey ORDeleteKey ORDeleteValue OREnumKey
            OREnumValue ORGetKeySecurity ORGetValue ORGetVersion ORGetVirtualFlags OROpenHive
            OROpenHiveByHandle OROpenKey ORQueryInfoKey ORRenameKey ORSaveHive ORSetKeySecurity
            ORSetValue ORSetVirtualFlags
        """,
        "wdkoffreg_validation_surface_exact": """
            ORMergeHives
        """,
    },
    "tests/windows_wdksi_api.rs": {
        "wdksi_validation_surface_exact": """
            NtQuerySystemInformation NtQuerySystemTime NtQueryTimerResolution ZwQuerySystemInformation
            ZwQuerySystemTime ZwQueryTimerResolution
        """,
    },
    "tests/windows_wdkmem_api.rs": {
        "wdkmem_validation_surface_exact": """
            NtMapViewOfSection NtOpenSection NtUnmapViewOfSection ZwMapViewOfSection ZwOpenSection
            ZwUnmapViewOfSection
        """,
    },
    "tests/windows_wdkhid_api.rs": {
        "wdkhid_shape_child": """
            VhfAsyncOperationComplete VhfCreate VhfDelete VhfReadReportSubmit VhfStart
        """,
    },
    "tests/windows_wdkwfp_api.rs": {
        "wdkwfp_hostabsent_census": """
            FwpmBfeStateGet0 FwpmBfeStateSubscribeChanges0 FwpmBfeStateUnsubscribeChanges0
        """,
    },
    "tests/windows_wdkfound_api.rs": {
        "wdkfound_validation_surface_exact": """
            NtClose NtQueryObject
        """,
    },
    "tests/windows_wdkio_api.rs": {
        "wdkio_validation_surface_exact": """
            NtDeviceIoControlFile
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
        "power_destructive_surface_census": """
            PowerReplaceDefaultPowerSchemes PowerRestoreDefaultPowerSchemes
        """,
        "power_destructive_surface_census": """
            PowerReplaceDefaultPowerSchemes PowerRestoreDefaultPowerSchemes
        """,
    },
    "tests/windows_usb_api.rs": {
        "usb_crash_child": """
            WinUsb_GetDescriptor WinUsb_GetOverlappedResult WinUsb_Initialize
            WinUsb_ParseConfigurationDescriptor WinUsb_RegisterIsochBuffer
        """,
        "usb_validation_surface_exact": """
            WinUsb_AbortPipe WinUsb_ControlTransfer WinUsb_FlushPipe WinUsb_Free
            WinUsb_GetAdjustedFrameNumber WinUsb_GetAssociatedInterface
            WinUsb_GetCurrentAlternateSetting WinUsb_GetCurrentFrameNumber
            WinUsb_GetCurrentFrameNumberAndQpc WinUsb_GetPipePolicy WinUsb_GetPowerPolicy
            WinUsb_ParseDescriptors WinUsb_QueryDeviceInformation WinUsb_QueryInterfaceSettings
            WinUsb_QueryPipe WinUsb_QueryPipeEx WinUsb_ReadIsochPipe WinUsb_ReadIsochPipeAsap
            WinUsb_ReadPipe WinUsb_ResetPipe WinUsb_SetCurrentAlternateSetting WinUsb_SetPipePolicy
            WinUsb_SetPowerPolicy WinUsb_StartTrackingForTimeSync WinUsb_StopTrackingForTimeSync
            WinUsb_UnregisterIsochBuffer WinUsb_WriteIsochPipe WinUsb_WriteIsochPipeAsap
            WinUsb_WritePipe
        """,
    },
    "tests/windows_tabletpc_api.rs": {
        "recognizer_census_positive": """
            GetAllRecognizers
        """,
        "tpc_shape_child": """
            CreateRecognizer
        """,
        "tpc_validation_surface_exact": """
            AddStroke AddWordsToWordList AdviseInkChange CreateContext DestroyContext DestroyRecognizer
            DestroyWordList EndInkInput GetBestResultString GetLatticePtr GetLeftSeparator
            GetRecoAttributes GetResultPropertyList GetRightSeparator GetUnicodeRanges IsStringSupported
            LoadCachedAttributes MakeWordList Process SetEnabledUnicodeRanges SetFactoid SetFlags
            SetGuide SetTextContext SetWordList
        """,
    },
    "tests/windows_touch_api.rs": {
        "touch_validation_surface_positional": """
            CloseGestureInfoHandle CloseTouchInputHandle GetGestureConfig GetGestureExtraArgs
            GetGestureInfo GetTouchInputInfo IsTouchWindow RegisterTouchWindow SetGestureConfig
            UnregisterTouchWindow
        """,
    },
    "tests/windows_urlmon_api.rs": {
        "url_string_machinery_positive": """
            CoInternetCombineUrl CoInternetCompareUrl CoInternetGetProtocolFlags
            CoInternetGetSecurityUrl CoInternetGetSecurityUrlEx CoInternetIsFeatureEnabled
            CoInternetIsFeatureEnabledForUrl CoInternetIsFeatureZoneElevationEnabled CoInternetParseIUri
            CoInternetParseUrl CoInternetQueryInfo
        """,
        "urlmon_crash_child": """
            CoGetClassObjectFromURL FindMediaTypeClass IEInstallScope URLDownloadToFileA
            URLOpenBlockingStreamA URLOpenPullStreamA URLOpenStreamA WriteHitLogging
        """,
        "urlmon_dead_stubs_exact": """
            GetClassURL GetSoftwareUpdateInfo IsLoggingEnabledA IsLoggingEnabledW
            SetSoftwareUpdateAdvertisementState
        """,
        "urlmon_validation_surface_exact": """
            CoInternetCombineIUri CoInternetCombineUrlEx CoInternetIsFeatureEnabledForIUri
            CoInternetSetFeatureEnabled CompatFlagsFromClsid CopyBindInfo CopyStgMedium
            CreateAsyncBindCtx CreateAsyncBindCtxEx CreateFormatEnumerator CreateURLMoniker
            CreateURLMonikerEx CreateURLMonikerEx2 FaultInIEFeature FindMediaType FindMimeFromData
            GetClassFileOrMime GetComponentIDFromCLSSPEC HlinkNavigateMoniker HlinkNavigateString
            HlinkSimpleNavigateToMoniker HlinkSimpleNavigateToString IEGetUserPrivateNamespaceName
            IsAsyncMoniker IsValidURL MkParseDisplayNameEx ObtainUserAgentString
            RegisterBindStatusCallback RegisterFormatEnumerator RegisterMediaTypeClass
            RegisterMediaTypes ReleaseBindInfo RevokeBindStatusCallback RevokeFormatEnumerator
            SetAccessForIEAppContainer URLDownloadToCacheFileA URLDownloadToCacheFileW
            URLDownloadToFileW URLOpenBlockingStreamW URLOpenPullStreamW URLOpenStreamW
            UrlMkGetSessionOption UrlMkSetSessionOption
        """,
        "zone_security_manager_positive": """
            CoInternetCreateSecurityManager CoInternetCreateZoneManager CoInternetGetSession
            CompareSecurityIds HlinkGoBack HlinkGoForward
        """,
    },
    "tests/windows_vhd_api.rs": {
        "vhd_crash_child": """
            ApplySnapshotVhdSet DeleteSnapshotVhdSet GetAllAttachedVirtualDiskPhysicalPaths ModifyVhdSet
            QueryChangesVirtualDisk TakeSnapshotVhdSet
        """,
        "vhd_validation_surface_exact": """
            AddVirtualDiskParent AttachVirtualDisk BreakMirrorVirtualDisk CompactVirtualDisk
            CompleteForkVirtualDisk CreateVirtualDisk DeleteVirtualDiskMetadata DetachVirtualDisk
            EnumerateVirtualDiskMetadata ExpandVirtualDisk ForkVirtualDisk
            GetStorageDependencyInformation GetVirtualDiskInformation GetVirtualDiskMetadata
            GetVirtualDiskOperationProgress GetVirtualDiskPhysicalPath MergeVirtualDisk
            MirrorVirtualDisk OpenVirtualDisk RawSCSIVirtualDisk ResizeVirtualDisk
            SetVirtualDiskInformation SetVirtualDiskMetadata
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
    "tests/windows_foundation_api.rs": {
        "handle_duplication_information_comparison_library_and_close_execute": """
            CloseHandle CompareObjectHandles DuplicateHandle FreeLibrary GetHandleInformation
            SetHandleInformation
        """,
        "thread_error_and_status_translation_roundtrip": """
            GetLastError RtlNtStatusToDosError SetLastError SetLastErrorEx
        """,
        "global_and_local_free_release_zeroed_allocations": """
            GlobalFree LocalFree
        """,
        "bstr_allocation_reallocation_pinning_and_lengths_execute": """
            SysAddRefString SysAllocString SysAllocStringByteLen SysAllocStringLen SysFreeString
            SysReAllocString SysReAllocStringLen SysReleaseString SysStringByteLen SysStringLen
        """,
    },
    "tests/windows_system_small_api.rs": {
        "correlation_vector_initializes_increments_extends_and_validates": """
            RtlInitializeCorrelationVector RtlValidateCorrelationVector RtlIncrementCorrelationVector
            RtlExtendCorrelationVector
        """,
        "thread_profiling_enable_query_read_and_disable_execute_on_current_thread": """
            QueryThreadProfiling EnableThreadProfiling ReadThreadProfilingData DisableThreadProfiling
        """,
        "customer_experience_improvement_program_state_is_stable_within_process": """
            CeipIsOptedIn
        """,
        "operation_recorder_start_and_discard_end_execute": """
            OperationStart OperationEnd
        """,
        "image_file_machines_identify_current_executable_and_reject_missing_image": """
            RtlGetImageFileMachines
        """,
    },
    "tests/windows_wts_api.rs": {
        "wts_open_server_variants_positive": """
            WTSOpenServerA WTSOpenServerExA WTSOpenServerExW
        """,
        "wts_server_lifecycle_positive": """
            WTSCloseServer WTSOpenServerW
        """,
        "wts_session_census_positive": """
            ProcessIdToSessionId
        """,
        "wts_shape_child": """
            WTSEnumerateSessionsExA WTSEnumerateSessionsExW
        """,
        "wts_validation_surface_positional": """
            WTSConnectSessionA WTSConnectSessionW WTSCreateListenerA WTSCreateListenerW
            WTSDisconnectSession WTSEnableChildSessions WTSEnumerateListenersA WTSEnumerateListenersW
            WTSEnumerateProcessesA WTSEnumerateProcessesExA WTSEnumerateProcessesExW
            WTSEnumerateProcessesW WTSEnumerateServersA WTSEnumerateServersW WTSEnumerateSessionsA
            WTSEnumerateSessionsW WTSFreeMemory WTSFreeMemoryExA WTSFreeMemoryExW
            WTSGetActiveConsoleSessionId WTSGetChildSessionId WTSGetListenerSecurityA
            WTSGetListenerSecurityW WTSIsChildSessionsEnabled WTSLogoffSession WTSQueryListenerConfigA
            WTSQueryListenerConfigW WTSQuerySessionInformationA WTSQuerySessionInformationW
            WTSQueryUserConfigA WTSQueryUserConfigW WTSQueryUserToken WTSRegisterSessionNotification
            WTSRegisterSessionNotificationEx WTSSendMessageA WTSSendMessageW WTSSetListenerSecurityA
            WTSSetListenerSecurityW WTSSetRenderHint WTSSetUserConfigA WTSSetUserConfigW
            WTSShutdownSystem WTSStartRemoteControlSessionA WTSStartRemoteControlSessionW
            WTSStopRemoteControlSession WTSTerminateProcess WTSUnRegisterSessionNotification
            WTSUnRegisterSessionNotificationEx WTSVirtualChannelClose WTSVirtualChannelOpen
            WTSVirtualChannelOpenEx WTSVirtualChannelPurgeInput WTSVirtualChannelPurgeOutput
            WTSVirtualChannelQuery WTSVirtualChannelRead WTSVirtualChannelWrite WTSWaitSystemEvent
        """,
    },
    "tests/windows_xinput_api.rs": {
        "xinput_state_capabilities_battery_audio_and_zero_vibration_execute": """
            XInputEnable XInputGetAudioDeviceIds XInputGetBatteryInformation XInputGetCapabilities
            XInputGetState XInputSetState
        """,
        "xinput_keystroke_reports_empty_or_valid_controller_event": """
            XInputGetKeystroke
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
    "tests/windows_mailslots_api.rs": {
        "mailslot_ansi_and_wide_servers_accept_info_changes_and_messages": """
            CreateMailslotA CreateMailslotW GetMailslotInfo SetMailslotInfo
        """,
    },
    "tests/windows_system_kernel_api.rs": {
        "rtl_slist_operations_preserve_lifo_order_and_depth": """
            RtlInitializeSListHead RtlQueryDepthSList RtlFirstEntrySList
            RtlInterlockedPushEntrySList RtlInterlockedPopEntrySList
            RtlInterlockedFlushSList RtlInterlockedPushListSListEx
        """,
    },
    "tests/windows_cloudfilters_api.rs": {
        "cf_crash_child": """
            CfExecute CfGetPlaceholderStateFromFindData CfGetPlatformInfo CfSetCorrelationVector
        """,
        "cf_validation_surface_exact": """
            CfCloseHandle CfConnectSyncRoot CfConvertToPlaceholder CfCreatePlaceholders
            CfDehydratePlaceholder CfDisconnectSyncRoot CfGetCorrelationVector CfGetPlaceholderInfo
            CfGetPlaceholderRangeInfo CfGetPlaceholderRangeInfoForHydration
            CfGetPlaceholderStateFromAttributeTag CfGetPlaceholderStateFromFileInfo
            CfGetSyncRootInfoByHandle CfGetSyncRootInfoByPath CfGetTransferKey
            CfGetWin32HandleFromProtectedHandle CfHydratePlaceholder CfOpenFileWithOplock
            CfQuerySyncProviderStatus CfReferenceProtectedHandle CfRegisterSyncRoot
            CfReleaseProtectedHandle CfReleaseTransferKey CfReportProviderProgress
            CfReportProviderProgress2 CfReportSyncStatus CfRevertPlaceholder CfSetInSyncState
            CfSetPinState CfUnregisterSyncRoot CfUpdatePlaceholder CfUpdateSyncProviderStatus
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
    "tests/windows_dde_api.rs": {
        "atom_lifecycle_positive": """
            AddAtomW DeleteAtom FindAtomW
        """,
        "clipboard_census_positive": """
            CountClipboardFormats GetClipboardSequenceNumber GetPriorityClipboardFormat
        """,
        "dde_shape_child": """
            DdeInitializeA DdeInitializeW
        """,
        "dde_validation_surface_positional": """
            AddAtomA AddClipboardFormatListener ChangeClipboardChain CloseClipboard
            DdeAbandonTransaction DdeAccessData DdeAddData DdeClientTransaction DdeCmpStringHandles
            DdeConnect DdeConnectList DdeCreateDataHandle DdeCreateStringHandleA DdeCreateStringHandleW
            DdeDisconnect DdeDisconnectList DdeEnableCallback DdeFreeDataHandle DdeFreeStringHandle
            DdeGetData DdeGetLastError DdeImpersonateClient DdeKeepStringHandle DdeNameService
            DdePostAdvise DdeQueryConvInfo DdeQueryNextServer DdeQueryStringA DdeQueryStringW
            DdeReconnect DdeSetQualityOfService DdeSetUserHandle DdeUnaccessData DdeUninitialize
            EmptyClipboard EnumClipboardFormats FindAtomA FreeDDElParam GetAtomNameA GetAtomNameW
            GetClipboardData GetClipboardFormatNameA GetClipboardFormatNameW GetClipboardOwner
            GetClipboardViewer GetOpenClipboardWindow GetUpdatedClipboardFormats GlobalAddAtomA
            GlobalAddAtomExA GlobalAddAtomExW GlobalAddAtomW GlobalDeleteAtom GlobalFindAtomA
            GlobalFindAtomW GlobalGetAtomNameA GlobalGetAtomNameW ImpersonateDdeClientWindow
            InitAtomTable IsClipboardFormatAvailable OpenClipboard PackDDElParam
            RegisterClipboardFormatA RegisterClipboardFormatW RemoveClipboardFormatListener
            ReuseDDElParam SetClipboardData SetClipboardViewer SetWinMetaFileBits UnpackDDElParam
        """,
    },
    "tests/windows_ddi_api.rs": {
        "ddi_positional_shape_child": """
            CM_Is_Version_Available_Ex DiInstallDevice DiInstallDriverA DiInstallDriverW
            DiRollbackDriver DiShowUpdateDevice DiUninstallDevice DiUninstallDriverA DiUninstallDriverW
            InstallHinfSectionA SetupAddInstallSectionToDiskSpaceListA
            SetupAddInstallSectionToDiskSpaceListW SetupAddSectionToDiskSpaceListA
            SetupAddSectionToDiskSpaceListW SetupAddToDiskSpaceListA SetupAddToDiskSpaceListW
            SetupAddToSourceListA SetupAddToSourceListW SetupAdjustDiskSpaceListA
            SetupAdjustDiskSpaceListW SetupCancelTemporarySourceList SetupCloseFileQueue
            SetupCloseInfFile SetupCloseLog SetupCommitFileQueueA SetupCommitFileQueueW
            SetupConfigureWmiFromInfSectionA SetupConfigureWmiFromInfSectionW SetupCopyErrorA
            SetupCopyErrorW SetupCopyOEMInfA SetupCopyOEMInfW SetupCreateDiskSpaceListW
            SetupDefaultQueueCallbackA SetupDefaultQueueCallbackW SetupDestroyDiskSpaceList
            SetupDiAskForOEMDisk SetupDiBuildClassInfoList SetupDiBuildClassInfoListExA
            SetupDiBuildClassInfoListExW SetupDiBuildDriverInfoList SetupDiCallClassInstaller
            SetupDiCancelDriverInfoSearch SetupDiChangeState SetupDiClassGuidsFromNameA
            SetupDiClassGuidsFromNameExA SetupDiClassGuidsFromNameExW SetupDiClassGuidsFromNameW
            SetupDiClassNameFromGuidA SetupDiClassNameFromGuidExA SetupDiClassNameFromGuidExW
            SetupDiClassNameFromGuidW SetupDiCreateDeviceInfoA SetupDiCreateDeviceInfoList
            SetupDiCreateDeviceInfoListExA SetupDiCreateDeviceInfoW SetupDiCreateDeviceInterfaceA
            SetupDiCreateDeviceInterfaceW SetupDiDeleteDevRegKey SetupDiDeleteDeviceInfo
            SetupDiDeleteDeviceInterfaceData SetupDiDeleteDeviceInterfaceRegKey
            SetupDiDestroyClassImageList SetupDiDestroyDeviceInfoList SetupDiDestroyDriverInfoList
            SetupDiDrawMiniIcon SetupDiEnumDeviceInfo SetupDiEnumDeviceInterfaces SetupDiEnumDriverInfoA
            SetupDiEnumDriverInfoW SetupDiGetActualModelsSectionA SetupDiGetActualModelsSectionW
            SetupDiGetActualSectionToInstallA SetupDiGetActualSectionToInstallExA
            SetupDiGetClassBitmapIndex SetupDiGetClassDescriptionA SetupDiGetClassDescriptionExA
            SetupDiGetClassDescriptionExW SetupDiGetClassDescriptionW SetupDiGetClassDevPropertySheetsA
            SetupDiGetClassDevPropertySheetsW SetupDiGetClassImageIndex SetupDiGetClassImageList
            SetupDiGetClassImageListExA SetupDiGetClassImageListExW SetupDiGetClassInstallParamsA
            SetupDiGetClassInstallParamsW SetupDiGetClassPropertyExW SetupDiGetClassPropertyKeys
            SetupDiGetClassPropertyKeysExW SetupDiGetClassPropertyW SetupDiGetClassRegistryPropertyA
            SetupDiGetClassRegistryPropertyW SetupDiGetCustomDevicePropertyA
            SetupDiGetCustomDevicePropertyW SetupDiGetDeviceInfoListClass
            SetupDiGetDeviceInfoListDetailA SetupDiGetDeviceInfoListDetailW
            SetupDiGetDeviceInstallParamsA SetupDiGetDeviceInstallParamsW SetupDiGetDeviceInstanceIdA
            SetupDiGetDeviceInstanceIdW SetupDiGetDeviceInterfaceAlias SetupDiGetDeviceInterfaceDetailA
            SetupDiGetDeviceInterfaceDetailW SetupDiGetDeviceInterfacePropertyKeys
            SetupDiGetDeviceInterfacePropertyW SetupDiGetDevicePropertyKeys SetupDiGetDevicePropertyW
            SetupDiGetDeviceRegistryPropertyA SetupDiGetDeviceRegistryPropertyW
            SetupDiGetDriverInfoDetailA SetupDiGetDriverInfoDetailW SetupDiGetDriverInstallParamsA
            SetupDiGetDriverInstallParamsW SetupDiGetHwProfileFriendlyNameA
            SetupDiGetHwProfileFriendlyNameExA SetupDiGetHwProfileFriendlyNameExW
            SetupDiGetHwProfileFriendlyNameW SetupDiGetHwProfileList SetupDiGetHwProfileListExA
            SetupDiGetHwProfileListExW SetupDiGetINFClassA SetupDiGetINFClassW SetupDiGetSelectedDevice
            SetupDiGetSelectedDriverA SetupDiGetSelectedDriverW SetupDiGetWizardPage
            SetupDiInstallClassA SetupDiInstallClassExA SetupDiInstallClassExW SetupDiInstallClassW
            SetupDiInstallDevice SetupDiInstallDeviceInterfaces SetupDiInstallDriverFiles
            SetupDiLoadClassIcon SetupDiLoadDeviceIcon SetupDiOpenDeviceInfoA SetupDiOpenDeviceInfoW
            SetupDiOpenDeviceInterfaceA SetupDiOpenDeviceInterfaceW SetupDiRegisterCoDeviceInstallers
            SetupDiRegisterDeviceInfo SetupDiRemoveDevice SetupDiRemoveDeviceInterface
            SetupDiRestartDevices SetupDiSelectBestCompatDrv SetupDiSelectDevice SetupDiSelectOEMDrv
            SetupDiSetClassInstallParamsA SetupDiSetClassInstallParamsW SetupDiSetClassPropertyExW
            SetupDiSetClassPropertyW SetupDiSetClassRegistryPropertyA SetupDiSetClassRegistryPropertyW
            SetupDiSetDeviceInstallParamsA SetupDiSetDeviceInstallParamsW
            SetupDiSetDeviceInterfaceDefault SetupDiSetDeviceInterfacePropertyW
            SetupDiSetDevicePropertyW SetupDiSetDeviceRegistryPropertyA
            SetupDiSetDeviceRegistryPropertyW SetupDiSetDriverInstallParamsA
            SetupDiSetDriverInstallParamsW SetupDiSetSelectedDevice SetupDiSetSelectedDriverA
            SetupDiSetSelectedDriverW SetupDiUnremoveDevice SetupDuplicateDiskSpaceListA
            SetupDuplicateDiskSpaceListW SetupEnumInfSectionsA SetupEnumInfSectionsW SetupFindFirstLineA
            SetupFindFirstLineW SetupFindNextLine SetupFindNextMatchLineA SetupFindNextMatchLineW
            SetupFreeSourceListA SetupFreeSourceListW SetupGetBackupInformationA
            SetupGetBackupInformationW SetupGetBinaryField SetupGetFieldCount
            SetupGetFileCompressionInfoExA SetupGetFileCompressionInfoExW SetupGetFileQueueCount
            SetupGetFileQueueFlags SetupGetInfDriverStoreLocationA SetupGetInfDriverStoreLocationW
            SetupGetInfFileListA SetupGetInfFileListW SetupGetInfInformationA SetupGetInfInformationW
            SetupGetInfPublishedNameA SetupGetInfPublishedNameW SetupGetIntField SetupGetLineByIndexA
            SetupGetLineByIndexW SetupGetLineTextA SetupGetLineTextW SetupGetMultiSzFieldA
            SetupGetMultiSzFieldW SetupGetNonInteractiveMode SetupGetSourceFileLocationA
            SetupGetSourceFileLocationW SetupGetSourceFileSizeA SetupGetSourceFileSizeW
            SetupGetSourceInfoA SetupGetSourceInfoW SetupGetStringFieldA SetupGetStringFieldW
            SetupGetTargetPathA SetupGetTargetPathW SetupGetThreadLogToken SetupInstallFileA
            SetupInstallFileExA SetupInstallFileExW SetupInstallFileW SetupInstallFilesFromInfSectionA
            SetupInstallFilesFromInfSectionW SetupInstallFromInfSectionA SetupInstallFromInfSectionW
            SetupInstallServicesFromInfSectionA SetupInstallServicesFromInfSectionExA
            SetupInstallServicesFromInfSectionExW SetupInstallServicesFromInfSectionW
            SetupIterateCabinetA SetupIterateCabinetW SetupLogErrorA SetupLogErrorW SetupLogFileA
            SetupLogFileW SetupOpenAppendInfFileA SetupOpenAppendInfFileW SetupOpenLog
            SetupPrepareQueueForRestoreA SetupPrepareQueueForRestoreW SetupPromptForDiskA
            SetupPromptForDiskW SetupQueryDrivesInDiskSpaceListA SetupQueryDrivesInDiskSpaceListW
            SetupQueryFileLogA SetupQueryFileLogW SetupQueryInfFileInformationA
            SetupQueryInfFileInformationW SetupQueryInfOriginalFileInformationA
            SetupQueryInfOriginalFileInformationW SetupQueryInfVersionInformationA
            SetupQueryInfVersionInformationW SetupQuerySourceListA SetupQuerySourceListW
            SetupQuerySpaceRequiredOnDriveA SetupQuerySpaceRequiredOnDriveW SetupQueueCopyA
            SetupQueueCopyIndirectA SetupQueueCopyIndirectW SetupQueueCopySectionA
            SetupQueueCopySectionW SetupQueueCopyW SetupQueueDefaultCopyA SetupQueueDefaultCopyW
            SetupQueueDeleteA SetupQueueDeleteSectionA SetupQueueDeleteSectionW SetupQueueDeleteW
            SetupQueueRenameA SetupQueueRenameSectionA SetupQueueRenameSectionW SetupQueueRenameW
            SetupRemoveFileLogEntryA SetupRemoveFileLogEntryW SetupRemoveFromDiskSpaceListA
            SetupRemoveFromDiskSpaceListW SetupRemoveFromSourceListA SetupRemoveFromSourceListW
            SetupRemoveInstallSectionFromDiskSpaceListA SetupRemoveInstallSectionFromDiskSpaceListW
            SetupRemoveSectionFromDiskSpaceListA SetupRemoveSectionFromDiskSpaceListW
            SetupScanFileQueueA SetupScanFileQueueW SetupSetDirectoryIdA SetupSetDirectoryIdExA
            SetupSetDirectoryIdExW SetupSetDirectoryIdW SetupSetFileQueueAlternatePlatformA
            SetupSetFileQueueAlternatePlatformW SetupSetFileQueueFlags SetupSetNonInteractiveMode
            SetupSetPlatformPathOverrideA SetupSetPlatformPathOverrideW SetupSetSourceListA
            SetupSetSourceListW SetupSetThreadLogToken SetupTermDefaultQueueCallback
            SetupTerminateFileLog SetupUninstallNewlyCopiedInfs SetupUninstallOEMInfA
            SetupUninstallOEMInfW SetupVerifyInfFileA SetupVerifyInfFileW SetupWriteTextLog
            SetupWriteTextLogError SetupWriteTextLogInfLine UpdateDriverForPlugAndPlayDevicesA
            UpdateDriverForPlugAndPlayDevicesW
        """,
        "ddi_shape_child": """
            DiShowUpdateDriver InstallHinfSectionW SetupBackupErrorA SetupBackupErrorW SetupDeleteErrorA
            SetupDeleteErrorW SetupDiGetActualSectionToInstallExW SetupDiGetActualSectionToInstallW
            SetupPromptReboot SetupRenameErrorA SetupRenameErrorW
        """,
        "ddi_validation_surface_exact": """
            CM_Add_Empty_Log_Conf CM_Add_Empty_Log_Conf_Ex CM_Add_IDA CM_Add_IDW CM_Add_ID_ExA
            CM_Add_ID_ExW CM_Add_Range CM_Add_Res_Des CM_Add_Res_Des_Ex CM_Connect_MachineA
            CM_Connect_MachineW CM_Create_DevNodeA CM_Create_DevNodeW CM_Create_DevNode_ExA
            CM_Create_DevNode_ExW CM_Create_Range_List CM_Delete_Class_Key CM_Delete_Class_Key_Ex
            CM_Delete_DevNode_Key CM_Delete_DevNode_Key_Ex CM_Delete_Device_Interface_KeyA
            CM_Delete_Device_Interface_KeyW CM_Delete_Device_Interface_Key_ExA
            CM_Delete_Device_Interface_Key_ExW CM_Delete_Range CM_Detect_Resource_Conflict
            CM_Detect_Resource_Conflict_Ex CM_Disable_DevNode CM_Disable_DevNode_Ex
            CM_Disconnect_Machine CM_Dup_Range_List CM_Enable_DevNode CM_Enable_DevNode_Ex
            CM_Enumerate_Classes CM_Enumerate_Classes_Ex CM_Enumerate_EnumeratorsA
            CM_Enumerate_EnumeratorsW CM_Enumerate_Enumerators_ExA CM_Enumerate_Enumerators_ExW
            CM_Find_Range CM_First_Range CM_Free_Log_Conf CM_Free_Log_Conf_Ex CM_Free_Log_Conf_Handle
            CM_Free_Range_List CM_Free_Res_Des CM_Free_Res_Des_Ex CM_Free_Res_Des_Handle
            CM_Free_Resource_Conflict_Handle CM_Get_Child CM_Get_Child_Ex CM_Get_Class_Key_NameA
            CM_Get_Class_Key_NameW CM_Get_Class_Key_Name_ExA CM_Get_Class_Key_Name_ExW
            CM_Get_Class_NameA CM_Get_Class_NameW CM_Get_Class_Name_ExA CM_Get_Class_Name_ExW
            CM_Get_Class_PropertyW CM_Get_Class_Property_ExW CM_Get_Class_Property_Keys
            CM_Get_Class_Property_Keys_Ex CM_Get_Class_Registry_PropertyA
            CM_Get_Class_Registry_PropertyW CM_Get_Depth CM_Get_Depth_Ex CM_Get_DevNode_Custom_PropertyA
            CM_Get_DevNode_Custom_PropertyW CM_Get_DevNode_Custom_Property_ExA
            CM_Get_DevNode_Custom_Property_ExW CM_Get_DevNode_PropertyW CM_Get_DevNode_Property_ExW
            CM_Get_DevNode_Property_Keys CM_Get_DevNode_Property_Keys_Ex
            CM_Get_DevNode_Registry_PropertyA CM_Get_DevNode_Registry_PropertyW
            CM_Get_DevNode_Registry_Property_ExA CM_Get_DevNode_Registry_Property_ExW
            CM_Get_DevNode_Status CM_Get_DevNode_Status_Ex CM_Get_Device_IDA CM_Get_Device_IDW
            CM_Get_Device_ID_ExA CM_Get_Device_ID_ExW CM_Get_Device_ID_ListA CM_Get_Device_ID_ListW
            CM_Get_Device_ID_List_ExA CM_Get_Device_ID_List_ExW CM_Get_Device_ID_List_SizeA
            CM_Get_Device_ID_List_SizeW CM_Get_Device_ID_List_Size_ExA CM_Get_Device_ID_List_Size_ExW
            CM_Get_Device_ID_Size CM_Get_Device_ID_Size_Ex CM_Get_Device_Interface_AliasA
            CM_Get_Device_Interface_AliasW CM_Get_Device_Interface_Alias_ExA
            CM_Get_Device_Interface_Alias_ExW CM_Get_Device_Interface_ListA
            CM_Get_Device_Interface_ListW CM_Get_Device_Interface_List_ExA
            CM_Get_Device_Interface_List_ExW CM_Get_Device_Interface_List_SizeA
            CM_Get_Device_Interface_List_SizeW CM_Get_Device_Interface_List_Size_ExA
            CM_Get_Device_Interface_List_Size_ExW CM_Get_Device_Interface_PropertyW
            CM_Get_Device_Interface_Property_ExW CM_Get_Device_Interface_Property_KeysW
            CM_Get_Device_Interface_Property_Keys_ExW CM_Get_First_Log_Conf CM_Get_First_Log_Conf_Ex
            CM_Get_Global_State CM_Get_Global_State_Ex CM_Get_HW_Prof_FlagsA CM_Get_HW_Prof_FlagsW
            CM_Get_HW_Prof_Flags_ExA CM_Get_HW_Prof_Flags_ExW CM_Get_Hardware_Profile_InfoA
            CM_Get_Hardware_Profile_InfoW CM_Get_Hardware_Profile_Info_ExA
            CM_Get_Hardware_Profile_Info_ExW CM_Get_Log_Conf_Priority CM_Get_Log_Conf_Priority_Ex
            CM_Get_Next_Log_Conf CM_Get_Next_Log_Conf_Ex CM_Get_Next_Res_Des CM_Get_Next_Res_Des_Ex
            CM_Get_Parent CM_Get_Parent_Ex CM_Get_Res_Des_Data CM_Get_Res_Des_Data_Ex
            CM_Get_Res_Des_Data_Size CM_Get_Res_Des_Data_Size_Ex CM_Get_Resource_Conflict_Count
            CM_Get_Resource_Conflict_DetailsA CM_Get_Resource_Conflict_DetailsW CM_Get_Sibling
            CM_Get_Sibling_Ex CM_Get_Version CM_Get_Version_Ex CM_Intersect_Range_List
            CM_Invert_Range_List CM_Is_Dock_Station_Present CM_Is_Dock_Station_Present_Ex
            CM_Locate_DevNodeA CM_Locate_DevNodeW CM_Locate_DevNode_ExA CM_Locate_DevNode_ExW
            CM_Merge_Range_List CM_Modify_Res_Des CM_Modify_Res_Des_Ex CM_Move_DevNode
            CM_Move_DevNode_Ex CM_Next_Range CM_Open_Class_KeyA CM_Open_Class_KeyW CM_Open_Class_Key_ExA
            CM_Open_Class_Key_ExW CM_Open_DevNode_Key CM_Open_DevNode_Key_Ex
            CM_Open_Device_Interface_KeyA CM_Open_Device_Interface_KeyW CM_Open_Device_Interface_Key_ExA
            CM_Open_Device_Interface_Key_ExW CM_Query_And_Remove_SubTreeA CM_Query_And_Remove_SubTreeW
            CM_Query_And_Remove_SubTree_ExA CM_Query_And_Remove_SubTree_ExW
            CM_Query_Arbitrator_Free_Data CM_Query_Arbitrator_Free_Data_Ex CM_Query_Arbitrator_Free_Size
            CM_Query_Arbitrator_Free_Size_Ex CM_Query_Remove_SubTree CM_Query_Remove_SubTree_Ex
            CM_Query_Resource_Conflict_List CM_Reenumerate_DevNode CM_Reenumerate_DevNode_Ex
            CM_Register_Device_Driver CM_Register_Device_Driver_Ex CM_Register_Device_InterfaceA
            CM_Register_Device_InterfaceW CM_Register_Device_Interface_ExA
            CM_Register_Device_Interface_ExW CM_Register_Notification CM_Remove_SubTree
            CM_Remove_SubTree_Ex CM_Request_Device_EjectA CM_Request_Device_EjectW
            CM_Request_Device_Eject_ExA CM_Request_Device_Eject_ExW CM_Request_Eject_PC
            CM_Request_Eject_PC_Ex CM_Run_Detection CM_Run_Detection_Ex CM_Set_Class_PropertyW
            CM_Set_Class_Property_ExW CM_Set_Class_Registry_PropertyA CM_Set_Class_Registry_PropertyW
            CM_Set_DevNode_Problem CM_Set_DevNode_Problem_Ex CM_Set_DevNode_PropertyW
            CM_Set_DevNode_Property_ExW CM_Set_DevNode_Registry_PropertyA
            CM_Set_DevNode_Registry_PropertyW CM_Set_DevNode_Registry_Property_ExA
            CM_Set_DevNode_Registry_Property_ExW CM_Set_Device_Interface_PropertyW
            CM_Set_Device_Interface_Property_ExW CM_Set_HW_Prof CM_Set_HW_Prof_Ex CM_Set_HW_Prof_FlagsA
            CM_Set_HW_Prof_FlagsW CM_Set_HW_Prof_Flags_ExA CM_Set_HW_Prof_Flags_ExW CM_Setup_DevNode
            CM_Setup_DevNode_Ex CM_Test_Range_Available CM_Uninstall_DevNode CM_Uninstall_DevNode_Ex
            CM_Unregister_Device_InterfaceA CM_Unregister_Device_InterfaceW
            CM_Unregister_Device_Interface_ExA CM_Unregister_Device_Interface_ExW
            CM_Unregister_Notification SetupCreateDiskSpaceListA SetupDecompressOrCopyFileA
            SetupDecompressOrCopyFileW SetupDiCreateDevRegKeyA SetupDiCreateDevRegKeyW
            SetupDiCreateDeviceInfoListExW SetupDiCreateDeviceInterfaceRegKeyA
            SetupDiCreateDeviceInterfaceRegKeyW SetupDiGetClassDevsA SetupDiGetClassDevsExA
            SetupDiGetClassDevsExW SetupDiGetClassDevsW SetupDiOpenClassRegKey SetupDiOpenClassRegKeyExA
            SetupDiOpenClassRegKeyExW SetupDiOpenDevRegKey SetupDiOpenDeviceInterfaceRegKey
            SetupGetFileCompressionInfoA SetupGetFileCompressionInfoW SetupGetLineCountA
            SetupGetLineCountW SetupInitDefaultQueueCallback SetupInitDefaultQueueCallbackEx
            SetupInitializeFileLogA SetupInitializeFileLogW SetupOpenFileQueue SetupOpenInfFileA
            SetupOpenInfFileW SetupOpenMasterInf
        """,
        "ddi_version_census_positive": """
            CMP_WaitNoPendingInstallEvents CM_Is_Version_Available CM_MapCrToWin32Err
        """,
    },
    "tests/windows_ddq_api.rs": {
        "ddq_crash_child": """
            DdqFreeDiagnosticRecordLocaleTags DdqFreeDiagnosticRecordPage
            DdqFreeDiagnosticRecordProducerCategories DdqFreeDiagnosticRecordProducers
            DdqFreeDiagnosticReport DdqGetDiagnosticRecordAtIndex DdqGetDiagnosticRecordCategoryAtIndex
            DdqGetDiagnosticRecordCategoryCount DdqGetDiagnosticRecordCount
            DdqGetDiagnosticRecordLocaleTagAtIndex DdqGetDiagnosticRecordLocaleTagCount
            DdqGetDiagnosticRecordProducerAtIndex DdqGetDiagnosticRecordProducerCount
            DdqGetDiagnosticReportAtIndex DdqGetDiagnosticReportCount
        """,
        "ddq_validation_surface_exact": """
            DdqCancelDiagnosticRecordOperation DdqCloseSession DdqCreateSession
            DdqExtractDiagnosticReport DdqGetDiagnosticDataAccessLevelAllowed
            DdqGetDiagnosticRecordBinaryDistribution DdqGetDiagnosticRecordLocaleTags
            DdqGetDiagnosticRecordPage DdqGetDiagnosticRecordPayload
            DdqGetDiagnosticRecordProducerCategories DdqGetDiagnosticRecordProducers
            DdqGetDiagnosticRecordStats DdqGetDiagnosticRecordSummary
            DdqGetDiagnosticRecordTagDistribution DdqGetDiagnosticReport
            DdqGetDiagnosticReportStoreReportCount DdqGetSessionAccessLevel
            DdqGetTranscriptConfiguration DdqIsDiagnosticRecordSampledIn DdqSetTranscriptConfiguration
        """,
    },
    "tests/windows_display_api.rs": {
        "disp_shape_child": """
            EngAcquireSemaphore EngFindResource EngGetCurrentCodePage EngQueryLocalTime
            EngReleaseSemaphore XLATEOBJ_piVector
        """,
        "display_config_census_positive": """
            GetDisplayConfigBufferSizes
        """,
        "display_validation_surface_exact": """
            CLIPOBJ_cEnumStart DisplayConfigGetDeviceInfo DisplayConfigSetDeviceInfo
            HT_Get8BPPFormatPalette HT_Get8BPPMaskPalette QueryDisplayConfig STROBJ_bEnum
            STROBJ_bEnumPositionsOnly SetDisplayConfig XFORMOBJ_iGetXform XLATEOBJ_iXlate
        """,
        "display_validation_surface_positional": """
            BRUSHOBJ_hGetColorTransform BRUSHOBJ_pvAllocRbrush BRUSHOBJ_pvGetRbrush
            BRUSHOBJ_ulGetBrushColor CLIPOBJ_bEnum CLIPOBJ_ppoGetPath
            CapabilitiesRequestAndCapabilitiesReply DegaussMonitor DestroyPhysicalMonitor
            DestroyPhysicalMonitors EngAlphaBlend EngAssociateSurface EngBitBlt EngCheckAbort
            EngComputeGlyphSet EngCopyBits EngCreateBitmap EngCreateClip EngCreateDeviceBitmap
            EngCreateDeviceSurface EngCreatePalette EngCreateSemaphore EngDeleteClip EngDeletePalette
            EngDeletePath EngDeleteSemaphore EngDeleteSurface EngEraseSurface EngFillPath EngFreeModule
            EngGetDriverName EngGetPrinterDataFileName EngGradientFill EngLineTo EngLoadModule
            EngLockSurface EngMarkBandingSurface EngMultiByteToUnicodeN EngMultiByteToWideChar EngPaint
            EngPlgBlt EngQueryEMFInfo EngStretchBlt EngStretchBltROP EngStrokeAndFillPath EngStrokePath
            EngTextOut EngTransparentBlt EngUnicodeToMultiByteN EngUnlockSurface EngWideCharToMultiByte
            FONTOBJ_cGetAllGlyphHandles FONTOBJ_cGetGlyphs FONTOBJ_pQueryGlyphAttrs FONTOBJ_pfdg
            FONTOBJ_pifi FONTOBJ_pvTrueTypeFontFile FONTOBJ_pxoGetXform FONTOBJ_vGetInfo
            GetAutoRotationState GetCapabilitiesStringLength GetDisplayAutoRotationPreferences
            GetMonitorBrightness GetMonitorCapabilities GetMonitorColorTemperature GetMonitorContrast
            GetMonitorDisplayAreaPosition GetMonitorDisplayAreaSize GetMonitorRedGreenOrBlueDrive
            GetMonitorRedGreenOrBlueGain GetMonitorTechnologyType
            GetNumberOfPhysicalMonitorsFromHMONITOR GetPhysicalMonitorsFromHMONITOR GetTimingReport
            GetVCPFeatureAndVCPFeatureReply PATHOBJ_bEnum PATHOBJ_bEnumClipLines PATHOBJ_vEnumStart
            PATHOBJ_vEnumStartClipLines PATHOBJ_vGetBounds RestoreMonitorFactoryColorDefaults
            RestoreMonitorFactoryDefaults STROBJ_bGetAdvanceWidths STROBJ_dwGetCodePage
            STROBJ_vEnumStart SaveCurrentMonitorSettings SaveCurrentSettings
            SetDisplayAutoRotationPreferences SetMonitorBrightness SetMonitorColorTemperature
            SetMonitorContrast SetMonitorDisplayAreaPosition SetMonitorDisplayAreaSize
            SetMonitorRedGreenOrBlueDrive SetMonitorRedGreenOrBlueGain SetVCPFeature
            XFORMOBJ_bApplyXform XLATEOBJ_cGetPalette XLATEOBJ_hGetColorTransform
        """,
    },
    "tests/windows_dlg_api.rs": {
        "dlg_shape_child": """
            PrintDlgExW
        """,
        "dlg_validation_surface_exact": """
            ChooseColorA ChooseColorW ChooseFontA ChooseFontW FindTextA FindTextW GetOpenFileNameA
            GetOpenFileNameW GetSaveFileNameA GetSaveFileNameW PageSetupDlgA PageSetupDlgW PrintDlgA
            PrintDlgExA PrintDlgW ReplaceTextA ReplaceTextW
        """,
        "filetitle_extraction_positive_exact": """
            CommDlgExtendedError GetFileTitleA GetFileTitleW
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
        "d2d_print_control_adds_pages_and_closes": """
            ID2D1Device_CreatePrintControl
            ID2D1PrintControl_AddPage
            ID2D1PrintControl_Close
        """,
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
    "tests/windows_cryptui_api.rs": {
        "cryptui_shape_child": """
            CryptUIDlgViewCertificateA CryptUIDlgViewCertificateW CryptUIWizDigitalSign CryptUIWizExport
            CryptUIWizImport
        """,
        "cryptui_validation_surface_exact": """
            CertSelectionGetSerializedBlob
        """,
        "cryptui_validation_surface_positional": """
            CryptUIDlgCertMgr CryptUIDlgSelectCertificateFromStore CryptUIDlgViewContext
            CryptUIWizFreeDigitalSignContext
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
    "tests/windows_wfp_api.rs": {
        "wfp_engine_lifecycle_positive": """
            FwpmEngineClose0 FwpmEngineOpen0
        """,
        "wfp_validation_surface_exact": """
            FwpmCalloutAdd0 FwpmCalloutCreateEnumHandle0 FwpmCalloutDeleteById0 FwpmCalloutDeleteByKey0
            FwpmCalloutEnum0 FwpmCalloutGetById0 FwpmCalloutGetByKey0 FwpmCalloutGetSecurityInfoByKey0
            FwpmCalloutSetSecurityInfoByKey0 FwpmCalloutSubscribeChanges0 FwpmCalloutSubscriptionsGet0
            FwpmConnectionCreateEnumHandle0 FwpmConnectionEnum0 FwpmConnectionGetById0
            FwpmConnectionGetSecurityInfo0 FwpmConnectionSetSecurityInfo0 FwpmConnectionSubscribe0
            FwpmDynamicKeywordSubscribe0 FwpmEngineGetOption0 FwpmEngineGetSecurityInfo0
            FwpmEngineSetOption0 FwpmEngineSetSecurityInfo0 FwpmFilterAdd0 FwpmFilterCreateEnumHandle0
            FwpmFilterDeleteById0 FwpmFilterDeleteByKey0 FwpmFilterEnum0 FwpmFilterGetById0
            FwpmFilterGetByKey0 FwpmFilterGetSecurityInfoByKey0 FwpmFilterSetSecurityInfoByKey0
            FwpmFilterSubscribeChanges0 FwpmFilterSubscriptionsGet0 FwpmGetAppIdFromFileName0
            FwpmIPsecTunnelAdd0 FwpmIPsecTunnelAdd1 FwpmIPsecTunnelAdd2 FwpmIPsecTunnelAdd3
            FwpmIPsecTunnelDeleteByKey0 FwpmLayerCreateEnumHandle0 FwpmLayerEnum0 FwpmLayerGetById0
            FwpmLayerGetByKey0 FwpmLayerGetSecurityInfoByKey0 FwpmLayerSetSecurityInfoByKey0
            FwpmNetEventCreateEnumHandle0 FwpmNetEventEnum0 FwpmNetEventEnum1 FwpmNetEventEnum2
            FwpmNetEventEnum3 FwpmNetEventEnum4 FwpmNetEventEnum5 FwpmNetEventSubscribe0
            FwpmNetEventSubscribe1 FwpmNetEventSubscribe2 FwpmNetEventSubscribe3 FwpmNetEventSubscribe4
            FwpmNetEventSubscriptionsGet0 FwpmNetEventsGetSecurityInfo0 FwpmNetEventsSetSecurityInfo0
            FwpmProviderAdd0 FwpmProviderContextAdd0 FwpmProviderContextAdd1 FwpmProviderContextAdd2
            FwpmProviderContextAdd3 FwpmProviderContextCreateEnumHandle0 FwpmProviderContextDeleteById0
            FwpmProviderContextDeleteByKey0 FwpmProviderContextEnum0 FwpmProviderContextEnum1
            FwpmProviderContextEnum2 FwpmProviderContextEnum3 FwpmProviderContextGetById0
            FwpmProviderContextGetById1 FwpmProviderContextGetById2 FwpmProviderContextGetById3
            FwpmProviderContextGetByKey0 FwpmProviderContextGetByKey1 FwpmProviderContextGetByKey2
            FwpmProviderContextGetByKey3 FwpmProviderContextGetSecurityInfoByKey0
            FwpmProviderContextSetSecurityInfoByKey0 FwpmProviderContextSubscribeChanges0
            FwpmProviderContextSubscriptionsGet0 FwpmProviderCreateEnumHandle0 FwpmProviderDeleteByKey0
            FwpmProviderEnum0 FwpmProviderGetByKey0 FwpmProviderGetSecurityInfoByKey0
            FwpmProviderSetSecurityInfoByKey0 FwpmProviderSubscribeChanges0
            FwpmProviderSubscriptionsGet0 FwpmSessionCreateEnumHandle0 FwpmSessionEnum0 FwpmSubLayerAdd0
            FwpmSubLayerCreateEnumHandle0 FwpmSubLayerDeleteByKey0 FwpmSubLayerEnum0
            FwpmSubLayerGetByKey0 FwpmSubLayerGetSecurityInfoByKey0 FwpmSubLayerSetSecurityInfoByKey0
            FwpmSubLayerSubscribeChanges0 FwpmSubLayerSubscriptionsGet0 FwpmSystemPortsGet0
            FwpmSystemPortsSubscribe0 FwpmTransactionAbort0 FwpmTransactionBegin0 FwpmTransactionCommit0
            FwpmvSwitchEventSubscribe0 FwpmvSwitchEventsGetSecurityInfo0
            FwpmvSwitchEventsSetSecurityInfo0 IPsecDospGetSecurityInfo0 IPsecDospGetStatistics0
            IPsecDospSetSecurityInfo0 IPsecDospStateCreateEnumHandle0 IPsecDospStateEnum0
            IPsecGetStatistics0 IPsecGetStatistics1 IPsecKeyManagerAddAndRegister0
            IPsecKeyManagerGetSecurityInfoByKey0 IPsecKeyManagerSetSecurityInfoByKey0
            IPsecKeyManagersGet0 IPsecSaContextAddInbound0 IPsecSaContextAddInbound1
            IPsecSaContextAddOutbound0 IPsecSaContextAddOutbound1 IPsecSaContextCreate0
            IPsecSaContextCreate1 IPsecSaContextCreateEnumHandle0 IPsecSaContextDeleteById0
            IPsecSaContextEnum0 IPsecSaContextEnum1 IPsecSaContextExpire0 IPsecSaContextGetById0
            IPsecSaContextGetById1 IPsecSaContextGetSpi0 IPsecSaContextGetSpi1 IPsecSaContextSetSpi0
            IPsecSaContextSubscribe0 IPsecSaContextSubscriptionsGet0 IPsecSaContextUpdate0
            IPsecSaCreateEnumHandle0 IPsecSaDbGetSecurityInfo0 IPsecSaDbSetSecurityInfo0 IPsecSaEnum0
            IPsecSaEnum1 IkeextGetStatistics0 IkeextGetStatistics1 IkeextSaCreateEnumHandle0
            IkeextSaDbGetSecurityInfo0 IkeextSaDbSetSecurityInfo0 IkeextSaDeleteById0 IkeextSaEnum0
            IkeextSaEnum1 IkeextSaEnum2 IkeextSaGetById0 IkeextSaGetById1 IkeextSaGetById2
        """,
        "wfp_validation_surface_positional": """
            FwpmCalloutDestroyEnumHandle0 FwpmCalloutUnsubscribeChanges0
            FwpmConnectionDestroyEnumHandle0 FwpmConnectionUnsubscribe0 FwpmDynamicKeywordUnsubscribe0
            FwpmFilterDestroyEnumHandle0 FwpmFilterUnsubscribeChanges0 FwpmFreeMemory0
            FwpmLayerDestroyEnumHandle0 FwpmNetEventDestroyEnumHandle0 FwpmNetEventUnsubscribe0
            FwpmProviderContextDestroyEnumHandle0 FwpmProviderContextUnsubscribeChanges0
            FwpmProviderDestroyEnumHandle0 FwpmProviderUnsubscribeChanges0 FwpmSessionDestroyEnumHandle0
            FwpmSubLayerDestroyEnumHandle0 FwpmSubLayerUnsubscribeChanges0 FwpmSystemPortsUnsubscribe0
            FwpmvSwitchEventUnsubscribe0 IPsecDospStateDestroyEnumHandle0
            IPsecKeyManagerUnregisterAndDelete0 IPsecSaContextDestroyEnumHandle0
            IPsecSaContextUnsubscribe0 IPsecSaDestroyEnumHandle0 IkeextSaDestroyEnumHandle0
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

    "tests/windows_gaming_api.rs": {
        "expanded_resource_census_positive": """
            ReleaseExclusiveCpuSets
        """,
        "gaming_crash_child": """
            GetExpandedResourceExclusiveCpuCount GetGamingDeviceModelInformation HasExpandedResources
        """,
        "gaming_tcui_validation_surface_exact": """
            CheckGamingPrivilegeSilently CheckGamingPrivilegeSilentlyForUser CheckGamingPrivilegeWithUI
            CheckGamingPrivilegeWithUIForUser ProcessPendingGameUI ShowChangeFriendRelationshipUI
            ShowChangeFriendRelationshipUIForUser ShowCustomizeUserProfileUI
            ShowCustomizeUserProfileUIForUser ShowFindFriendsUI ShowFindFriendsUIForUser ShowGameInfoUI
            ShowGameInfoUIForUser ShowGameInviteUI ShowGameInviteUIForUser ShowGameInviteUIWithContext
            ShowGameInviteUIWithContextForUser ShowPlayerPickerUI ShowPlayerPickerUIForUser
            ShowProfileCardUI ShowProfileCardUIForUser ShowTitleAchievementsUI
            ShowTitleAchievementsUIForUser ShowUserSettingsUI ShowUserSettingsUIForUser
            TryCancelPendingGameUI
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

    "tests/windows_devquery_api.rs": {
        "dq_shape_child": """
            DevCloseObjectQuery DevFindProperty DevGetObjects DevGetObjectsEx
        """,
        "dq_validation_surface_exact": """
            DevCreateObjectQuery DevCreateObjectQueryEx DevCreateObjectQueryFromId
            DevCreateObjectQueryFromIdEx DevCreateObjectQueryFromIds DevCreateObjectQueryFromIdsEx
            DevGetObjectProperties DevGetObjectPropertiesEx
        """,
        "dq_validation_surface_positional": """
            DevFreeObjectProperties DevFreeObjects
        """,
    },
    "tests/windows_dfs_api.rs": {
        "dfs_validation": """
            NetDfsAdd NetDfsAddFtRoot NetDfsAddRootTarget NetDfsAddStdRoot NetDfsEnum
            NetDfsGetClientInfo NetDfsGetFtContainerSecurity NetDfsGetInfo NetDfsGetSecurity
            NetDfsGetStdContainerSecurity NetDfsGetSupportedNamespaceVersion NetDfsMove NetDfsRemove
            NetDfsRemoveFtRoot NetDfsRemoveFtRootForced NetDfsRemoveRootTarget NetDfsRemoveStdRoot
            NetDfsSetClientInfo NetDfsSetFtContainerSecurity NetDfsSetInfo NetDfsSetSecurity
            NetDfsSetStdContainerSecurity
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

    "tests/windows_certificates_api.rs": {
        "certadm_host_is_genuinely_absent": """
            CertSrvBackupClose CertSrvBackupEnd CertSrvBackupFree CertSrvBackupGetBackupLogsW
            CertSrvBackupGetDatabaseNamesW CertSrvBackupGetDynamicFileListW CertSrvBackupOpenFileW
            CertSrvBackupPrepareW CertSrvBackupRead CertSrvBackupTruncateLogs CertSrvIsServerOnlineW
            CertSrvRestoreEnd CertSrvRestoreGetDatabaseLocationsW CertSrvRestorePrepareW
            CertSrvRestoreRegisterComplete CertSrvRestoreRegisterThroughFile CertSrvRestoreRegisterW
            CertSrvServerControlW
        """,
        "certs_crash_child": """
            PstGetCertificateChain PstGetCertificates PstValidate
        """,
        "pst_validation_surface_exact": """
            PstAcquirePrivateKey PstGetTrustAnchors PstGetTrustAnchorsEx PstGetUserNameForCertificate
            PstMapCertificate
        """,
    },
    "tests/windows_clr_api.rs": {
        "clr_absent_exports_machine_truth": """
            CorLaunchApplication GetCLRIdentityManager
        """,
        "clr_shape_child": """
            CLRCreateInstance ClrCreateManagedInstance CorBindToCurrentRuntime CorBindToRuntime
            CorBindToRuntimeByCfg CorBindToRuntimeEx CorBindToRuntimeHost CorExitProcess
        """,
        "clr_validation_surface_exact": """
            CallFunctionShim CreateDebuggingInterfaceFromVersion GetCORRequiredVersion
            GetCORSystemDirectory GetCORVersion GetFileVersion GetRealProcAddress
            GetRequestedRuntimeInfo GetRequestedRuntimeVersion GetRequestedRuntimeVersionForCLSID
            GetVersionFromProcess LoadLibraryShim LoadStringRC LoadStringRCEx LockClrVersion
            RunDll32ShimW
        """,
        "clr_validation_surface_positional": """
            CorMarkThreadInThreadPool
        """,
    },
    "tests/windows_clustering_api.rs": {
        "clus_positional_shape_child": """
            AddClusterNode AddClusterNodeEx AddClusterStorageNode CloseCluster CloseClusterGroup
            CloseClusterGroupSet CloseClusterNetInterface CloseClusterNetwork CloseClusterNode
            CloseClusterNotifyPort ClusterGetVolumeNameForVolumeMountPoint ClusterGetVolumePathName
            ClusterGroupOpenEnum ClusterGroupOpenEnumEx ClusterGroupSetOpenEnum
            ClusterIsPathOnSharedVolume ClusterNetInterfaceOpenEnum ClusterNetworkOpenEnum
            ClusterNodeOpenEnum ClusterNodeOpenEnumEx ClusterOpenEnum ClusterOpenEnumEx
            ClusterResourceOpenEnum ClusterResourceOpenEnumEx ClusterResourceTypeOpenEnum
            CreateClusterAvailabilitySet CreateClusterGroup CreateClusterGroupEx CreateClusterGroupSet
            CreateClusterNotifyPort CreateClusterNotifyPortV2 CreateClusterResource
            CreateClusterResourceEx GetClusterFromGroup GetClusterFromNetInterface GetClusterFromNode
            GetClusterFromResource GetClusterGroupKey GetClusterKey GetClusterNetInterfaceKey
            GetClusterNodeKey GetClusterResourceKey GetClusterResourceNetworkName
            GetClusterResourceTypeKey OpenCluster OpenClusterCryptProvider OpenClusterCryptProviderEx
            OpenClusterEx OpenClusterGroup OpenClusterGroupEx OpenClusterGroupSet
            OpenClusterNetInterface OpenClusterNetInterfaceEx OpenClusterNetwork OpenClusterNetworkEx
            OpenClusterNode OpenClusterNodeById OpenClusterNodeEx OpenClusterResource
            OpenClusterResourceEx RemoveClusterStorageNode ResUtilFreeEnvironment ResUtilGetCoreGroup
            ResUtilGetEnvironmentWithNetName ResUtilGetResourceDependency
            ResUtilGetResourceDependencyByClass ResUtilGetResourceDependencyByClassEx
            ResUtilGetResourceDependencyByName ResUtilGetResourceDependencyByNameEx
            ResUtilGetResourceDependencyEx ResUtilGetResourceNameDependency
            ResUtilGetResourceNameDependencyEx ResUtilGetSzValue ResUtilIsPathValid
            ResUtilIsResourceClassEqual ResUtilResourceTypesEqual ResUtilResourcesEqual
            SetAppInstanceCsvFlags
        """,
        "clus_shape_child": """
            ClusWorkerCheckTerminate ClusWorkerCreate ClusWorkerTerminate ClusterAffinityRuleControl
            ClusterCreateAffinityRule ClusterRegCreateKey ClusterRegCreateKeyEx ClusterRegOpenKey
            ClusterRemoveAffinityRule CreateCluster GetClusterFromNetwork GetClusterNetworkKey
            GetNodeCloudTypeDW GetNodeClusterState RegisterClusterResourceTypeNotifyV2
            ResUtilAddUnknownProperties ResUtilDupParameterBlock ResUtilDupString
            ResUtilEnumPrivateProperties ResUtilEnumProperties ResUtilFreeParameterBlock
            ResUtilGetAllProperties ResUtilGetBinaryProperty ResUtilGetBinaryValue
            ResUtilGetDwordProperty ResUtilGetDwordValue ResUtilGetFileTimeProperty
            ResUtilGetLongProperty ResUtilGetMultiSzProperty ResUtilGetPrivateProperties
            ResUtilGetProperties ResUtilGetPropertyFormats ResUtilGetQwordValue ResUtilGroupsEqual
            ResUtilLeftPaxosIsLessThanRight ResUtilPaxosComparer ResUtilPropertyListFromParameterBlock
            ResUtilRemoveResourceServiceEnvironment ResUtilSetExpandSzValue
            ResUtilSetResourceServiceEnvironment ResUtilSetResourceServiceStartParameters
            ResUtilSetSzValue ResUtilStopService ResUtilTerminateServiceProcessFromResDll
            ResUtilsDeleteKeyTree
        """,
        "clus_validation_surface_exact": """
            AddClusterGroupDependency AddClusterGroupDependencyEx AddClusterGroupSetDependency
            AddClusterGroupSetDependencyEx AddClusterGroupToGroupSetDependency
            AddClusterGroupToGroupSetDependencyEx AddClusterResourceDependency
            AddClusterResourceDependencyEx AddClusterResourceNode AddClusterResourceNodeEx
            AddCrossClusterGroupSetDependency AddResourceToClusterSharedVolumes BackupClusterDatabase
            CanResourceBeDependent CancelClusterGroupOperation ChangeClusterResourceGroup
            ChangeClusterResourceGroupEx ChangeClusterResourceGroupEx2 CloseClusterCryptProvider
            CloseClusterResource ClusAddClusterHealthFault ClusGetClusterHealthFaults
            ClusRemoveClusterHealthFault ClusWorkerTerminateEx ClusWorkersTerminate
            ClusapiSetReasonHandler ClusterAddGroupToAffinityRule ClusterAddGroupToGroupSet
            ClusterAddGroupToGroupSetWithDomains ClusterAddGroupToGroupSetWithDomainsEx
            ClusterClearBackupStateForSharedVolume ClusterCloseEnum ClusterCloseEnumEx ClusterControl
            ClusterControlEx ClusterDecrypt ClusterEncrypt ClusterEnum ClusterEnumEx ClusterGetEnumCount
            ClusterGetEnumCountEx ClusterGroupCloseEnum ClusterGroupCloseEnumEx ClusterGroupControl
            ClusterGroupControlEx ClusterGroupEnum ClusterGroupEnumEx ClusterGroupGetEnumCount
            ClusterGroupGetEnumCountEx ClusterGroupSetCloseEnum ClusterGroupSetControl
            ClusterGroupSetControlEx ClusterGroupSetEnum ClusterGroupSetGetEnumCount
            ClusterNetInterfaceCloseEnum ClusterNetInterfaceControl ClusterNetInterfaceControlEx
            ClusterNetInterfaceEnum ClusterNetworkCloseEnum ClusterNetworkControl
            ClusterNetworkControlEx ClusterNetworkEnum ClusterNetworkGetEnumCount ClusterNodeCloseEnum
            ClusterNodeCloseEnumEx ClusterNodeControl ClusterNodeControlEx ClusterNodeEnum
            ClusterNodeEnumEx ClusterNodeGetEnumCount ClusterNodeGetEnumCountEx ClusterNodeReplacement
            ClusterPrepareSharedVolumeForBackup ClusterRegBatchAddCommand
            ClusterRegBatchCloseNotification ClusterRegBatchReadCommand ClusterRegCloseBatch
            ClusterRegCloseBatchEx ClusterRegCloseBatchNotifyPort ClusterRegCloseKey
            ClusterRegCloseReadBatch ClusterRegCloseReadBatchEx ClusterRegCloseReadBatchReply
            ClusterRegCreateBatch ClusterRegCreateBatchNotifyPort ClusterRegCreateReadBatch
            ClusterRegDeleteKey ClusterRegDeleteKeyEx ClusterRegDeleteValue ClusterRegDeleteValueEx
            ClusterRegEnumKey ClusterRegEnumValue ClusterRegGetBatchNotification
            ClusterRegGetKeySecurity ClusterRegQueryInfoKey ClusterRegQueryValue
            ClusterRegReadBatchAddCommand ClusterRegReadBatchReplyNextCommand ClusterRegSetKeySecurity
            ClusterRegSetKeySecurityEx ClusterRegSetValue ClusterRegSetValueEx ClusterRegSyncDatabase
            ClusterRemoveGroupFromAffinityRule ClusterRemoveGroupFromGroupSet
            ClusterRemoveGroupFromGroupSetEx ClusterResourceCloseEnum ClusterResourceCloseEnumEx
            ClusterResourceControl ClusterResourceControlAsUser ClusterResourceControlAsUserEx
            ClusterResourceControlEx ClusterResourceEnum ClusterResourceEnumEx
            ClusterResourceGetEnumCount ClusterResourceGetEnumCountEx ClusterResourceTypeCloseEnum
            ClusterResourceTypeControl ClusterResourceTypeControlAsUser
            ClusterResourceTypeControlAsUserEx ClusterResourceTypeControlEx ClusterResourceTypeEnum
            ClusterResourceTypeGetEnumCount ClusterSetAccountAccess ClusterSharedVolumeSetSnapshotState
            ClusterUpgradeFunctionalLevel CreateClusterNameAccount CreateClusterResourceType
            CreateClusterResourceTypeEx DeleteClusterGroup DeleteClusterGroupEx DeleteClusterGroupSet
            DeleteClusterGroupSetEx DeleteClusterResource DeleteClusterResourceEx
            DeleteClusterResourceType DeleteClusterResourceTypeEx DestroyCluster DestroyClusterGroup
            DestroyClusterGroupEx DetermineCNOResTypeFromCluster DetermineCNOResTypeFromNodelist
            DetermineClusterCloudTypeFromCluster DetermineClusterCloudTypeFromNodelist EvictClusterNode
            EvictClusterNodeEx EvictClusterNodeEx2 FailClusterResource FailClusterResourceEx
            FreeClusterCrypt FreeClusterHealthFault FreeClusterHealthFaultArray GetClusterGroupState
            GetClusterInformation GetClusterNetInterface GetClusterNetInterfaceState GetClusterNetworkId
            GetClusterNetworkState GetClusterNodeId GetClusterNodeState GetClusterNotify
            GetClusterNotifyV2 GetClusterQuorumResource GetClusterResourceDependencyExpression
            GetClusterResourceState GetNotifyEventHandle InitializeClusterHealthFault
            InitializeClusterHealthFaultArray IsFileOnClusterSharedVolume MoveClusterGroup
            MoveClusterGroupEx MoveClusterGroupEx2 OfflineClusterGroup OfflineClusterGroupEx
            OfflineClusterGroupEx2 OfflineClusterResource OfflineClusterResourceEx
            OfflineClusterResourceEx2 OnlineClusterGroup OnlineClusterGroupEx OnlineClusterGroupEx2
            OnlineClusterResource OnlineClusterResourceEx OnlineClusterResourceEx2 PauseClusterNode
            PauseClusterNodeEx PauseClusterNodeEx2 QueryAppInstanceVersion RegisterAppInstance
            RegisterAppInstanceVersion RegisterClusterNotify RegisterClusterNotifyV2
            RemoveClusterGroupDependency RemoveClusterGroupDependencyEx RemoveClusterGroupSetDependency
            RemoveClusterGroupSetDependencyEx RemoveClusterGroupToGroupSetDependency
            RemoveClusterGroupToGroupSetDependencyEx RemoveClusterNameAccount
            RemoveClusterResourceDependency RemoveClusterResourceDependencyEx RemoveClusterResourceNode
            RemoveClusterResourceNodeEx RemoveCrossClusterGroupSetDependency
            RemoveResourceFromClusterSharedVolumes ResUtilCreateDirectoryTree ResUtilDupGroup
            ResUtilDupResource ResUtilEnumGroups ResUtilEnumGroupsEx ResUtilEnumResources
            ResUtilEnumResourcesEx ResUtilEnumResourcesEx2 ResUtilExpandEnvironmentStrings
            ResUtilFindBinaryProperty ResUtilFindDependentDiskResourceDriveLetter
            ResUtilFindDwordProperty ResUtilFindExpandSzProperty ResUtilFindExpandedSzProperty
            ResUtilFindFileTimeProperty ResUtilFindLongProperty ResUtilFindMultiSzProperty
            ResUtilFindSzProperty ResUtilFindULargeIntegerProperty ResUtilGetClusterGroupType
            ResUtilGetClusterId ResUtilGetClusterRoleState ResUtilGetCoreClusterResources
            ResUtilGetCoreClusterResourcesEx ResUtilGetPropertiesToParameterBlock ResUtilGetProperty
            ResUtilGetPropertySize ResUtilGetResourceDependentIPAddressProps ResUtilGetResourceName
            ResUtilGetSzProperty ResUtilNodeEnum ResUtilResourceDepEnum ResUtilSetBinaryValue
            ResUtilSetDwordValue ResUtilSetMultiSzValue ResUtilSetPrivatePropertyList
            ResUtilSetPropertyParameterBlock ResUtilSetPropertyParameterBlockEx ResUtilSetPropertyTable
            ResUtilSetPropertyTableEx ResUtilSetQwordValue ResUtilSetResourceServiceStartParametersEx
            ResUtilSetUnknownProperties ResUtilSetValueEx ResUtilStartResourceService
            ResUtilStopResourceService ResUtilVerifyPrivatePropertyList ResUtilVerifyPropertyTable
            ResUtilVerifyResourceService ResUtilVerifyService ResUtilVerifyShutdownSafe
            ResetAllAppInstanceVersions RestartClusterResource RestartClusterResourceEx
            RestoreClusterDatabase ResumeClusterNode ResumeClusterNodeEx ResumeClusterNodeEx2
            SetClusterGroupName SetClusterGroupNameEx SetClusterGroupNodeList SetClusterGroupNodeListEx
            SetClusterGroupSetDependencyExpression SetClusterGroupSetDependencyExpressionEx
            SetClusterName SetClusterNameEx SetClusterNetworkName SetClusterNetworkNameEx
            SetClusterNetworkPriorityOrder SetClusterQuorumResource SetClusterQuorumResourceEx
            SetClusterResourceDependencyExpression SetClusterResourceName SetClusterResourceNameEx
            SetClusterServiceAccountPassword SetGroupDependencyExpression SetGroupDependencyExpressionEx
        """,
    },
    "tests/windows_color_api.rs": {
        "color_shape_child": """
            CMCreateDeviceLinkProfile CMCreateProfileW CMCreateTransformExtW CMIsProfileValid
            SetupColorMatchingA SetupColorMatchingW WcsGetCalibrationManagementState
        """,
        "color_validation_surface_exact": """
            CMCreateMultiProfileTransform CMCreateTransform CMCreateTransformExt CMCreateTransformW
            ColorProfileAddDisplayAssociation ColorProfileGetDisplayDefault ColorProfileGetDisplayList
            ColorProfileGetDisplayUserScope ColorProfileRemoveDisplayAssociation
            ColorProfileSetDisplayDefaultAssociation EnumICMProfilesA EnumICMProfilesW
        """,
        "color_validation_surface_positional": """
            AssociateColorProfileWithDeviceA AssociateColorProfileWithDeviceW CMCheckColors
            CMCheckColorsInGamut CMCheckRGBs CMConvertColorNameToIndex CMConvertIndexToColorName
            CMCreateProfile CMDeleteTransform CMGetInfo CMGetNamedProfileInfo CMTranslateColors
            CMTranslateRGB CMTranslateRGBs CMTranslateRGBsExt CheckBitmapBits CheckColors
            CheckColorsInGamut CloseColorProfile ColorCorrectPalette ColorMatchToTarget
            ConvertColorNameToIndex ConvertIndexToColorName CreateColorSpaceA CreateColorSpaceW
            CreateColorTransformA CreateColorTransformW CreateDeviceLinkProfile
            CreateMultiProfileTransform CreateProfileFromLogColorSpaceA CreateProfileFromLogColorSpaceW
            DeleteColorSpace DeleteColorTransform DisassociateColorProfileFromDeviceA
            DisassociateColorProfileFromDeviceW EnumColorProfilesA EnumColorProfilesW GetCMMInfo
            GetColorDirectoryA GetColorDirectoryW GetColorProfileElement GetColorProfileElementTag
            GetColorProfileFromHandle GetColorProfileHeader GetColorSpace GetCountColorProfileElements
            GetDeviceGammaRamp GetICMProfileA GetICMProfileW GetLogColorSpaceA GetLogColorSpaceW
            GetNamedProfileInfo GetPS2ColorRenderingDictionary GetPS2ColorRenderingIntent
            GetPS2ColorSpaceArray GetStandardColorSpaceProfileA GetStandardColorSpaceProfileW
            InstallColorProfileA InstallColorProfileW IsColorProfileTagPresent IsColorProfileValid
            OpenColorProfileA OpenColorProfileW RegisterCMMA RegisterCMMW SelectCMM
            SetColorProfileElement SetColorProfileElementReference SetColorProfileElementSize
            SetColorProfileHeader SetColorSpace SetDeviceGammaRamp SetICMMode SetICMProfileA
            SetICMProfileW SetStandardColorSpaceProfileA SetStandardColorSpaceProfileW
            TranslateBitmapBits TranslateColors UninstallColorProfileA UninstallColorProfileW
            UnregisterCMMA UnregisterCMMW UpdateICMRegKeyA UpdateICMRegKeyW
            WcsAssociateColorProfileWithDevice WcsCheckColors WcsCreateIccProfile
            WcsDisassociateColorProfileFromDevice WcsEnumColorProfiles WcsEnumColorProfilesSize
            WcsGetDefaultColorProfile WcsGetDefaultColorProfileSize WcsGetDefaultRenderingIntent
            WcsGetUsePerUserProfiles WcsOpenColorProfileA WcsOpenColorProfileW
            WcsSetCalibrationManagementState WcsSetDefaultColorProfile WcsSetDefaultRenderingIntent
            WcsSetUsePerUserProfiles WcsTranslateColors
        """,
    },
    "tests/windows_com_api.rs": {
        "com_build_version_census_positive": """
            CoBuildVersion
        """,
        "com_clsid_lookup_positive": """
            CLSIDFromProgID
        """,
        "com_device_catalog_absent_machine_truth": """
            CoRegisterDeviceCatalog CoRevokeDeviceCatalog
        """,
        "com_shape_child": """
            CoCreateInstanceEx CoCreateInstanceFromApp CoDecrementMTAUsage CoFreeAllLibraries
            CoFreeUnusedLibraries CoGetClassObject CoGetMalloc CoGetObjectContext CoIncrementMTAUsage
            CoRegisterChannelHook CoSwitchCallContext CoUninitialize CoWaitForMultipleObjects
            CreateFileMoniker CreateGenericComposite CreateStdProgressIndicator MonikerCommonPrefixWith
            MonikerRelativePathTo
        """,
        "com_validation_surface_exact": """
            BindMoniker CLSIDFromProgIDEx CLSIDFromString CoAllowSetForegroundWindow
            CoAllowUnmarshalerCLSID CoCancelCall CoCopyProxy CoCreateFreeThreadedMarshaler CoCreateGuid
            CoCreateInstance CoDisableCallCancellation CoDisconnectContext CoDisconnectObject
            CoFileTimeNow CoGetApartmentType CoGetCallContext CoGetCallerTID CoGetCancelObject
            CoGetContextToken CoGetCurrentLogicalThreadId CoGetCurrentProcess CoGetObject CoGetPSClsid
            CoGetSystemSecurityPermissions CoGetTreatAsClass CoImpersonateClient CoInitializeSecurity
            CoInstall CoInvalidateRemoteMachineBindings CoLockObjectExternal
            CoQueryAuthenticationServices CoQueryClientBlanket CoQueryProxyBlanket
            CoRegisterActivationFilter CoRegisterClassObject CoRegisterInitializeSpy CoRegisterMallocSpy
            CoRegisterPSClsid CoRegisterSurrogate CoRevertToSelf CoRevokeClassObject
            CoRevokeInitializeSpy CoRevokeMallocSpy CoSetProxyBlanket CoTaskMemAlloc CoTaskMemRealloc
            CoTestCancel CoTreatAsClass CoWaitForMultipleHandles CreateAntiMoniker CreateBindCtx
            CreateClassMoniker CreateDataAdviseHolder CreateDataCache CreateIUriBuilder
            CreateItemMoniker CreateObjrefMoniker CreatePointerMoniker CreateUri
            CreateUriFromMultiByteString CreateUriWithFragment GetClassFile GetErrorInfo
            GetRunningObjectTable IIDFromString MkParseDisplayName ProgIDFromCLSID StringFromCLSID
            StringFromIID
        """,
        "com_validation_surface_positional": """
            CoAddRefServerProcess CoDosDateTimeToFileTime CoEnableCallCancellation
            CoFileTimeToDosDateTime CoFreeLibrary CoFreeUnusedLibrariesEx CoInitialize CoInitializeEx
            CoIsHandlerConnected CoIsOle1Class CoLoadLibrary CoReleaseServerProcess CoResumeClassObjects
            CoSetCancelObject CoSuspendClassObjects CoTaskMemFree DcomChannelSetHResult SetErrorInfo
            StringFromGUID2
        """,
    },
    "tests/windows_comm_api.rs": {
        "comm_crash_child": """
            GetCommProperties GetCommState SetCommConfig SetCommTimeouts
        """,
        "comm_dcb_parse_positive_exact": """
            BuildCommDCBA BuildCommDCBAndTimeoutsA BuildCommDCBAndTimeoutsW BuildCommDCBW GetCommPorts
        """,
        "comm_validation_surface_exact": """
            ClearCommBreak ClearCommError CommConfigDialogA CommConfigDialogW EscapeCommFunction
            GetCommConfig GetCommMask GetCommModemStatus GetCommTimeouts GetDefaultCommConfigA
            GetDefaultCommConfigW OpenCommPort PurgeComm SetCommBreak SetCommMask SetCommState
            SetDefaultCommConfigA SetDefaultCommConfigW SetupComm TransmitCommChar WaitCommEvent
        """,
    },
    "tests/windows_commarshal_api.rs": {
        "com_interface_marshal_round_trip_positive": """
            CoGetMarshalSizeMax CoGetStandardMarshal CoGetStdMarshalEx CoMarshalHresult
            CoMarshalInterThreadInterfaceInStream CoMarshalInterface CoReleaseMarshalData
            CoUnmarshalHresult CoUnmarshalInterface
        """,
        "commarshal_crash_child": """
            BSTR_UserUnmarshal BSTR_UserUnmarshal64 CLIPFORMAT_UserUnmarshal CLIPFORMAT_UserUnmarshal64
            HACCEL_UserUnmarshal HACCEL_UserUnmarshal64 HBITMAP_UserUnmarshal HBITMAP_UserUnmarshal64
            HDC_UserUnmarshal HDC_UserUnmarshal64 HGLOBAL_UserUnmarshal HGLOBAL_UserUnmarshal64
            HICON_UserUnmarshal HICON_UserUnmarshal64 HMENU_UserUnmarshal HMENU_UserUnmarshal64
            HPALETTE_UserUnmarshal HPALETTE_UserUnmarshal64 HWND_UserUnmarshal HWND_UserUnmarshal64
            LPSAFEARRAY_UserUnmarshal LPSAFEARRAY_UserUnmarshal64 SNB_UserUnmarshal SNB_UserUnmarshal64
            STGMEDIUM_UserUnmarshal STGMEDIUM_UserUnmarshal64
        """,
        "handle_wire_round_trips_exact": """
            HACCEL_UserMarshal HACCEL_UserMarshal64 HACCEL_UserSize HACCEL_UserSize64
            HBITMAP_UserMarshal HBITMAP_UserMarshal64 HBITMAP_UserSize HBITMAP_UserSize64
            HDC_UserMarshal HDC_UserMarshal64 HDC_UserSize HDC_UserSize64 HICON_UserMarshal
            HICON_UserMarshal64 HICON_UserSize HICON_UserSize64 HMENU_UserMarshal HMENU_UserMarshal64
            HMENU_UserSize HMENU_UserSize64 HPALETTE_UserMarshal HPALETTE_UserMarshal64
            HPALETTE_UserSize HPALETTE_UserSize64 HWND_UserMarshal HWND_UserMarshal64 HWND_UserSize
            HWND_UserSize64
        """,
        "safearray_wire_validation_surface": """
            LPSAFEARRAY_UserFree LPSAFEARRAY_UserFree64 LPSAFEARRAY_UserMarshal
            LPSAFEARRAY_UserMarshal64 LPSAFEARRAY_UserSize LPSAFEARRAY_UserSize64
        """,
        "snb_wire_validation_surface": """
            SNB_UserFree SNB_UserFree64 SNB_UserMarshal SNB_UserMarshal64 SNB_UserSize SNB_UserSize64
        """,
        "stgmedium_wire_validation_surface": """
            STGMEDIUM_UserFree STGMEDIUM_UserFree64 STGMEDIUM_UserMarshal STGMEDIUM_UserMarshal64
            STGMEDIUM_UserSize STGMEDIUM_UserSize64
        """,
        "wire_free_channels_genuine_invocations": """
            BSTR_UserFree BSTR_UserFree64 CLIPFORMAT_UserFree CLIPFORMAT_UserFree64 HACCEL_UserFree
            HACCEL_UserFree64 HBITMAP_UserFree HBITMAP_UserFree64 HDC_UserFree HDC_UserFree64
            HGLOBAL_UserFree HGLOBAL_UserFree64 HICON_UserFree HICON_UserFree64 HMENU_UserFree
            HMENU_UserFree64 HPALETTE_UserFree HPALETTE_UserFree64 HWND_UserFree HWND_UserFree64
        """,
        "wire_helper_null_shape_validation_exact": """
            BSTR_UserMarshal BSTR_UserMarshal64 BSTR_UserSize BSTR_UserSize64 CLIPFORMAT_UserMarshal
            CLIPFORMAT_UserMarshal64 CLIPFORMAT_UserSize CLIPFORMAT_UserSize64 HGLOBAL_UserMarshal
            HGLOBAL_UserMarshal64 HGLOBAL_UserSize HGLOBAL_UserSize64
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

    "tests/windows_drm_api.rs": {
        "drm_shape_child": """
            DRMCreateBoundLicense DRMGetBoundLicenseAttribute
        """,
        "drm_validation_surface_exact": """
            DRMAcquireAdvisories DRMAcquireIssuanceLicenseTemplate DRMAcquireLicense DRMActivate
            DRMAddLicense DRMAddRightWithUser DRMAttest DRMCheckSecurity DRMClearAllRights
            DRMCloseEnvironmentHandle DRMCloseHandle DRMClosePubHandle DRMCloseQueryHandle
            DRMCloseSession DRMConstructCertificateChain DRMCreateClientSession
            DRMCreateEnablingBitsDecryptor DRMCreateEnablingBitsEncryptor DRMCreateEnablingPrincipal
            DRMCreateIssuanceLicense DRMCreateLicenseStorageSession DRMCreateRight DRMCreateUser
            DRMDecode DRMDeconstructCertificateChain DRMDecrypt DRMDeleteLicense
            DRMDuplicateEnvironmentHandle DRMDuplicateHandle DRMDuplicatePubHandle DRMDuplicateSession
            DRMEncode DRMEncrypt DRMEnumerateLicense DRMGetApplicationSpecificData
            DRMGetBoundLicenseAttributeCount DRMGetBoundLicenseObject DRMGetBoundLicenseObjectCount
            DRMGetCertificateChainCount DRMGetClientVersion DRMGetInfo DRMGetIntervalTime
            DRMGetIssuanceLicenseInfo DRMGetIssuanceLicenseTemplate DRMGetMetaData
            DRMGetNameAndDescription DRMGetOwnerLicense DRMGetProcAddress DRMGetRevocationPoint
            DRMGetRightExtendedInfo DRMGetRightInfo DRMGetSecurityProvider DRMGetServiceLocation
            DRMGetSignedIssuanceLicense DRMGetSignedIssuanceLicenseEx DRMGetTime
            DRMGetUnboundLicenseAttribute DRMGetUnboundLicenseAttributeCount DRMGetUnboundLicenseObject
            DRMGetUnboundLicenseObjectCount DRMGetUsagePolicy DRMGetUserInfo DRMGetUserRights
            DRMGetUsers DRMInitEnvironment DRMIsActivated DRMIsWindowProtected DRMLoadLibrary
            DRMParseUnboundLicense DRMRegisterProtectedWindow DRMRegisterRevocationList
            DRMSetApplicationSpecificData DRMSetIntervalTime DRMSetMetaData DRMSetNameAndDescription
            DRMSetRevocationPoint DRMSetUsagePolicy DRMVerify
        """,
        "drm_validation_surface_positional": """
            DRMGetEnvironmentInfo DRMRegisterContent DRMRepair DRMSetGlobalOptions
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
    "tests/windows_fw_api.rs": {
        "fw_shape_child": """
            NetworkIsolationDiagnoseConnectFailureAndGetInfo NetworkIsolationEnumerateAppContainerRules
            NetworkIsolationGetEnterpriseIdAsync
        """,
        "fw_validation_surface_exact": """
            NetworkIsolationEnumAppContainers NetworkIsolationGetAppContainerConfig
            NetworkIsolationGetEnterpriseIdClose NetworkIsolationRegisterForAppContainerChanges
            NetworkIsolationSetupAppContainerBinaries NetworkIsolationUnregisterForAppContainerChanges
        """,
        "fw_validation_surface_positional": """
            NcFreeNetconProperties NcIsValidConnectionName NetworkIsolationFreeAppContainers
            NetworkIsolationSetAppContainerConfig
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
    "tests/windows_ddi_cmkeys_api.rs": {
        "machine_connection_lifecycle_genuine": """
            CM_Connect_MachineA CM_Connect_MachineW CM_Disconnect_Machine CM_Get_Device_ID_ExW CM_Get_Version
            CM_Get_Version_Ex CM_Locate_DevNode_ExW
        """,
        "devnode_and_class_keys_genuine": """
            CM_Get_Child CM_Locate_DevNodeW CM_Open_Class_KeyA CM_Open_Class_KeyW CM_Open_Class_Key_ExA
            CM_Open_Class_Key_ExW CM_Open_DevNode_Key CM_Open_DevNode_Key_Ex
        """,
        "power_id_and_subtree_validation": """
            CM_Add_IDA CM_Add_IDW CM_Add_ID_ExA CM_Add_ID_ExW CM_Create_DevNodeA CM_Create_DevNodeW
            CM_Create_DevNode_ExA CM_Create_DevNode_ExW CM_Create_Range_List CM_Delete_Class_Key
            CM_Delete_Class_Key_Ex CM_Delete_DevNode_Key CM_Delete_DevNode_Key_Ex
            CM_Delete_Device_Interface_KeyA CM_Delete_Device_Interface_KeyW
            CM_Delete_Device_Interface_Key_ExA CM_Delete_Device_Interface_Key_ExW CM_Dup_Range_List
            CM_Free_Log_Conf CM_Free_Log_Conf_Ex CM_Free_Range_List CM_Get_Child CM_Get_First_Log_Conf
            CM_Get_First_Log_Conf_Ex CM_Get_Global_State CM_Get_Global_State_Ex CM_Get_Hardware_Profile_InfoA
            CM_Get_Hardware_Profile_InfoW CM_Get_Hardware_Profile_Info_ExA CM_Get_Hardware_Profile_Info_ExW
            CM_Get_Log_Conf_Priority_Ex CM_Is_Dock_Station_Present CM_Is_Dock_Station_Present_Ex
            CM_Locate_DevNodeW CM_MapCrToWin32Err CM_Query_Remove_SubTree CM_Query_Remove_SubTree_Ex
            CM_Reenumerate_DevNode CM_Reenumerate_DevNode_Ex CM_Remove_SubTree CM_Remove_SubTree_Ex
            CM_Set_DevNode_Problem CM_Set_DevNode_Problem_Ex
        """,
    },
    "tests/windows_ddi_cmmisc_api.rs": {
        "class_and_enumerator_enumeration_genuine": """
            CM_Enumerate_Classes CM_Enumerate_Classes_Ex CM_Enumerate_EnumeratorsA CM_Enumerate_EnumeratorsW
            CM_Enumerate_Enumerators_ExA CM_Enumerate_Enumerators_ExW CM_Get_Class_Key_NameA
            CM_Get_Class_Key_NameW CM_Get_Class_Key_Name_ExA CM_Get_Class_Key_Name_ExW CM_Get_Class_NameA
            CM_Get_Class_NameW CM_Get_Class_Name_ExA CM_Get_Class_Name_ExW CM_Get_Class_Registry_PropertyA
            CM_Get_Class_Registry_PropertyW
        """,
        "interface_lists_and_properties": """
            CM_Get_Device_Interface_AliasA CM_Get_Device_Interface_AliasW CM_Get_Device_Interface_ListA
            CM_Get_Device_Interface_ListW CM_Get_Device_Interface_List_ExA CM_Get_Device_Interface_List_ExW
            CM_Get_Device_Interface_List_SizeA CM_Get_Device_Interface_List_SizeW
            CM_Get_Device_Interface_List_Size_ExA CM_Get_Device_Interface_List_Size_ExW
            CM_Get_Device_Interface_Property_KeysW
        """,
        "hwprofile_presence_and_notify_validation": """
            CM_Get_Device_IDA CM_Get_Device_IDW CM_Get_HW_Prof_FlagsA CM_Get_HW_Prof_FlagsW
            CM_Get_HW_Prof_Flags_ExA CM_Get_HW_Prof_Flags_ExW CM_Locate_DevNodeW CM_Register_Notification
            CM_Run_Detection CM_Run_Detection_Ex CM_Set_HW_Prof_FlagsA CM_Set_HW_Prof_FlagsW
            CM_Set_HW_Prof_Flags_ExA CM_Set_HW_Prof_Flags_ExW CM_Setup_DevNode CM_Setup_DevNode_Ex
            CM_Uninstall_DevNode CM_Uninstall_DevNode_Ex CM_Unregister_Notification
        """,
    },
    "tests/windows_ddi_cmprops_api.rs": {
        "device_id_list_genuine_enumeration": """
            CM_Get_Device_ID_ListA CM_Get_Device_ID_ListW CM_Get_Device_ID_List_ExA CM_Get_Device_ID_List_ExW
            CM_Get_Device_ID_List_SizeA CM_Get_Device_ID_List_SizeW CM_Get_Device_ID_List_Size_ExA
            CM_Get_Device_ID_List_Size_ExW
        """,
        "devnode_property_keys_and_values": """
            CM_Get_Child CM_Get_DevNode_PropertyW CM_Get_DevNode_Property_ExW CM_Get_DevNode_Property_Keys
            CM_Get_DevNode_Property_Keys_Ex CM_Locate_DevNodeW CM_Set_DevNode_PropertyW
            CM_Set_DevNode_Property_ExW
        """,
        "registry_properties_and_custom": """
            CM_Get_Child CM_Get_DevNode_Custom_PropertyA CM_Get_DevNode_Custom_PropertyW
            CM_Get_DevNode_Custom_Property_ExA CM_Get_DevNode_Custom_Property_ExW
            CM_Get_DevNode_Registry_PropertyA CM_Get_DevNode_Registry_PropertyW
            CM_Get_DevNode_Registry_Property_ExA CM_Get_DevNode_Registry_Property_ExW CM_Get_DevNode_Status
            CM_Get_DevNode_Status_Ex CM_Locate_DevNodeW CM_Set_DevNode_Registry_PropertyA
            CM_Set_DevNode_Registry_PropertyW CM_Set_DevNode_Registry_Property_ExA
            CM_Set_DevNode_Registry_Property_ExW
        """,
    },
    "tests/windows_ddi_cmres_api.rs": {
        "range_list_full_lifecycle_genuine": """
            CM_Add_Range CM_Create_Range_List CM_Delete_Range CM_Find_Range CM_First_Range CM_Free_Range_List
            CM_Next_Range
        """,
        "range_list_set_operations_genuine": """
            CM_Add_Range CM_Create_Range_List CM_First_Range CM_Free_Range_List CM_Intersect_Range_List
            CM_Invert_Range_List CM_Merge_Range_List CM_Test_Range_Available
        """,
        "logconf_and_resdes_validation_surfaces": """
            CM_Add_Empty_Log_Conf CM_Add_Empty_Log_Conf_Ex CM_Add_Res_Des CM_Add_Res_Des_Ex
            CM_Detect_Resource_Conflict CM_Detect_Resource_Conflict_Ex CM_Free_Log_Conf
            CM_Free_Log_Conf_Handle CM_Free_Res_Des CM_Free_Res_Des_Ex CM_Free_Res_Des_Handle
            CM_Free_Resource_Conflict_Handle CM_Get_Child CM_Get_Log_Conf_Priority CM_Get_Next_Log_Conf
            CM_Get_Next_Log_Conf_Ex CM_Get_Next_Res_Des CM_Get_Next_Res_Des_Ex CM_Get_Res_Des_Data
            CM_Get_Res_Des_Data_Ex CM_Get_Res_Des_Data_Size CM_Get_Res_Des_Data_Size_Ex
            CM_Get_Resource_Conflict_Count CM_Get_Resource_Conflict_DetailsA
            CM_Get_Resource_Conflict_DetailsW CM_Locate_DevNodeW CM_Modify_Res_Des CM_Modify_Res_Des_Ex
            CM_Move_DevNode CM_Move_DevNode_Ex CM_Query_Resource_Conflict_List
        """,
    },
    "tests/windows_ddi_cmtail_api.rs": {
        "class_property_machinery_genuine": """
            CM_Get_Class_PropertyW CM_Get_Class_Property_ExW CM_Get_Class_Property_Keys
            CM_Get_Class_Property_Keys_Ex CM_Set_Class_PropertyW CM_Set_Class_Property_ExW
            CM_Set_Class_Registry_PropertyA CM_Set_Class_Registry_PropertyW
        """,
        "arbitrator_and_eject_validation": """
            CM_Get_Child CM_Locate_DevNodeW CM_Query_Arbitrator_Free_Data CM_Query_Arbitrator_Free_Data_Ex
            CM_Query_Arbitrator_Free_Size CM_Query_Arbitrator_Free_Size_Ex CM_Register_Device_Driver
            CM_Register_Device_Driver_Ex CM_Request_Eject_PC CM_Request_Eject_PC_Ex CM_Set_HW_Prof
            CM_Set_HW_Prof_Ex
        """,
        "interface_key_and_registration_surfaces": """
            CM_Get_Device_Interface_Alias_ExA CM_Get_Device_Interface_Alias_ExW CM_Get_Device_Interface_ListW
            CM_Get_Device_Interface_List_SizeW CM_Get_Device_Interface_PropertyW
            CM_Get_Device_Interface_Property_ExW CM_Get_Device_Interface_Property_KeysW
            CM_Get_Device_Interface_Property_Keys_ExW CM_Open_Device_Interface_KeyA
            CM_Open_Device_Interface_KeyW CM_Open_Device_Interface_Key_ExA CM_Open_Device_Interface_Key_ExW
            CM_Register_Device_InterfaceA CM_Register_Device_InterfaceW CM_Register_Device_Interface_ExA
            CM_Register_Device_Interface_ExW CM_Set_Device_Interface_PropertyW
            CM_Set_Device_Interface_Property_ExW CM_Unregister_Device_InterfaceA
            CM_Unregister_Device_InterfaceW CM_Unregister_Device_Interface_ExA
            CM_Unregister_Device_Interface_ExW
        """,
    },
    "tests/windows_ddi_devinfo_api.rs": {
        "synthetic_element_lifecycle_genuine": """
            CM_Get_Device_ID_ListW CM_Get_Device_ID_List_SizeW SetupDiBuildDriverInfoList
            SetupDiCreateDeviceInfoA SetupDiCreateDeviceInfoList SetupDiCreateDeviceInfoListExA
            SetupDiCreateDeviceInfoListExW SetupDiCreateDeviceInfoW SetupDiDeleteDeviceInfo
            SetupDiDestroyDeviceInfoList SetupDiDestroyDriverInfoList SetupDiEnumDriverInfoW
            SetupDiGetDeviceInstallParamsA SetupDiGetDeviceInstallParamsW SetupDiGetDeviceRegistryPropertyA
            SetupDiGetDeviceRegistryPropertyW SetupDiOpenDeviceInfoW SetupDiSetDeviceInstallParamsA
            SetupDiSetDeviceInstallParamsW SetupDiSetDeviceRegistryPropertyA
            SetupDiSetDeviceRegistryPropertyW
        """,
        "class_info_list_genuine_machine_catalog": """
            SetupDiBuildClassInfoList SetupDiBuildClassInfoListExA SetupDiBuildClassInfoListExW
            SetupDiClassGuidsFromNameA SetupDiClassGuidsFromNameExA SetupDiClassGuidsFromNameExW
            SetupDiClassGuidsFromNameW SetupDiClassNameFromGuidExA SetupDiClassNameFromGuidExW
            SetupDiClassNameFromGuidW SetupDiGetClassDescriptionA SetupDiGetClassDescriptionExA
            SetupDiGetClassDescriptionExW SetupDiGetClassDescriptionW
        """,
        "open_real_device_info": """
            SetupDiCreateDeviceInfoList SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInfo
            SetupDiGetClassDevsW SetupDiGetDeviceInstallParamsW SetupDiGetDeviceInstanceIdA
            SetupDiGetDeviceInstanceIdW SetupDiOpenDeviceInfoA SetupDiOpenDeviceInfoW
        """,
    },
    "tests/windows_ddi_diprops_api.rs": {
        "device_property_keys_genuine_read": """
            SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInfo SetupDiGetClassDevsW
            SetupDiGetCustomDevicePropertyA SetupDiGetCustomDevicePropertyW SetupDiGetDevicePropertyKeys
            SetupDiGetDevicePropertyW SetupDiGetDeviceRegistryPropertyW SetupDiSetDevicePropertyW
        """,
        "hw_profile_and_infclass_genuine": """
            SetupDiGetClassBitmapIndex SetupDiGetClassPropertyExW SetupDiGetClassPropertyKeys
            SetupDiGetClassPropertyKeysExW SetupDiGetClassPropertyW SetupDiGetClassRegistryPropertyA
            SetupDiGetClassRegistryPropertyW SetupDiGetHwProfileFriendlyNameA
            SetupDiGetHwProfileFriendlyNameExA SetupDiGetHwProfileFriendlyNameExW
            SetupDiGetHwProfileFriendlyNameW SetupDiGetHwProfileList SetupDiGetHwProfileListExA
            SetupDiGetHwProfileListExW SetupDiGetINFClassA SetupDiGetINFClassW
        """,
        "install_params_and_class_installer_validation": """
            SetupDiAskForOEMDisk SetupDiCallClassInstaller SetupDiCancelDriverInfoSearch SetupDiChangeState
            SetupDiCreateDevRegKeyA SetupDiCreateDevRegKeyW SetupDiDestroyDeviceInfoList
            SetupDiEnumDeviceInfo SetupDiGetClassDevsW SetupDiGetClassInstallParamsA
            SetupDiGetClassInstallParamsW SetupDiGetDriverInstallParamsA SetupDiGetDriverInstallParamsW
            SetupDiGetSelectedDriverA SetupDiGetSelectedDriverW SetupDiSelectBestCompatDrv
            SetupDiSelectDevice SetupDiSelectOEMDrv SetupDiSetClassInstallParamsA
            SetupDiSetClassInstallParamsW SetupDiSetDriverInstallParamsA SetupDiSetDriverInstallParamsW
        """,
    },
    "tests/windows_ddi_final_api.rs": {
        "install_validation_layers": """
            InstallHinfSectionA InstallHinfSectionW SetupBackupErrorA SetupBackupErrorW
            SetupConfigureWmiFromInfSectionA SetupConfigureWmiFromInfSectionW SetupCopyErrorA SetupCopyErrorW
            SetupDeleteErrorA SetupDeleteErrorW SetupInstallFileA SetupInstallFileExA SetupInstallFileExW
            SetupInstallFileW SetupInstallFilesFromInfSectionA SetupInstallFilesFromInfSectionW
            SetupInstallFromInfSectionA SetupInstallFromInfSectionW SetupInstallServicesFromInfSectionA
            SetupInstallServicesFromInfSectionExA SetupInstallServicesFromInfSectionExW
            SetupInstallServicesFromInfSectionW SetupPromptForDiskA SetupPromptForDiskW SetupPromptReboot
            SetupRenameErrorA SetupRenameErrorW SetupUninstallNewlyCopiedInfs
        """,
        "device_install_mutation_validation": """
            SetupDiCreateDeviceInfoList SetupDiDeleteDevRegKey SetupDiDestroyDeviceInfoList
            SetupDiGetClassDevPropertySheetsA SetupDiGetClassDevPropertySheetsW SetupDiGetSelectedDevice
            SetupDiGetWizardPage SetupDiInstallClassA SetupDiInstallClassExA SetupDiInstallClassExW
            SetupDiInstallClassW SetupDiInstallDevice SetupDiInstallDeviceInterfaces
            SetupDiInstallDriverFiles SetupDiRegisterCoDeviceInstallers SetupDiRegisterDeviceInfo
            SetupDiRemoveDevice SetupDiRemoveDeviceInterface SetupDiRestartDevices SetupDiSetClassPropertyExW
            SetupDiSetClassPropertyW SetupDiSetClassRegistryPropertyA SetupDiSetClassRegistryPropertyW
            SetupDiSetDeviceInterfaceDefault SetupDiSetSelectedDevice SetupDiSetSelectedDriverA
            SetupDiSetSelectedDriverW SetupDiUnremoveDevice
        """,
        "newdev_and_driver_update_validation": """
            DiInstallDevice DiInstallDriverA DiInstallDriverW DiRollbackDriver DiShowUpdateDevice
            DiShowUpdateDriver DiUninstallDevice DiUninstallDriverA DiUninstallDriverW SetupLogFileA
            SetupLogFileW SetupRemoveFileLogEntryA SetupRemoveFileLogEntryW SetupWriteTextLogInfLine
            UpdateDriverForPlugAndPlayDevicesA UpdateDriverForPlugAndPlayDevicesW
        """,
        "class_and_device_regkey_genuine": """
            SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInfo SetupDiEnumDeviceInterfaces
            SetupDiGetClassDevsW SetupDiGetDeviceInterfaceDetailW SetupDiOpenClassRegKey
            SetupDiOpenClassRegKeyExA SetupDiOpenClassRegKeyExW SetupDiOpenDevRegKey
            SetupDiOpenDeviceInterfaceA
        """,
    },
    "tests/windows_ddi_iface_api.rs": {
        "real_interface_enumeration_genuine": """
            SetupDiCreateDeviceInterfaceA SetupDiCreateDeviceInterfaceW SetupDiDeleteDeviceInterfaceData
            SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInterfaces SetupDiGetClassDevsW
            SetupDiGetDeviceInterfaceAlias SetupDiGetDeviceInterfaceDetailA SetupDiGetDeviceInterfaceDetailW
            SetupDiGetDeviceInterfacePropertyKeys SetupDiGetDeviceInterfacePropertyW
            SetupDiOpenDeviceInterfaceW SetupDiSetDeviceInterfacePropertyW
        """,
        "interface_registry_keys_and_actions": """
            SetupDiCreateDeviceInterfaceRegKeyA SetupDiCreateDeviceInterfaceRegKeyW
            SetupDiDeleteDeviceInterfaceRegKey SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInterfaces
            SetupDiGetClassDevsW SetupDiOpenDeviceInterfaceRegKey
        """,
        "device_interfaces_for_specific_device": """
            SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInfo SetupDiEnumDeviceInterfaces
            SetupDiGetClassDevsW
        """,
    },
    "tests/windows_ddi_inf_api.rs": {
        "inf_parse_genuine_roundtrip": """
            SetupCloseInfFile SetupFindFirstLineA SetupFindFirstLineW SetupFindNextLine SetupGetBinaryField
            SetupGetIntField SetupGetLineByIndexA SetupGetLineByIndexW SetupGetLineCountA SetupGetLineCountW
            SetupGetLineTextA SetupGetLineTextW SetupGetMultiSzFieldA SetupGetMultiSzFieldW
            SetupGetStringFieldA SetupGetStringFieldW SetupOpenAppendInfFileA SetupOpenAppendInfFileW
            SetupOpenInfFileA SetupOpenInfFileW
        """,
        "inf_information_and_listing": """
            SetupGetInfFileListA SetupGetInfFileListW SetupGetInfInformationA SetupGetInfInformationW
            SetupQueryInfFileInformationA SetupQueryInfFileInformationW SetupQueryInfOriginalFileInformationA
            SetupQueryInfOriginalFileInformationW SetupQueryInfVersionInformationA
            SetupQueryInfVersionInformationW
        """,
        "inf_open_write_and_driverstore_validation": """
            SetupCloseInfFile SetupGetInfDriverStoreLocationA SetupGetInfDriverStoreLocationW
            SetupGetInfPublishedNameA SetupGetInfPublishedNameW SetupOpenInfFileW SetupOpenMasterInf
        """,
    },
    "tests/windows_ddi_qsec_api.rs": {
        "queue_section_operations_genuine": """
            SetupCloseFileQueue SetupCloseInfFile SetupGetFileQueueCount SetupOpenFileQueue SetupOpenInfFileW
            SetupPrepareQueueForRestoreA SetupPrepareQueueForRestoreW SetupQueueCopySectionA
            SetupQueueCopySectionW SetupQueueDefaultCopyA SetupQueueDefaultCopyW SetupQueueDeleteSectionA
            SetupQueueDeleteSectionW SetupQueueRenameSectionA SetupQueueRenameSectionW
            SetupSetFileQueueAlternatePlatformA SetupSetFileQueueAlternatePlatformW
        """,
        "directory_id_and_source_roster": """
            SetupCloseInfFile SetupCreateDiskSpaceListW SetupDestroyDiskSpaceList SetupFreeSourceListW
            SetupOpenInfFileW SetupQuerySourceListW SetupRemoveFromSourceListA SetupRemoveFromSourceListW
            SetupRemoveInstallSectionFromDiskSpaceListA SetupRemoveInstallSectionFromDiskSpaceListW
            SetupRemoveSectionFromDiskSpaceListA SetupRemoveSectionFromDiskSpaceListW SetupSetDirectoryIdA
            SetupSetDirectoryIdExA SetupSetDirectoryIdExW SetupSetDirectoryIdW SetupSetPlatformPathOverrideA
            SetupSetPlatformPathOverrideW SetupSetSourceListA SetupSetSourceListW SetupUninstallOEMInfA
            SetupUninstallOEMInfW
        """,
        "icons_and_actual_sections_genuine": """
            SetupCloseInfFile SetupDiDestroyDeviceInfoList SetupDiDrawMiniIcon SetupDiEnumDeviceInfo
            SetupDiGetActualModelsSectionA SetupDiGetActualModelsSectionW SetupDiGetActualSectionToInstallA
            SetupDiGetActualSectionToInstallExA SetupDiGetActualSectionToInstallExW
            SetupDiGetActualSectionToInstallW SetupDiGetClassDevsW SetupDiLoadClassIcon SetupDiLoadDeviceIcon
            SetupFindFirstLineW SetupOpenInfFileW
        """,
    },
    "tests/windows_ddi_queue_api.rs": {
        "queue_copy_commit_genuine_endtoend": """
            SetupCloseFileQueue SetupCommitFileQueueW SetupDefaultQueueCallbackW
            SetupInitDefaultQueueCallback SetupOpenFileQueue SetupQueueCopyA SetupQueueCopyW
            SetupQueueRenameA SetupQueueRenameW SetupScanFileQueueA SetupScanFileQueueW
            SetupTermDefaultQueueCallback
        """,
        "queue_delete_and_copyindirect": """
            SetupCloseFileQueue SetupCommitFileQueueA SetupCommitFileQueueW SetupDefaultQueueCallbackA
            SetupDefaultQueueCallbackW SetupInitDefaultQueueCallback SetupOpenFileQueue
            SetupQueueCopyIndirectA SetupQueueCopyIndirectW SetupQueueDeleteA SetupQueueDeleteW
            SetupTermDefaultQueueCallback
        """,
        "queue_defaultcopycontext_and_misc": """
            SetupCloseFileQueue SetupCopyOEMInfA SetupCopyOEMInfW SetupGetNonInteractiveMode
            SetupInitDefaultQueueCallback SetupInitDefaultQueueCallbackEx SetupOpenFileQueue
            SetupSetNonInteractiveMode SetupTermDefaultQueueCallback SetupVerifyInfFileA SetupVerifyInfFileW
        """,
    },
    "tests/windows_ddi_dienum_api.rs": {
        "real_device_inventory_enumeration": """
            SetupDiClassGuidsFromNameA SetupDiClassGuidsFromNameExA SetupDiClassGuidsFromNameExW
            SetupDiClassGuidsFromNameW SetupDiClassNameFromGuidA SetupDiClassNameFromGuidExA
            SetupDiClassNameFromGuidExW SetupDiClassNameFromGuidW SetupDiDestroyDeviceInfoList
            SetupDiEnumDeviceInfo SetupDiGetClassDescriptionA SetupDiGetClassDescriptionExA
            SetupDiGetClassDescriptionExW SetupDiGetClassDescriptionW SetupDiGetClassDevsA
            SetupDiGetClassDevsExA SetupDiGetClassDevsExW SetupDiGetClassDevsW SetupDiGetDeviceInfoListClass
            SetupDiGetDeviceInfoListDetailA SetupDiGetDeviceInfoListDetailW SetupDiGetDeviceInstanceIdA
            SetupDiGetDeviceInstanceIdW SetupDiGetDeviceRegistryPropertyA SetupDiGetDeviceRegistryPropertyW
        """,
        "class_image_list_genuine": """
            SetupDiDestroyClassImageList SetupDiGetClassImageIndex SetupDiGetClassImageList
            SetupDiGetClassImageListExA SetupDiGetClassImageListExW
        """,
        "driver_info_and_interface_enumeration": """
            SetupDiBuildDriverInfoList SetupDiDestroyDeviceInfoList SetupDiEnumDeviceInfo
            SetupDiEnumDeviceInterfaces SetupDiEnumDriverInfoA SetupDiEnumDriverInfoW SetupDiGetClassDevsW
            SetupDiGetDriverInfoDetailA SetupDiGetDriverInfoDetailW SetupDiGetSelectedDriverA
            SetupDiGetSelectedDriverW
        """,
    },
    "tests/windows_ddi_dimach_api.rs": {
        "disk_space_list_genuine": """
            SetupAddInstallSectionToDiskSpaceListA SetupAddInstallSectionToDiskSpaceListW
            SetupAddSectionToDiskSpaceListA SetupAddSectionToDiskSpaceListW SetupAddToDiskSpaceListA
            SetupAddToDiskSpaceListW SetupCreateDiskSpaceListA SetupCreateDiskSpaceListW
            SetupDestroyDiskSpaceList SetupQuerySpaceRequiredOnDriveA SetupQuerySpaceRequiredOnDriveW
            SetupRemoveFromDiskSpaceListA SetupRemoveFromDiskSpaceListW
        """,
        "file_log_genuine_lifecycle": """
            SetupCloseLog SetupGetThreadLogToken SetupInitializeFileLogA SetupInitializeFileLogW
            SetupSetThreadLogToken SetupTerminateFileLog
        """,
        "queue_metrics_and_inf_sections": """
            SetupCloseFileQueue SetupCloseInfFile SetupEnumInfSectionsA SetupEnumInfSectionsW
            SetupFindFirstLineW SetupFindNextMatchLineA SetupFindNextMatchLineW SetupGetBackupInformationA
            SetupGetBackupInformationW SetupGetFieldCount SetupGetFileQueueCount SetupGetFileQueueFlags
            SetupGetSourceFileLocationA SetupGetSourceFileLocationW SetupGetSourceFileSizeA
            SetupGetSourceFileSizeW SetupGetSourceInfoA SetupGetSourceInfoW SetupGetTargetPathA
            SetupGetTargetPathW SetupOpenFileQueue SetupOpenInfFileW SetupQueueCopyW SetupQueueDeleteW
            SetupSetFileQueueFlags
        """,
        "decompress_copy_and_compression_info": """
            SetupDecompressOrCopyFileA SetupDecompressOrCopyFileW SetupGetFileCompressionInfoA
            SetupGetFileCompressionInfoExA SetupGetFileCompressionInfoExW SetupGetFileCompressionInfoW
        """,
    },
    "tests/windows_ddi_disrc_api.rs": {
        "source_list_lifecycle_genuine": """
            SetupAddToSourceListA SetupAddToSourceListW SetupCancelTemporarySourceList SetupFreeSourceListA
            SetupFreeSourceListW SetupQuerySourceListA SetupQuerySourceListW
        """,
        "disk_space_list_duplicate_adjust_genuine": """
            SetupAddToDiskSpaceListW SetupAdjustDiskSpaceListA SetupAdjustDiskSpaceListW
            SetupCreateDiskSpaceListW SetupDestroyDiskSpaceList SetupDuplicateDiskSpaceListA
            SetupDuplicateDiskSpaceListW SetupQueryDrivesInDiskSpaceListA SetupQueryDrivesInDiskSpaceListW
            SetupQuerySpaceRequiredOnDriveW
        """,
        "cabinet_iteration_and_file_log_query": """
            SetupCloseLog SetupInitializeFileLogW SetupIterateCabinetA SetupIterateCabinetW SetupLogErrorA
            SetupLogErrorW SetupOpenLog SetupQueryFileLogA SetupQueryFileLogW SetupTerminateFileLog
        """,
    },
    "tests/windows_ddi_tree_api.rs": {
        "real_device_tree_walk_genuine": """
            CM_Get_Child CM_Get_Child_Ex CM_Get_Depth CM_Get_Depth_Ex CM_Get_Device_IDA CM_Get_Device_IDW
            CM_Get_Device_ID_ExA CM_Get_Device_ID_ExW CM_Get_Device_ID_Size CM_Get_Device_ID_Size_Ex
            CM_Get_Parent CM_Get_Parent_Ex CM_Get_Sibling CM_Get_Sibling_Ex CM_Locate_DevNodeW
        """,
        "device_status_and_properties_genuine": """
            CM_Get_Child CM_Get_DevNode_Custom_PropertyA CM_Get_DevNode_Custom_PropertyW
            CM_Get_DevNode_Custom_Property_ExA CM_Get_DevNode_Custom_Property_ExW
            CM_Get_DevNode_Registry_PropertyA CM_Get_DevNode_Registry_PropertyW
            CM_Get_DevNode_Registry_Property_ExA CM_Get_DevNode_Registry_Property_ExW CM_Get_DevNode_Status
            CM_Get_DevNode_Status_Ex CM_Get_Device_ID_ListW CM_Get_Device_ID_List_SizeA
            CM_Get_Device_ID_List_SizeW CM_Get_Device_ID_List_Size_ExA CM_Get_Device_ID_List_Size_ExW
            CM_Get_Version CM_Get_Version_Ex CM_Is_Version_Available CM_Is_Version_Available_Ex
            CM_Locate_DevNodeW
        """,
        "devnode_lookup_and_mutation_validation": """
            CMP_WaitNoPendingInstallEvents CM_Connect_MachineA CM_Connect_MachineW CM_Disable_DevNode
            CM_Disable_DevNode_Ex CM_Disconnect_Machine CM_Enable_DevNode CM_Enable_DevNode_Ex
            CM_Locate_DevNodeA CM_Locate_DevNodeW CM_Locate_DevNode_ExA CM_Locate_DevNode_ExW
            CM_Query_And_Remove_SubTreeA CM_Query_And_Remove_SubTreeW CM_Query_And_Remove_SubTree_ExA
            CM_Query_And_Remove_SubTree_ExW CM_Reenumerate_DevNode CM_Reenumerate_DevNode_Ex
            CM_Request_Device_EjectA CM_Request_Device_EjectW CM_Request_Device_Eject_ExA
            CM_Request_Device_Eject_ExW
        """,
    },
    "tests/windows_winrt_activation_api.rs": {
        "roinitialize_and_apartment_lifecycle_genuine": """
            RoGetApartmentIdentifier RoInitialize
        """,
        "real_class_activation_genuine": """
            RoActivateInstance RoGetActivationFactory RoInitialize
        """,
        "dispatcher_queue_and_stream_machinery_genuine": """
            CreateDispatcherQueueController CreateRandomAccessStreamOnFile CreateStreamOverRandomAccessStream RoInitialize
        """,
        "registration_and_proxy_surface_validation": """
            CoDecodeProxy RoActivateInstance RoGetAgileReference RoGetServerActivatableClasses RoInitialize
        """,
    },
    "tests/windows_winrt_d3d11_interop_api.rs": {
        "winrt_d3d11_interop_wraps_warp_device_and_dxgi_surface": """
            RoInitialize RoUninitialize
        """,
    },
    "tests/windows_winrt_error_api.rs": {
        "originate_and_restricted_info_roundtrip_genuine": """
            GetRestrictedErrorInfo RoClearError RoInitialize RoOriginateError RoOriginateErrorW RoTransformError RoTransformErrorW
        """,
        "error_reporting_flags_and_capture_genuine": """
            IsErrorPropagationEnabled RoCaptureErrorContext RoGetErrorReportingFlags RoGetMatchingRestrictedErrorInfo RoInitialize RoSetErrorReportingFlags
        """,
        "error_reference_and_language_exception_surface": """
            GetRestrictedErrorInfo RoClearError RoFailFastWithErrorContext RoInitialize RoInspectCapturedStackBackTrace RoInspectThreadErrorInfo RoOriginateError RoOriginateLanguageException RoReportFailedDelegate RoReportUnhandledError RoResolveRestrictedErrorInfoReference SetRestrictedErrorInfo
        """,
    },
    "tests/windows_winrt_final_api.rs": {
        "string_inspection_cross_memory_genuine": """
            WindowsCreateString WindowsDeleteString WindowsInspectString WindowsInspectString2
        """,
        "string_buffer_and_empty_machinery_genuine": """
            WindowsCreateString WindowsDeleteString WindowsDeleteStringBuffer WindowsIsStringEmpty WindowsPreallocateStringBuffer
        """,
        "factory_registration_and_control_input_lifecycle": """
            CreateControlInput CreateControlInputEx RoGetBufferMarshaler RoInitialize RoRegisterActivationFactories RoRegisterForApartmentShutdown RoRevokeActivationFactories RoUnregisterForApartmentShutdown
        """,
        "stream_conversion_validation_surface": """
            CreateRandomAccessStreamOverStream RoInitialize
        """,
    },
    "tests/windows_winrt_hstring_api.rs": {
        "hstring_create_algebra_and_compare_genuine": """
            WindowsCompareStringOrdinal WindowsConcatString WindowsCreateString WindowsDeleteString WindowsDuplicateString WindowsGetStringLen WindowsGetStringRawBuffer WindowsStringHasEmbeddedNull
        """,
        "hstring_substring_trim_replace_genuine": """
            WindowsCreateString WindowsDeleteString WindowsReplaceString WindowsSubstring WindowsSubstringWithSpecifiedLength WindowsTrimStringEnd WindowsTrimStringStart
        """,
        "hstring_buffer_and_reference_machinery_genuine": """
            WindowsCreateStringReference WindowsDeleteString WindowsPreallocateStringBuffer WindowsPromoteStringBuffer
        """,
        "hstring_wire_marshal_roundtrip_genuine": """
            HSTRING_UserFree HSTRING_UserFree64 HSTRING_UserMarshal HSTRING_UserMarshal64 HSTRING_UserSize HSTRING_UserSize64 HSTRING_UserUnmarshal HSTRING_UserUnmarshal64 WindowsCreateString WindowsDeleteString
        """,
    },


    "tests/windows_dsound_api.rs": {
        "render_device_enumeration_and_creation_genuine": """
            DirectSoundCreate DirectSoundCreate8 DirectSoundEnumerateA DirectSoundEnumerateW
        """,
        "capture_device_enumeration_genuine": """
            DirectSoundCaptureCreate DirectSoundCaptureCreate8 DirectSoundCaptureEnumerateA DirectSoundCaptureEnumerateW
        """,
        "device_id_mapping_and_fullduplex_validation": """
            DirectSoundFullDuplexCreate Windows.Win32.Media.Audio.DirectSound.GetDeviceID
        """,
    },
    "tests/windows_dcomp_api.rs": {
        "composition_device_creation_genuine": """
            DCompositionCreateDevice DCompositionCreateDevice2 DCompositionCreateDevice3
        """,
        "frame_id_and_statistics_genuine": """
            DCompositionBoostCompositorClock DCompositionGetFrameId DCompositionGetStatistics DCompositionGetTargetStatistics DCompositionWaitForCompositorClock
        """,
        "surface_handle_and_attach_validation": """
            DCompositionAttachMouseDragToHwnd DCompositionAttachMouseWheelToHwnd DCompositionCreateSurfaceHandle
        """,
    },
    "tests/windows_winrt_metadata_api.rs": {
        "api_contract_presence_genuine": """
            RoIsApiContractMajorVersionPresent RoIsApiContractPresent
        """,
        "type_name_parsing_genuine": """
            RoParseTypeName RoResolveNamespace
        """,
        "metadata_file_and_parameterized_iid_surface": """
            MetaDataGetDispenser RoCreateNonAgilePropertySet RoCreatePropertySetSerializer RoFreeParameterizedTypeExtra RoGetMetaDataFile RoGetParameterizedTypeInstanceIID RoParameterizedTypeExtraGetTypeSignature
        """,
    },
    "tests/windows_webauthn_api.rs": {
        "platform_capability_interrogation_genuine": """
            WebAuthNGetApiVersionNumber WebAuthNGetErrorName WebAuthNGetW3CExceptionDOMError WebAuthNIsUserVerifyingPlatformAuthenticatorAvailable
        """,
        "authenticator_inventory_and_plugin_state": """
            WebAuthNAuthenticatorGetAssertion WebAuthNAuthenticatorMakeCredential WebAuthNDeletePlatformCredential WebAuthNFreeAssertion WebAuthNFreeAuthenticatorList WebAuthNFreeCredentialAttestation WebAuthNFreeDecodedGetAssertionRequest WebAuthNFreeDecodedMakeCredentialRequest WebAuthNGetAuthenticatorList WebAuthNPluginAddAuthenticator WebAuthNPluginAddAuthenticator2 WebAuthNPluginAuthenticatorAddCredentials WebAuthNPluginAuthenticatorFreeCredentialDetailsArray WebAuthNPluginAuthenticatorGetAllCredentials WebAuthNPluginAuthenticatorRemoveAllCredentials WebAuthNPluginAuthenticatorRemoveCredentials WebAuthNPluginFreeAddAuthenticatorResponse WebAuthNPluginFreePublicKeyResponse WebAuthNPluginFreeUserVerificationResponse WebAuthNPluginGetAuthenticatorState WebAuthNPluginGetOperationSigningPublicKey WebAuthNPluginGetUserVerificationCount WebAuthNPluginGetUserVerificationPublicKey WebAuthNPluginPerformUserVerification WebAuthNPluginPerformUserVerification2 WebAuthNPluginRegisterStatusChangeCallback WebAuthNPluginRemoveAuthenticator WebAuthNPluginUnregisterStatusChangeCallback WebAuthNPluginUpdateAuthenticatorDetails WebAuthNPluginUpdateAuthenticatorDetails2
        """,
        "decode_validation_surface_genuine": """
            WebAuthNDecodeGetAssertionRequest WebAuthNDecodeMakeCredentialRequest WebAuthNEncodeGetAssertionResponse WebAuthNEncodeMakeCredentialResponse WebAuthNFreeDecodedGetAssertionRequest WebAuthNFreeDecodedMakeCredentialRequest
        """,
        "operation_and_plugin_management_validation": """
            WebAuthNAuthenticatorGetAssertion WebAuthNAuthenticatorMakeCredential WebAuthNCancelCurrentOperation WebAuthNDeletePlatformCredential WebAuthNFreeAssertion WebAuthNFreeCredentialAttestation WebAuthNFreeDecodedGetAssertionRequest WebAuthNFreeDecodedMakeCredentialRequest WebAuthNFreePlatformCredentialList WebAuthNGetCancellationId WebAuthNGetPlatformCredentialList WebAuthNPluginAddAuthenticator WebAuthNPluginAddAuthenticator2 WebAuthNPluginAuthenticatorAddCredentials WebAuthNPluginAuthenticatorFreeCredentialDetailsArray WebAuthNPluginAuthenticatorGetAllCredentials WebAuthNPluginAuthenticatorRemoveAllCredentials WebAuthNPluginAuthenticatorRemoveCredentials WebAuthNPluginFreeAddAuthenticatorResponse WebAuthNPluginFreePublicKeyResponse WebAuthNPluginFreeUserVerificationResponse WebAuthNPluginGetOperationSigningPublicKey WebAuthNPluginGetUserVerificationCount WebAuthNPluginGetUserVerificationPublicKey WebAuthNPluginPerformUserVerification WebAuthNPluginPerformUserVerification2 WebAuthNPluginRegisterStatusChangeCallback WebAuthNPluginRemoveAuthenticator WebAuthNPluginUnregisterStatusChangeCallback WebAuthNPluginUpdateAuthenticatorDetails WebAuthNPluginUpdateAuthenticatorDetails2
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
    for source in sorted(NATIVE_API_TESTS):
        if subprocess.run(
            [*git, "cat-file", "-e", f"{sha}:{source}"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode == 0:
            paths.append(source)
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
                if len(matches) > 1:
                    # cross-namespace duplicates (Windows.Win32 vs Windows.Wdk) naming one physical
                    # export collapse to a single function identity — same dll + same entrypoint
                    physical = {(cat.entries[k][1], cat.entries[k][2]) for k in matches if k in cat.entries}
                    if len(physical) == 1:
                        matches = {next(iter(matches))}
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
    rows, flat = [], []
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
