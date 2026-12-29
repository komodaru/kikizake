#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::DistributedTransactionCoordinator::*;
use windows::Win32::System::Search::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    DataSource,
    DataSourceListener,
    IAccessor,
    IAlterIndex,
    IAlterTable,
    IBindResource,
    IChapteredRowset,
    IColumnMapper,
    IColumnMapperCreator,
    IColumnsInfo,
    IColumnsInfo2,
    IColumnsRowset,
    ICommand,
    ICommandCost,
    ICommandPersist,
    ICommandPrepare,
    ICommandProperties,
    ICommandStream,
    ICommandText,
    ICommandValidate,
    ICommandWithParameters,
    ICondition,
    IPersistStream,
    IPersist,
    ICondition2,
    IConditionFactory,
    IConditionFactory2,
    IConditionGenerator,
    IConvertType,
    ICreateRow,
    IDBAsynchNotify,
    IDBAsynchStatus,
    IDBBinderProperties,
    IDBProperties,
    IDBCreateCommand,
    IDBCreateSession,
    IDBDataSourceAdmin,
    IDBInfo,
    IDBInitialize,
    IDBPromptInitialize,
    IDBSchemaCommand,
    IDBSchemaRowset,
    IDCInfo,
    IDataConvert,
    IDataInitialize,
    IDataSourceLocator,
    IDispatch,
    IEntity,
    IEnumItemProperties,
    IEnumSearchRoots,
    IEnumSearchScopeRules,
    IEnumSubscription,
    IErrorLookup,
    IErrorRecords,
    IGetDataSource,
    IGetRow,
    IGetSession,
    IGetSourceRow,
    IIndexDefinition,
    IInterval,
    ILoadFilter,
    ILoadFilterWithPrivateComActivation,
    IMDDataset,
    IMDFind,
    IMDRangeRowset,
    IMetaData,
    IMultipleResults,
    INamedEntity,
    INamedEntityCollector,
    IObjectAccessControl,
    IOpLockStatus,
    IOpenRowset,
    IParentRowset,
    IProtocolHandlerSite,
    IProvideMoniker,
    IQueryParser,
    IQueryParserManager,
    IQuerySolution,
    IReadData,
    IRegisterProvider,
    IRelationship,
    IRichChunk,
    IRow,
    IRowChange,
    IRowPosition,
    IRowPositionChange,
    IRowSchemaChange,
    IRowset,
    IRowsetAsynch,
    IRowsetBookmark,
    IRowsetChange,
    IRowsetChangeExtInfo,
    IRowsetChapterMember,
    IRowsetCopyRows,
    IRowsetCurrentIndex,
    IRowsetIndex,
    IRowsetEvents,
    IRowsetExactScroll,
    IRowsetScroll,
    IRowsetLocate,
    IRowsetFastLoad,
    IRowsetFind,
    IRowsetIdentity,
    IRowsetInfo,
    IRowsetKeys,
    IRowsetNewRowAfter,
    IRowsetNextRowset,
    IRowsetNotify,
    IRowsetPrioritization,
    IRowsetQueryStatus,
    IRowsetRefresh,
    IRowsetResynch,
    IRowsetUpdate,
    IRowsetView,
    IRowsetWatchAll,
    IRowsetWatchNotify,
    IRowsetWatchRegion,
    IRowsetWithParameters,
    ISQLErrorInfo,
    ISQLGetDiagField,
    ISQLRequestDiagFields,
    ISQLServerErrorInfo,
    ISchemaLocalizerSupport,
    ISchemaLock,
    ISchemaProvider,
    IScopedOperations,
    ISearchCatalogManager,
    ISearchCatalogManager2,
    ISearchCrawlScopeManager,
    ISearchCrawlScopeManager2,
    ISearchItemsChangedSink,
    ISearchLanguageSupport,
    ISearchManager,
    ISearchManager2,
    ISearchNotifyInlineSite,
    ISearchPersistentItemsChangedSink,
    ISearchProtocol,
    ISearchProtocol2,
    ISearchProtocolThreadContext,
    ISearchQueryHelper,
    ISearchQueryHits,
    ISearchRoot,
    ISearchScopeRule,
    ISearchViewChangedSink,
    ISecurityInfo,
    IService,
    ISessionProperties,
    ISimpleCommandCreator,
    ISourcesRowset,
    IStemmer,
    ISubscriptionItem,
    ISubscriptionMgr,
    ISubscriptionMgr2,
    ITableCreation,
    ITableDefinition,
    ITableDefinitionWithConstraints,
    ITableRename,
    ITokenCollection,
    ITransactionJoin,
    ITransactionLocal,
    ITransaction,
    ITransactionObject,
    ITrusteeAdmin,
    ITrusteeGroupAdmin,
    IUMSInitialize,
    IUrlAccessor,
    IUrlAccessor2,
    IUrlAccessor3,
    IUrlAccessor4,
    IViewChapter,
    IViewFilter,
    IViewRowset,
    IViewSort,
    IWordBreaker,
    IWordFormSink,
    IWordSink,
    OLEDBSimpleProvider,
    OLEDBSimpleProviderListener
)]
#[derive(Default)]
struct SearchContractMock {
    invocations: AtomicUsize,
}

impl SearchContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(SearchContractMock_Impl);

impl DataSource_Impl for SearchContractMock_Impl {
    fn getDataMember(&self, bstrdm: *const u16, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn getDataMemberName(&self, lindex: i32) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn getDataMemberCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn addDataSourceListener(&self, pdsl: windows_core::Ref<'_, DataSourceListener>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeDataSourceListener(&self, pdsl: windows_core::Ref<'_, DataSourceListener>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl DataSourceListener_Impl for SearchContractMock_Impl {
    fn dataMemberChanged(&self, bstrdm: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dataMemberAdded(&self, bstrdm: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dataMemberRemoved(&self, bstrdm: *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccessor_Impl for SearchContractMock_Impl {
    fn AddRefAccessor(&self, haccessor: HACCESSOR, pcrefcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateAccessor(&self, dwaccessorflags: u32, cbindings: usize, rgbindings: *const DBBINDING, cbrowsize: usize, phaccessor: *mut HACCESSOR, rgstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBindings(&self, haccessor: HACCESSOR, pdwaccessorflags: *mut u32, pcbindings: *mut usize, prgbindings: *mut *mut DBBINDING) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseAccessor(&self, haccessor: HACCESSOR, pcrefcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAlterIndex_Impl for SearchContractMock_Impl {
    fn AlterIndex(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pindexid: *const windows::Win32::Storage::IndexServer::DBID, pnewindexid: *const windows::Win32::Storage::IndexServer::DBID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAlterTable_Impl for SearchContractMock_Impl {
    fn AlterColumn(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pcolumnid: *const windows::Win32::Storage::IndexServer::DBID, dwcolumndescflags: u32, pcolumndesc: *const DBCOLUMNDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlterTable(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pnewtableid: *const windows::Win32::Storage::IndexServer::DBID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBindResource_Impl for SearchContractMock_Impl {
    fn Bind(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, pwszurl: &windows_core::PCWSTR, dwbindurlflags: u32, rguid: *const windows_core::GUID, riid: *const windows_core::GUID, pauthenticate: windows_core::Ref<'_, windows::Win32::System::Com::IAuthenticate>, pimplsession: *mut DBIMPLICITSESSION, pdwbindstatus: *mut u32, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChapteredRowset_Impl for SearchContractMock_Impl {
    fn AddRefChapter(&self, hchapter: usize, pcrefcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseChapter(&self, hchapter: usize, pcrefcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnMapper_Impl for SearchContractMock_Impl {
    fn GetPropInfoFromName(&self, wcspropname: &windows_core::PCWSTR, pppropid: *mut *mut windows::Win32::Storage::IndexServer::DBID, pproptype: *mut u16, puiwidth: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropInfoFromId(&self, ppropid: *const windows::Win32::Storage::IndexServer::DBID, pwcsname: *mut *mut u16, pproptype: *mut u16, puiwidth: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumPropInfo(&self, ientry: u32, pwcsname: *const *const u16, pppropid: *mut *mut windows::Win32::Storage::IndexServer::DBID, pproptype: *mut u16, puiwidth: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMapUpToDate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnMapperCreator_Impl for SearchContractMock_Impl {
    fn GetColumnMapper(&self, wcsmachinename: &windows_core::PCWSTR, wcscatalogname: &windows_core::PCWSTR) -> windows_core::Result<IColumnMapper> {
        self.not_implemented()
    }
}

impl IColumnsInfo_Impl for SearchContractMock_Impl {
    fn GetColumnInfo(&self, pccolumns: *mut usize, prginfo: *mut *mut DBCOLUMNINFO, ppstringsbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MapColumnIDs(&self, ccolumnids: usize, rgcolumnids: *const windows::Win32::Storage::IndexServer::DBID, rgcolumns: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnsInfo2_Impl for SearchContractMock_Impl {
    fn GetRestrictedColumnInfo(&self, ccolumnidmasks: usize, rgcolumnidmasks: *const windows::Win32::Storage::IndexServer::DBID, dwflags: u32, pccolumns: *mut usize, prgcolumnids: *mut *mut windows::Win32::Storage::IndexServer::DBID, prgcolumninfo: *mut *mut DBCOLUMNINFO, ppstringsbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnsRowset_Impl for SearchContractMock_Impl {
    fn GetAvailableColumns(&self, pcoptcolumns: *mut usize, prgoptcolumns: *mut *mut windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnsRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, coptcolumns: usize, rgoptcolumns: *const windows::Win32::Storage::IndexServer::DBID, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, ppcolrowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommand_Impl for SearchContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Execute(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, pparams: *mut DBPARAMS, pcrowsaffected: *mut isize, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDBSession(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ICommandCost_Impl for SearchContractMock_Impl {
    fn GetAccumulatedCost(&self, pwszrowsetname: &windows_core::PCWSTR, pccostlimits: *mut u32, prgcostlimits: *mut *mut DBCOST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCostEstimate(&self, pwszrowsetname: &windows_core::PCWSTR, pccostestimates: *mut u32, prgcostestimates: *mut DBCOST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCostGoals(&self, pwszrowsetname: &windows_core::PCWSTR, pccostgoals: *mut u32, prgcostgoals: *mut DBCOST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCostLimits(&self, pwszrowsetname: &windows_core::PCWSTR, pccostlimits: *mut u32, prgcostlimits: *mut DBCOST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCostGoals(&self, pwszrowsetname: &windows_core::PCWSTR, ccostgoals: u32, rgcostgoals: *const DBCOST) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCostLimits(&self, pwszrowsetname: &windows_core::PCWSTR, ccostlimits: u32, prgcostlimits: *const DBCOST, dwexecutionflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandPersist_Impl for SearchContractMock_Impl {
    fn DeleteCommand(&self, pcommandid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentCommand(&self) -> windows_core::Result<*mut windows::Win32::Storage::IndexServer::DBID> {
        self.not_implemented()
    }
    fn LoadCommand(&self, pcommandid: *const windows::Win32::Storage::IndexServer::DBID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveCommand(&self, pcommandid: *const windows::Win32::Storage::IndexServer::DBID, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandPrepare_Impl for SearchContractMock_Impl {
    fn Prepare(&self, cexpectedruns: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unprepare(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandProperties_Impl for SearchContractMock_Impl {
    fn GetProperties(&self, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertysets: *mut u32, prgpropertysets: *mut *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, cpropertysets: u32, rgpropertysets: *const DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandStream_Impl for SearchContractMock_Impl {
    fn GetCommandStream(&self, piid: *mut windows_core::GUID, pguiddialect: *mut windows_core::GUID, ppcommandstream: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommandStream(&self, riid: *const windows_core::GUID, rguiddialect: *const windows_core::GUID, pcommandstream: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandText_Impl for SearchContractMock_Impl {
    fn GetCommandText(&self, pguiddialect: *mut windows_core::GUID, ppwszcommand: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCommandText(&self, rguiddialect: *const windows_core::GUID, pwszcommand: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandValidate_Impl for SearchContractMock_Impl {
    fn ValidateCompletely(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ValidateSyntax(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICommandWithParameters_Impl for SearchContractMock_Impl {
    fn GetParameterInfo(&self, pcparams: *mut usize, prgparaminfo: *mut *mut DBPARAMINFO, ppnamesbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MapParameterNames(&self, cparamnames: usize, rgparamnames: *const windows_core::PCWSTR, rgparamordinals: *mut isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetParameterInfo(&self, cparams: usize, rgparamordinals: *const usize, rgparambindinfo: *const DBPARAMBINDINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICondition_Impl for SearchContractMock_Impl {
    fn GetConditionType(&self) -> windows_core::Result<Common::CONDITION_TYPE> {
        self.not_implemented()
    }
    fn GetSubConditions(&self, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComparisonInfo(&self, ppszpropertyname: *mut windows_core::PWSTR, pcop: *mut Common::CONDITION_OPERATION, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValueType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetValueNormalization(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetInputTerms(&self, pppropertyterm: windows_core::OutRef<'_, IRichChunk>, ppoperationterm: windows_core::OutRef<'_, IRichChunk>, ppvalueterm: windows_core::OutRef<'_, IRichChunk>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ICondition> {
        self.not_implemented()
    }
}

impl IPersistStream_Impl for SearchContractMock_Impl {
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Load(&self, pstm: windows_core::Ref<'_, IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, pstm: windows_core::Ref<'_, IStream>, fcleardirty: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSizeMax(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
}

impl IPersist_Impl for SearchContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl ICondition2_Impl for SearchContractMock_Impl {
    fn GetLocale(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLeafConditionInfo(&self, ppropkey: *mut windows::Win32::Foundation::PROPERTYKEY, pcop: *mut Common::CONDITION_OPERATION, ppropvar: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConditionFactory_Impl for SearchContractMock_Impl {
    fn MakeNot(&self, pcsub: windows_core::Ref<'_, ICondition>, fsimplify: windows_core::BOOL) -> windows_core::Result<ICondition> {
        self.not_implemented()
    }
    fn MakeAndOr(&self, ct: Common::CONDITION_TYPE, peusubs: windows_core::Ref<'_, windows::Win32::System::Com::IEnumUnknown>, fsimplify: windows_core::BOOL) -> windows_core::Result<ICondition> {
        self.not_implemented()
    }
    fn MakeLeaf(&self, pszpropertyname: &windows_core::PCWSTR, cop: Common::CONDITION_OPERATION, pszvaluetype: &windows_core::PCWSTR, ppropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, ppropertynameterm: windows_core::Ref<'_, IRichChunk>, poperationterm: windows_core::Ref<'_, IRichChunk>, pvalueterm: windows_core::Ref<'_, IRichChunk>, fexpand: windows_core::BOOL) -> windows_core::Result<ICondition> {
        self.not_implemented()
    }
    fn Resolve(&self, pc: windows_core::Ref<'_, ICondition>, sqro: STRUCTURED_QUERY_RESOLVE_OPTION, pstreferencetime: *const windows::Win32::Foundation::SYSTEMTIME) -> windows_core::Result<ICondition> {
        self.not_implemented()
    }
}

impl IConditionFactory2_Impl for SearchContractMock_Impl {
    fn CreateTrueFalse(&self, fval: windows_core::BOOL, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateNegation(&self, pcsub: windows_core::Ref<'_, ICondition>, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateCompoundFromObjectArray(&self, ct: Common::CONDITION_TYPE, poasubs: windows_core::Ref<'_, windows::Win32::UI::Shell::Common::IObjectArray>, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateCompoundFromArray(&self, ct: Common::CONDITION_TYPE, ppcondsubs: *const Option<ICondition>, csubs: u32, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStringLeaf(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, cop: Common::CONDITION_OPERATION, pszvalue: &windows_core::PCWSTR, pszlocalename: &windows_core::PCWSTR, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateIntegerLeaf(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, cop: Common::CONDITION_OPERATION, lvalue: i32, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateBooleanLeaf(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, cop: Common::CONDITION_OPERATION, fvalue: windows_core::BOOL, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateLeaf(&self, propkey: *const windows::Win32::Foundation::PROPERTYKEY, cop: Common::CONDITION_OPERATION, propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pszsemantictype: &windows_core::PCWSTR, pszlocalename: &windows_core::PCWSTR, ppropertynameterm: windows_core::Ref<'_, IRichChunk>, poperationterm: windows_core::Ref<'_, IRichChunk>, pvalueterm: windows_core::Ref<'_, IRichChunk>, cco: CONDITION_CREATION_OPTIONS, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResolveCondition(&self, pc: windows_core::Ref<'_, ICondition>, sqro: STRUCTURED_QUERY_RESOLVE_OPTION, pstreferencetime: *const windows::Win32::Foundation::SYSTEMTIME, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConditionGenerator_Impl for SearchContractMock_Impl {
    fn Initialize(&self, pschemaprovider: windows_core::Ref<'_, ISchemaProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecognizeNamedEntities(&self, pszinputstring: &windows_core::PCWSTR, lciduserlocale: u32, ptokencollection: windows_core::Ref<'_, ITokenCollection>, pnamedentities: windows_core::Ref<'_, INamedEntityCollector>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateForLeaf(&self, pconditionfactory: windows_core::Ref<'_, IConditionFactory>, pszpropertyname: &windows_core::PCWSTR, cop: Common::CONDITION_OPERATION, pszvaluetype: &windows_core::PCWSTR, pszvalue: &windows_core::PCWSTR, pszvalue2: &windows_core::PCWSTR, ppropertynameterm: windows_core::Ref<'_, IRichChunk>, poperationterm: windows_core::Ref<'_, IRichChunk>, pvalueterm: windows_core::Ref<'_, IRichChunk>, automaticwildcard: windows_core::BOOL, pnostringquery: *mut windows_core::BOOL) -> windows_core::Result<ICondition> {
        self.not_implemented()
    }
    fn DefaultPhrase(&self, pszvaluetype: &windows_core::PCWSTR, ppropvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, fuseenglish: windows_core::BOOL, ppszphrase: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConvertType_Impl for SearchContractMock_Impl {
    fn CanConvert(&self, wfromtype: u16, wtotype: u16, dwconvertflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateRow_Impl for SearchContractMock_Impl {
    fn CreateRow(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, pwszurl: &windows_core::PCWSTR, dwbindurlflags: u32, rguid: *const windows_core::GUID, riid: *const windows_core::GUID, pauthenticate: windows_core::Ref<'_, windows::Win32::System::Com::IAuthenticate>, pimplsession: *mut DBIMPLICITSESSION, pdwbindstatus: *mut u32, ppwsznewurl: *mut windows_core::PWSTR, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBAsynchNotify_Impl for SearchContractMock_Impl {
    fn OnLowResource(&self, dwreserved: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProgress(&self, hchapter: usize, eoperation: u32, ulprogress: usize, ulprogressmax: usize, easynchphase: u32, pwszstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStop(&self, hchapter: usize, eoperation: u32, hrstatus: windows_core::HRESULT, pwszstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBAsynchStatus_Impl for SearchContractMock_Impl {
    fn Abort(&self, hchapter: usize, eoperation: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self, hchapter: usize, eoperation: u32, pulprogress: *mut usize, pulprogressmax: *mut usize, peasynchphase: *mut u32, ppwszstatustext: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBBinderProperties_Impl for SearchContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBProperties_Impl for SearchContractMock_Impl {
    fn GetProperties(&self, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertysets: *mut u32, prgpropertysets: *mut *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyInfo(&self, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertyinfosets: *mut u32, prgpropertyinfosets: *mut *mut DBPROPINFOSET, ppdescbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBCreateCommand_Impl for SearchContractMock_Impl {
    fn CreateCommand(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IDBCreateSession_Impl for SearchContractMock_Impl {
    fn CreateSession(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IDBDataSourceAdmin_Impl for SearchContractMock_Impl {
    fn CreateDataSource(&self, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppdbsession: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DestroyDataSource(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreationProperties(&self, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertyinfosets: *mut u32, prgpropertyinfosets: *mut *mut DBPROPINFOSET, ppdescbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyDataSource(&self, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBInfo_Impl for SearchContractMock_Impl {
    fn GetKeywords(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLiteralInfo(&self, cliterals: u32, rgliterals: *const u32, pcliteralinfo: *mut u32, prgliteralinfo: *mut *mut DBLITERALINFO, ppcharbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBInitialize_Impl for SearchContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Uninitialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBPromptInitialize_Impl for SearchContractMock_Impl {
    fn PromptDataSource(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, hwndparent: windows::Win32::Foundation::HWND, dwpromptoptions: u32, csourcetypefilter: u32, rgsourcetypefilter: *const u32, pwszszzproviderfilter: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppdatasource: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PromptFileName(&self, hwndparent: windows::Win32::Foundation::HWND, dwpromptoptions: u32, pwszinitialdirectory: &windows_core::PCWSTR, pwszinitialfile: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IDBSchemaCommand_Impl for SearchContractMock_Impl {
    fn GetCommand(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, rguidschema: *const windows_core::GUID) -> windows_core::Result<ICommand> {
        self.not_implemented()
    }
    fn GetSchemas(&self, pcschemas: *mut u32, prgschemas: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDBSchemaRowset_Impl for SearchContractMock_Impl {
    fn GetRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, rguidschema: *const windows_core::GUID, crestrictions: u32, rgrestrictions: *const windows::Win32::System::Variant::VARIANT, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSchemas(&self, pcschemas: *mut u32, prgschemas: *mut *mut windows_core::GUID, prgrestrictionsupport: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDCInfo_Impl for SearchContractMock_Impl {
    fn GetInfo(&self, cinfo: u32, rgeinfotype: *const u32, prginfo: *mut *mut DCINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInfo(&self, cinfo: u32, rginfo: *const DCINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataConvert_Impl for SearchContractMock_Impl {
    fn DataConvert(&self, wsrctype: u16, wdsttype: u16, cbsrclength: usize, pcbdstlength: *mut usize, psrc: *const core::ffi::c_void, pdst: *mut core::ffi::c_void, cbdstmaxlength: usize, dbssrcstatus: u32, pdbsstatus: *mut u32, bprecision: u8, bscale: u8, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanConvert(&self, wsrctype: u16, wdsttype: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConversionSize(&self, wsrctype: u16, wdsttype: u16, pcbsrclength: *const usize, pcbdstlength: *mut usize, psrc: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataInitialize_Impl for SearchContractMock_Impl {
    fn GetDataSource(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, dwclsctx: u32, pwszinitializationstring: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppdatasource: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInitializationString(&self, pdatasource: windows_core::Ref<'_, windows_core::IUnknown>, fincludepassword: u8) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn CreateDBInstance(&self, clsidprovider: *const windows_core::GUID, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, dwclsctx: u32, pwszreserved: &windows_core::PCWSTR, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CreateDBInstanceEx(&self, clsidprovider: *const windows_core::GUID, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, dwclsctx: u32, pwszreserved: &windows_core::PCWSTR, pserverinfo: *const windows::Win32::System::Com::COSERVERINFO, cmq: u32, rgmqresults: *mut windows::Win32::System::Com::MULTI_QI) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadStringFromStorage(&self, pwszfilename: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn WriteStringToStorage(&self, pwszfilename: &windows_core::PCWSTR, pwszinitializationstring: &windows_core::PCWSTR, dwcreationdisposition: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataSourceLocator_Impl for SearchContractMock_Impl {
    fn hWnd(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn SethWnd(&self, hwndparent: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PromptNew(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn PromptEdit(&self, ppadoconnection: windows_core::OutRef<'_, windows::Win32::System::Com::IDispatch>, pbsuccess: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEntity_Impl for SearchContractMock_Impl {
    fn Name(&self, ppszname: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Base(&self) -> windows_core::Result<IEntity> {
        self.not_implemented()
    }
    fn Relationships(&self, riid: *const windows_core::GUID, prelationships: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRelationship(&self, pszrelationname: &windows_core::PCWSTR) -> windows_core::Result<IRelationship> {
        self.not_implemented()
    }
    fn MetaData(&self, riid: *const windows_core::GUID, pmetadata: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamedEntities(&self, riid: *const windows_core::GUID, pnamedentities: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNamedEntity(&self, pszvalue: &windows_core::PCWSTR) -> windows_core::Result<INamedEntity> {
        self.not_implemented()
    }
    fn DefaultPhrase(&self, ppszphrase: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumItemProperties_Impl for SearchContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut ITEMPROP, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumItemProperties> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumSearchRoots_Impl for SearchContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<ISearchRoot>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSearchRoots> {
        self.not_implemented()
    }
}

impl IEnumSearchScopeRules_Impl for SearchContractMock_Impl {
    fn Next(&self, celt: u32, pprgelt: *mut Option<ISearchScopeRule>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSearchScopeRules> {
        self.not_implemented()
    }
}

impl IEnumSubscription_Impl for SearchContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut windows_core::GUID, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSubscription> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IErrorLookup_Impl for SearchContractMock_Impl {
    fn GetErrorDescription(&self, hrerror: windows_core::HRESULT, dwlookupid: u32, pdispparams: *const windows::Win32::System::Com::DISPPARAMS, lcid: u32, pbstrsource: *mut windows_core::BSTR, pbstrdescription: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHelpInfo(&self, hrerror: windows_core::HRESULT, dwlookupid: u32, lcid: u32, pbstrhelpfile: *mut windows_core::BSTR, pdwhelpcontext: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseErrors(&self, dwdynamicerrorid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IErrorRecords_Impl for SearchContractMock_Impl {
    fn AddErrorRecord(&self, perrorinfo: *const ERRORINFO, dwlookupid: u32, pdispparams: *const windows::Win32::System::Com::DISPPARAMS, punkcustomerror: windows_core::Ref<'_, windows_core::IUnknown>, dwdynamicerrorid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBasicErrorInfo(&self, ulrecordnum: u32, perrorinfo: *mut ERRORINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCustomErrorObject(&self, ulrecordnum: u32, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetErrorInfo(&self, ulrecordnum: u32, lcid: u32) -> windows_core::Result<windows::Win32::System::Com::IErrorInfo> {
        self.not_implemented()
    }
    fn GetErrorParameters(&self, ulrecordnum: u32) -> windows_core::Result<windows::Win32::System::Com::DISPPARAMS> {
        self.not_implemented()
    }
    fn GetRecordCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IGetDataSource_Impl for SearchContractMock_Impl {
    fn GetDataSource(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IGetRow_Impl for SearchContractMock_Impl {
    fn GetRowFromHROW(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, hrow: usize, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetURLFromHROW(&self, hrow: usize) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IGetSession_Impl for SearchContractMock_Impl {
    fn GetSession(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IGetSourceRow_Impl for SearchContractMock_Impl {
    fn GetSourceRow(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IIndexDefinition_Impl for SearchContractMock_Impl {
    fn CreateIndex(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pindexid: *const windows::Win32::Storage::IndexServer::DBID, cindexcolumndescs: usize, rgindexcolumndescs: *const DBINDEXCOLUMNDESC, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, ppindexid: *mut *mut windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DropIndex(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pindexid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInterval_Impl for SearchContractMock_Impl {
    fn GetLimits(&self, pilklower: *mut INTERVAL_LIMIT_KIND, ppropvarlower: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT, pilkupper: *mut INTERVAL_LIMIT_KIND, ppropvarupper: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILoadFilter_Impl for SearchContractMock_Impl {
    fn LoadIFilter(&self, pwcspath: &windows_core::PCWSTR, pfilteredsources: *const FILTERED_DATA_SOURCES, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, fusedefault: windows_core::BOOL, pfilterclsid: *mut windows_core::GUID, searchdecsize: *mut i32, pwcssearchdesc: *mut *mut u16, ppifilt: windows_core::OutRef<'_, windows::Win32::Storage::IndexServer::IFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadIFilterFromStorage(&self, pstg: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, pwcsoverride: &windows_core::PCWSTR, fusedefault: windows_core::BOOL, pfilterclsid: *mut windows_core::GUID, searchdecsize: *mut i32, pwcssearchdesc: *mut *mut u16, ppifilt: windows_core::OutRef<'_, windows::Win32::Storage::IndexServer::IFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadIFilterFromStream(&self, pstm: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pfilteredsources: *const FILTERED_DATA_SOURCES, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, fusedefault: windows_core::BOOL, pfilterclsid: *mut windows_core::GUID, searchdecsize: *mut i32, pwcssearchdesc: *mut *mut u16, ppifilt: windows_core::OutRef<'_, windows::Win32::Storage::IndexServer::IFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILoadFilterWithPrivateComActivation_Impl for SearchContractMock_Impl {
    fn LoadIFilterWithPrivateComActivation(&self, filteredsources: *const FILTERED_DATA_SOURCES, usedefault: windows_core::BOOL, filterclsid: *mut windows_core::GUID, isfilterprivatecomactivated: *mut windows_core::BOOL, filterobj: windows_core::OutRef<'_, windows::Win32::Storage::IndexServer::IFilter>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMDDataset_Impl for SearchContractMock_Impl {
    fn FreeAxisInfo(&self, caxes: usize, rgaxisinfo: *const MDAXISINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAxisInfo(&self, pcaxes: *mut usize, prgaxisinfo: *mut *mut MDAXISINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAxisRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, iaxis: usize, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellData(&self, haccessor: HACCESSOR, ulstartcell: usize, ulendcell: usize, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpecification(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMDFind_Impl for SearchContractMock_Impl {
    fn FindCell(&self, ulstartingordinal: usize, cmembers: usize, rgpwszmember: *const windows_core::PCWSTR) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn FindTuple(&self, ulaxisidentifier: u32, ulstartingordinal: usize, cmembers: usize, rgpwszmember: *const windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IMDRangeRowset_Impl for SearchContractMock_Impl {
    fn GetRangeRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, ulstartcell: usize, ulendcell: usize, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMetaData_Impl for SearchContractMock_Impl {
    fn GetData(&self, ppszkey: *mut windows_core::PWSTR, ppszvalue: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMultipleResults_Impl for SearchContractMock_Impl {
    fn GetResult(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, lresultflag: isize, riid: *const windows_core::GUID, pcrowsaffected: *mut isize, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INamedEntity_Impl for SearchContractMock_Impl {
    fn GetValue(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn DefaultPhrase(&self, ppszphrase: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INamedEntityCollector_Impl for SearchContractMock_Impl {
    fn Add(&self, beginspan: u32, endspan: u32, beginactual: u32, endactual: u32, ptype: windows_core::Ref<'_, IEntity>, pszvalue: &windows_core::PCWSTR, certainty: NAMED_ENTITY_CERTAINTY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectAccessControl_Impl for SearchContractMock_Impl {
    fn GetObjectAccessRights(&self, pobject: *const SEC_OBJECT, pcaccessentries: *mut u32, prgaccessentries: *mut *mut windows::Win32::Security::Authorization::EXPLICIT_ACCESS_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectOwner(&self, pobject: *const SEC_OBJECT) -> windows_core::Result<*mut windows::Win32::Security::Authorization::TRUSTEE_W> {
        self.not_implemented()
    }
    fn IsObjectAccessAllowed(&self, pobject: *const SEC_OBJECT, paccessentry: *const windows::Win32::Security::Authorization::EXPLICIT_ACCESS_W) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetObjectAccessRights(&self, pobject: *const SEC_OBJECT, caccessentries: u32, prgaccessentries: *mut windows::Win32::Security::Authorization::EXPLICIT_ACCESS_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectOwner(&self, pobject: *const SEC_OBJECT, powner: *const windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpLockStatus_Impl for SearchContractMock_Impl {
    fn IsOplockValid(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsOplockBroken(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetOplockEventHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl IOpenRowset_Impl for SearchContractMock_Impl {
    fn OpenRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pindexid: *const windows::Win32::Storage::IndexServer::DBID, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IParentRowset_Impl for SearchContractMock_Impl {
    fn GetChildRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, iordinal: usize, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IProtocolHandlerSite_Impl for SearchContractMock_Impl {
    fn GetFilter(&self, pclsidobj: *const windows_core::GUID, pcwszcontenttype: &windows_core::PCWSTR, pcwszextension: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Storage::IndexServer::IFilter> {
        self.not_implemented()
    }
}

impl IProvideMoniker_Impl for SearchContractMock_Impl {
    fn GetMoniker(&self) -> windows_core::Result<windows::Win32::System::Com::IMoniker> {
        self.not_implemented()
    }
}

impl IQueryParser_Impl for SearchContractMock_Impl {
    fn Parse(&self, pszinputstring: &windows_core::PCWSTR, pcustomproperties: windows_core::Ref<'_, windows::Win32::System::Com::IEnumUnknown>) -> windows_core::Result<IQuerySolution> {
        self.not_implemented()
    }
    fn SetOption(&self, option: STRUCTURED_QUERY_SINGLE_OPTION, poptionvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOption(&self, option: STRUCTURED_QUERY_SINGLE_OPTION) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetMultiOption(&self, option: STRUCTURED_QUERY_MULTIOPTION, pszoptionkey: &windows_core::PCWSTR, poptionvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSchemaProvider(&self) -> windows_core::Result<ISchemaProvider> {
        self.not_implemented()
    }
    fn RestateToString(&self, pcondition: windows_core::Ref<'_, ICondition>, fuseenglish: windows_core::BOOL) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn ParsePropertyValue(&self, pszpropertyname: &windows_core::PCWSTR, pszinputstring: &windows_core::PCWSTR) -> windows_core::Result<IQuerySolution> {
        self.not_implemented()
    }
    fn RestatePropertyValueToString(&self, pcondition: windows_core::Ref<'_, ICondition>, fuseenglish: windows_core::BOOL, ppszpropertyname: *mut windows_core::PWSTR, ppszquerystring: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryParserManager_Impl for SearchContractMock_Impl {
    fn CreateLoadedParser(&self, pszcatalog: &windows_core::PCWSTR, langidforkeywords: u16, riid: *const windows_core::GUID, ppqueryparser: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeOptions(&self, funderstandnqs: windows_core::BOOL, fautowildcard: windows_core::BOOL, pqueryparser: windows_core::Ref<'_, IQueryParser>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOption(&self, option: QUERY_PARSER_MANAGER_OPTION, poptionvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQuerySolution_Impl for SearchContractMock_Impl {
    fn GetQuery(&self, ppquerynode: windows_core::OutRef<'_, ICondition>, ppmaintype: windows_core::OutRef<'_, IEntity>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetErrors(&self, riid: *const windows_core::GUID, ppparseerrors: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLexicalData(&self, ppszinputstring: *mut windows_core::PWSTR, pptokens: windows_core::OutRef<'_, ITokenCollection>, plcid: *mut u32, ppwordbreaker: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IReadData_Impl for SearchContractMock_Impl {
    fn ReadData(&self, hchapter: usize, cbbookmark: usize, pbookmark: *const u8, lrowsoffset: isize, haccessor: HACCESSOR, crows: isize, pcrowsobtained: *mut usize, ppfixeddata: *mut *mut u8, pcbvariabletotal: *mut usize, ppvariabledata: *mut *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseChapter(&self, hchapter: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRegisterProvider_Impl for SearchContractMock_Impl {
    fn GetURLMapping(&self, pwszurl: &windows_core::PCWSTR, dwreserved: usize) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetURLMapping(&self, pwszurl: &windows_core::PCWSTR, dwreserved: usize, rclsidprovider: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterProvider(&self, pwszurl: &windows_core::PCWSTR, dwreserved: usize, rclsidprovider: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRelationship_Impl for SearchContractMock_Impl {
    fn Name(&self, ppszname: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsReal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Destination(&self) -> windows_core::Result<IEntity> {
        self.not_implemented()
    }
    fn MetaData(&self, riid: *const windows_core::GUID, pmetadata: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultPhrase(&self, ppszphrase: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRichChunk_Impl for SearchContractMock_Impl {
    fn GetData(&self, pfirstpos: *mut u32, plength: *mut u32, ppsz: *mut windows_core::PWSTR, pvalue: *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRow_Impl for SearchContractMock_Impl {
    fn GetColumns(&self, ccolumns: usize, rgcolumns: *mut DBCOLUMNACCESS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceRowset(&self, riid: *const windows_core::GUID, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>, phrow: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, pcolumnid: *const windows::Win32::Storage::IndexServer::DBID, rguidcolumntype: *const windows_core::GUID, dwbindflags: u32, riid: *const windows_core::GUID, ppunk: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowChange_Impl for SearchContractMock_Impl {
    fn SetColumns(&self, ccolumns: usize, rgcolumns: *const DBCOLUMNACCESS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowPosition_Impl for SearchContractMock_Impl {
    fn ClearRowPosition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRowPosition(&self, phchapter: *mut usize, phrow: *mut usize, pdwpositionflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRowset(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Initialize(&self, prowset: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRowPosition(&self, hchapter: usize, hrow: usize, dwpositionflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowPositionChange_Impl for SearchContractMock_Impl {
    fn OnRowPositionChange(&self, ereason: u32, ephase: u32, fcantdeny: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowSchemaChange_Impl for SearchContractMock_Impl {
    fn DeleteColumns(&self, ccolumns: usize, rgcolumnids: *const windows::Win32::Storage::IndexServer::DBID, rgdwstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddColumns(&self, ccolumns: usize, rgnewcolumninfo: *const DBCOLUMNINFO, rgcolumns: *mut DBCOLUMNACCESS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowset_Impl for SearchContractMock_Impl {
    fn AddRefRows(&self, crows: usize, rghrows: *const usize, rgrefcounts: *mut u32, rgrowstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetData(&self, hrow: usize, haccessor: HACCESSOR, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextRows(&self, hreserved: usize, lrowsoffset: isize, crows: isize, pcrowsobtained: *mut usize, prghrows: *mut *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseRows(&self, crows: usize, rghrows: *const usize, rgrowoptions: *const u32, rgrefcounts: *mut u32, rgrowstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestartPosition(&self, hreserved: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetAsynch_Impl for SearchContractMock_Impl {
    fn RatioFinished(&self, puldenominator: *mut usize, pulnumerator: *mut usize, pcrows: *mut usize, pfnewrows: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetBookmark_Impl for SearchContractMock_Impl {
    fn PositionOnBookmark(&self, hchapter: usize, cbbookmark: usize, pbookmark: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetChange_Impl for SearchContractMock_Impl {
    fn DeleteRows(&self, hreserved: usize, crows: usize, rghrows: *const usize, rgrowstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetData(&self, hrow: usize, haccessor: HACCESSOR, pdata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertRow(&self, hreserved: usize, haccessor: HACCESSOR, pdata: *const core::ffi::c_void) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl IRowsetChangeExtInfo_Impl for SearchContractMock_Impl {
    fn GetOriginalRow(&self, hreserved: usize, hrow: usize, phroworiginal: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPendingColumns(&self, hreserved: usize, hrow: usize, ccolumnordinals: u32, rgiordinals: *const u32, rgcolumnstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetChapterMember_Impl for SearchContractMock_Impl {
    fn IsRowInChapter(&self, hchapter: usize, hrow: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetCopyRows_Impl for SearchContractMock_Impl {
    fn CloseSource(&self, hsourceid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyByHROWS(&self, hsourceid: u16, hreserved: usize, crows: isize, rghrows: *const usize, bflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyRows(&self, hsourceid: u16, hreserved: usize, crows: isize, bflags: u32) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn DefineSource(&self, prowsetsource: windows_core::Ref<'_, IRowset>, ccolids: usize, rgsourcecolumns: *const isize, rgtargetcolumns: *const isize) -> windows_core::Result<u16> {
        self.not_implemented()
    }
}

impl IRowsetCurrentIndex_Impl for SearchContractMock_Impl {
    fn GetIndex(&self) -> windows_core::Result<*mut windows::Win32::Storage::IndexServer::DBID> {
        self.not_implemented()
    }
    fn SetIndex(&self, pindexid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetIndex_Impl for SearchContractMock_Impl {
    fn GetIndexInfo(&self, pckeycolumns: *mut usize, prgindexcolumndesc: *mut *mut DBINDEXCOLUMNDESC, pcindexpropertysets: *mut u32, prgindexpropertysets: *mut *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(&self, haccessor: HACCESSOR, ckeyvalues: usize, pdata: *const core::ffi::c_void, dwseekoptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRange(&self, haccessor: HACCESSOR, cstartkeycolumns: usize, pstartdata: *const core::ffi::c_void, cendkeycolumns: usize, penddata: *const core::ffi::c_void, dwrangeoptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetEvents_Impl for SearchContractMock_Impl {
    fn OnNewItem(&self, itemid: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, newitemstate: ROWSETEVENT_ITEMSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChangedItem(&self, itemid: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, rowsetitemstate: ROWSETEVENT_ITEMSTATE, changeditemstate: ROWSETEVENT_ITEMSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDeletedItem(&self, itemid: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT, deleteditemstate: ROWSETEVENT_ITEMSTATE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRowsetEvent(&self, eventtype: ROWSETEVENT_TYPE, eventdata: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetExactScroll_Impl for SearchContractMock_Impl {
    fn GetExactPosition(&self, hchapter: usize, cbbookmark: usize, pbookmark: *const u8, pulposition: *mut usize, pcrows: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetScroll_Impl for SearchContractMock_Impl {
    fn GetApproximatePosition(&self, hreserved: usize, cbbookmark: usize, pbookmark: *const u8, pulposition: *mut usize, pcrows: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRowsAtRatio(&self, hreserved1: usize, hreserved2: usize, ulnumerator: usize, uldenominator: usize, crows: isize, pcrowsobtained: *mut usize, prghrows: *mut *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetLocate_Impl for SearchContractMock_Impl {
    fn Compare(&self, hreserved: usize, cbbookmark1: usize, pbookmark1: *const u8, cbbookmark2: usize, pbookmark2: *const u8) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetRowsAt(&self, hreserved1: usize, hreserved2: usize, cbbookmark: usize, pbookmark: *const u8, lrowsoffset: isize, crows: isize, pcrowsobtained: *mut usize, prghrows: *mut *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRowsByBookmark(&self, hreserved: usize, crows: usize, rgcbbookmarks: *const usize, rgpbookmarks: *const *const u8, rghrows: *mut usize, rgrowstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hash(&self, hreserved: usize, cbookmarks: usize, rgcbbookmarks: *const usize, rgpbookmarks: *const *const u8, rghashedvalues: *mut usize, rgbookmarkstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetFastLoad_Impl for SearchContractMock_Impl {
    fn InsertRow(&self, haccessor: HACCESSOR, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self, fdone: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetFind_Impl for SearchContractMock_Impl {
    fn FindNextRow(&self, hchapter: usize, haccessor: HACCESSOR, pfindvalue: *const core::ffi::c_void, compareop: u32, cbbookmark: usize, pbookmark: *const u8, lrowsoffset: isize, crows: isize, pcrowsobtained: *mut usize, prghrows: *mut *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetIdentity_Impl for SearchContractMock_Impl {
    fn IsSameRow(&self, hthisrow: usize, hthatrow: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetInfo_Impl for SearchContractMock_Impl {
    fn GetProperties(&self, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertysets: *mut u32, prgpropertysets: *mut *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReferencedRowset(&self, iordinal: usize, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetSpecification(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IRowsetKeys_Impl for SearchContractMock_Impl {
    fn ListKeys(&self, pccolumns: *mut usize, prgcolumns: *mut *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetNewRowAfter_Impl for SearchContractMock_Impl {
    fn SetNewDataAfter(&self, hchapter: usize, cbbmprevious: u32, pbmprevious: *const u8, haccessor: HACCESSOR, pdata: *const u8) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl IRowsetNextRowset_Impl for SearchContractMock_Impl {
    fn GetNextRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IRowsetNotify_Impl for SearchContractMock_Impl {
    fn OnFieldChange(&self, prowset: windows_core::Ref<'_, IRowset>, hrow: usize, ccolumns: usize, rgcolumns: *const usize, ereason: u32, ephase: u32, fcantdeny: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRowChange(&self, prowset: windows_core::Ref<'_, IRowset>, crows: usize, rghrows: *const usize, ereason: u32, ephase: u32, fcantdeny: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRowsetChange(&self, prowset: windows_core::Ref<'_, IRowset>, ereason: u32, ephase: u32, fcantdeny: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetPrioritization_Impl for SearchContractMock_Impl {
    fn SetScopePriority(&self, priority: PRIORITY_LEVEL, scopestatisticseventfrequency: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopePriority(&self, priority: *mut PRIORITY_LEVEL, scopestatisticseventfrequency: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeStatistics(&self, indexeddocumentcount: *mut u32, oustandingaddcount: *mut u32, oustandingmodifycount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetQueryStatus_Impl for SearchContractMock_Impl {
    fn GetStatus(&self, pdwstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatusEx(&self, pdwstatus: *mut u32, pcfiltereddocuments: *mut u32, pcdocumentstofilter: *mut u32, pdwratiofinisheddenominator: *mut usize, pdwratiofinishednumerator: *mut usize, cbbmk: usize, pbmk: *const u8, pirowbmk: *mut usize, pcrowstotal: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetRefresh_Impl for SearchContractMock_Impl {
    fn RefreshVisibleData(&self, hchapter: usize, crows: usize, rghrows: *const usize, foverwrite: windows_core::BOOL, pcrowsrefreshed: *mut usize, prghrowsrefreshed: *mut *mut usize, prgrowstatus: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastVisibleData(&self, hrow: usize, haccessor: HACCESSOR, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetResynch_Impl for SearchContractMock_Impl {
    fn GetVisibleData(&self, hrow: usize, haccessor: HACCESSOR, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResynchRows(&self, crows: usize, rghrows: *const usize, pcrowsresynched: *mut usize, prghrowsresynched: *mut *mut usize, prgrowstatus: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetUpdate_Impl for SearchContractMock_Impl {
    fn GetOriginalData(&self, hrow: usize, haccessor: HACCESSOR, pdata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPendingRows(&self, hreserved: usize, dwrowstatus: u32, pcpendingrows: *mut usize, prgpendingrows: *mut *mut usize, prgpendingstatus: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRowStatus(&self, hreserved: usize, crows: usize, rghrows: *const usize, rgpendingstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Undo(&self, hreserved: usize, crows: usize, rghrows: *const usize, pcrowsundone: *mut usize, prgrowsundone: *mut *mut usize, prgrowstatus: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, hreserved: usize, crows: usize, rghrows: *const usize, pcrows: *mut usize, prgrows: *mut *mut usize, prgrowstatus: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetView_Impl for SearchContractMock_Impl {
    fn CreateView(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetView(&self, hchapter: usize, riid: *const windows_core::GUID, phchaptersource: *mut usize, ppview: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetWatchAll_Impl for SearchContractMock_Impl {
    fn Acknowledge(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopWatching(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetWatchNotify_Impl for SearchContractMock_Impl {
    fn OnChange(&self, prowset: windows_core::Ref<'_, IRowset>, echangereason: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetWatchRegion_Impl for SearchContractMock_Impl {
    fn CreateWatchRegion(&self, dwwatchmode: u32) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn ChangeWatchMode(&self, hregion: usize, dwwatchmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteWatchRegion(&self, hregion: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWatchRegionInfo(&self, hregion: usize, pdwwatchmode: *mut u32, phchapter: *mut usize, pcbbookmark: *mut usize, ppbookmark: *mut *mut u8, pcrows: *mut isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self, pcchangesobtained: *mut usize, prgchanges: *mut *mut DBROWWATCHCHANGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShrinkWatchRegion(&self, hregion: usize, hchapter: usize, cbbookmark: usize, pbookmark: *const u8, crows: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRowsetWithParameters_Impl for SearchContractMock_Impl {
    fn GetParameterInfo(&self, pcparams: *mut usize, prgparaminfo: *mut *mut DBPARAMINFO, ppnamesbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Requery(&self, pparams: *const DBPARAMS, pulerrorparam: *mut u32, phreserved: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISQLErrorInfo_Impl for SearchContractMock_Impl {
    fn GetSQLInfo(&self, pbstrsqlstate: *mut windows_core::BSTR, plnativeerror: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISQLGetDiagField_Impl for SearchContractMock_Impl {
    fn GetDiagField(&self, pdiaginfo: *mut KAGGETDIAG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISQLRequestDiagFields_Impl for SearchContractMock_Impl {
    fn RequestDiagFields(&self, cdiagfields: u32, rgdiagfields: *const KAGREQDIAG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISQLServerErrorInfo_Impl for SearchContractMock_Impl {
    fn GetErrorInfo(&self, pperrorinfo: *mut *mut SSERRORINFO, ppstringsbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISchemaLocalizerSupport_Impl for SearchContractMock_Impl {
    fn Localize(&self, pszglobalstring: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISchemaLock_Impl for SearchContractMock_Impl {
    fn GetSchemaLock(&self, ptableid: *mut windows::Win32::Storage::IndexServer::DBID, lmmode: u32, phlockhandle: *mut windows::Win32::Foundation::HANDLE, ptableversion: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseSchemaLock(&self, hlockhandle: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISchemaProvider_Impl for SearchContractMock_Impl {
    fn Entities(&self, riid: *const windows_core::GUID, pentities: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootEntity(&self) -> windows_core::Result<IEntity> {
        self.not_implemented()
    }
    fn GetEntity(&self, pszentityname: &windows_core::PCWSTR) -> windows_core::Result<IEntity> {
        self.not_implemented()
    }
    fn MetaData(&self, riid: *const windows_core::GUID, pmetadata: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Localize(&self, lcid: u32, pschemalocalizersupport: windows_core::Ref<'_, ISchemaLocalizerSupport>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveBinary(&self, pszschemabinarypath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LookupAuthoredNamedEntity(&self, pentity: windows_core::Ref<'_, IEntity>, pszinputstring: &windows_core::PCWSTR, ptokencollection: windows_core::Ref<'_, ITokenCollection>, ctokensbegin: u32, pctokenslength: *mut u32, ppszvalue: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScopedOperations_Impl for SearchContractMock_Impl {
    fn Copy(&self, crows: usize, rgpwszsourceurls: *const windows_core::PCWSTR, rgpwszdesturls: *const windows_core::PCWSTR, dwcopyflags: u32, pauthenticate: windows_core::Ref<'_, windows::Win32::System::Com::IAuthenticate>, rgdwstatus: *mut u32, rgpwsznewurls: *mut windows_core::PWSTR, ppstringsbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Move(&self, crows: usize, rgpwszsourceurls: *const windows_core::PCWSTR, rgpwszdesturls: *const windows_core::PCWSTR, dwmoveflags: u32, pauthenticate: windows_core::Ref<'_, windows::Win32::System::Com::IAuthenticate>, rgdwstatus: *mut u32, rgpwsznewurls: *mut windows_core::PWSTR, ppstringsbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self, crows: usize, rgpwszurls: *const windows_core::PCWSTR, dwdeleteflags: u32, rgdwstatus: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pindexid: *const windows::Win32::Storage::IndexServer::DBID, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchCatalogManager_Impl for SearchContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetParameter(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<*mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetParameter(&self, pszname: &windows_core::PCWSTR, pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCatalogStatus(&self, pstatus: *mut CatalogStatus, ppausedreason: *mut CatalogPausedReason) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reindex(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReindexMatchingURLs(&self, pszpattern: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReindexSearchRoot(&self, pszrooturl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConnectTimeout(&self, dwconnecttimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDataTimeout(&self, dwdatatimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn NumberOfItems(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn NumberOfItemsToIndex(&self, plincrementalcount: *mut i32, plnotificationqueue: *mut i32, plhighpriorityqueue: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn URLBeingIndexed(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetURLIndexingState(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPersistentItemsChangedSink(&self) -> windows_core::Result<ISearchPersistentItemsChangedSink> {
        self.not_implemented()
    }
    fn RegisterViewForNotification(&self, pszview: &windows_core::PCWSTR, pviewchangedsink: windows_core::Ref<'_, ISearchViewChangedSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetItemsChangedSink(&self, pisearchnotifyinlinesite: windows_core::Ref<'_, ISearchNotifyInlineSite>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void, pguidcatalogresetsignature: *mut windows_core::GUID, pguidcheckpointsignature: *mut windows_core::GUID, pdwlastcheckpointnumber: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterViewForNotification(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetExtensionClusion(&self, pszextension: &windows_core::PCWSTR, fexclude: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateExcludedExtensions(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString> {
        self.not_implemented()
    }
    fn GetQueryHelper(&self) -> windows_core::Result<ISearchQueryHelper> {
        self.not_implemented()
    }
    fn SetDiacriticSensitivity(&self, fdiacriticsensitive: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiacriticSensitivity(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCrawlScopeManager(&self) -> windows_core::Result<ISearchCrawlScopeManager> {
        self.not_implemented()
    }
}

impl ISearchCatalogManager2_Impl for SearchContractMock_Impl {
    fn PrioritizeMatchingURLs(&self, pszpattern: &windows_core::PCWSTR, dwprioritizeflags: PRIORITIZE_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchCrawlScopeManager_Impl for SearchContractMock_Impl {
    fn AddDefaultScopeRule(&self, pszurl: &windows_core::PCWSTR, finclude: windows_core::BOOL, ffollowflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRoot(&self, psearchroot: windows_core::Ref<'_, ISearchRoot>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveRoot(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateRoots(&self) -> windows_core::Result<IEnumSearchRoots> {
        self.not_implemented()
    }
    fn AddHierarchicalScope(&self, pszurl: &windows_core::PCWSTR, finclude: windows_core::BOOL, fdefault: windows_core::BOOL, foverridechildren: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddUserScopeRule(&self, pszurl: &windows_core::PCWSTR, finclude: windows_core::BOOL, foverridechildren: windows_core::BOOL, ffollowflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveScopeRule(&self, pszrule: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateScopeRules(&self) -> windows_core::Result<IEnumSearchScopeRules> {
        self.not_implemented()
    }
    fn HasParentScopeRule(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn HasChildScopeRule(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IncludedInCrawlScope(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IncludedInCrawlScopeEx(&self, pszurl: &windows_core::PCWSTR, pfisincluded: *mut windows_core::BOOL, preason: *mut CLUSION_REASON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevertToDefaultScopes(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParentScopeVersionId(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RemoveDefaultScopeRule(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchCrawlScopeManager2_Impl for SearchContractMock_Impl {
    fn GetVersion(&self, plversion: *mut *mut i32, phfilemapping: *mut windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchItemsChangedSink_Impl for SearchContractMock_Impl {
    fn StartedMonitoringScope(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StoppedMonitoringScope(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnItemsChanged(&self, dwnumberofchanges: u32, rgdatachangeentries: *const SEARCH_ITEM_CHANGE, rgdwdocids: *mut u32, rghrcompletioncodes: *mut windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchLanguageSupport_Impl for SearchContractMock_Impl {
    fn SetDiacriticSensitivity(&self, fdiacriticsensitive: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDiacriticSensitivity(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn LoadWordBreaker(&self, lcid: u32, riid: *const windows_core::GUID, ppwordbreaker: *mut *mut core::ffi::c_void, plcidused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadStemmer(&self, lcid: u32, riid: *const windows_core::GUID, ppstemmer: *mut *mut core::ffi::c_void, plcidused: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPrefixNormalized(&self, pwcsquerytoken: &windows_core::PCWSTR, cwcquerytoken: u32, pwcsdocumenttoken: &windows_core::PCWSTR, cwcdocumenttoken: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISearchManager_Impl for SearchContractMock_Impl {
    fn GetIndexerVersionStr(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetIndexerVersion(&self, pdwmajor: *mut u32, pdwminor: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameter(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<*mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetParameter(&self, pszname: &windows_core::PCWSTR, pvalue: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProxyName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn BypassList(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetProxy(&self, suseproxy: PROXY_ACCESS, flocalbypassproxy: windows_core::BOOL, dwportnumber: u32, pszproxyname: &windows_core::PCWSTR, pszbypasslist: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCatalog(&self, pszcatalog: &windows_core::PCWSTR) -> windows_core::Result<ISearchCatalogManager> {
        self.not_implemented()
    }
    fn UserAgent(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetUserAgent(&self, pszuseragent: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseProxy(&self) -> windows_core::Result<PROXY_ACCESS> {
        self.not_implemented()
    }
    fn LocalBypass(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn PortNumber(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISearchManager2_Impl for SearchContractMock_Impl {
    fn CreateCatalog(&self, pszcatalog: &windows_core::PCWSTR) -> windows_core::Result<ISearchCatalogManager> {
        self.not_implemented()
    }
    fn DeleteCatalog(&self, pszcatalog: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchNotifyInlineSite_Impl for SearchContractMock_Impl {
    fn OnItemIndexedStatusChange(&self, sipstatus: SEARCH_INDEXING_PHASE, dwnumentries: u32, rgitemstatusentries: *const SEARCH_ITEM_INDEXING_STATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnCatalogStatusChange(&self, guidcatalogresetsignature: *const windows_core::GUID, guidcheckpointsignature: *const windows_core::GUID, dwlastcheckpointnumber: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchPersistentItemsChangedSink_Impl for SearchContractMock_Impl {
    fn StartedMonitoringScope(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StoppedMonitoringScope(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnItemsChanged(&self, dwnumberofchanges: u32, datachangeentries: *const SEARCH_ITEM_PERSISTENT_CHANGE, hrcompletioncodes: *mut windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchProtocol_Impl for SearchContractMock_Impl {
    fn Init(&self, ptimeoutinfo: *const TIMEOUT_INFO, pprotocolhandlersite: windows_core::Ref<'_, IProtocolHandlerSite>, pproxyinfo: *const PROXY_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateAccessor(&self, pcwszurl: &windows_core::PCWSTR, pauthenticationinfo: *const AUTHENTICATION_INFO, pincrementalaccessinfo: *const INCREMENTAL_ACCESS_INFO, piteminfo: *const ITEM_INFO) -> windows_core::Result<IUrlAccessor> {
        self.not_implemented()
    }
    fn CloseAccessor(&self, paccessor: windows_core::Ref<'_, IUrlAccessor>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchProtocol2_Impl for SearchContractMock_Impl {
    fn CreateAccessorEx(&self, pcwszurl: &windows_core::PCWSTR, pauthenticationinfo: *const AUTHENTICATION_INFO, pincrementalaccessinfo: *const INCREMENTAL_ACCESS_INFO, piteminfo: *const ITEM_INFO, puserdata: *const windows::Win32::System::Com::BLOB) -> windows_core::Result<IUrlAccessor> {
        self.not_implemented()
    }
}

impl ISearchProtocolThreadContext_Impl for SearchContractMock_Impl {
    fn ThreadInit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThreadShutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThreadIdle(&self, dwtimeelaspedsincelastcallinms: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISearchQueryHelper_Impl for SearchContractMock_Impl {
    fn ConnectionString(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetQueryContentLocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryContentLocale(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetQueryKeywordLocale(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryKeywordLocale(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetQueryTermExpansion(&self, expandterms: SEARCH_TERM_EXPANSION) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryTermExpansion(&self) -> windows_core::Result<SEARCH_TERM_EXPANSION> {
        self.not_implemented()
    }
    fn SetQuerySyntax(&self, querysyntax: SEARCH_QUERY_SYNTAX) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySyntax(&self) -> windows_core::Result<SEARCH_QUERY_SYNTAX> {
        self.not_implemented()
    }
    fn SetQueryContentProperties(&self, pszcontentproperties: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryContentProperties(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetQuerySelectColumns(&self, pszselectcolumns: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySelectColumns(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetQueryWhereRestrictions(&self, pszrestrictions: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryWhereRestrictions(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetQuerySorting(&self, pszsorting: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySorting(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GenerateSQLFromUserQuery(&self, pszquery: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn WriteProperties(&self, itemid: i32, dwnumberofcolumns: u32, pcolumns: *const windows::Win32::Foundation::PROPERTYKEY, pvalues: *const SEARCH_COLUMN_PROPERTIES, pftgathermodifiedtime: *const windows::Win32::Foundation::FILETIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetQueryMaxResults(&self, cmaxresults: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryMaxResults(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISearchQueryHits_Impl for SearchContractMock_Impl {
    fn Init(&self, pflt: windows_core::Ref<'_, windows::Win32::Storage::IndexServer::IFilter>, ulflags: u32) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NextHitMoniker(&self, pcmnk: *mut u32, papmnk: *mut *mut Option<windows::Win32::System::Com::IMoniker>) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NextHitOffset(&self, pcregion: *mut u32, paregion: *mut *mut windows::Win32::Storage::IndexServer::FILTERREGION) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISearchRoot_Impl for SearchContractMock_Impl {
    fn SetSchedule(&self, psztaskarg: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Schedule(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetRootURL(&self, pszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootURL(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetIsHierarchical(&self, fishierarchical: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsHierarchical(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetProvidesNotifications(&self, fprovidesnotifications: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProvidesNotifications(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetUseNotificationsOnly(&self, fusenotificationsonly: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseNotificationsOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnumerationDepth(&self, dwdepth: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerationDepth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetHostDepth(&self, dwdepth: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HostDepth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFollowDirectories(&self, ffollowdirectories: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FollowDirectories(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAuthenticationType(&self, authtype: AUTH_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationType(&self) -> windows_core::Result<AUTH_TYPE> {
        self.not_implemented()
    }
    fn SetUser(&self, pszuser: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn User(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetPassword(&self, pszpassword: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Password(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISearchScopeRule_Impl for SearchContractMock_Impl {
    fn PatternOrURL(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsIncluded(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsDefault(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn FollowFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl ISearchViewChangedSink_Impl for SearchContractMock_Impl {
    fn OnChange(&self, pdwdocid: *const i32, pchange: *const SEARCH_ITEM_CHANGE, pfinview: *const windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISecurityInfo_Impl for SearchContractMock_Impl {
    fn GetCurrentTrustee(&self) -> windows_core::Result<*mut windows::Win32::Security::Authorization::TRUSTEE_W> {
        self.not_implemented()
    }
    fn GetObjectTypes(&self, cobjecttypes: *mut u32, rgobjecttypes: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPermissions(&self, objecttype: &windows_core::GUID) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IService_Impl for SearchContractMock_Impl {
    fn InvokeService(&self, punkinner: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISessionProperties_Impl for SearchContractMock_Impl {
    fn GetProperties(&self, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertysets: *mut u32, prgpropertysets: *mut *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperties(&self, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISimpleCommandCreator_Impl for SearchContractMock_Impl {
    fn CreateICommand(&self, ppiunknown: windows_core::OutRef<'_, windows_core::IUnknown>, pouterunk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VerifyCatalog(&self, pwszmachine: &windows_core::PCWSTR, pwszcatalogname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultCatalog(&self, pwszcatalogname: &windows_core::PCWSTR, cwcin: u32, pcwcout: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISourcesRowset_Impl for SearchContractMock_Impl {
    fn GetSourcesRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, cpropertysets: u32, rgproperties: *mut DBPROPSET, ppsourcesrowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStemmer_Impl for SearchContractMock_Impl {
    fn Init(&self, ulmaxtokensize: u32, pflicense: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateWordForms(&self, pwcinbuf: &windows_core::PCWSTR, cwc: u32, pstemsink: windows_core::Ref<'_, IWordFormSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseToUse(&self, ppwcslicense: *const *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISubscriptionItem_Impl for SearchContractMock_Impl {
    fn GetCookie(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetSubscriptionItemInfo(&self, psubscriptioniteminfo: *mut SUBSCRIPTIONITEMINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSubscriptionItemInfo(&self, psubscriptioniteminfo: *const SUBSCRIPTIONITEMINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadProperties(&self, ncount: u32, rgwszname: *const windows_core::PCWSTR, rgvalue: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteProperties(&self, ncount: u32, rgwszname: *const windows_core::PCWSTR, rgvalue: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumProperties(&self) -> windows_core::Result<IEnumItemProperties> {
        self.not_implemented()
    }
    fn NotifyChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISubscriptionMgr_Impl for SearchContractMock_Impl {
    fn DeleteSubscription(&self, pwszurl: &windows_core::PCWSTR, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateSubscription(&self, pwszurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSubscribed(&self, pwszurl: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetSubscriptionInfo(&self, pwszurl: &windows_core::PCWSTR, pinfo: *mut SUBSCRIPTIONINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultInfo(&self, subtype: SUBSCRIPTIONTYPE, pinfo: *mut SUBSCRIPTIONINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowSubscriptionProperties(&self, pwszurl: &windows_core::PCWSTR, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSubscription(&self, hwnd: windows::Win32::Foundation::HWND, pwszurl: &windows_core::PCWSTR, pwszfriendlyname: &windows_core::PCWSTR, dwflags: u32, substype: SUBSCRIPTIONTYPE, pinfo: *mut SUBSCRIPTIONINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISubscriptionMgr2_Impl for SearchContractMock_Impl {
    fn GetItemFromURL(&self, pwszurl: &windows_core::PCWSTR) -> windows_core::Result<ISubscriptionItem> {
        self.not_implemented()
    }
    fn GetItemFromCookie(&self, psubscriptioncookie: *const windows_core::GUID) -> windows_core::Result<ISubscriptionItem> {
        self.not_implemented()
    }
    fn GetSubscriptionRunState(&self, dwnumcookies: u32, pcookies: *const windows_core::GUID, pdwrunstate: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumSubscriptions(&self, dwflags: u32) -> windows_core::Result<IEnumSubscription> {
        self.not_implemented()
    }
    fn UpdateItems(&self, dwflags: u32, dwnumcookies: u32, pcookies: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortItems(&self, dwnumcookies: u32, pcookies: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITableCreation_Impl for SearchContractMock_Impl {
    fn GetTableDefinition(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pccolumndescs: *mut usize, prgcolumndescs: *mut *mut DBCOLUMNDESC, pcpropertysets: *mut u32, prgpropertysets: *mut *mut DBPROPSET, pcconstraintdescs: *mut u32, prgconstraintdescs: *mut *mut DBCONSTRAINTDESC, ppwszstringbuffer: *mut *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITableDefinition_Impl for SearchContractMock_Impl {
    fn CreateTable(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, ptableid: *const windows::Win32::Storage::IndexServer::DBID, ccolumndescs: usize, rgcolumndescs: *const DBCOLUMNDESC, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pptableid: *mut *mut windows::Win32::Storage::IndexServer::DBID, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DropTable(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddColumn(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pcolumndesc: *const DBCOLUMNDESC, ppcolumnid: *mut *mut windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DropColumn(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pcolumnid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITableDefinitionWithConstraints_Impl for SearchContractMock_Impl {
    fn AddConstraint(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pconstraintdesc: *const DBCONSTRAINTDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTableWithConstraints(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, ptableid: *const windows::Win32::Storage::IndexServer::DBID, ccolumndescs: usize, rgcolumndescs: *mut DBCOLUMNDESC, cconstraintdescs: u32, rgconstraintdescs: *const DBCONSTRAINTDESC, riid: *const windows_core::GUID, cpropertysets: u32, rgpropertysets: *mut DBPROPSET, pptableid: *mut *mut windows::Win32::Storage::IndexServer::DBID, pprowset: windows_core::OutRef<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DropConstraint(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, pconstraintid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITableRename_Impl for SearchContractMock_Impl {
    fn RenameColumn(&self, ptableid: *const windows::Win32::Storage::IndexServer::DBID, poldcolumnid: *const windows::Win32::Storage::IndexServer::DBID, pnewcolumnid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenameTable(&self, poldtableid: *const windows::Win32::Storage::IndexServer::DBID, poldindexid: *const windows::Win32::Storage::IndexServer::DBID, pnewtableid: *const windows::Win32::Storage::IndexServer::DBID, pnewindexid: *const windows::Win32::Storage::IndexServer::DBID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITokenCollection_Impl for SearchContractMock_Impl {
    fn NumberOfTokens(&self, pcount: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetToken(&self, i: u32, pbegin: *mut u32, plength: *mut u32, ppsz: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionJoin_Impl for SearchContractMock_Impl {
    fn GetOptionsObject(&self) -> windows_core::Result<windows::Win32::System::DistributedTransactionCoordinator::ITransactionOptions> {
        self.not_implemented()
    }
    fn JoinTransaction(&self, punktransactioncoord: windows_core::Ref<'_, windows_core::IUnknown>, isolevel: i32, isoflags: u32, potheroptions: windows_core::Ref<'_, windows::Win32::System::DistributedTransactionCoordinator::ITransactionOptions>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionLocal_Impl for SearchContractMock_Impl {
    fn GetOptionsObject(&self) -> windows_core::Result<windows::Win32::System::DistributedTransactionCoordinator::ITransactionOptions> {
        self.not_implemented()
    }
    fn StartTransaction(&self, isolevel: i32, isoflags: u32, potheroptions: windows_core::Ref<'_, windows::Win32::System::DistributedTransactionCoordinator::ITransactionOptions>, pultransactionlevel: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransaction_Impl for SearchContractMock_Impl {
    fn Commit(&self, fretaining: windows_core::BOOL, grftc: u32, grfrm: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self, pboidreason: *const BOID, fretaining: windows_core::BOOL, fasync: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransactionInfo(&self, pinfo: *mut XACTTRANSINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionObject_Impl for SearchContractMock_Impl {
    fn GetTransactionObject(&self, ultransactionlevel: u32) -> windows_core::Result<windows::Win32::System::DistributedTransactionCoordinator::ITransaction> {
        self.not_implemented()
    }
}

impl ITrusteeAdmin_Impl for SearchContractMock_Impl {
    fn CompareTrustees(&self, ptrustee1: *const windows::Win32::Security::Authorization::TRUSTEE_W, ptrustee2: *const windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTrustee(&self, ptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTrustee(&self, ptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTrusteeProperties(&self, ptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, cpropertysets: u32, rgpropertysets: *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTrusteeProperties(&self, ptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, cpropertyidsets: u32, rgpropertyidsets: *const DBPROPIDSET, pcpropertysets: *mut u32, prgpropertysets: *mut *mut DBPROPSET) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITrusteeGroupAdmin_Impl for SearchContractMock_Impl {
    fn AddMember(&self, pmembershiptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, pmembertrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMember(&self, pmembershiptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, pmembertrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMember(&self, pmembershiptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, pmembertrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetMembers(&self, pmembershiptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, pcmembers: *mut u32, prgmembers: *mut *mut windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMemberships(&self, ptrustee: *const windows::Win32::Security::Authorization::TRUSTEE_W, pcmemberships: *mut u32, prgmemberships: *mut *mut windows::Win32::Security::Authorization::TRUSTEE_W) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUMSInitialize_Impl for SearchContractMock_Impl {
    fn Initialize(&self, pums: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUrlAccessor_Impl for SearchContractMock_Impl {
    fn AddRequestParameter(&self, pspec: *const windows::Win32::System::Com::StructuredStorage::PROPSPEC, pvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocFormat(&self, wszdocformat: windows_core::PWSTR, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCLSID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetHost(&self, wszhost: windows_core::PWSTR, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDirectory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSize(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetLastModified(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn GetFileName(&self, wszfilename: windows_core::PWSTR, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurityDescriptor(&self, psd: *mut u8, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRedirectedURL(&self, wszredirectedurl: windows_core::PWSTR, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurityProvider(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn BindToStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn BindToFilter(&self) -> windows_core::Result<windows::Win32::Storage::IndexServer::IFilter> {
        self.not_implemented()
    }
}

impl IUrlAccessor2_Impl for SearchContractMock_Impl {
    fn GetDisplayUrl(&self, wszdocurl: windows_core::PWSTR, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDocument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCodePage(&self, wszcodepage: windows_core::PWSTR, dwsize: u32, pdwlength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUrlAccessor3_Impl for SearchContractMock_Impl {
    fn GetImpersonationSidBlobs(&self, pcwszurl: &windows_core::PCWSTR, pcsidcount: *mut u32, ppsidblobs: *mut *mut windows::Win32::System::Com::BLOB) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUrlAccessor4_Impl for SearchContractMock_Impl {
    fn ShouldIndexItemContent(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ShouldIndexProperty(&self, key: *const windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IViewChapter_Impl for SearchContractMock_Impl {
    fn GetSpecification(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OpenViewChapter(&self, hsource: usize, phviewchapter: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewFilter_Impl for SearchContractMock_Impl {
    fn GetFilter(&self, haccessor: HACCESSOR, pcrows: *mut usize, pcompareops: *mut *mut u32, pcriteriadata: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilterBindings(&self, pcbindings: *mut usize, prgbindings: *mut *mut DBBINDING) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFilter(&self, haccessor: HACCESSOR, crows: usize, compareops: *const u32, pcriteriadata: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewRowset_Impl for SearchContractMock_Impl {
    fn GetSpecification(&self, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OpenViewRowset(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IViewSort_Impl for SearchContractMock_Impl {
    fn GetSortOrder(&self, pcvalues: *mut usize, prgcolumns: *mut *mut usize, prgorders: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSortOrder(&self, cvalues: usize, rgcolumns: *const usize, rgorders: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWordBreaker_Impl for SearchContractMock_Impl {
    fn Init(&self, fquery: windows_core::BOOL, ulmaxtokensize: u32, pflicense: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BreakText(&self, ptextsource: *mut TEXT_SOURCE, pwordsink: windows_core::Ref<'_, IWordSink>, pphrasesink: windows_core::Ref<'_, windows::Win32::Storage::IndexServer::IPhraseSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ComposePhrase(&self, pwcnoun: &windows_core::PCWSTR, cwcnoun: u32, pwcmodifier: &windows_core::PCWSTR, cwcmodifier: u32, ulattachmenttype: u32, pwcphrase: &windows_core::PCWSTR, pcwcphrase: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLicenseToUse(&self, ppwcslicense: *const *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWordFormSink_Impl for SearchContractMock_Impl {
    fn PutAltWord(&self, pwcinbuf: &windows_core::PCWSTR, cwc: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutWord(&self, pwcinbuf: &windows_core::PCWSTR, cwc: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWordSink_Impl for SearchContractMock_Impl {
    fn PutWord(&self, cwc: u32, pwcinbuf: &windows_core::PCWSTR, cwcsrclen: u32, cwcsrcpos: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutAltWord(&self, cwc: u32, pwcinbuf: &windows_core::PCWSTR, cwcsrclen: u32, cwcsrcpos: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartAltPhrase(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndAltPhrase(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutBreak(&self, breaktype: windows::Win32::Storage::IndexServer::WORDREP_BREAK_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl OLEDBSimpleProvider_Impl for SearchContractMock_Impl {
    fn getRowCount(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn getColumnCount(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn getRWStatus(&self, irow: isize, icolumn: isize) -> windows_core::Result<OSPRW> {
        self.not_implemented()
    }
    fn getVariant(&self, irow: isize, icolumn: isize, format: OSPFORMAT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn setVariant(&self, irow: isize, icolumn: isize, format: OSPFORMAT, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getLocale(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn deleteRows(&self, irow: isize, crows: isize) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn insertRows(&self, irow: isize, crows: isize) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn find(&self, irowstart: isize, icolumn: isize, val: &windows::Win32::System::Variant::VARIANT, findflags: OSPFIND, comptype: OSPCOMP) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn addOLEDBSimpleProviderListener(&self, pospilistener: windows_core::Ref<'_, OLEDBSimpleProviderListener>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeOLEDBSimpleProviderListener(&self, pospilistener: windows_core::Ref<'_, OLEDBSimpleProviderListener>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isAsync(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn getEstimatedRows(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn stopTransfer(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl OLEDBSimpleProviderListener_Impl for SearchContractMock_Impl {
    fn aboutToChangeCell(&self, irow: isize, icolumn: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn cellChanged(&self, irow: isize, icolumn: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn aboutToDeleteRows(&self, irow: isize, crows: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn deletedRows(&self, irow: isize, crows: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn aboutToInsertRows(&self, irow: isize, crows: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn insertedRows(&self, irow: isize, crows: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn rowsAvailable(&self, irow: isize, crows: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn transferComplete(&self, xfer: OSPXFER) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn search_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(SearchContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<DataSource>();
            let _ = (interface.vtable().getDataMember)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getDataMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getDataMemberCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addDataSourceListener)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeDataSourceListener)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<DataSourceListener>();
            let _ = (interface.vtable().dataMemberChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataMemberAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataMemberRemoved)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessor>();
            let _ = (interface.vtable().AddRefAccessor)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAccessor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBindings)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseAccessor)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAlterIndex>();
            let _ = (interface.vtable().AlterIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAlterTable>();
            let _ = (interface.vtable().AlterColumn)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AlterTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IBindResource>();
            let _ = (interface.vtable().Bind)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IChapteredRowset>();
            let _ = (interface.vtable().AddRefChapter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseChapter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnMapper>();
            let _ = (interface.vtable().GetPropInfoFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropInfoFromId)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumPropInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsMapUpToDate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IColumnMapperCreator>();
            let _ = (interface.vtable().GetColumnMapper)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnsInfo>();
            let _ = (interface.vtable().GetColumnInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MapColumnIDs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnsInfo2>();
            let _ = (interface.vtable().GetRestrictedColumnInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnsRowset>();
            let _ = (interface.vtable().GetAvailableColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColumnsRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommand>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDBSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommandCost>();
            let _ = (interface.vtable().GetAccumulatedCost)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCostEstimate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCostGoals)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCostLimits)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCostGoals)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCostLimits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommandPersist>();
            let _ = (interface.vtable().DeleteCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadCommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveCommand)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommandPrepare>();
            let _ = (interface.vtable().Prepare)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unprepare)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICommandProperties>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommandStream>();
            let _ = (interface.vtable().GetCommandStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommandStream)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommandText>();
            let _ = (interface.vtable().GetCommandText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCommandText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommandValidate>();
            let _ = (interface.vtable().ValidateCompletely)(interface.as_raw());
            let _ = (interface.vtable().ValidateSyntax)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICommandWithParameters>();
            let _ = (interface.vtable().GetParameterInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MapParameterNames)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameterInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICondition>();
            let _ = (interface.vtable().GetConditionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubConditions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetComparisonInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValueNormalization)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInputTerms)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistStream>();
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSizeMax)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICondition2>();
            let _ = (interface.vtable().GetLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLeafConditionInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConditionFactory>();
            let _ = (interface.vtable().MakeNot)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MakeAndOr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MakeLeaf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConditionFactory2>();
            let _ = (interface.vtable().CreateTrueFalse)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateNegation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCompoundFromObjectArray)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateCompoundFromArray)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateStringLeaf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateIntegerLeaf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateBooleanLeaf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateLeaf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResolveCondition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConditionGenerator>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecognizeNamedEntities)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateForLeaf)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DefaultPhrase)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IConvertType>();
            let _ = (interface.vtable().CanConvert)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateRow>();
            let _ = (interface.vtable().CreateRow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBAsynchNotify>();
            let _ = (interface.vtable().OnLowResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnProgress)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnStop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBAsynchStatus>();
            let _ = (interface.vtable().Abort)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBBinderProperties>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDBProperties>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBCreateCommand>();
            let _ = (interface.vtable().CreateCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBCreateSession>();
            let _ = (interface.vtable().CreateSession)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBDataSourceAdmin>();
            let _ = (interface.vtable().CreateDataSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DestroyDataSource)(interface.as_raw());
            let _ = (interface.vtable().GetCreationProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ModifyDataSource)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBInfo>();
            let _ = (interface.vtable().GetKeywords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLiteralInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBInitialize>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDBPromptInitialize>();
            let _ = (interface.vtable().PromptDataSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PromptFileName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBSchemaCommand>();
            let _ = (interface.vtable().GetCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSchemas)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDBSchemaRowset>();
            let _ = (interface.vtable().GetRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSchemas)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDCInfo>();
            let _ = (interface.vtable().GetInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataConvert>();
            let _ = (interface.vtable().DataConvert)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanConvert)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConversionSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataInitialize>();
            let _ = (interface.vtable().GetDataSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInitializationString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDBInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateDBInstanceEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadStringFromStorage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteStringToStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataSourceLocator>();
            let _ = (interface.vtable().hWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PromptNew)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PromptEdit)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEntity>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Base)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Relationships)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRelationship)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MetaData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NamedEntities)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamedEntity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DefaultPhrase)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumItemProperties>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSearchRoots>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSearchScopeRules>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSubscription>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IErrorLookup>();
            let _ = (interface.vtable().GetErrorDescription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHelpInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseErrors)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IErrorRecords>();
            let _ = (interface.vtable().AddErrorRecord)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBasicErrorInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCustomErrorObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetErrorInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetErrorParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRecordCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetDataSource>();
            let _ = (interface.vtable().GetDataSource)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetRow>();
            let _ = (interface.vtable().GetRowFromHROW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetURLFromHROW)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetSession>();
            let _ = (interface.vtable().GetSession)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetSourceRow>();
            let _ = (interface.vtable().GetSourceRow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIndexDefinition>();
            let _ = (interface.vtable().CreateIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DropIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInterval>();
            let _ = (interface.vtable().GetLimits)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILoadFilter>();
            let _ = (interface.vtable().LoadIFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadIFilterFromStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadIFilterFromStream)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILoadFilterWithPrivateComActivation>();
            let _ = (interface.vtable().LoadIFilterWithPrivateComActivation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDDataset>();
            let _ = (interface.vtable().FreeAxisInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAxisInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAxisRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCellData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecification)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDFind>();
            let _ = (interface.vtable().FindCell)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindTuple)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMDRangeRowset>();
            let _ = (interface.vtable().GetRangeRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMetaData>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultipleResults>();
            let _ = (interface.vtable().GetResult)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<INamedEntity>();
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultPhrase)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INamedEntityCollector>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectAccessControl>();
            let _ = (interface.vtable().GetObjectAccessRights)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectOwner)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsObjectAccessAllowed)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetObjectAccessRights)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetObjectOwner)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpLockStatus>();
            let _ = (interface.vtable().IsOplockValid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsOplockBroken)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOplockEventHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenRowset>();
            let _ = (interface.vtable().OpenRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IParentRowset>();
            let _ = (interface.vtable().GetChildRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProtocolHandlerSite>();
            let _ = (interface.vtable().GetFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideMoniker>();
            let _ = (interface.vtable().GetMoniker)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryParser>();
            let _ = (interface.vtable().Parse)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOption)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOption)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMultiOption)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSchemaProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestateToString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ParsePropertyValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RestatePropertyValueToString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQueryParserManager>();
            let _ = (interface.vtable().CreateLoadedParser)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetOption)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQuerySolution>();
            let _ = (interface.vtable().GetQuery)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetErrors)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLexicalData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IReadData>();
            let _ = (interface.vtable().ReadData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseChapter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRegisterProvider>();
            let _ = (interface.vtable().GetURLMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetURLMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRelationship>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsReal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Destination)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MetaData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DefaultPhrase)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRichChunk>();
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRow>();
            let _ = (interface.vtable().GetColumns)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowChange>();
            let _ = (interface.vtable().SetColumns)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowPosition>();
            let _ = (interface.vtable().ClearRowPosition)(interface.as_raw());
            let _ = (interface.vtable().GetRowPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRowPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowPositionChange>();
            let _ = (interface.vtable().OnRowPositionChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowSchemaChange>();
            let _ = (interface.vtable().DeleteColumns)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddColumns)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowset>();
            let _ = (interface.vtable().AddRefRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RestartPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetAsynch>();
            let _ = (interface.vtable().RatioFinished)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRowsetBookmark>();
            let _ = (interface.vtable().PositionOnBookmark)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetChange>();
            let _ = (interface.vtable().DeleteRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertRow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetChangeExtInfo>();
            let _ = (interface.vtable().GetOriginalRow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPendingColumns)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetChapterMember>();
            let _ = (interface.vtable().IsRowInChapter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetCopyRows>();
            let _ = (interface.vtable().CloseSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyByHROWS)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CopyRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DefineSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetCurrentIndex>();
            let _ = (interface.vtable().GetIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetIndex>();
            let _ = (interface.vtable().GetIndexInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Seek)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetEvents>();
            let _ = (interface.vtable().OnNewItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnChangedItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDeletedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnRowsetEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetExactScroll>();
            let _ = (interface.vtable().GetExactPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetScroll>();
            let _ = (interface.vtable().GetApproximatePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowsAtRatio)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetLocate>();
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowsAt)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowsByBookmark)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Hash)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetFastLoad>();
            let _ = (interface.vtable().InsertRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetFind>();
            let _ = (interface.vtable().FindNextRow)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetIdentity>();
            let _ = (interface.vtable().IsSameRow)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetInfo>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetReferencedRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSpecification)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetKeys>();
            let _ = (interface.vtable().ListKeys)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetNewRowAfter>();
            let _ = (interface.vtable().SetNewDataAfter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetNextRowset>();
            let _ = (interface.vtable().GetNextRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetNotify>();
            let _ = (interface.vtable().OnFieldChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnRowChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnRowsetChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetPrioritization>();
            let _ = (interface.vtable().SetScopePriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopePriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetScopeStatistics)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetQueryStatus>();
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatusEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetRefresh>();
            let _ = (interface.vtable().RefreshVisibleData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastVisibleData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetResynch>();
            let _ = (interface.vtable().GetVisibleData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ResynchRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetUpdate>();
            let _ = (interface.vtable().GetOriginalData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPendingRows)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRowStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Undo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetView>();
            let _ = (interface.vtable().CreateView)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetView)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetWatchAll>();
            let _ = (interface.vtable().Acknowledge)(interface.as_raw());
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().StopWatching)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRowsetWatchNotify>();
            let _ = (interface.vtable().OnChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetWatchRegion>();
            let _ = (interface.vtable().CreateWatchRegion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeWatchMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteWatchRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWatchRegionInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShrinkWatchRegion)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRowsetWithParameters>();
            let _ = (interface.vtable().GetParameterInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Requery)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISQLErrorInfo>();
            let _ = (interface.vtable().GetSQLInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISQLGetDiagField>();
            let _ = (interface.vtable().GetDiagField)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISQLRequestDiagFields>();
            let _ = (interface.vtable().RequestDiagFields)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISQLServerErrorInfo>();
            let _ = (interface.vtable().GetErrorInfo)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaLocalizerSupport>();
            let _ = (interface.vtable().Localize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaLock>();
            let _ = (interface.vtable().GetSchemaLock)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseSchemaLock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaProvider>();
            let _ = (interface.vtable().Entities)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RootEntity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MetaData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Localize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveBinary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupAuthoredNamedEntity)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IScopedOperations>();
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCatalogManager>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCatalogStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Reindex)(interface.as_raw());
            let _ = (interface.vtable().ReindexMatchingURLs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReindexSearchRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConnectTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfItemsToIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().URLBeingIndexed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetURLIndexingState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPersistentItemsChangedSink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterViewForNotification)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemsChangedSink)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UnregisterViewForNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtensionClusion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumerateExcludedExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQueryHelper)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDiacriticSensitivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiacriticSensitivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCrawlScopeManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCatalogManager2>();
            let _ = (interface.vtable().PrioritizeMatchingURLs)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCrawlScopeManager>();
            let _ = (interface.vtable().AddDefaultScopeRule)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddHierarchicalScope)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddUserScopeRule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveScopeRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateScopeRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasParentScopeRule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasChildScopeRule)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IncludedInCrawlScope)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IncludedInCrawlScopeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RevertToDefaultScopes)(interface.as_raw());
            let _ = (interface.vtable().SaveAll)(interface.as_raw());
            let _ = (interface.vtable().GetParentScopeVersionId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveDefaultScopeRule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchCrawlScopeManager2>();
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchItemsChangedSink>();
            let _ = (interface.vtable().StartedMonitoringScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StoppedMonitoringScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnItemsChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchLanguageSupport>();
            let _ = (interface.vtable().SetDiacriticSensitivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDiacriticSensitivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadWordBreaker)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadStemmer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPrefixNormalized)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchManager>();
            let _ = (interface.vtable().GetIndexerVersionStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndexerVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProxyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BypassList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCatalog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UserAgent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserAgent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseProxy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalBypass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PortNumber)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchManager2>();
            let _ = (interface.vtable().CreateCatalog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteCatalog)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchNotifyInlineSite>();
            let _ = (interface.vtable().OnItemIndexedStatusChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnCatalogStatusChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchPersistentItemsChangedSink>();
            let _ = (interface.vtable().StartedMonitoringScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StoppedMonitoringScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnItemsChanged)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchProtocol>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAccessor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseAccessor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShutDown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISearchProtocol2>();
            let _ = (interface.vtable().CreateAccessorEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchProtocolThreadContext>();
            let _ = (interface.vtable().ThreadInit)(interface.as_raw());
            let _ = (interface.vtable().ThreadShutdown)(interface.as_raw());
            let _ = (interface.vtable().ThreadIdle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchQueryHelper>();
            let _ = (interface.vtable().ConnectionString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueryContentLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryContentLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueryKeywordLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryKeywordLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueryTermExpansion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryTermExpansion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuerySyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuerySyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueryContentProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryContentProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuerySelectColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuerySelectColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueryWhereRestrictions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryWhereRestrictions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuerySorting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuerySorting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenerateSQLFromUserQuery)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetQueryMaxResults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryMaxResults)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchQueryHits>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NextHitMoniker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NextHitOffset)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchRoot>();
            let _ = (interface.vtable().SetSchedule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Schedule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRootURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsHierarchical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsHierarchical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProvidesNotifications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProvidesNotifications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseNotificationsOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseNotificationsOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnumerationDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerationDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHostDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HostDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFollowDirectories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FollowDirectories)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthenticationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthenticationType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().User)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Password)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchScopeRule>();
            let _ = (interface.vtable().PatternOrURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsIncluded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FollowFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISearchViewChangedSink>();
            let _ = (interface.vtable().OnChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecurityInfo>();
            let _ = (interface.vtable().GetCurrentTrustee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectTypes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPermissions)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IService>();
            let _ = (interface.vtable().InvokeService)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISessionProperties>();
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperties)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimpleCommandCreator>();
            let _ = (interface.vtable().CreateICommand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VerifyCatalog)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultCatalog)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISourcesRowset>();
            let _ = (interface.vtable().GetSourcesRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStemmer>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GenerateWordForms)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLicenseToUse)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISubscriptionItem>();
            let _ = (interface.vtable().GetCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubscriptionItemInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubscriptionItemInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyChanged)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISubscriptionMgr>();
            let _ = (interface.vtable().DeleteSubscription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateSubscription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateAll)(interface.as_raw());
            let _ = (interface.vtable().IsSubscribed)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubscriptionInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDefaultInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowSubscriptionProperties)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateSubscription)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISubscriptionMgr2>();
            let _ = (interface.vtable().GetItemFromURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetItemFromCookie)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSubscriptionRunState)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumSubscriptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateItems)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AbortItems)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AbortAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITableCreation>();
            let _ = (interface.vtable().GetTableDefinition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITableDefinition>();
            let _ = (interface.vtable().CreateTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DropTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddColumn)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DropColumn)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITableDefinitionWithConstraints>();
            let _ = (interface.vtable().AddConstraint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTableWithConstraints)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DropConstraint)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITableRename>();
            let _ = (interface.vtable().RenameColumn)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RenameTable)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITokenCollection>();
            let _ = (interface.vtable().NumberOfTokens)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetToken)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionJoin>();
            let _ = (interface.vtable().GetOptionsObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JoinTransaction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionLocal>();
            let _ = (interface.vtable().GetOptionsObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTransaction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransaction>();
            let _ = (interface.vtable().Commit)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransactionInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionObject>();
            let _ = (interface.vtable().GetTransactionObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrusteeAdmin>();
            let _ = (interface.vtable().CompareTrustees)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTrustee)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTrustee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrusteeProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTrusteeProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrusteeGroupAdmin>();
            let _ = (interface.vtable().AddMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsMember)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMembers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMemberships)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUMSInitialize>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlAccessor>();
            let _ = (interface.vtable().AddRequestParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDocFormat)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHost)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDirectory)(interface.as_raw());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastModified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSecurityDescriptor)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRedirectedURL)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSecurityProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlAccessor2>();
            let _ = (interface.vtable().GetDisplayUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDocument)(interface.as_raw());
            let _ = (interface.vtable().GetCodePage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlAccessor3>();
            let _ = (interface.vtable().GetImpersonationSidBlobs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlAccessor4>();
            let _ = (interface.vtable().ShouldIndexItemContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShouldIndexProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewChapter>();
            let _ = (interface.vtable().GetSpecification)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenViewChapter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewFilter>();
            let _ = (interface.vtable().GetFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFilterBindings)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewRowset>();
            let _ = (interface.vtable().GetSpecification)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenViewRowset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewSort>();
            let _ = (interface.vtable().GetSortOrder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetSortOrder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWordBreaker>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BreakText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ComposePhrase)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLicenseToUse)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWordFormSink>();
            let _ = (interface.vtable().PutAltWord)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PutWord)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWordSink>();
            let _ = (interface.vtable().PutWord)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PutAltWord)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StartAltPhrase)(interface.as_raw());
            let _ = (interface.vtable().EndAltPhrase)(interface.as_raw());
            let _ = (interface.vtable().PutBreak)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<OLEDBSimpleProvider>();
            let _ = (interface.vtable().getRowCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getRWStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getVariant)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setVariant)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteRows)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().insertRows)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().find)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().addOLEDBSimpleProviderListener)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeOLEDBSimpleProviderListener)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isAsync)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getEstimatedRows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stopTransfer)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<OLEDBSimpleProviderListener>();
            let _ = (interface.vtable().aboutToChangeCell)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().cellChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().aboutToDeleteRows)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deletedRows)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().aboutToInsertRows)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().insertedRows)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().rowsAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().transferComplete)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        591,
        "every cataloged Windows.Win32.System.Search COM method and required base vtable slot was dispatched"
    );
}
