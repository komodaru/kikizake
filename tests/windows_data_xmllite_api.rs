#![cfg(windows)]

use std::ptr;

use windows::Win32::Data::Xml::XmlLite::{
    CreateXmlReader, CreateXmlReaderInputWithEncodingCodePage,
    CreateXmlReaderInputWithEncodingName, CreateXmlWriter,
    CreateXmlWriterOutputWithEncodingCodePage, CreateXmlWriterOutputWithEncodingName, IXmlReader,
    IXmlWriter, XmlNodeType_Element, XmlNodeType_None,
};
use windows::Win32::Foundation::{HGLOBAL, S_FALSE, S_OK};
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Com::{IMalloc, STREAM_SEEK_SET};
use windows_core::{Interface, PCWSTR};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn empty_pcwstr() -> PCWSTR {
    PCWSTR::null()
}

fn pcwstr(text: &[u16]) -> PCWSTR {
    PCWSTR(text.as_ptr())
}

#[test]
fn xmllite_reader_writer_and_encoding_input_output_factories_round_trip() {
    unsafe {
        let xml = b"<root/>";
        let input_stream = CreateStreamOnHGlobal(HGLOBAL::default(), true).unwrap();
        assert_eq!(
            input_stream.Write(xml.as_ptr().cast(), xml.len() as u32, None),
            S_OK
        );
        input_stream.Seek(0, STREAM_SEEK_SET, None).unwrap();

        let input_by_code_page = CreateXmlReaderInputWithEncodingCodePage(
            &input_stream,
            None::<&IMalloc>,
            65_001,
            false,
            PCWSTR::null(),
        )
        .unwrap();
        let encoding_name = wide("utf-8");
        let input_by_name = CreateXmlReaderInputWithEncodingName(
            &input_stream,
            None::<&IMalloc>,
            pcwstr(&encoding_name),
            false,
            PCWSTR::null(),
        )
        .unwrap();

        let mut reader_raw = ptr::null_mut();
        CreateXmlReader(&IXmlReader::IID, &raw mut reader_raw, None::<&IMalloc>).unwrap();
        let reader = IXmlReader::from_raw(reader_raw);
        reader.SetInput(&input_by_name).unwrap();
        let mut node_type = XmlNodeType_None;
        assert_eq!(reader.Read(Some(&raw mut node_type)), S_OK);
        assert_eq!(node_type, XmlNodeType_Element);
        drop(input_by_code_page);

        let output_stream = CreateStreamOnHGlobal(HGLOBAL::default(), true).unwrap();
        let output_by_code_page =
            CreateXmlWriterOutputWithEncodingCodePage(&output_stream, None::<&IMalloc>, 65_001)
                .unwrap();
        let output_by_name = CreateXmlWriterOutputWithEncodingName(
            &output_stream,
            None::<&IMalloc>,
            pcwstr(&encoding_name),
        )
        .unwrap();

        let mut writer_raw = ptr::null_mut();
        CreateXmlWriter(&IXmlWriter::IID, &raw mut writer_raw, None::<&IMalloc>).unwrap();
        let writer = IXmlWriter::from_raw(writer_raw);
        writer.SetOutput(&output_by_name).unwrap();
        let root = wide("root");
        let value = wide("value");
        writer
            .WriteElementString(
                empty_pcwstr(),
                pcwstr(&root),
                empty_pcwstr(),
                pcwstr(&value),
            )
            .unwrap();
        writer.WriteEndDocument().unwrap();
        writer.Flush().unwrap();
        drop(output_by_code_page);

        output_stream.Seek(0, STREAM_SEEK_SET, None).unwrap();
        let mut written = [0u8; 512];
        let mut read = 0;
        let read_result = output_stream.Read(
            written.as_mut_ptr().cast(),
            written.len() as u32,
            Some(&raw mut read),
        );
        assert!(read_result == S_OK || read_result == S_FALSE);
        assert!(read > 0);
        let written = &written[..read as usize];
        assert!(written.windows(4).any(|window| window == b"root"));
    }
}
