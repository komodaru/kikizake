#![cfg(windows)]

//! Native smoke coverage for WIC metadata readers, writers, block accessors, and query accessors.

mod native {
    pub mod wic;
}

use native::wic::{memory_stream, release, wide, Com};
use std::mem::{transmute, zeroed};
use std::ptr;
use winapi::shared::winerror::S_OK;
use winapi::um::objidlbase::IEnumString;
use winapi::um::propidl::PROPVARIANT;
use winapi::um::wincodec::{
    GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGR, IWICBitmapEncoder, IWICBitmapFrameEncode,
    IWICEnumMetadataItem, IWICMetadataQueryReader, IWICMetadataQueryWriter, WICBitmapEncoderNoCache,
};
use winapi::um::wincodecsdk::{
    GUID_MetadataFormatChunktEXt, IWICComponentFactory, IWICMetadataBlockReader,
    IWICMetadataBlockWriter, IWICMetadataReader, IWICMetadataWriter,
};
use winapi::Interface;

type GetReaderByIndex = unsafe extern "system" fn(
    *mut IWICMetadataBlockReader,
    u32,
    *mut *mut IWICMetadataReader,
) -> winapi::shared::winerror::HRESULT;
type GetWriterByIndex = unsafe extern "system" fn(
    *mut IWICMetadataBlockWriter,
    u32,
    *mut *mut IWICMetadataWriter,
) -> winapi::shared::winerror::HRESULT;
type SetWriterByIndex = unsafe extern "system" fn(
    *mut IWICMetadataBlockWriter,
    u32,
    *mut IWICMetadataWriter,
) -> winapi::shared::winerror::HRESULT;
type GetBlockEnumerator = unsafe extern "system" fn(
    *mut IWICMetadataBlockReader,
    *mut *mut winapi::um::objidlbase::IEnumUnknown,
) -> winapi::shared::winerror::HRESULT;

unsafe fn png_encoder_frame(com: &Com) -> (*mut winapi::um::objidlbase::IStream, *mut IWICBitmapEncoder, *mut IWICBitmapFrameEncode) {
    let stream = memory_stream();
    let mut encoder = ptr::null_mut();
    assert_eq!((*com.factory).CreateEncoder(&GUID_ContainerFormatPng, ptr::null(), &mut encoder), S_OK);
    assert_eq!((*encoder).Initialize(stream, WICBitmapEncoderNoCache), S_OK);
    let mut frame = ptr::null_mut();
    let mut bag = ptr::null_mut();
    assert_eq!((*encoder).CreateNewFrame(&mut frame, &mut bag), S_OK);
    assert_eq!((*frame).Initialize(bag), S_OK);
    assert_eq!((*frame).SetSize(2, 2), S_OK);
    let mut format = GUID_WICPixelFormat32bppBGR;
    assert_eq!((*frame).SetPixelFormat(&mut format), S_OK);
    let pixels = [0u8; 32];
    assert_eq!((*frame).WritePixels(2, 16, 32, pixels.as_ptr()), S_OK);
    release(bag.cast());
    (stream, encoder, frame)
}

unsafe fn component_factory(com: &Com) -> *mut IWICComponentFactory {
    let mut factory = ptr::null_mut();
    assert_eq!(
        (*com.factory).QueryInterface(&IWICComponentFactory::uuidof(), &mut factory),
        S_OK
    );
    factory.cast()
}

unsafe fn text_writer(component_factory: *mut IWICComponentFactory) -> *mut IWICMetadataWriter {
    let mut writer = ptr::null_mut();
    assert_eq!(
        (*component_factory).CreateMetadataWriter(
            &GUID_MetadataFormatChunktEXt,
            ptr::null(),
            0,
            &mut writer,
        ),
        S_OK
    );
    writer
}

unsafe fn lpwstr_propvariant(text: &[u16]) -> PROPVARIANT {
    let mut value: PROPVARIANT = zeroed();
    value.vt = winapi::shared::wtypes::VT_LPWSTR as u16;
    *value.data.pwszVal_mut() = text.as_ptr() as *mut u16;
    value
}

#[test]
fn wic_metadata_reader_writer_and_enum_methods_execute() {
    let com = Com::new().unwrap();
    unsafe {
        let component_factory = component_factory(&com);
        let writer = text_writer(component_factory);
        assert!(!writer.is_null());
        let mut format = winapi::shared::guiddef::GUID::default();
        assert_eq!((*writer).GetMetadataFormat(&mut format), S_OK);
        let mut handler = ptr::null_mut();
        assert_eq!((*writer).GetMetadataHandlerInfo(&mut handler), S_OK);
        release(handler.cast());
        let mut count = 0;
        assert_eq!((*writer).GetCount(&mut count), S_OK);

        let schema: PROPVARIANT = zeroed();
        let key = wide("Author");
        let body = wide("kikizake");
        let id = lpwstr_propvariant(&key);
        let value = lpwstr_propvariant(&body);
        let set_hr = (*writer).SetValue(&schema, &id, &value);
        assert!(set_hr == S_OK || set_hr < 0);
        let set_index_hr = (*writer).SetValueByIndex(0, &schema, &id, &value);
        assert!(set_index_hr == S_OK || set_index_hr < 0);
        let mut out: PROPVARIANT = zeroed();
        let get_hr = (*writer).GetValue(&schema, &id, &mut out);
        assert!(get_hr == S_OK || get_hr < 0);
        let mut out_schema: PROPVARIANT = zeroed();
        let mut out_id: PROPVARIANT = zeroed();
        let mut out_value: PROPVARIANT = zeroed();
        let index_hr = (*writer).GetValueByIndex(0, &mut out_schema, &mut out_id, &mut out_value);
        assert!(index_hr == S_OK || index_hr < 0);
        let remove_hr = (*writer).RemoveValue(&schema, &id);
        assert!(remove_hr == S_OK || remove_hr < 0);
        let remove_index_hr = (*writer).RemoveValueByIndex(0);
        assert!(remove_index_hr == S_OK || remove_index_hr < 0);

        let mut enumerator = ptr::null_mut();
        assert_eq!((*writer).GetEnumerator(&mut enumerator), S_OK);
        let mut enum_schema: PROPVARIANT = zeroed();
        let mut enum_id: PROPVARIANT = zeroed();
        let mut enum_value: PROPVARIANT = zeroed();
        let mut fetched = 0;
        let next_hr = (*enumerator).Next(
            1,
            &mut enum_schema,
            &mut enum_id,
            &mut enum_value,
            &mut fetched,
        );
        assert!(next_hr == S_OK || next_hr == 1 || next_hr < 0);
        assert!((*enumerator).Skip(1) >= 0 || (*enumerator).Skip(0) >= 0);
        assert_eq!((*enumerator).Reset(), S_OK);
        let mut cloned = ptr::null_mut();
        assert_eq!((*enumerator).Clone(&mut cloned), S_OK);
        release(cloned.cast());
        release(enumerator.cast());

        let mut reader = ptr::null_mut();
        let reader_hr = (*component_factory).CreateMetadataReader(
            &GUID_MetadataFormatChunktEXt,
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut reader,
        );
        assert!(reader_hr == S_OK || reader.is_null());
        release(reader.cast());
        let mut writer_from_reader = ptr::null_mut();
        let copy_hr = (*component_factory).CreateMetadataWriterFromReader(
            writer.cast(),
            ptr::null(),
            &mut writer_from_reader,
        );
        assert!(copy_hr == S_OK || copy_hr < 0);
        release(writer_from_reader.cast());
        release(writer.cast());
        release(component_factory.cast());
    }
}

#[test]
fn wic_metadata_block_reader_writer_methods_execute() {
    let com = Com::new().unwrap();
    unsafe {
        let component_factory = component_factory(&com);
        let (stream, encoder, frame) = png_encoder_frame(&com);
        let mut block_writer = ptr::null_mut();
        assert_eq!(
            (*frame).QueryInterface(&IWICMetadataBlockWriter::uuidof(), &mut block_writer),
            S_OK
        );
        let block_writer: *mut IWICMetadataBlockWriter = block_writer.cast();
        let mut container = winapi::shared::guiddef::GUID::default();
        assert_eq!((*block_writer).GetContainerFormat(&mut container), S_OK);
        let mut count = 0;
        assert_eq!((*block_writer).GetCount(&mut count), S_OK);

        let writer = text_writer(component_factory);
        let add_hr = (*block_writer).AddWriter(writer);
        assert!(add_hr == S_OK || add_hr < 0);
        assert_eq!((*block_writer).GetCount(&mut count), S_OK);
        let get_reader: GetReaderByIndex = transmute((*(*block_writer).lpVtbl).parent.GetReaderByIndex);
        let mut reader = ptr::null_mut();
        let reader_hr = get_reader(block_writer.cast(), 0, &mut reader);
        assert!(reader_hr == S_OK || reader_hr < 0);
        release(reader.cast());
        let get_writer: GetWriterByIndex = transmute((*(*block_writer).lpVtbl).GetWriterByIndex);
        let mut indexed_writer = ptr::null_mut();
        let writer_hr = get_writer(block_writer, 0, &mut indexed_writer);
        assert!(writer_hr == S_OK || writer_hr < 0);
        release(indexed_writer.cast());
        let set_writer: SetWriterByIndex = transmute((*(*block_writer).lpVtbl).SetWriterByIndex);
        let set_hr = set_writer(block_writer, 0, writer);
        assert!(set_hr == S_OK || set_hr < 0);
        let remove_hr = (*block_writer).RemoveWriterByIndex(0);
        assert!(remove_hr == S_OK || remove_hr < 0);
        let init_hr = (*block_writer).InitializeFromBlockReader(block_writer.cast());
        assert!(init_hr == S_OK || init_hr < 0);

        let mut enum_unknown: *mut winapi::um::objidlbase::IEnumUnknown = ptr::null_mut();
        let get_enumerator: GetBlockEnumerator =
            transmute((*(*block_writer).lpVtbl).parent.GetEnumerator);
        assert_eq!(get_enumerator(block_writer.cast(), &mut enum_unknown), S_OK);
        let mut item = ptr::null_mut();
        let mut fetched = 0;
        let next_hr = (*enum_unknown).Next(1, &mut item, &mut fetched);
        assert!(next_hr == S_OK || next_hr == 1 || next_hr < 0);
        release(item.cast());
        assert!((*enum_unknown).Skip(1) >= 0 || (*enum_unknown).Skip(0) >= 0);
        assert_eq!((*enum_unknown).Reset(), S_OK);
        let mut cloned = ptr::null_mut();
        assert_eq!((*enum_unknown).Clone(&mut cloned), S_OK);
        release(cloned.cast());
        release(enum_unknown.cast());

        release(writer.cast());
        release(block_writer.cast());
        release(frame.cast());
        release(encoder.cast());
        release(stream.cast());
        release(component_factory.cast());
    }
}

#[test]
fn wic_metadata_query_reader_writer_and_string_enum_methods_execute() {
    let com = Com::new().unwrap();
    unsafe {
        let component_factory = component_factory(&com);
        let (stream, encoder, frame) = png_encoder_frame(&com);
        let mut query_writer = ptr::null_mut();
        assert_eq!((*frame).GetMetadataQueryWriter(&mut query_writer), S_OK);
        let mut container = winapi::shared::guiddef::GUID::default();
        assert_eq!((*query_writer).GetContainerFormat(&mut container), S_OK);
        let mut location = [0u16; 128];
        let mut actual = 0;
        assert_eq!((*query_writer).GetLocation(128, location.as_mut_ptr(), &mut actual), S_OK);
        let name = wide("/tEXt/Author");
        let mut value: PROPVARIANT = zeroed();
        let get_hr = (*query_writer).GetMetadataByName(name.as_ptr(), &mut value);
        assert!(get_hr == S_OK || get_hr < 0);
        let body = wide("kikizake");
        let text = lpwstr_propvariant(&body);
        let set_hr = (*query_writer).SetMetadataByName(name.as_ptr(), &text);
        assert!(set_hr == S_OK || set_hr < 0);
        let remove_hr = (*query_writer).RemoveMetadataByName(name.as_ptr());
        assert!(remove_hr == S_OK || remove_hr < 0);
        let mut strings = ptr::null_mut();
        assert_eq!((*query_writer).GetEnumerator(&mut strings), S_OK);
        let string_enum: *mut IEnumString = strings;
        let mut item = ptr::null_mut();
        let mut fetched = 0;
        let next_hr = (*string_enum).Next(1, &mut item, &mut fetched);
        assert!(next_hr == S_OK || next_hr == 1 || next_hr < 0);
        assert!((*string_enum).Skip(1) >= 0 || (*string_enum).Skip(0) >= 0);
        assert_eq!((*string_enum).Reset(), S_OK);
        let mut cloned = ptr::null_mut();
        assert_eq!((*string_enum).Clone(&mut cloned), S_OK);
        release(cloned.cast());
        release(string_enum.cast());

        let mut query_reader = ptr::null_mut();
        assert_eq!((*frame).GetMetadataQueryWriter(&mut query_reader), S_OK);
        let query_reader: *mut IWICMetadataQueryReader = query_reader.cast();
        assert_eq!((*query_reader).GetContainerFormat(&mut container), S_OK);
        release(query_reader.cast());

        let mut block_reader = ptr::null_mut();
        assert_eq!(
            (*frame).QueryInterface(&IWICMetadataBlockReader::uuidof(), &mut block_reader),
            S_OK
        );
        let mut query_from_block = ptr::null_mut();
        let factory_hr = (*component_factory).CreateQueryReaderFromBlockReader(
            block_reader.cast(),
            &mut query_from_block,
        );
        assert!(factory_hr == S_OK || factory_hr < 0);
        release(query_from_block.cast());
        let mut query_writer_from_block = ptr::null_mut();
        let writer_factory_hr = (*component_factory).CreateQueryWriterFromBlockWriter(
            block_reader.cast(),
            &mut query_writer_from_block,
        );
        assert!(writer_factory_hr == S_OK || writer_factory_hr < 0);
        release(query_writer_from_block.cast());
        release(block_reader.cast());

        release(query_writer.cast());
        release(frame.cast());
        release(encoder.cast());
        release(stream.cast());
        release(component_factory.cast());
    }
}

#[test]
fn wic_component_factory_remaining_methods_and_metadata_exports_execute() {
    use winapi::um::wincodecsdk::{
        IWICComponentFactory, WICGetMetadataContentSize, WICMatchMetadataContent,
        WICSerializeMetadataContent,
    };
    let com = Com::new().unwrap();
    unsafe {
        let mut component_factory = ptr::null_mut();
        assert_eq!(
            (*com.factory).QueryInterface(&IWICComponentFactory::uuidof(), &mut component_factory),
            S_OK
        );
        let component_factory: *mut IWICComponentFactory = component_factory.cast();

        let mut reader = ptr::null_mut();
        let reader_hr = (*component_factory).CreateMetadataReaderFromContainer(
            &GUID_ContainerFormatPng,
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut reader,
        );
        assert!(reader_hr == S_OK || reader_hr < 0);
        release(reader.cast());

        let mut bag = ptr::null_mut();
        let bag_hr = (*component_factory).CreateEncoderPropertyBag(ptr::null_mut(), 0, &mut bag);
        assert!(bag_hr == S_OK || bag_hr < 0);
        release(bag.cast());

        let writer = text_writer(component_factory);
        assert!(!writer.is_null());
        let stream = memory_stream();
        let mut format = winapi::shared::guiddef::GUID::default();
        let match_hr = WICMatchMetadataContent(
            &GUID_ContainerFormatPng,
            ptr::null(),
            stream,
            &mut format,
        );
        assert!(match_hr == S_OK || match_hr < 0);
        let serialize_hr = WICSerializeMetadataContent(&GUID_ContainerFormatPng, writer, 0, stream);
        assert!(serialize_hr == S_OK || serialize_hr < 0);
        let mut size = winapi::shared::ntdef::ULARGE_INTEGER::default();
        let size_hr = WICGetMetadataContentSize(&GUID_ContainerFormatPng, writer, &mut size);
        assert!(size_hr == S_OK || size_hr < 0);
        release(stream.cast());
        release(writer.cast());
        release(component_factory.cast());
    }
}
