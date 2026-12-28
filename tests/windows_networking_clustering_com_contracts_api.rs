#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Networking::Clustering::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IGetClusterDataInfo,
    IGetClusterGroupInfo,
    IGetClusterNetInterfaceInfo,
    IGetClusterNetworkInfo,
    IGetClusterNodeInfo,
    IGetClusterObjectInfo,
    IGetClusterResourceInfo,
    IGetClusterUIInfo,
    ISClusApplication,
    IDispatch,
    ISClusCryptoKeys,
    ISClusDisk,
    ISClusDisks,
    ISClusNetInterface,
    ISClusNetInterfaces,
    ISClusNetwork,
    ISClusNetworkNetInterfaces,
    ISClusNetworks,
    ISClusNode,
    ISClusNodeNetInterfaces,
    ISClusNodes,
    ISClusPartition,
    ISClusPartitionEx,
    ISClusPartitions,
    ISClusProperties,
    ISClusProperty,
    ISClusPropertyValue,
    ISClusPropertyValueData,
    ISClusPropertyValues,
    ISClusRefObject,
    ISClusRegistryKeys,
    ISClusResDependencies,
    ISClusResDependents,
    ISClusResGroup,
    ISClusResGroupPreferredOwnerNodes,
    ISClusResGroupResources,
    ISClusResGroups,
    ISClusResPossibleOwnerNodes,
    ISClusResType,
    ISClusResTypePossibleOwnerNodes,
    ISClusResTypeResources,
    ISClusResTypes,
    ISClusResource,
    ISClusResources,
    ISClusScsiAddress,
    ISClusVersion,
    ISCluster,
    ISClusterNames,
    ISDomainNames,
    IWCContextMenuCallback,
    IWCPropertySheetCallback,
    IWCWizard97Callback,
    IWCWizardCallback,
    IWEExtendContextMenu,
    IWEExtendPropertySheet,
    IWEExtendWizard,
    IWEExtendWizard97,
    IWEInvokeCommand
)]
#[derive(Default)]
struct ClusteringContractMock {
    invocations: AtomicUsize,
}

impl ClusteringContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(ClusteringContractMock_Impl);

impl IGetClusterDataInfo_Impl for ClusteringContractMock_Impl {
    fn GetClusterName(&self, lpszname: windows_core::BSTR, pcchname: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClusterHandle(&self) -> HCLUSTER {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetObjectCount(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterGroupInfo_Impl for ClusteringContractMock_Impl {
    fn GetGroupHandle(&self, lobjindex: i32) -> HGROUP {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterNetInterfaceInfo_Impl for ClusteringContractMock_Impl {
    fn GetNetInterfaceHandle(&self, lobjindex: i32) -> HNETINTERFACE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterNetworkInfo_Impl for ClusteringContractMock_Impl {
    fn GetNetworkHandle(&self, lobjindex: i32) -> HNETWORK {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterNodeInfo_Impl for ClusteringContractMock_Impl {
    fn GetNodeHandle(&self, lobjindex: i32) -> HNODE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterObjectInfo_Impl for ClusteringContractMock_Impl {
    fn GetObjectName(&self, lobjindex: i32, lpszname: windows_core::BSTR, pcchname: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectType(&self, lobjindex: i32) -> CLUADMEX_OBJECT_TYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterResourceInfo_Impl for ClusteringContractMock_Impl {
    fn GetResourceHandle(&self, lobjindex: i32) -> HRESOURCE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetResourceTypeName(&self, lobjindex: i32, lpszrestypename: windows_core::BSTR, pcchrestypename: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResourceNetworkName(&self, lobjindex: i32, lpsznetname: windows_core::BSTR, pcchnetname: *mut u32) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IGetClusterUIInfo_Impl for ClusteringContractMock_Impl {
    fn GetClusterName(&self, lpszname: windows_core::BSTR, pcchname: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLocale(&self) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFont(&self) -> windows::Win32::Graphics::Gdi::HFONT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetIcon(&self) -> windows::Win32::UI::WindowsAndMessaging::HICON {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl ISClusApplication_Impl for ClusteringContractMock_Impl {
    fn DomainNames(&self) -> windows_core::Result<ISDomainNames> {
        self.not_implemented()
    }
    fn get_ClusterNames(&self, bstrdomainname: &windows_core::BSTR) -> windows_core::Result<ISClusterNames> {
        self.not_implemented()
    }
    fn OpenCluster(&self, bstrclustername: &windows_core::BSTR) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
}

impl ISClusCryptoKeys_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AddItem(&self, bstrcryptokey: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusDisk_Impl for ClusteringContractMock_Impl {
    fn Signature(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ScsiAddress(&self) -> windows_core::Result<ISClusScsiAddress> {
        self.not_implemented()
    }
    fn DiskNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Partitions(&self) -> windows_core::Result<ISClusPartitions> {
        self.not_implemented()
    }
}

impl ISClusDisks_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusDisk> {
        self.not_implemented()
    }
}

impl ISClusNetInterface_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CLUSTER_NETINTERFACE_STATE> {
        self.not_implemented()
    }
    fn Cluster(&self) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
}

impl ISClusNetInterfaces_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNetInterface> {
        self.not_implemented()
    }
}

impl ISClusNetwork_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrnetworkname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NetworkID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CLUSTER_NETWORK_STATE> {
        self.not_implemented()
    }
    fn NetInterfaces(&self) -> windows_core::Result<ISClusNetworkNetInterfaces> {
        self.not_implemented()
    }
    fn Cluster(&self) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
}

impl ISClusNetworkNetInterfaces_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNetInterface> {
        self.not_implemented()
    }
}

impl ISClusNetworks_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNetwork> {
        self.not_implemented()
    }
}

impl ISClusNode_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn NodeID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CLUSTER_NODE_STATE> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Evict(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResourceGroups(&self) -> windows_core::Result<ISClusResGroups> {
        self.not_implemented()
    }
    fn Cluster(&self) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
    fn NetInterfaces(&self) -> windows_core::Result<ISClusNodeNetInterfaces> {
        self.not_implemented()
    }
}

impl ISClusNodeNetInterfaces_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNetInterface> {
        self.not_implemented()
    }
}

impl ISClusNodes_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNode> {
        self.not_implemented()
    }
}

impl ISClusPartition_Impl for ClusteringContractMock_Impl {
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VolumeLabel(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SerialNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MaximumComponentLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FileSystemFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FileSystem(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISClusPartitionEx_Impl for ClusteringContractMock_Impl {
    fn TotalSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FreeSpace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DeviceNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PartitionNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VolumeGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISClusPartitions_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusPartition> {
        self.not_implemented()
    }
}

impl ISClusProperties_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusProperty> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrname: &windows_core::BSTR, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusProperty> {
        self.not_implemented()
    }
    fn UseDefaultValue(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveChanges(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Private(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Common(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISClusProperty_Impl for ClusteringContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ValueCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Values(&self) -> windows_core::Result<ISClusPropertyValues> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(&self, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<CLUSTER_PROPERTY_TYPE> {
        self.not_implemented()
    }
    fn SetType(&self, r#type: CLUSTER_PROPERTY_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Format(&self) -> windows_core::Result<CLUSTER_PROPERTY_FORMAT> {
        self.not_implemented()
    }
    fn SetFormat(&self, format: CLUSTER_PROPERTY_FORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Private(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Common(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn UseDefaultValue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusPropertyValue_Impl for ClusteringContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(&self, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<CLUSTER_PROPERTY_TYPE> {
        self.not_implemented()
    }
    fn SetType(&self, r#type: CLUSTER_PROPERTY_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Format(&self) -> windows_core::Result<CLUSTER_PROPERTY_FORMAT> {
        self.not_implemented()
    }
    fn SetFormat(&self, format: CLUSTER_PROPERTY_FORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn DataCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Data(&self) -> windows_core::Result<ISClusPropertyValueData> {
        self.not_implemented()
    }
}

impl ISClusPropertyValueData_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CreateItem(&self, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusPropertyValues_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusPropertyValue> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrname: &windows_core::BSTR, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusPropertyValue> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusRefObject_Impl for ClusteringContractMock_Impl {
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
}

impl ISClusRegistryKeys_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AddItem(&self, bstrregistrykey: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResDependencies_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcename: &windows_core::BSTR, bstrresourcetype: &windows_core::BSTR, dwflags: CLUSTER_RESOURCE_CREATE_FLAGS) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddItem(&self, presource: windows_core::Ref<'_, ISClusResource>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResDependents_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcename: &windows_core::BSTR, bstrresourcetype: &windows_core::BSTR, dwflags: CLUSTER_RESOURCE_CREATE_FLAGS) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddItem(&self, presource: windows_core::Ref<'_, ISClusResource>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResGroup_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrgroupname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CLUSTER_GROUP_STATE> {
        self.not_implemented()
    }
    fn OwnerNode(&self) -> windows_core::Result<ISClusNode> {
        self.not_implemented()
    }
    fn Resources(&self) -> windows_core::Result<ISClusResGroupResources> {
        self.not_implemented()
    }
    fn PreferredOwnerNodes(&self) -> windows_core::Result<ISClusResGroupPreferredOwnerNodes> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Online(&self, vartimeout: &windows::Win32::System::Variant::VARIANT, varnode: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Move(&self, vartimeout: &windows::Win32::System::Variant::VARIANT, varnode: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Offline(&self, vartimeout: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Cluster(&self) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
}

impl ISClusResGroupPreferredOwnerNodes_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNode> {
        self.not_implemented()
    }
    fn InsertItem(&self, pnode: windows_core::Ref<'_, ISClusNode>, nposition: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SaveChanges(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddItem(&self, pnode: windows_core::Ref<'_, ISClusNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResGroupResources_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcename: &windows_core::BSTR, bstrresourcetype: &windows_core::BSTR, dwflags: CLUSTER_RESOURCE_CREATE_FLAGS) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResGroups_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResGroup> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcegroupname: &windows_core::BSTR) -> windows_core::Result<ISClusResGroup> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResPossibleOwnerNodes_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNode> {
        self.not_implemented()
    }
    fn AddItem(&self, pnode: windows_core::Ref<'_, ISClusNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISClusResType_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cluster(&self) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
    fn Resources(&self) -> windows_core::Result<ISClusResTypeResources> {
        self.not_implemented()
    }
    fn PossibleOwnerNodes(&self) -> windows_core::Result<ISClusResTypePossibleOwnerNodes> {
        self.not_implemented()
    }
    fn AvailableDisks(&self) -> windows_core::Result<ISClusDisks> {
        self.not_implemented()
    }
}

impl ISClusResTypePossibleOwnerNodes_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusNode> {
        self.not_implemented()
    }
}

impl ISClusResTypeResources_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcename: &windows_core::BSTR, bstrgroupname: &windows_core::BSTR, dwflags: CLUSTER_RESOURCE_CREATE_FLAGS) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResTypes_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResType> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcetypename: &windows_core::BSTR, bstrdisplayname: &windows_core::BSTR, bstrresourcetypedll: &windows_core::BSTR, dwlooksalivepollinterval: i32, dwisalivepollinterval: i32) -> windows_core::Result<ISClusResType> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResource_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrresourcename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<CLUSTER_RESOURCE_STATE> {
        self.not_implemented()
    }
    fn CoreFlag(&self) -> windows_core::Result<CLUS_FLAGS> {
        self.not_implemented()
    }
    fn BecomeQuorumResource(&self, bstrdevicepath: &windows_core::BSTR, lmaxlogsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Fail(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Online(&self, ntimeout: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Offline(&self, ntimeout: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ChangeResourceGroup(&self, presourcegroup: windows_core::Ref<'_, ISClusResGroup>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddResourceNode(&self, pnode: windows_core::Ref<'_, ISClusNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveResourceNode(&self, pnode: windows_core::Ref<'_, ISClusNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanResourceBeDependent(&self, presource: windows_core::Ref<'_, ISClusResource>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PossibleOwnerNodes(&self) -> windows_core::Result<ISClusResPossibleOwnerNodes> {
        self.not_implemented()
    }
    fn Dependencies(&self) -> windows_core::Result<ISClusResDependencies> {
        self.not_implemented()
    }
    fn Dependents(&self) -> windows_core::Result<ISClusResDependents> {
        self.not_implemented()
    }
    fn Group(&self) -> windows_core::Result<ISClusResGroup> {
        self.not_implemented()
    }
    fn OwnerNode(&self) -> windows_core::Result<ISClusNode> {
        self.not_implemented()
    }
    fn Cluster(&self) -> windows_core::Result<ISCluster> {
        self.not_implemented()
    }
    fn ClassInfo(&self) -> windows_core::Result<CLUSTER_RESOURCE_CLASS> {
        self.not_implemented()
    }
    fn Disk(&self) -> windows_core::Result<ISClusDisk> {
        self.not_implemented()
    }
    fn RegistryKeys(&self) -> windows_core::Result<ISClusRegistryKeys> {
        self.not_implemented()
    }
    fn CryptoKeys(&self) -> windows_core::Result<ISClusCryptoKeys> {
        self.not_implemented()
    }
    fn TypeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<ISClusResType> {
        self.not_implemented()
    }
    fn MaintenanceMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMaintenanceMode(&self, bmaintenancemode: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusResources_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn CreateItem(&self, bstrresourcename: &windows_core::BSTR, bstrresourcetype: &windows_core::BSTR, bstrgroupname: &windows_core::BSTR, dwflags: CLUSTER_RESOURCE_CREATE_FLAGS) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn DeleteItem(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISClusScsiAddress_Impl for ClusteringContractMock_Impl {
    fn PortNumber(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PathId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn TargetId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Lun(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISClusVersion_Impl for ClusteringContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BuildNumber(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn VendorId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CSDVersion(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ClusterHighestVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ClusterLowestVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MixedVersion(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISCluster_Impl for ClusteringContractMock_Impl {
    fn CommonProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn CommonROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn PrivateROProperties(&self) -> windows_core::Result<ISClusProperties> {
        self.not_implemented()
    }
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn Open(&self, bstrclustername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrclustername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<ISClusVersion> {
        self.not_implemented()
    }
    fn SetQuorumResource(&self, pclusterresource: windows_core::Ref<'_, ISClusResource>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuorumResource(&self) -> windows_core::Result<ISClusResource> {
        self.not_implemented()
    }
    fn QuorumLogSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetQuorumLogSize(&self, nlogsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuorumPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetQuorumPath(&self, ppath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Nodes(&self) -> windows_core::Result<ISClusNodes> {
        self.not_implemented()
    }
    fn ResourceGroups(&self) -> windows_core::Result<ISClusResGroups> {
        self.not_implemented()
    }
    fn Resources(&self) -> windows_core::Result<ISClusResources> {
        self.not_implemented()
    }
    fn ResourceTypes(&self) -> windows_core::Result<ISClusResTypes> {
        self.not_implemented()
    }
    fn Networks(&self) -> windows_core::Result<ISClusNetworks> {
        self.not_implemented()
    }
    fn NetInterfaces(&self) -> windows_core::Result<ISClusNetInterfaces> {
        self.not_implemented()
    }
}

impl ISClusterNames_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DomainName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISDomainNames_Impl for ClusteringContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Item(&self, varindex: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IWCContextMenuCallback_Impl for ClusteringContractMock_Impl {
    fn AddExtensionMenuItem(&self, lpszname: &windows_core::BSTR, lpszstatusbartext: &windows_core::BSTR, ncommandid: u32, nsubmenucommandid: u32, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWCPropertySheetCallback_Impl for ClusteringContractMock_Impl {
    fn AddPropertySheetPage(&self, hpage: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWCWizard97Callback_Impl for ClusteringContractMock_Impl {
    fn AddWizard97Page(&self, hpage: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableNext(&self, hpage: *const i32, benable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWCWizardCallback_Impl for ClusteringContractMock_Impl {
    fn AddWizardPage(&self, hpage: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableNext(&self, hpage: *const i32, benable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWEExtendContextMenu_Impl for ClusteringContractMock_Impl {
    fn AddContextMenuItems(&self, pidata: windows_core::Ref<'_, windows_core::IUnknown>, picallback: windows_core::Ref<'_, IWCContextMenuCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWEExtendPropertySheet_Impl for ClusteringContractMock_Impl {
    fn CreatePropertySheetPages(&self, pidata: windows_core::Ref<'_, windows_core::IUnknown>, picallback: windows_core::Ref<'_, IWCPropertySheetCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWEExtendWizard_Impl for ClusteringContractMock_Impl {
    fn CreateWizardPages(&self, pidata: windows_core::Ref<'_, windows_core::IUnknown>, picallback: windows_core::Ref<'_, IWCWizardCallback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWEExtendWizard97_Impl for ClusteringContractMock_Impl {
    fn CreateWizard97Pages(&self, pidata: windows_core::Ref<'_, windows_core::IUnknown>, picallback: windows_core::Ref<'_, IWCWizard97Callback>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWEInvokeCommand_Impl for ClusteringContractMock_Impl {
    fn InvokeCommand(&self, ncommandid: u32, pidata: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn clustering_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ClusteringContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IGetClusterDataInfo>();
            let _ = (interface.vtable().GetClusterName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClusterHandle)(interface.as_raw());
            let _ = (interface.vtable().GetObjectCount)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IGetClusterGroupInfo>();
            let _ = (interface.vtable().GetGroupHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetClusterNetInterfaceInfo>();
            let _ = (interface.vtable().GetNetInterfaceHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetClusterNetworkInfo>();
            let _ = (interface.vtable().GetNetworkHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetClusterNodeInfo>();
            let _ = (interface.vtable().GetNodeHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetClusterObjectInfo>();
            let _ = (interface.vtable().GetObjectName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetClusterResourceInfo>();
            let _ = (interface.vtable().GetResourceHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetResourceTypeName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResourceNetworkName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetClusterUIInfo>();
            let _ = (interface.vtable().GetClusterName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLocale)(interface.as_raw());
            let _ = (interface.vtable().GetFont)(interface.as_raw());
            let _ = (interface.vtable().GetIcon)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISClusApplication>();
            let _ = (interface.vtable().DomainNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ClusterNames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenCluster)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusCryptoKeys>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusDisk>();
            let _ = (interface.vtable().Signature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScsiAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiskNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Partitions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusDisks>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNetInterface>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cluster)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNetInterfaces>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNetwork>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cluster)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNetworkNetInterfaces>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNetworks>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNode>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NodeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Evict)(interface.as_raw());
            let _ = (interface.vtable().ResourceGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cluster)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetInterfaces)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNodeNetInterfaces>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusNodes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusPartition>();
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SerialNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaximumComponentLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileSystemFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileSystem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusPartitionEx>();
            let _ = (interface.vtable().TotalSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeviceNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PartitionNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeGuid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusPartitions>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusProperties>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UseDefaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveChanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Private)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Common)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Values)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Format)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Private)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Common)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseDefaultValue)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISClusPropertyValue>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Format)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusPropertyValueData>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusPropertyValues>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusRefObject>();
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusRegistryKeys>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResDependencies>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResDependents>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResGroup>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredOwnerNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Online)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Offline)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Cluster)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResGroupPreferredOwnerNodes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveChanges)(interface.as_raw());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResGroupResources>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResGroups>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResPossibleOwnerNodes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResType>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Cluster)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PossibleOwnerNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AvailableDisks)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResTypePossibleOwnerNodes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResTypeResources>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResTypes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResource>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CoreFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BecomeQuorumResource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Fail)(interface.as_raw());
            let _ = (interface.vtable().Online)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Offline)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ChangeResourceGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddResourceNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveResourceNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanResourceBeDependent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PossibleOwnerNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dependencies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dependents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Group)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cluster)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegistryKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CryptoKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TypeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaintenanceMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaintenanceMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusResources>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusScsiAddress>();
            let _ = (interface.vtable().PortNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TargetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Lun)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusVersion>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BuildNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VendorId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSDVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClusterHighestVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClusterLowestVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MixedVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISCluster>();
            let _ = (interface.vtable().CommonProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateROProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuorumResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuorumResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuorumLogSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuorumLogSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QuorumPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQuorumPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Nodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResourceGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResourceTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Networks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetInterfaces)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISClusterNames>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DomainName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISDomainNames>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWCContextMenuCallback>();
            let _ = (interface.vtable().AddExtensionMenuItem)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWCPropertySheetCallback>();
            let _ = (interface.vtable().AddPropertySheetPage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWCWizard97Callback>();
            let _ = (interface.vtable().AddWizard97Page)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableNext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWCWizardCallback>();
            let _ = (interface.vtable().AddWizardPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableNext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWEExtendContextMenu>();
            let _ = (interface.vtable().AddContextMenuItems)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWEExtendPropertySheet>();
            let _ = (interface.vtable().CreatePropertySheetPages)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWEExtendWizard>();
            let _ = (interface.vtable().CreateWizardPages)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWEExtendWizard97>();
            let _ = (interface.vtable().CreateWizard97Pages)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWEInvokeCommand>();
            let _ = (interface.vtable().InvokeCommand)(interface.as_raw(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        335,
        "every cataloged Windows.Win32.Networking.Clustering COM method and required base vtable slot was dispatched"
    );
}
