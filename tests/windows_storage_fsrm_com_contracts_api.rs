#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Storage::FileServerResourceManager::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IFsrmAccessDeniedRemediationClient,
    IDispatch,
    IFsrmAction,
    IFsrmActionCommand,
    IFsrmActionEmail,
    IFsrmActionEmail2,
    IFsrmActionEventLog,
    IFsrmActionReport,
    IFsrmAutoApplyQuota,
    IFsrmQuotaObject,
    IFsrmQuotaBase,
    IFsrmObject,
    IFsrmClassificationManager,
    IFsrmClassificationManager2,
    IFsrmClassificationRule,
    IFsrmRule,
    IFsrmClassifierModuleDefinition,
    IFsrmPipelineModuleDefinition,
    IFsrmClassifierModuleImplementation,
    IFsrmPipelineModuleImplementation,
    IFsrmCollection,
    IFsrmCommittableCollection,
    IFsrmMutableCollection,
    IFsrmDerivedObjectsResult,
    IFsrmExportImport,
    IFsrmFileCondition,
    IFsrmFileConditionProperty,
    IFsrmFileGroup,
    IFsrmFileGroupImported,
    IFsrmFileGroupManager,
    IFsrmFileManagementJob,
    IFsrmFileManagementJobManager,
    IFsrmFileScreen,
    IFsrmFileScreenBase,
    IFsrmFileScreenException,
    IFsrmFileScreenManager,
    IFsrmFileScreenTemplate,
    IFsrmFileScreenTemplateImported,
    IFsrmFileScreenTemplateManager,
    IFsrmPathMapper,
    IFsrmPipelineModuleConnector,
    IFsrmProperty,
    IFsrmPropertyBag,
    IFsrmPropertyBag2,
    IFsrmPropertyCondition,
    IFsrmPropertyDefinition,
    IFsrmPropertyDefinition2,
    IFsrmPropertyDefinitionValue,
    IFsrmQuota,
    IFsrmQuotaManager,
    IFsrmQuotaManagerEx,
    IFsrmQuotaTemplate,
    IFsrmQuotaTemplateImported,
    IFsrmQuotaTemplateManager,
    IFsrmReport,
    IFsrmReportJob,
    IFsrmReportManager,
    IFsrmReportScheduler,
    IFsrmSetting,
    IFsrmStorageModuleDefinition,
    IFsrmStorageModuleImplementation
)]
#[derive(Default)]
struct FsrmContractMock {
    invocations: AtomicUsize,
}

impl FsrmContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(FsrmContractMock_Impl);

impl IFsrmAccessDeniedRemediationClient_Impl for FsrmContractMock_Impl {
    fn Show(
        &self,
        parentwnd: usize,
        accesspath: &windows_core::BSTR,
        errortype: AdrClientErrorType,
        flags: i32,
        windowtitle: &windows_core::BSTR,
        windowmessage: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFsrmAction_Impl for FsrmContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn ActionType(&self) -> windows_core::Result<FsrmActionType> {
        self.not_implemented()
    }
    fn RunLimitInterval(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRunLimitInterval(&self, minutes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmActionCommand_Impl for FsrmContractMock_Impl {
    fn ExecutablePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetExecutablePath(&self, executablepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Arguments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetArguments(&self, arguments: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Account(&self) -> windows_core::Result<FsrmAccountType> {
        self.not_implemented()
    }
    fn SetAccount(&self, account: FsrmAccountType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WorkingDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(
        &self,
        workingdirectory: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonitorCommand(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMonitorCommand(
        &self,
        monitorcommand: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KillTimeOut(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetKillTimeOut(&self, minutes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogResult(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogResult(
        &self,
        logresults: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmActionEmail_Impl for FsrmContractMock_Impl {
    fn MailFrom(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailFrom(&self, mailfrom: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailReplyTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailReplyTo(&self, mailreplyto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailTo(&self, mailto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailCc(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailCc(&self, mailcc: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailBcc(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailBcc(&self, mailbcc: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailSubject(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailSubject(&self, mailsubject: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MessageText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMessageText(&self, messagetext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmActionEmail2_Impl for FsrmContractMock_Impl {
    fn AttachmentFileListSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAttachmentFileListSize(&self, attachmentfilelistsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmActionEventLog_Impl for FsrmContractMock_Impl {
    fn EventType(&self) -> windows_core::Result<FsrmEventType> {
        self.not_implemented()
    }
    fn SetEventType(&self, eventtype: FsrmEventType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MessageText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMessageText(&self, messagetext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmActionReport_Impl for FsrmContractMock_Impl {
    fn ReportTypes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetReportTypes(
        &self,
        reporttypes: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailTo(&self, mailto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmAutoApplyQuota_Impl for FsrmContractMock_Impl {
    fn ExcludeFolders(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetExcludeFolders(
        &self,
        folders: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitAndUpdateDerived(
        &self,
        commitoptions: FsrmCommitOptions,
        applyoptions: FsrmTemplateApplyOptions,
    ) -> windows_core::Result<IFsrmDerivedObjectsResult> {
        self.not_implemented()
    }
}

impl IFsrmQuotaObject_Impl for FsrmContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserSid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserAccount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SourceTemplateName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MatchesSourceTemplate(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ApplyTemplate(&self, quotatemplatename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmQuotaBase_Impl for FsrmContractMock_Impl {
    fn QuotaLimit(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetQuotaLimit(
        &self,
        quotalimit: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuotaFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuotaFlags(&self, quotaflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Thresholds(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn AddThreshold(&self, threshold: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteThreshold(&self, threshold: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyThreshold(&self, threshold: i32, newthreshold: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateThresholdAction(
        &self,
        threshold: i32,
        actiontype: FsrmActionType,
    ) -> windows_core::Result<IFsrmAction> {
        self.not_implemented()
    }
    fn EnumThresholdActions(&self, threshold: i32) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
}

impl IFsrmObject_Impl for FsrmContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmClassificationManager_Impl for FsrmContractMock_Impl {
    fn ClassificationReportFormats(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetClassificationReportFormats(
        &self,
        formats: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Logging(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLogging(&self, logging: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassificationReportMailTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClassificationReportMailTo(
        &self,
        mailto: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassificationReportEnabled(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetClassificationReportEnabled(
        &self,
        reportenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClassificationLastReportPathWithoutExtension(
        &self,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClassificationLastError(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClassificationRunningStatus(&self) -> windows_core::Result<FsrmReportRunningStatus> {
        self.not_implemented()
    }
    fn EnumPropertyDefinitions(
        &self,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreatePropertyDefinition(&self) -> windows_core::Result<IFsrmPropertyDefinition> {
        self.not_implemented()
    }
    fn GetPropertyDefinition(
        &self,
        propertyname: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmPropertyDefinition> {
        self.not_implemented()
    }
    fn EnumRules(
        &self,
        ruletype: FsrmRuleType,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreateRule(&self, ruletype: FsrmRuleType) -> windows_core::Result<IFsrmRule> {
        self.not_implemented()
    }
    fn GetRule(
        &self,
        rulename: &windows_core::BSTR,
        ruletype: FsrmRuleType,
    ) -> windows_core::Result<IFsrmRule> {
        self.not_implemented()
    }
    fn EnumModuleDefinitions(
        &self,
        moduletype: FsrmPipelineModuleType,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreateModuleDefinition(
        &self,
        moduletype: FsrmPipelineModuleType,
    ) -> windows_core::Result<IFsrmPipelineModuleDefinition> {
        self.not_implemented()
    }
    fn GetModuleDefinition(
        &self,
        modulename: &windows_core::BSTR,
        moduletype: FsrmPipelineModuleType,
    ) -> windows_core::Result<IFsrmPipelineModuleDefinition> {
        self.not_implemented()
    }
    fn RunClassification(
        &self,
        context: FsrmReportGenerationContext,
        reserved: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForClassificationCompletion(
        &self,
        waitseconds: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CancelClassification(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFileProperties(
        &self,
        filepath: &windows_core::BSTR,
        options: FsrmGetFilePropertyOptions,
    ) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn GetFileProperty(
        &self,
        filepath: &windows_core::BSTR,
        propertyname: &windows_core::BSTR,
        options: FsrmGetFilePropertyOptions,
    ) -> windows_core::Result<IFsrmProperty> {
        self.not_implemented()
    }
    fn SetFileProperty(
        &self,
        filepath: &windows_core::BSTR,
        propertyname: &windows_core::BSTR,
        propertyvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearFileProperty(
        &self,
        filepath: &windows_core::BSTR,
        property: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmClassificationManager2_Impl for FsrmContractMock_Impl {
    fn ClassifyFiles(
        &self,
        filepaths: *const windows::Win32::System::Com::SAFEARRAY,
        propertynames: *const windows::Win32::System::Com::SAFEARRAY,
        propertyvalues: *const windows::Win32::System::Com::SAFEARRAY,
        options: FsrmGetFilePropertyOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmClassificationRule_Impl for FsrmContractMock_Impl {
    fn ExecutionOption(&self) -> windows_core::Result<FsrmExecutionOption> {
        self.not_implemented()
    }
    fn SetExecutionOption(&self, executionoption: FsrmExecutionOption) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertyAffected(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPropertyAffected(&self, property: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetValue(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmRule_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuleType(&self) -> windows_core::Result<FsrmRuleType> {
        self.not_implemented()
    }
    fn ModuleDefinitionName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetModuleDefinitionName(
        &self,
        moduledefinitionname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamespaceRoots(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetNamespaceRoots(
        &self,
        namespaceroots: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuleFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRuleFlags(&self, ruleflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parameters(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetParameters(
        &self,
        parameters: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastModified(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IFsrmClassifierModuleDefinition_Impl for FsrmContractMock_Impl {
    fn PropertiesAffected(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetPropertiesAffected(
        &self,
        propertiesaffected: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertiesUsed(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetPropertiesUsed(
        &self,
        propertiesused: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NeedsExplicitValue(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetNeedsExplicitValue(
        &self,
        needsexplicitvalue: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmPipelineModuleDefinition_Impl for FsrmContractMock_Impl {
    fn ModuleClsid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetModuleClsid(&self, moduleclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Company(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCompany(&self, company: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetVersion(&self, version: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModuleType(&self) -> windows_core::Result<FsrmPipelineModuleType> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NeedsFileContent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetNeedsFileContent(
        &self,
        needsfilecontent: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Account(&self) -> windows_core::Result<FsrmAccountType> {
        self.not_implemented()
    }
    fn SetAccount(&self, retrievalaccount: FsrmAccountType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupportedExtensions(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetSupportedExtensions(
        &self,
        supportedextensions: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parameters(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetParameters(
        &self,
        parameters: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmClassifierModuleImplementation_Impl for FsrmContractMock_Impl {
    fn LastModified(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn UseRulesAndDefinitions(
        &self,
        rules: windows_core::Ref<'_, IFsrmCollection>,
        propertydefinitions: windows_core::Ref<'_, IFsrmCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBeginFile(
        &self,
        propertybag: windows_core::Ref<'_, IFsrmPropertyBag>,
        arrayruleids: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoesPropertyValueApply(
        &self,
        property: &windows_core::BSTR,
        value: &windows_core::BSTR,
        applyvalue: *mut windows::Win32::Foundation::VARIANT_BOOL,
        idrule: &windows_core::GUID,
        idpropdef: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyValueToApply(
        &self,
        property: &windows_core::BSTR,
        value: *mut windows_core::BSTR,
        idrule: &windows_core::GUID,
        idpropdef: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnEndFile(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmPipelineModuleImplementation_Impl for FsrmContractMock_Impl {
    fn OnLoad(
        &self,
        moduledefinition: windows_core::Ref<'_, IFsrmPipelineModuleDefinition>,
    ) -> windows_core::Result<IFsrmPipelineModuleConnector> {
        self.not_implemented()
    }
    fn OnUnload(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmCollection_Impl for FsrmContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<FsrmCollectionState> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForCompletion(
        &self,
        waitseconds: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetById(
        &self,
        id: &windows_core::GUID,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IFsrmCommittableCollection_Impl for FsrmContractMock_Impl {
    fn Commit(&self, options: FsrmCommitOptions) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
}

impl IFsrmMutableCollection_Impl for FsrmContractMock_Impl {
    fn Add(&self, item: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveById(&self, id: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IFsrmMutableCollection> {
        self.not_implemented()
    }
}

impl IFsrmDerivedObjectsResult_Impl for FsrmContractMock_Impl {
    fn DerivedObjects(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn Results(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
}

impl IFsrmExportImport_Impl for FsrmContractMock_Impl {
    fn ExportFileGroups(
        &self,
        filepath: &windows_core::BSTR,
        filegroupnamessafearray: *const windows::Win32::System::Variant::VARIANT,
        remotehost: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportFileGroups(
        &self,
        filepath: &windows_core::BSTR,
        filegroupnamessafearray: *const windows::Win32::System::Variant::VARIANT,
        remotehost: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn ExportFileScreenTemplates(
        &self,
        filepath: &windows_core::BSTR,
        templatenamessafearray: *const windows::Win32::System::Variant::VARIANT,
        remotehost: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportFileScreenTemplates(
        &self,
        filepath: &windows_core::BSTR,
        templatenamessafearray: *const windows::Win32::System::Variant::VARIANT,
        remotehost: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn ExportQuotaTemplates(
        &self,
        filepath: &windows_core::BSTR,
        templatenamessafearray: *const windows::Win32::System::Variant::VARIANT,
        remotehost: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportQuotaTemplates(
        &self,
        filepath: &windows_core::BSTR,
        templatenamessafearray: *const windows::Win32::System::Variant::VARIANT,
        remotehost: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
}

impl IFsrmFileCondition_Impl for FsrmContractMock_Impl {
    fn Type(&self) -> windows_core::Result<FsrmFileConditionType> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileConditionProperty_Impl for FsrmContractMock_Impl {
    fn PropertyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPropertyName(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertyId(&self) -> windows_core::Result<FsrmFileSystemPropertyId> {
        self.not_implemented()
    }
    fn SetPropertyId(&self, newval: FsrmFileSystemPropertyId) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Operator(&self) -> windows_core::Result<FsrmPropertyConditionType> {
        self.not_implemented()
    }
    fn SetOperator(&self, newval: FsrmPropertyConditionType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ValueType(&self) -> windows_core::Result<FsrmPropertyValueType> {
        self.not_implemented()
    }
    fn SetValueType(&self, newval: FsrmPropertyValueType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        newval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileGroup_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Members(&self) -> windows_core::Result<IFsrmMutableCollection> {
        self.not_implemented()
    }
    fn SetMembers(
        &self,
        members: windows_core::Ref<'_, IFsrmMutableCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NonMembers(&self) -> windows_core::Result<IFsrmMutableCollection> {
        self.not_implemented()
    }
    fn SetNonMembers(
        &self,
        nonmembers: windows_core::Ref<'_, IFsrmMutableCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileGroupImported_Impl for FsrmContractMock_Impl {
    fn OverwriteOnCommit(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOverwriteOnCommit(
        &self,
        overwrite: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileGroupManager_Impl for FsrmContractMock_Impl {
    fn CreateFileGroup(&self) -> windows_core::Result<IFsrmFileGroup> {
        self.not_implemented()
    }
    fn GetFileGroup(&self, name: &windows_core::BSTR) -> windows_core::Result<IFsrmFileGroup> {
        self.not_implemented()
    }
    fn EnumFileGroups(
        &self,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn ExportFileGroups(
        &self,
        filegroupnamesarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImportFileGroups(
        &self,
        serializedfilegroups: &windows_core::BSTR,
        filegroupnamesarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
}

impl IFsrmFileManagementJob_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamespaceRoots(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetNamespaceRoots(
        &self,
        namespaceroots: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OperationType(&self) -> windows_core::Result<FsrmFileManagementType> {
        self.not_implemented()
    }
    fn SetOperationType(&self, operationtype: FsrmFileManagementType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExpirationDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetExpirationDirectory(
        &self,
        expirationdirectory: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CustomAction(&self) -> windows_core::Result<IFsrmActionCommand> {
        self.not_implemented()
    }
    fn Notifications(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn Logging(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLogging(&self, loggingflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetReportEnabled(
        &self,
        reportenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Formats(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetFormats(
        &self,
        formats: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailTo(&self, mailto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DaysSinceFileCreated(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDaysSinceFileCreated(&self, dayssincecreation: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DaysSinceFileLastAccessed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDaysSinceFileLastAccessed(&self, dayssinceaccess: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DaysSinceFileLastModified(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDaysSinceFileLastModified(&self, dayssincemodify: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertyConditions(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn FromDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetFromDate(&self, fromdate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Task(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTask(&self, taskname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parameters(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetParameters(
        &self,
        parameters: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunningStatus(&self) -> windows_core::Result<FsrmReportRunningStatus> {
        self.not_implemented()
    }
    fn LastError(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LastReportPathWithoutExtension(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LastRun(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn FileNamePattern(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFileNamePattern(&self, filenamepattern: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(&self, context: FsrmReportGenerationContext) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForCompletion(
        &self,
        waitseconds: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddNotification(&self, days: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteNotification(&self, days: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyNotification(&self, days: i32, newdays: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNotificationAction(
        &self,
        days: i32,
        actiontype: FsrmActionType,
    ) -> windows_core::Result<IFsrmAction> {
        self.not_implemented()
    }
    fn EnumNotificationActions(&self, days: i32) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreatePropertyCondition(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmPropertyCondition> {
        self.not_implemented()
    }
    fn CreateCustomAction(&self) -> windows_core::Result<IFsrmActionCommand> {
        self.not_implemented()
    }
}

impl IFsrmFileManagementJobManager_Impl for FsrmContractMock_Impl {
    fn ActionVariables(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ActionVariableDescriptions(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn EnumFileManagementJobs(
        &self,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreateFileManagementJob(&self) -> windows_core::Result<IFsrmFileManagementJob> {
        self.not_implemented()
    }
    fn GetFileManagementJob(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmFileManagementJob> {
        self.not_implemented()
    }
}

impl IFsrmFileScreen_Impl for FsrmContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SourceTemplateName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MatchesSourceTemplate(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn UserSid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserAccount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ApplyTemplate(
        &self,
        filescreentemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileScreenBase_Impl for FsrmContractMock_Impl {
    fn BlockedFileGroups(&self) -> windows_core::Result<IFsrmMutableCollection> {
        self.not_implemented()
    }
    fn SetBlockedFileGroups(
        &self,
        blocklist: windows_core::Ref<'_, IFsrmMutableCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileScreenFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFileScreenFlags(&self, filescreenflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateAction(&self, actiontype: FsrmActionType) -> windows_core::Result<IFsrmAction> {
        self.not_implemented()
    }
    fn EnumActions(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
}

impl IFsrmFileScreenException_Impl for FsrmContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AllowedFileGroups(&self) -> windows_core::Result<IFsrmMutableCollection> {
        self.not_implemented()
    }
    fn SetAllowedFileGroups(
        &self,
        allowlist: windows_core::Ref<'_, IFsrmMutableCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileScreenManager_Impl for FsrmContractMock_Impl {
    fn ActionVariables(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ActionVariableDescriptions(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CreateFileScreen(&self, path: &windows_core::BSTR) -> windows_core::Result<IFsrmFileScreen> {
        self.not_implemented()
    }
    fn GetFileScreen(&self, path: &windows_core::BSTR) -> windows_core::Result<IFsrmFileScreen> {
        self.not_implemented()
    }
    fn EnumFileScreens(
        &self,
        path: &windows_core::BSTR,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn CreateFileScreenException(
        &self,
        path: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmFileScreenException> {
        self.not_implemented()
    }
    fn GetFileScreenException(
        &self,
        path: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmFileScreenException> {
        self.not_implemented()
    }
    fn EnumFileScreenExceptions(
        &self,
        path: &windows_core::BSTR,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn CreateFileScreenCollection(&self) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
}

impl IFsrmFileScreenTemplate_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyTemplate(
        &self,
        filescreentemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitAndUpdateDerived(
        &self,
        commitoptions: FsrmCommitOptions,
        applyoptions: FsrmTemplateApplyOptions,
    ) -> windows_core::Result<IFsrmDerivedObjectsResult> {
        self.not_implemented()
    }
}

impl IFsrmFileScreenTemplateImported_Impl for FsrmContractMock_Impl {
    fn OverwriteOnCommit(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOverwriteOnCommit(
        &self,
        overwrite: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmFileScreenTemplateManager_Impl for FsrmContractMock_Impl {
    fn CreateTemplate(&self) -> windows_core::Result<IFsrmFileScreenTemplate> {
        self.not_implemented()
    }
    fn GetTemplate(
        &self,
        name: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmFileScreenTemplate> {
        self.not_implemented()
    }
    fn EnumTemplates(
        &self,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn ExportTemplates(
        &self,
        filescreentemplatenamesarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImportTemplates(
        &self,
        serializedfilescreentemplates: &windows_core::BSTR,
        filescreentemplatenamesarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
}

impl IFsrmPathMapper_Impl for FsrmContractMock_Impl {
    fn GetSharePathsForLocalPath(
        &self,
        localpath: &windows_core::BSTR,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IFsrmPipelineModuleConnector_Impl for FsrmContractMock_Impl {
    fn ModuleImplementation(&self) -> windows_core::Result<IFsrmPipelineModuleImplementation> {
        self.not_implemented()
    }
    fn ModuleName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HostingUserAccount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HostingProcessPid(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Bind(
        &self,
        moduledefinition: windows_core::Ref<'_, IFsrmPipelineModuleDefinition>,
        moduleimplementation: windows_core::Ref<'_, IFsrmPipelineModuleImplementation>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmProperty_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Sources(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn PropertyFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFsrmPropertyBag_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RelativePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RelativeNamespaceRoot(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumeIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn FileId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ParentDirectoryId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SizeAllocated(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CreationTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn LastAccessTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn LastModificationTime(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Attributes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OwnerSid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FilePropertyNames(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn Messages(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn PropertyBagFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetFileProperty(&self, name: &windows_core::BSTR) -> windows_core::Result<IFsrmProperty> {
        self.not_implemented()
    }
    fn SetFileProperty(
        &self,
        name: &windows_core::BSTR,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMessage(&self, message: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileStreamInterface(
        &self,
        accessmode: FsrmFileStreamingMode,
        interfacetype: FsrmFileStreamingInterfaceType,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IFsrmPropertyBag2_Impl for FsrmContractMock_Impl {
    fn GetFieldValue(
        &self,
        field: FsrmPropertyBagField,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetUntrustedInFileProperties(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
}

impl IFsrmPropertyCondition_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<FsrmPropertyConditionType> {
        self.not_implemented()
    }
    fn SetType(&self, r#type: FsrmPropertyConditionType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetValue(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmPropertyDefinition_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<FsrmPropertyDefinitionType> {
        self.not_implemented()
    }
    fn SetType(&self, r#type: FsrmPropertyDefinitionType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PossibleValues(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetPossibleValues(
        &self,
        possiblevalues: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ValueDescriptions(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetValueDescriptions(
        &self,
        valuedescriptions: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parameters(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetParameters(
        &self,
        parameters: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmPropertyDefinition2_Impl for FsrmContractMock_Impl {
    fn PropertyDefinitionFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppliesTo(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ValueDefinitions(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
}

impl IFsrmPropertyDefinitionValue_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UniqueID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IFsrmQuota_Impl for FsrmContractMock_Impl {
    fn QuotaUsed(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn QuotaPeakUsage(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn QuotaPeakUsageTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ResetPeakUsage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshUsageProperties(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmQuotaManager_Impl for FsrmContractMock_Impl {
    fn ActionVariables(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ActionVariableDescriptions(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CreateQuota(&self, path: &windows_core::BSTR) -> windows_core::Result<IFsrmQuota> {
        self.not_implemented()
    }
    fn CreateAutoApplyQuota(
        &self,
        quotatemplatename: &windows_core::BSTR,
        path: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmAutoApplyQuota> {
        self.not_implemented()
    }
    fn GetQuota(&self, path: &windows_core::BSTR) -> windows_core::Result<IFsrmQuota> {
        self.not_implemented()
    }
    fn GetAutoApplyQuota(
        &self,
        path: &windows_core::BSTR,
    ) -> windows_core::Result<IFsrmAutoApplyQuota> {
        self.not_implemented()
    }
    fn GetRestrictiveQuota(&self, path: &windows_core::BSTR) -> windows_core::Result<IFsrmQuota> {
        self.not_implemented()
    }
    fn EnumQuotas(
        &self,
        path: &windows_core::BSTR,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn EnumAutoApplyQuotas(
        &self,
        path: &windows_core::BSTR,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn EnumEffectiveQuotas(
        &self,
        path: &windows_core::BSTR,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn Scan(&self, strpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateQuotaCollection(&self) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
}

impl IFsrmQuotaManagerEx_Impl for FsrmContractMock_Impl {
    fn IsAffectedByQuota(
        &self,
        path: &windows_core::BSTR,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IFsrmQuotaTemplate_Impl for FsrmContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyTemplate(&self, quotatemplatename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitAndUpdateDerived(
        &self,
        commitoptions: FsrmCommitOptions,
        applyoptions: FsrmTemplateApplyOptions,
    ) -> windows_core::Result<IFsrmDerivedObjectsResult> {
        self.not_implemented()
    }
}

impl IFsrmQuotaTemplateImported_Impl for FsrmContractMock_Impl {
    fn OverwriteOnCommit(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOverwriteOnCommit(
        &self,
        overwrite: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmQuotaTemplateManager_Impl for FsrmContractMock_Impl {
    fn CreateTemplate(&self) -> windows_core::Result<IFsrmQuotaTemplate> {
        self.not_implemented()
    }
    fn GetTemplate(&self, name: &windows_core::BSTR) -> windows_core::Result<IFsrmQuotaTemplate> {
        self.not_implemented()
    }
    fn EnumTemplates(
        &self,
        options: FsrmEnumOptions,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
    fn ExportTemplates(
        &self,
        quotatemplatenamesarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImportTemplates(
        &self,
        serializedquotatemplates: &windows_core::BSTR,
        quotatemplatenamesarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFsrmCommittableCollection> {
        self.not_implemented()
    }
}

impl IFsrmReport_Impl for FsrmContractMock_Impl {
    fn Type(&self) -> windows_core::Result<FsrmReportType> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastGeneratedFileNamePrefix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFilter(
        &self,
        filter: FsrmReportFilter,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetFilter(
        &self,
        filter: FsrmReportFilter,
        filtervalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmReportJob_Impl for FsrmContractMock_Impl {
    fn Task(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTask(&self, taskname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamespaceRoots(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetNamespaceRoots(
        &self,
        namespaceroots: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Formats(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetFormats(
        &self,
        formats: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailTo(&self, mailto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunningStatus(&self) -> windows_core::Result<FsrmReportRunningStatus> {
        self.not_implemented()
    }
    fn LastRun(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LastError(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LastGeneratedInDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumReports(&self) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreateReport(&self, reporttype: FsrmReportType) -> windows_core::Result<IFsrmReport> {
        self.not_implemented()
    }
    fn Run(&self, context: FsrmReportGenerationContext) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForCompletion(
        &self,
        waitseconds: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmReportManager_Impl for FsrmContractMock_Impl {
    fn EnumReportJobs(&self, options: FsrmEnumOptions) -> windows_core::Result<IFsrmCollection> {
        self.not_implemented()
    }
    fn CreateReportJob(&self) -> windows_core::Result<IFsrmReportJob> {
        self.not_implemented()
    }
    fn GetReportJob(&self, taskname: &windows_core::BSTR) -> windows_core::Result<IFsrmReportJob> {
        self.not_implemented()
    }
    fn GetOutputDirectory(
        &self,
        context: FsrmReportGenerationContext,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOutputDirectory(
        &self,
        context: FsrmReportGenerationContext,
        path: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsFilterValidForReportType(
        &self,
        reporttype: FsrmReportType,
        filter: FsrmReportFilter,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetDefaultFilter(
        &self,
        reporttype: FsrmReportType,
        filter: FsrmReportFilter,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDefaultFilter(
        &self,
        reporttype: FsrmReportType,
        filter: FsrmReportFilter,
        filtervalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReportSizeLimit(
        &self,
        limit: FsrmReportLimit,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetReportSizeLimit(
        &self,
        limit: FsrmReportLimit,
        limitvalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmReportScheduler_Impl for FsrmContractMock_Impl {
    fn VerifyNamespaces(
        &self,
        namespacessafearray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateScheduleTask(
        &self,
        taskname: &windows_core::BSTR,
        namespacessafearray: *const windows::Win32::System::Variant::VARIANT,
        serializedtask: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyScheduleTask(
        &self,
        taskname: &windows_core::BSTR,
        namespacessafearray: *const windows::Win32::System::Variant::VARIANT,
        serializedtask: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteScheduleTask(&self, taskname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmSetting_Impl for FsrmContractMock_Impl {
    fn SmtpServer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSmtpServer(&self, smtpserver: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MailFrom(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMailFrom(&self, mailfrom: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdminEmail(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAdminEmail(&self, adminemail: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableCommandLine(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDisableCommandLine(
        &self,
        disablecommandline: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableScreeningAudit(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnableScreeningAudit(
        &self,
        enablescreeningaudit: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EmailTest(&self, mailto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActionRunLimitInterval(
        &self,
        actiontype: FsrmActionType,
        delaytimeminutes: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActionRunLimitInterval(&self, actiontype: FsrmActionType) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IFsrmStorageModuleDefinition_Impl for FsrmContractMock_Impl {
    fn Capabilities(&self) -> windows_core::Result<FsrmStorageModuleCaps> {
        self.not_implemented()
    }
    fn SetCapabilities(&self, capabilities: FsrmStorageModuleCaps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StorageType(&self) -> windows_core::Result<FsrmStorageModuleType> {
        self.not_implemented()
    }
    fn SetStorageType(&self, storagetype: FsrmStorageModuleType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdatesFileContent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUpdatesFileContent(
        &self,
        updatesfilecontent: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFsrmStorageModuleImplementation_Impl for FsrmContractMock_Impl {
    fn UseDefinitions(
        &self,
        propertydefinitions: windows_core::Ref<'_, IFsrmCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadProperties(
        &self,
        propertybag: windows_core::Ref<'_, IFsrmPropertyBag>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveProperties(
        &self,
        propertybag: windows_core::Ref<'_, IFsrmPropertyBag>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn fsrm_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(FsrmContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IFsrmAccessDeniedRemediationClient>();
            let _ = (interface.vtable().Show)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIDsOfNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Invoke)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmAction>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunLimitInterval)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRunLimitInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmActionCommand>();
            let _ = (interface.vtable().ExecutablePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutablePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Arguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Account)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WorkingDirectory)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MonitorCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonitorCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KillTimeOut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKillTimeOut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogResult)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmActionEmail>();
            let _ = (interface.vtable().MailFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailReplyTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailReplyTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailCc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailCc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailBcc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailBcc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmActionEmail2>();
            let _ =
                (interface.vtable().AttachmentFileListSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachmentFileListSize)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmActionEventLog>();
            let _ = (interface.vtable().EventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmActionReport>();
            let _ = (interface.vtable().ReportTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailTo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmAutoApplyQuota>();
            let _ = (interface.vtable().ExcludeFolders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExcludeFolders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitAndUpdateDerived)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmQuotaObject>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserSid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceTemplateName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MatchesSourceTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyTemplate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmQuotaBase>();
            let _ = (interface.vtable().QuotaLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuotaLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuotaFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuotaFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Thresholds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteThreshold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyThreshold)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateThresholdAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumThresholdActions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmObject>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmClassificationManager>();
            let _ = (interface.vtable().ClassificationReportFormats)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClassificationReportFormats)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Logging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassificationReportMailTo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClassificationReportMailTo)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ClassificationReportEnabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClassificationReportEnabled)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .ClassificationLastReportPathWithoutExtension)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ClassificationLastError)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ClassificationRunningStatus)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumPropertyDefinitions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePropertyDefinition)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumRules)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumModuleDefinitions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateModuleDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetModuleDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RunClassification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WaitForClassificationCompletion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelClassification)(interface.as_raw());
            let _ = (interface.vtable().EnumFileProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFileProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearFileProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmClassificationManager2>();
            let _ = (interface.vtable().ClassifyFiles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmClassificationRule>();
            let _ = (interface.vtable().ExecutionOption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExecutionOption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyAffected)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPropertyAffected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmRule>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RuleType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ModuleDefinitionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModuleDefinitionName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().NamespaceRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamespaceRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RuleFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRuleFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastModified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmClassifierModuleDefinition>();
            let _ = (interface.vtable().PropertiesAffected)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPropertiesAffected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertiesUsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropertiesUsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NeedsExplicitValue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNeedsExplicitValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmPipelineModuleDefinition>();
            let _ = (interface.vtable().ModuleClsid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModuleClsid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Company)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompany)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModuleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NeedsFileContent)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNeedsFileContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Account)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SupportedExtensions)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSupportedExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmClassifierModuleImplementation>();
            let _ = (interface.vtable().LastModified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseRulesAndDefinitions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnBeginFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DoesPropertyValueApply)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyValueToApply)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnEndFile)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmPipelineModuleImplementation>();
            let _ = (interface.vtable().OnLoad)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnUnload)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().WaitForCompletion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetById)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmCommittableCollection>();
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmMutableCollection>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveById)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmDerivedObjectsResult>();
            let _ = (interface.vtable().DerivedObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Results)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmExportImport>();
            let _ = (interface.vtable().ExportFileGroups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportFileGroups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportFileScreenTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportFileScreenTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportQuotaTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportQuotaTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmFileCondition>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmFileConditionProperty>();
            let _ = (interface.vtable().PropertyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropertyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropertyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Operator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOperator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileGroup>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Members)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMembers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NonMembers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNonMembers)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileGroupImported>();
            let _ = (interface.vtable().OverwriteOnCommit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetOverwriteOnCommit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileGroupManager>();
            let _ = (interface.vtable().CreateFileGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumFileGroups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportFileGroups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportFileGroups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmFileManagementJob>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamespaceRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamespaceRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OperationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOperationType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ExpirationDirectory)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetExpirationDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CustomAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notifications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Logging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogging)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Formats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailTo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DaysSinceFileCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaysSinceFileCreated)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DaysSinceFileLastAccessed)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDaysSinceFileLastAccessed)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DaysSinceFileLastModified)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDaysSinceFileLastModified)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PropertyConditions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FromDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFromDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Task)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunningStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastReportPathWithoutExtension)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().LastRun)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileNamePattern)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileNamePattern)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForCompletion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().AddNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyNotification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateNotificationAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumNotificationActions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePropertyCondition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCustomAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileManagementJobManager>();
            let _ = (interface.vtable().ActionVariables)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActionVariableDescriptions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumFileManagementJobs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFileManagementJob)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileManagementJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmFileScreen>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceTemplateName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MatchesSourceTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserSid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyTemplate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileScreenBase>();
            let _ = (interface.vtable().BlockedFileGroups)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBlockedFileGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileScreenFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileScreenFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateAction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumActions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileScreenException>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowedFileGroups)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAllowedFileGroups)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileScreenManager>();
            let _ = (interface.vtable().ActionVariables)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActionVariableDescriptions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFileScreen)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileScreen)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumFileScreens)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFileScreenException)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileScreenException)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumFileScreenExceptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFileScreenCollection)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmFileScreenTemplate>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitAndUpdateDerived)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmFileScreenTemplateImported>();
            let _ = (interface.vtable().OverwriteOnCommit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetOverwriteOnCommit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmFileScreenTemplateManager>();
            let _ = (interface.vtable().CreateTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmPathMapper>();
            let _ = (interface.vtable().GetSharePathsForLocalPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmPipelineModuleConnector>();
            let _ =
                (interface.vtable().ModuleImplementation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModuleName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HostingUserAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HostingProcessPid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bind)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmPropertyBag>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RelativePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RelativeNamespaceRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentDirectoryId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeAllocated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastAccessTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().LastModificationTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerSid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilePropertyNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Messages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyBagFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFileProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileStreamInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmPropertyBag2>();
            let _ = (interface.vtable().GetFieldValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetUntrustedInFileProperties)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmPropertyCondition>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmPropertyDefinition>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PossibleValues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPossibleValues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueDescriptions)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetValueDescriptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmPropertyDefinition2>();
            let _ = (interface.vtable().PropertyDefinitionFlags)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppliesTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueDefinitions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmPropertyDefinitionValue>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UniqueID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmQuota>();
            let _ = (interface.vtable().QuotaUsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuotaPeakUsage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuotaPeakUsageTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetPeakUsage)(interface.as_raw());
            let _ = (interface.vtable().RefreshUsageProperties)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmQuotaManager>();
            let _ = (interface.vtable().ActionVariables)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActionVariableDescriptions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateQuota)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAutoApplyQuota)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetQuota)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAutoApplyQuota)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRestrictiveQuota)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumQuotas)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumAutoApplyQuotas)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumEffectiveQuotas)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Scan)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CreateQuotaCollection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmQuotaManagerEx>();
            let _ = (interface.vtable().IsAffectedByQuota)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmQuotaTemplate>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitAndUpdateDerived)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmQuotaTemplateImported>();
            let _ = (interface.vtable().OverwriteOnCommit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetOverwriteOnCommit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmQuotaTemplateManager>();
            let _ = (interface.vtable().CreateTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportTemplates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmReport>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastGeneratedFileNamePrefix)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmReportJob>();
            let _ = (interface.vtable().Task)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamespaceRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamespaceRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Formats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormats)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunningStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastRun)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastGeneratedInDirectory)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumReports)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateReport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Run)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitForCompletion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IFsrmReportManager>();
            let _ = (interface.vtable().EnumReportJobs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateReportJob)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReportJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOutputDirectory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOutputDirectory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsFilterValidForReportType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDefaultFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReportSizeLimit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReportSizeLimit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmReportScheduler>();
            let _ = (interface.vtable().VerifyNamespaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateScheduleTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ModifyScheduleTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteScheduleTask)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmSetting>();
            let _ = (interface.vtable().SmtpServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSmtpServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MailFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMailFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AdminEmail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAdminEmail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisableCommandLine)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDisableCommandLine)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableScreeningAudit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableScreeningAudit)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EmailTest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActionRunLimitInterval)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetActionRunLimitInterval)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFsrmStorageModuleDefinition>();
            let _ = (interface.vtable().Capabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StorageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStorageType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdatesFileContent)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUpdatesFileContent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFsrmStorageModuleImplementation>();
            let _ = (interface.vtable().UseDefinitions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveProperties)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        435,
        "every cataloged Windows.Win32.Storage.FileServerResourceManager COM method and required base vtable slot was dispatched"
    );
}
