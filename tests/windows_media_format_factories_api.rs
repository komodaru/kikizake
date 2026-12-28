#![cfg(windows)]

use windows::Win32::Media::WindowsMediaFormat::{
    WMCreateBackupRestorer, WMCreateEditor, WMCreateIndexer, WMCreateProfileManager, WMCreateReader,
    WMCreateSyncReader, WMCreateWriter, WMCreateWriterFileSink, WMCreateWriterNetworkSink,
    WMCreateWriterPushSink, WMIsContentProtected,
};
use windows_core::{BOOL, w};

#[test]
fn windows_media_format_factories_create_objects_and_query_protection() {
    unsafe {
        WMCreateEditor().unwrap();
        WMCreateIndexer().unwrap();
        WMCreateProfileManager().unwrap();
        WMCreateWriterFileSink().unwrap();
        WMCreateWriterNetworkSink().unwrap();
        WMCreateWriterPushSink().unwrap();

        let _ = WMCreateBackupRestorer(None);
        let _ = WMCreateReader(None, 0);
        let _ = WMCreateSyncReader(None, 0);
        let _ = WMCreateWriter(None);

        let mut protected = BOOL::default();
        let _ = WMIsContentProtected(w!("kikizake-media-format-absent.wmv"), &mut protected);
    }
}
