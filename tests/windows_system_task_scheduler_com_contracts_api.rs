#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::TaskScheduler::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAction,
    IDispatch,
    IActionCollection,
    IBootTrigger,
    ITrigger,
    IComHandlerAction,
    IDailyTrigger,
    IEmailAction,
    IEnumWorkItems,
    IEventTrigger,
    IExecAction,
    IExecAction2,
    IIdleSettings,
    ILogonTrigger,
    IMaintenanceSettings,
    IMonthlyDOWTrigger,
    IMonthlyTrigger,
    INetworkSettings,
    IPrincipal,
    IPrincipal2,
    IProvideTaskPage,
    IRegisteredTask,
    IRegisteredTaskCollection,
    IRegistrationInfo,
    IRegistrationTrigger,
    IRepetitionPattern,
    IRunningTask,
    IRunningTaskCollection,
    IScheduledWorkItem,
    ISessionStateChangeTrigger,
    IShowMessageAction,
    ITask,
    ITaskDefinition,
    ITaskFolder,
    ITaskFolderCollection,
    ITaskHandler,
    ITaskHandlerStatus,
    ITaskNamedValueCollection,
    ITaskNamedValuePair,
    ITaskScheduler,
    ITaskService,
    ITaskSettings,
    ITaskSettings2,
    ITaskSettings3,
    ITaskTrigger,
    ITaskVariables,
    ITimeTrigger,
    ITriggerCollection,
    IWeeklyTrigger
)]
#[derive(Default)]
struct TaskSchedulerContractMock {
    invocations: AtomicUsize,
}

impl TaskSchedulerContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(TaskSchedulerContractMock_Impl);

impl IAction_Impl for TaskSchedulerContractMock_Impl {
    fn Id(&self, pid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetId(&self, id: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self, ptype: *mut TASK_ACTION_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActionCollection_Impl for TaskSchedulerContractMock_Impl {
    fn Count(&self, pcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<IAction> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn XmlText(&self, ptext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetXmlText(&self, text: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Create(&self, r#type: TASK_ACTION_TYPE) -> windows_core::Result<IAction> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Context(&self, pcontext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContext(&self, context: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBootTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn Delay(&self, pdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDelay(&self, delay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITrigger_Impl for TaskSchedulerContractMock_Impl {
    fn Type(&self, ptype: *mut TASK_TRIGGER_TYPE2) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self, pid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetId(&self, id: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Repetition(&self) -> windows_core::Result<IRepetitionPattern> {
        self.not_implemented()
    }
    fn SetRepetition(
        &self,
        prepeat: windows_core::Ref<'_, IRepetitionPattern>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecutionTimeLimit(&self, ptimelimit: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExecutionTimeLimit(&self, timelimit: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartBoundary(&self, pstart: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStartBoundary(&self, start: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndBoundary(&self, pend: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEndBoundary(&self, end: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(
        &self,
        penabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComHandlerAction_Impl for TaskSchedulerContractMock_Impl {
    fn ClassId(&self, pclsid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClassId(&self, clsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Data(&self, pdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetData(&self, data: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDailyTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn DaysInterval(&self, pdays: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDaysInterval(&self, days: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RandomDelay(&self, prandomdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRandomDelay(&self, randomdelay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEmailAction_Impl for TaskSchedulerContractMock_Impl {
    fn Server(&self, pserver: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetServer(&self, server: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Subject(&self, psubject: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSubject(&self, subject: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn To(&self, pto: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTo(&self, to: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cc(&self, pcc: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCc(&self, cc: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bcc(&self, pbcc: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBcc(&self, bcc: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplyTo(&self, preplyto: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReplyTo(&self, replyto: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn From(&self, pfrom: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFrom(&self, from: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HeaderFields(&self) -> windows_core::Result<ITaskNamedValueCollection> {
        self.not_implemented()
    }
    fn SetHeaderFields(
        &self,
        pheaderfields: windows_core::Ref<'_, ITaskNamedValueCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Body(&self, pbody: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBody(&self, body: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Attachments(
        &self,
        pattachements: *mut *mut windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAttachments(
        &self,
        pattachements: *mut windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumWorkItems_Impl for TaskSchedulerContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgpwsznames: *mut *mut windows_core::PWSTR,
        pceltfetched: *mut u32,
    ) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumWorkItems> {
        self.not_implemented()
    }
}

impl IEventTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn Subscription(&self, pquery: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSubscription(&self, query: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delay(&self, pdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDelay(&self, delay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ValueQueries(&self) -> windows_core::Result<ITaskNamedValueCollection> {
        self.not_implemented()
    }
    fn SetValueQueries(
        &self,
        pnamedxpaths: windows_core::Ref<'_, ITaskNamedValueCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExecAction_Impl for TaskSchedulerContractMock_Impl {
    fn Path(&self, ppath: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPath(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Arguments(&self, pargument: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetArguments(&self, argument: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WorkingDirectory(
        &self,
        pworkingdirectory: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(
        &self,
        workingdirectory: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExecAction2_Impl for TaskSchedulerContractMock_Impl {
    fn HideAppWindow(
        &self,
        phideappwindow: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHideAppWindow(
        &self,
        hideappwindow: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIdleSettings_Impl for TaskSchedulerContractMock_Impl {
    fn IdleDuration(&self, pdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIdleDuration(&self, delay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitTimeout(&self, ptimeout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWaitTimeout(&self, timeout: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopOnIdleEnd(
        &self,
        pstop: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStopOnIdleEnd(
        &self,
        stop: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestartOnIdle(
        &self,
        prestart: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestartOnIdle(
        &self,
        restart: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILogonTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn Delay(&self, pdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDelay(&self, delay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserId(&self, puser: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserId(&self, user: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMaintenanceSettings_Impl for TaskSchedulerContractMock_Impl {
    fn SetPeriod(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Period(&self, target: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDeadline(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Deadline(&self, target: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExclusive(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Exclusive(
        &self,
        target: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMonthlyDOWTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn DaysOfWeek(&self, pdays: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDaysOfWeek(&self, days: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WeeksOfMonth(&self, pweeks: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWeeksOfMonth(&self, weeks: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonthsOfYear(&self, pmonths: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMonthsOfYear(&self, months: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunOnLastWeekOfMonth(
        &self,
        plastweek: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRunOnLastWeekOfMonth(
        &self,
        lastweek: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RandomDelay(&self, prandomdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRandomDelay(&self, randomdelay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMonthlyTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn DaysOfMonth(&self, pdays: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDaysOfMonth(&self, days: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonthsOfYear(&self, pmonths: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMonthsOfYear(&self, months: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunOnLastDayOfMonth(
        &self,
        plastday: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRunOnLastDayOfMonth(
        &self,
        lastday: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RandomDelay(&self, prandomdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRandomDelay(&self, randomdelay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INetworkSettings_Impl for TaskSchedulerContractMock_Impl {
    fn Name(&self, pname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self, pid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetId(&self, id: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrincipal_Impl for TaskSchedulerContractMock_Impl {
    fn Id(&self, pid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetId(&self, id: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayName(&self, pname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserId(&self, puser: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserId(&self, user: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogonType(&self, plogon: *mut TASK_LOGON_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLogonType(&self, logon: TASK_LOGON_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GroupId(&self, pgroup: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGroupId(&self, group: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunLevel(&self, prunlevel: *mut TASK_RUNLEVEL_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRunLevel(&self, runlevel: TASK_RUNLEVEL_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrincipal2_Impl for TaskSchedulerContractMock_Impl {
    fn ProcessTokenSidType(
        &self,
        pprocesstokensidtype: *mut TASK_PROCESSTOKENSID_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProcessTokenSidType(
        &self,
        processtokensidtype: TASK_PROCESSTOKENSID_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequiredPrivilegeCount(&self, pcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RequiredPrivilege(
        &self,
        index: i32,
        pprivilege: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRequiredPrivilege(&self, privilege: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProvideTaskPage_Impl for TaskSchedulerContractMock_Impl {
    fn GetPage(
        &self,
        tptype: TASKPAGE,
        fpersistchanges: windows_core::BOOL,
    ) -> windows_core::Result<windows::Win32::UI::Controls::HPROPSHEETPAGE> {
        self.not_implemented()
    }
}

impl IRegisteredTask_Impl for TaskSchedulerContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<TASK_STATE> {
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
    fn Run(
        &self,
        params: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRunningTask> {
        self.not_implemented()
    }
    fn RunEx(
        &self,
        params: &windows::Win32::System::Variant::VARIANT,
        flags: i32,
        sessionid: i32,
        user: &windows_core::BSTR,
    ) -> windows_core::Result<IRunningTask> {
        self.not_implemented()
    }
    fn GetInstances(&self, flags: i32) -> windows_core::Result<IRunningTaskCollection> {
        self.not_implemented()
    }
    fn LastRunTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LastTaskResult(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfMissedRuns(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NextRunTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Definition(&self) -> windows_core::Result<ITaskDefinition> {
        self.not_implemented()
    }
    fn Xml(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSecurityDescriptor(
        &self,
        securityinformation: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(
        &self,
        sddl: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRunTimes(
        &self,
        pststart: *const windows::Win32::Foundation::SYSTEMTIME,
        pstend: *const windows::Win32::Foundation::SYSTEMTIME,
        pcount: *mut u32,
        pruntimes: *mut *mut windows::Win32::Foundation::SYSTEMTIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRegisteredTaskCollection_Impl for TaskSchedulerContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRegisteredTask> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IRegistrationInfo_Impl for TaskSchedulerContractMock_Impl {
    fn Description(&self, pdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Author(&self, pauthor: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAuthor(&self, author: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self, pversion: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVersion(&self, version: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Date(&self, pdate: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDate(&self, date: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Documentation(&self, pdocumentation: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDocumentation(&self, documentation: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn XmlText(&self, ptext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetXmlText(&self, text: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn URI(&self, puri: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetURI(&self, uri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SecurityDescriptor(
        &self,
        psddl: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(
        &self,
        sddl: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Source(&self, psource: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSource(&self, source: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRegistrationTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn Delay(&self, pdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDelay(&self, delay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRepetitionPattern_Impl for TaskSchedulerContractMock_Impl {
    fn Interval(&self, pinterval: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInterval(&self, interval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Duration(&self, pduration: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDuration(&self, duration: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopAtDurationEnd(
        &self,
        pstop: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStopAtDurationEnd(
        &self,
        stop: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRunningTask_Impl for TaskSchedulerContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InstanceGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<TASK_STATE> {
        self.not_implemented()
    }
    fn CurrentAction(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnginePID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IRunningTaskCollection_Impl for TaskSchedulerContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRunningTask> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IScheduledWorkItem_Impl for TaskSchedulerContractMock_Impl {
    fn CreateTrigger(
        &self,
        pinewtrigger: *mut u16,
        pptrigger: windows_core::OutRef<'_, ITaskTrigger>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTrigger(&self, itrigger: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTriggerCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn GetTrigger(&self, itrigger: u16) -> windows_core::Result<ITaskTrigger> {
        self.not_implemented()
    }
    fn GetTriggerString(&self, itrigger: u16) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetRunTimes(
        &self,
        pstbegin: *const windows::Win32::Foundation::SYSTEMTIME,
        pstend: *const windows::Win32::Foundation::SYSTEMTIME,
        pcount: *mut u16,
        rgsttasktimes: *mut *mut windows::Win32::Foundation::SYSTEMTIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextRunTime(
        &self,
        pstnextrun: *mut windows::Win32::Foundation::SYSTEMTIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIdleWait(&self, widleminutes: u16, wdeadlineminutes: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdleWait(
        &self,
        pwidleminutes: *mut u16,
        pwdeadlineminutes: *mut u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditWorkItem(
        &self,
        hparent: windows::Win32::Foundation::HWND,
        dwreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMostRecentRunTime(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetExitCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetComment(&self, pwszcomment: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComment(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetCreator(&self, pwszcreator: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreator(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetWorkItemData(&self, cbdata: u16, rgbdata: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWorkItemData(
        &self,
        pcbdata: *mut u16,
        prgbdata: *mut *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetErrorRetryCount(&self, wretrycount: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetErrorRetryCount(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetErrorRetryInterval(&self, wretryinterval: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetErrorRetryInterval(&self) -> windows_core::Result<u16> {
        self.not_implemented()
    }
    fn SetFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAccountInformation(
        &self,
        pwszaccountname: &windows_core::PCWSTR,
        pwszpassword: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAccountInformation(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISessionStateChangeTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn Delay(&self, pdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDelay(&self, delay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserId(&self, puser: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUserId(&self, user: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StateChange(&self, ptype: *mut TASK_SESSION_STATE_CHANGE_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStateChange(&self, r#type: TASK_SESSION_STATE_CHANGE_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IShowMessageAction_Impl for TaskSchedulerContractMock_Impl {
    fn Title(&self, ptitle: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTitle(&self, title: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MessageBody(&self, pmessagebody: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMessageBody(&self, messagebody: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITask_Impl for TaskSchedulerContractMock_Impl {
    fn SetApplicationName(
        &self,
        pwszapplicationname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetApplicationName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetParameters(&self, pwszparameters: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameters(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetWorkingDirectory(
        &self,
        pwszworkingdirectory: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWorkingDirectory(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetPriority(&self, dwpriority: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetTaskFlags(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTaskFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxRunTime(&self, dwmaxruntimems: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxRunTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITaskDefinition_Impl for TaskSchedulerContractMock_Impl {
    fn RegistrationInfo(&self) -> windows_core::Result<IRegistrationInfo> {
        self.not_implemented()
    }
    fn SetRegistrationInfo(
        &self,
        pregistrationinfo: windows_core::Ref<'_, IRegistrationInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Triggers(&self) -> windows_core::Result<ITriggerCollection> {
        self.not_implemented()
    }
    fn SetTriggers(
        &self,
        ptriggers: windows_core::Ref<'_, ITriggerCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Settings(&self) -> windows_core::Result<ITaskSettings> {
        self.not_implemented()
    }
    fn SetSettings(
        &self,
        psettings: windows_core::Ref<'_, ITaskSettings>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Data(&self, pdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetData(&self, data: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Principal(&self) -> windows_core::Result<IPrincipal> {
        self.not_implemented()
    }
    fn SetPrincipal(
        &self,
        pprincipal: windows_core::Ref<'_, IPrincipal>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Actions(&self) -> windows_core::Result<IActionCollection> {
        self.not_implemented()
    }
    fn SetActions(
        &self,
        pactions: windows_core::Ref<'_, IActionCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn XmlText(&self, pxml: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetXmlText(&self, xml: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskFolder_Impl for TaskSchedulerContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFolder(&self, path: &windows_core::BSTR) -> windows_core::Result<ITaskFolder> {
        self.not_implemented()
    }
    fn GetFolders(&self, flags: i32) -> windows_core::Result<ITaskFolderCollection> {
        self.not_implemented()
    }
    fn CreateFolder(
        &self,
        subfoldername: &windows_core::BSTR,
        sddl: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ITaskFolder> {
        self.not_implemented()
    }
    fn DeleteFolder(
        &self,
        subfoldername: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTask(&self, path: &windows_core::BSTR) -> windows_core::Result<IRegisteredTask> {
        self.not_implemented()
    }
    fn GetTasks(&self, flags: i32) -> windows_core::Result<IRegisteredTaskCollection> {
        self.not_implemented()
    }
    fn DeleteTask(&self, name: &windows_core::BSTR, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterTask(
        &self,
        path: &windows_core::BSTR,
        xmltext: &windows_core::BSTR,
        flags: i32,
        userid: &windows::Win32::System::Variant::VARIANT,
        password: &windows::Win32::System::Variant::VARIANT,
        logontype: TASK_LOGON_TYPE,
        sddl: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRegisteredTask> {
        self.not_implemented()
    }
    fn RegisterTaskDefinition(
        &self,
        path: &windows_core::BSTR,
        pdefinition: windows_core::Ref<'_, ITaskDefinition>,
        flags: i32,
        userid: &windows::Win32::System::Variant::VARIANT,
        password: &windows::Win32::System::Variant::VARIANT,
        logontype: TASK_LOGON_TYPE,
        sddl: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IRegisteredTask> {
        self.not_implemented()
    }
    fn GetSecurityDescriptor(
        &self,
        securityinformation: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(
        &self,
        sddl: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskFolderCollection_Impl for TaskSchedulerContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ITaskFolder> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITaskHandler_Impl for TaskSchedulerContractMock_Impl {
    fn Start(
        &self,
        phandlerservices: windows_core::Ref<'_, windows_core::IUnknown>,
        data: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskHandlerStatus_Impl for TaskSchedulerContractMock_Impl {
    fn UpdateStatus(
        &self,
        percentcomplete: i16,
        statusmessage: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskCompleted(&self, taskerrcode: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskNamedValueCollection_Impl for TaskSchedulerContractMock_Impl {
    fn Count(&self, pcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<ITaskNamedValuePair> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Create(
        &self,
        name: &windows_core::BSTR,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<ITaskNamedValuePair> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskNamedValuePair_Impl for TaskSchedulerContractMock_Impl {
    fn Name(&self, pname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self, pvalue: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskScheduler_Impl for TaskSchedulerContractMock_Impl {
    fn SetTargetComputer(&self, pwszcomputer: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTargetComputer(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Enum(&self) -> windows_core::Result<IEnumWorkItems> {
        self.not_implemented()
    }
    fn Activate(
        &self,
        pwszname: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Delete(&self, pwszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NewWorkItem(
        &self,
        pwsztaskname: &windows_core::PCWSTR,
        rclsid: *const windows_core::GUID,
        riid: *const windows_core::GUID,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn AddWorkItem(
        &self,
        pwsztaskname: &windows_core::PCWSTR,
        pworkitem: windows_core::Ref<'_, IScheduledWorkItem>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsOfType(
        &self,
        pwszname: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskService_Impl for TaskSchedulerContractMock_Impl {
    fn GetFolder(&self, path: &windows_core::BSTR) -> windows_core::Result<ITaskFolder> {
        self.not_implemented()
    }
    fn GetRunningTasks(&self, flags: i32) -> windows_core::Result<IRunningTaskCollection> {
        self.not_implemented()
    }
    fn NewTask(&self, flags: u32) -> windows_core::Result<ITaskDefinition> {
        self.not_implemented()
    }
    fn Connect(
        &self,
        servername: &windows::Win32::System::Variant::VARIANT,
        user: &windows::Win32::System::Variant::VARIANT,
        domain: &windows::Win32::System::Variant::VARIANT,
        password: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Connected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn TargetServer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ConnectedUser(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ConnectedDomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HighestVersion(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ITaskSettings_Impl for TaskSchedulerContractMock_Impl {
    fn AllowDemandStart(
        &self,
        pallowdemandstart: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllowDemandStart(
        &self,
        allowdemandstart: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestartInterval(
        &self,
        prestartinterval: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestartInterval(&self, restartinterval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestartCount(&self, prestartcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestartCount(&self, restartcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MultipleInstances(&self, ppolicy: *mut TASK_INSTANCES_POLICY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMultipleInstances(&self, policy: TASK_INSTANCES_POLICY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopIfGoingOnBatteries(
        &self,
        pstopifonbatteries: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStopIfGoingOnBatteries(
        &self,
        stopifonbatteries: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisallowStartIfOnBatteries(
        &self,
        pdisallowstart: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisallowStartIfOnBatteries(
        &self,
        disallowstart: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AllowHardTerminate(
        &self,
        pallowhardterminate: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllowHardTerminate(
        &self,
        allowhardterminate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartWhenAvailable(
        &self,
        pstartwhenavailable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStartWhenAvailable(
        &self,
        startwhenavailable: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn XmlText(&self, ptext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetXmlText(&self, text: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunOnlyIfNetworkAvailable(
        &self,
        prunonlyifnetworkavailable: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRunOnlyIfNetworkAvailable(
        &self,
        runonlyifnetworkavailable: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecutionTimeLimit(
        &self,
        pexecutiontimelimit: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExecutionTimeLimit(
        &self,
        executiontimelimit: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(
        &self,
        penabled: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteExpiredTaskAfter(
        &self,
        pexpirationdelay: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDeleteExpiredTaskAfter(
        &self,
        expirationdelay: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self, ppriority: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPriority(&self, priority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Compatibility(&self, pcompatlevel: *mut TASK_COMPATIBILITY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCompatibility(&self, compatlevel: TASK_COMPATIBILITY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hidden(
        &self,
        phidden: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHidden(
        &self,
        hidden: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IdleSettings(&self) -> windows_core::Result<IIdleSettings> {
        self.not_implemented()
    }
    fn SetIdleSettings(
        &self,
        pidlesettings: windows_core::Ref<'_, IIdleSettings>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RunOnlyIfIdle(
        &self,
        prunonlyifidle: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRunOnlyIfIdle(
        &self,
        runonlyifidle: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WakeToRun(
        &self,
        pwake: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWakeToRun(
        &self,
        wake: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NetworkSettings(&self) -> windows_core::Result<INetworkSettings> {
        self.not_implemented()
    }
    fn SetNetworkSettings(
        &self,
        pnetworksettings: windows_core::Ref<'_, INetworkSettings>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskSettings2_Impl for TaskSchedulerContractMock_Impl {
    fn DisallowStartOnRemoteAppSession(
        &self,
        pdisallowstart: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisallowStartOnRemoteAppSession(
        &self,
        disallowstart: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseUnifiedSchedulingEngine(
        &self,
        puseunifiedengine: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUseUnifiedSchedulingEngine(
        &self,
        useunifiedengine: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskSettings3_Impl for TaskSchedulerContractMock_Impl {
    fn DisallowStartOnRemoteAppSession(
        &self,
        pdisallowstart: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisallowStartOnRemoteAppSession(
        &self,
        disallowstart: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseUnifiedSchedulingEngine(
        &self,
        puseunifiedengine: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUseUnifiedSchedulingEngine(
        &self,
        useunifiedengine: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaintenanceSettings(&self) -> windows_core::Result<IMaintenanceSettings> {
        self.not_implemented()
    }
    fn SetMaintenanceSettings(
        &self,
        pmaintenancesettings: windows_core::Ref<'_, IMaintenanceSettings>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateMaintenanceSettings(&self) -> windows_core::Result<IMaintenanceSettings> {
        self.not_implemented()
    }
    fn Volatile(
        &self,
        pvolatile: *mut windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVolatile(
        &self,
        volatile: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITaskTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn SetTrigger(&self, ptrigger: *const TASK_TRIGGER) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTrigger(&self, ptrigger: *mut TASK_TRIGGER) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTriggerString(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ITaskVariables_Impl for TaskSchedulerContractMock_Impl {
    fn GetInput(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOutput(&self, input: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContext(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ITimeTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn RandomDelay(&self, prandomdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRandomDelay(&self, randomdelay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITriggerCollection_Impl for TaskSchedulerContractMock_Impl {
    fn Count(&self, pcount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, index: i32) -> windows_core::Result<ITrigger> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Create(&self, r#type: TASK_TRIGGER_TYPE2) -> windows_core::Result<ITrigger> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWeeklyTrigger_Impl for TaskSchedulerContractMock_Impl {
    fn DaysOfWeek(&self, pdays: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDaysOfWeek(&self, days: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WeeksInterval(&self, pweeks: *mut i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWeeksInterval(&self, weeks: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RandomDelay(&self, prandomdelay: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRandomDelay(&self, randomdelay: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn task_scheduler_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(TaskSchedulerContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAction>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IActionCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().Context)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBootTrigger>();
            let _ = (interface.vtable().Delay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrigger>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Repetition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRepetition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExecutionTimeLimit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetExecutionTimeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEndBoundary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IComHandlerAction>();
            let _ = (interface.vtable().ClassId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClassId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDailyTrigger>();
            let _ = (interface.vtable().DaysInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaysInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RandomDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRandomDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEmailAction>();
            let _ = (interface.vtable().Server)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().To)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bcc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBcc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReplyTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReplyTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().From)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HeaderFields)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHeaderFields)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Attachments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachments)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumWorkItems>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventTrigger>();
            let _ = (interface.vtable().Subscription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubscription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueQueries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValueQueries)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExecAction>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Arguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WorkingDirectory)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExecAction2>();
            let _ = (interface.vtable().HideAppWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHideAppWindow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIdleSettings>();
            let _ = (interface.vtable().IdleDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIdleDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WaitTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWaitTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopOnIdleEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStopOnIdleEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestartOnIdle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRestartOnIdle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILogonTrigger>();
            let _ = (interface.vtable().Delay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMaintenanceSettings>();
            let _ = (interface.vtable().SetPeriod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Period)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeadline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deadline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExclusive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Exclusive)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMonthlyDOWTrigger>();
            let _ = (interface.vtable().DaysOfWeek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaysOfWeek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WeeksOfMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWeeksOfMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MonthsOfYear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonthsOfYear)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RunOnLastWeekOfMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRunOnLastWeekOfMonth)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RandomDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRandomDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMonthlyTrigger>();
            let _ = (interface.vtable().DaysOfMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaysOfMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MonthsOfYear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonthsOfYear)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RunOnLastDayOfMonth)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRunOnLastDayOfMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RandomDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRandomDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INetworkSettings>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrincipal>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogonType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogonType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRunLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrincipal2>();
            let _ =
                (interface.vtable().ProcessTokenSidType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetProcessTokenSidType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequiredPrivilegeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RequiredPrivilege)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AddRequiredPrivilege)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideTaskPage>();
            let _ = (interface.vtable().GetPage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRegisteredTask>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Run)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RunEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInstances)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LastRunTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastTaskResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfMissedRuns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextRunTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Definition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Xml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Stop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRunTimes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRegisteredTaskCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegistrationInfo>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Author)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Date)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Documentation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SecurityDescriptor)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSecurityDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Source)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegistrationTrigger>();
            let _ = (interface.vtable().Delay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRepetitionPattern>();
            let _ = (interface.vtable().Interval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Duration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopAtDurationEnd)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStopAtDurationEnd)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRunningTask>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InstanceGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().EnginePID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRunningTaskCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IScheduledWorkItem>();
            let _ = (interface.vtable().CreateTrigger)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteTrigger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTriggerCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTrigger)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTriggerString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRunTimes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNextRunTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIdleWait)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIdleWait)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Run)(interface.as_raw());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
            let _ = (interface.vtable().EditWorkItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetMostRecentRunTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExitCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetComment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWorkItemData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWorkItemData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetErrorRetryCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorRetryCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetErrorRetryInterval)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetErrorRetryInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccountInformation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetAccountInformation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISessionStateChangeTrigger>();
            let _ = (interface.vtable().Delay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StateChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStateChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IShowMessageAction>();
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MessageBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMessageBody)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITask>();
            let _ = (interface.vtable().SetApplicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetApplicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameters)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetWorkingDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTaskFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxRunTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxRunTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskDefinition>();
            let _ = (interface.vtable().RegistrationInfo)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRegistrationInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Triggers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTriggers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Principal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrincipal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Actions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXmlText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskFolder>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFolders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTasks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterTask)(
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
            let _ = (interface.vtable().RegisterTaskDefinition)(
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
            let _ = (interface.vtable().GetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITaskFolderCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskHandler>();
            let _ = (interface.vtable().Start)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Stop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITaskHandlerStatus>();
            let _ = (interface.vtable().UpdateStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TaskCompleted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskNamedValueCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITaskNamedValuePair>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskScheduler>();
            let _ = (interface.vtable().SetTargetComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NewWorkItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddWorkItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsOfType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITaskService>();
            let _ = (interface.vtable().GetFolder)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRunningTasks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NewTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Connect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Connected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectedUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectedDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HighestVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskSettings>();
            let _ = (interface.vtable().AllowDemandStart)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAllowDemandStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestartInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRestartInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestartCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRestartCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MultipleInstances)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMultipleInstances)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().StopIfGoingOnBatteries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStopIfGoingOnBatteries)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DisallowStartIfOnBatteries)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisallowStartIfOnBatteries)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AllowHardTerminate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAllowHardTerminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartWhenAvailable)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStartWhenAvailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunOnlyIfNetworkAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRunOnlyIfNetworkAvailable)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecutionTimeLimit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetExecutionTimeLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DeleteExpiredTaskAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeleteExpiredTaskAfter)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Compatibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompatibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IdleSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIdleSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RunOnlyIfIdle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRunOnlyIfIdle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WakeToRun)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWakeToRun)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkSettings)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskSettings2>();
            let _ = (interface.vtable().DisallowStartOnRemoteAppSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisallowStartOnRemoteAppSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UseUnifiedSchedulingEngine)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetUseUnifiedSchedulingEngine)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITaskSettings3>();
            let _ = (interface.vtable().DisallowStartOnRemoteAppSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisallowStartOnRemoteAppSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UseUnifiedSchedulingEngine)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetUseUnifiedSchedulingEngine)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().MaintenanceSettings)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaintenanceSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateMaintenanceSettings)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Volatile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolatile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskTrigger>();
            let _ = (interface.vtable().SetTrigger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTrigger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTriggerString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITaskVariables>();
            let _ = (interface.vtable().GetInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITimeTrigger>();
            let _ = (interface.vtable().RandomDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRandomDelay)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITriggerCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWeeklyTrigger>();
            let _ = (interface.vtable().DaysOfWeek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaysOfWeek)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WeeksInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWeeksInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RandomDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRandomDelay)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        381,
        "every cataloged Windows.Win32.System.TaskScheduler COM method and required base vtable slot was dispatched"
    );
}
