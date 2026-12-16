use neocogi_com_sdk::{ComResult, ComArc, ComOption, ComRef, INcBytesAbi, ComBytesExt, ComStringExt, IUnknown, NcBytes, NcStatus, NcString, com_object};

const NC_E_EXAMPLE_INVALID_ARG_CODE: i32 = -101;
const NC_E_EXAMPLE_INVALID_ARG: NcStatus = NcStatus::from_code(NC_E_EXAMPLE_INVALID_ARG_CODE);

// Contract identity and wire codecs are compiled from examples/schemas/nc/examples/strings_and_bytes.ncidl.
#[allow(dead_code, unused_imports)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/example_strings_and_bytes.rs"));
}
use bindings::*;

/// A local byte stream with an independent cursor.
#[com_object(interfaces(IByteStream))]
pub struct MemoryByteStream {
    /// Immutable source copied into independently owned byte chunks.
    bytes: Vec<u8>,
    /// Next unread byte, always at most bytes.len(); equality is terminal EOF.
    #[com_persist(skip)]
    offset: std::cell::Cell<usize>,
}

impl MemoryByteStream {
    /// Owns the complete source and returns its checked stream projection.
    fn create_stream(bytes: Vec<u8>) -> ComArc<IByteStreamAbi> {
        let unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(Self { bytes, offset: std::cell::Cell::new(0) });
        unknown.query::<IByteStreamAbi>().expect("MemoryByteStream exposes IByteStream")
    }
}

impl IByteStream for MemoryByteStream {
    /// Copies a prefix and advances its cursor without calling outside the object.
    fn next_chunk(&self, max_len: u64) -> ComResult<ComOption<ComArc<INcBytesAbi>>, NcStatus> {
        // Zero remains invalid at EOF and must never advance the cursor.
        if max_len == 0 {
            return ComResult::Err(NC_E_EXAMPLE_INVALID_ARG);
        }

        let start = self.offset.get();
        if start >= self.bytes.len() {
            return ComResult::Ok(ComOption::None);
        }

        let requested = if max_len > usize::MAX as u64 { usize::MAX } else { max_len as usize };
        let end = start + requested.min(self.bytes.len() - start);
        self.offset.set(end);

        ComResult::Ok(ComOption::Some(NcBytes::from_slice(&self.bytes[start..end])))
    }
}

#[com_object(interfaces(IByteConsumer))]
pub struct ByteCounter;

impl IByteConsumer for ByteCounter {
    fn consume(&self, bytes: ComRef<'_, INcBytesAbi>) -> ComResult<u64, NcStatus> {
        bytes.len().into()
    }
}

/// Runs the real checked calls, including silent boundaries reused by archive qualification.
fn main() -> Result<(), NcStatus> {
    let display_name = NcString::from_utf8_str("neocogi-com");
    println!("display name: {}", display_name.to_string()?);
    let mut prefix = [0; 2];
    display_name.copy_to(0, &mut prefix)?;
    assert_eq!(&prefix, b"ne");

    let counter_unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(ByteCounter);
    let counter = counter_unknown.query::<IByteConsumerAbi>()?;
    let stream = MemoryByteStream::create_stream(b"chunked stream over COM".to_vec());
    let peer = stream.clone();
    assert!(matches!(stream.next_chunk(0), ComResult::Err(status) if status == NC_E_EXAMPLE_INVALID_ARG));
    let mut expected = [b"chunked ".as_slice(), b"stream o", b"ver COM"].into_iter();

    while let ComOption::Some(chunk) = stream.next_chunk(8).into_result()? {
        let len = counter.consume(chunk.as_com_ref()).into_result()?;
        let bytes = chunk.to_vec()?;
        assert_eq!(bytes.as_slice(), expected.next().expect("exactly three chunks"));
        let text = String::from_utf8(bytes).expect("example data is UTF-8");
        println!("chunk len={len}: {text:?}");
    }
    assert!(expected.next().is_none());
    assert!(matches!(stream.next_chunk(8).into_result()?, ComOption::None));
    assert!(matches!(peer.next_chunk(8).into_result()?, ComOption::None));
    assert!(matches!(stream.next_chunk(0), ComResult::Err(status) if status == NC_E_EXAMPLE_INVALID_ARG));

    let empty = MemoryByteStream::create_stream(Vec::new());
    assert!(matches!(empty.next_chunk(8).into_result()?, ComOption::None));
    let short = MemoryByteStream::create_stream(b"tail".to_vec());
    let remainder = Option::<ComArc<INcBytesAbi>>::from(short.next_chunk(u64::MAX).into_result()?).expect("short stream holds one chunk");
    assert!(matches!(short.next_chunk(1).into_result()?, ComOption::None));
    drop(short);
    assert_eq!(remainder.to_vec()?, b"tail");

    Ok(())
}
