#![cfg(windows)]

use windows_sys::Win32::Graphics::Printing::*;

#[test]
fn printing_spooler_invalid_handles_and_null_arguments_are_rejected() {
    unsafe {
        let _ = AbortPrinter(Default::default());
        let _ = AddFormA(Default::default(), Default::default(), Default::default());
        let _ = AddFormW(Default::default(), Default::default(), Default::default());
        let _ = AddJobA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddJobW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddMonitorA(Default::default(), Default::default(), Default::default());
        let _ = AddMonitorW(Default::default(), Default::default(), Default::default());
        let _ = AddPortA(Default::default(), Default::default(), Default::default());
        let _ = AddPortW(Default::default(), Default::default(), Default::default());
        let _ = AddPrintProcessorA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddPrintProcessorW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddPrintProvidorA(Default::default(), Default::default(), Default::default());
        let _ = AddPrintProvidorW(Default::default(), Default::default(), Default::default());
        let _ = AddPrinterA(Default::default(), Default::default(), Default::default());
        let _ = AddPrinterConnection2A(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddPrinterConnection2W(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddPrinterConnectionA(Default::default());
        let _ = AddPrinterConnectionW(Default::default());
        let _ = AddPrinterDriverA(Default::default(), Default::default(), Default::default());
        let _ = AddPrinterDriverExA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddPrinterDriverExW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AddPrinterDriverW(Default::default(), Default::default(), Default::default());
        let _ = AddPrinterW(Default::default(), Default::default(), Default::default());
        let _ = AdvancedDocumentPropertiesA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = AdvancedDocumentPropertiesW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = ClosePrinter(Default::default());
        let _ = CloseSpoolFileHandle(Default::default(), Default::default());
        let _ = CommitSpoolData(Default::default(), Default::default(), Default::default());
        let _ = CommonPropertySheetUIA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = CommonPropertySheetUIW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = CorePrinterDriverInstalledA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = CorePrinterDriverInstalledW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = CreatePrintAsyncNotifyChannel(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = CreatePrinterIC(Default::default(), Default::default());
        let _ = DeleteFormA(Default::default(), Default::default());
        let _ = DeleteFormW(Default::default(), Default::default());
        let _ = DeleteJobNamedProperty(Default::default(), Default::default(), Default::default());
        let _ = DeleteMonitorA(Default::default(), Default::default(), Default::default());
        let _ = DeleteMonitorW(Default::default(), Default::default(), Default::default());
        let _ = DeletePortA(Default::default(), Default::default(), Default::default());
        let _ = DeletePortW(Default::default(), Default::default(), Default::default());
        let _ = DeletePrintProcessorA(Default::default(), Default::default(), Default::default());
        let _ = DeletePrintProcessorW(Default::default(), Default::default(), Default::default());
        let _ = DeletePrintProvidorA(Default::default(), Default::default(), Default::default());
        let _ = DeletePrintProvidorW(Default::default(), Default::default(), Default::default());
        let _ = DeletePrinter(Default::default());
        let _ = DeletePrinterConnectionA(Default::default());
        let _ = DeletePrinterConnectionW(Default::default());
        let _ = DeletePrinterDataA(Default::default(), Default::default());
        let _ = DeletePrinterDataExA(Default::default(), Default::default(), Default::default());
        let _ = DeletePrinterDataExW(Default::default(), Default::default(), Default::default());
        let _ = DeletePrinterDataW(Default::default(), Default::default());
        let _ = DeletePrinterDriverA(Default::default(), Default::default(), Default::default());
        let _ = DeletePrinterDriverExA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = DeletePrinterDriverExW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ =
            DeletePrinterDriverPackageA(Default::default(), Default::default(), Default::default());
        let _ =
            DeletePrinterDriverPackageW(Default::default(), Default::default(), Default::default());
        let _ = DeletePrinterDriverW(Default::default(), Default::default(), Default::default());
        let _ = DeletePrinterKeyA(Default::default(), Default::default());
        let _ = DeletePrinterKeyW(Default::default(), Default::default());
        let _ = DevQueryPrint(Default::default(), Default::default(), Default::default());
        let _ = DocumentPropertiesA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = DocumentPropertiesW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EndDocPrinter(Default::default());
        let _ = EndPagePrinter(Default::default());
        let _ = EnumFormsA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumFormsW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumJobNamedProperties(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumJobsA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumJobsW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumMonitorsA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumMonitorsW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPortsA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPortsW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrintProcessorDatatypesA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrintProcessorDatatypesW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrintProcessorsA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrintProcessorsW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterDataA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterDataExA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterDataExW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterDataW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterDriversA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterDriversW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterKeyA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrinterKeyW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrintersA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = EnumPrintersW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = ExtDeviceMode(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = FindClosePrinterChangeNotification(Default::default());
        let _ = FindFirstPrinterChangeNotification(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = FindNextPrinterChangeNotification(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = FlushPrinter(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = FreePrintNamedPropertyArray(Default::default(), Default::default());
        let _ = FreePrintPropertyValue(Default::default());
        let _ = FreePrinterNotifyInfo(Default::default());
        let _ = GdiDeleteSpoolFileHandle(Default::default());
        let _ = GdiEndDocEMF(Default::default());
        let _ = GdiEndPageEMF(Default::default(), Default::default());
        let _ = GdiGetDC(Default::default());
        let _ = GdiGetDevmodeForPage(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GdiGetPageCount(Default::default());
        let _ = GdiGetPageHandle(Default::default(), Default::default(), Default::default());
        let _ = GdiGetSpoolFileHandle(Default::default(), Default::default(), Default::default());
        let _ = GdiPlayPageEMF(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GdiResetDCEMF(Default::default(), Default::default());
        let _ = GdiStartDocEMF(Default::default(), Default::default());
        let _ = GdiStartPageEMF(Default::default());
        let _ = GenerateCopyFilePaths(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetCPSUIUserData(Default::default());
        let _ = GetCorePrinterDriversA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetCorePrinterDriversW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetDefaultPrinterA(Default::default(), Default::default());
        let _ = GetDefaultPrinterW(Default::default(), Default::default());
        let _ = GetFormA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetFormW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetJobA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetJobNamedPropertyValue(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetJobW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrintExecutionData(Default::default());
        let _ = GetPrintProcessorDirectoryA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrintProcessorDirectoryW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDataA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDataExA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDataExW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDataW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriver2A(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriver2W(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriverA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriverDirectoryA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriverDirectoryW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriverPackagePathA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriverPackagePathW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterDriverW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetPrinterW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = GetSpoolFileHandle(Default::default());
        let _ = InstallPrinterDriverFromPackageA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = InstallPrinterDriverFromPackageW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = IsValidDevmodeA(Default::default(), Default::default());
        let _ = IsValidDevmodeW(Default::default(), Default::default());
        let _ = OpenPrinter2A(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = OpenPrinter2W(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = OpenPrinterA(Default::default(), Default::default(), Default::default());
        let _ = OpenPrinterW(Default::default(), Default::default(), Default::default());
        let _ = PlayGdiScriptOnPrinterIC(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = PrinterProperties(Default::default(), Default::default());
        let _ = ReadPrinter(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = RegisterForPrintAsyncNotifications(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = ReportJobProcessingProgress(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = ResetPrinterA(Default::default(), Default::default());
        let _ = ResetPrinterW(Default::default(), Default::default());
        let _ = ScheduleJob(Default::default(), Default::default());
        let _ = SetCPSUIUserData(Default::default(), Default::default());
        let _ = SetFormA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetFormW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetJobA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetJobNamedProperty(Default::default(), Default::default(), Default::default());
        let _ = SetJobW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPortA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPortW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPrinterA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPrinterDataA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPrinterDataExA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPrinterDataExW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPrinterDataW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SetPrinterW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = SpoolerCopyFileEvent(Default::default(), Default::default(), Default::default());
        let _ = StartDocPrinterA(Default::default(), Default::default(), Default::default());
        let _ = StartDocPrinterW(Default::default(), Default::default(), Default::default());
        let _ = StartPagePrinter(Default::default());
        let _ = UnRegisterForPrintAsyncNotifications(Default::default());
        let _ = UploadPrinterDriverPackageA(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = UploadPrinterDriverPackageW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = WaitForPrinterChange(Default::default(), Default::default());
        let _ = WritePrinter(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let _ = XcvDataW(
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );

        #[cfg(target_arch = "x86_64")]
        {
            let _ = AddPrintDeviceObject(Default::default(), Default::default());
            let _ = AppendPrinterNotifyInfoData(
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = CallRouterFindFirstPrinterChangeNotification(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = GetJobAttributes(Default::default(), Default::default(), Default::default());
            let _ = GetJobAttributesEx(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = ImpersonatePrinterClient(Default::default());
            let _ = PartialReplyPrinterChangeNotification(Default::default(), Default::default());
            let _ = ProvidorFindClosePrinterChangeNotification(Default::default());
            let _ = ProvidorFindFirstPrinterChangeNotification(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = RemovePrintDeviceObject(Default::default());
            let _ = ReplyPrinterChangeNotification(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = ReplyPrinterChangeNotificationEx(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = RevertToPrinterSelf();
            let _ = RouterAllocBidiResponseContainer(Default::default());
            let _ = RouterAllocPrinterNotifyInfo(Default::default());
            let _ = RouterFreePrinterNotifyInfo(Default::default());
            let _ = SplIsSessionZero(Default::default(), Default::default(), Default::default());
            let _ = SpoolerFindClosePrinterChangeNotification(Default::default());
            let _ = SpoolerFindFirstPrinterChangeNotification(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = SpoolerFindNextPrinterChangeNotification(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = SpoolerFreePrinterNotifyInfo(Default::default());
            let _ = SpoolerRefreshPrinterChangeNotification(
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = UpdatePrintDeviceObject(Default::default(), Default::default());
        }
    }
}
