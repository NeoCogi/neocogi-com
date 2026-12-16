//! Real generated COM calls may retain acquired values, never borrowed wire guards.

#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
use neocogi_com_sdk::{ComResult, com_object, ComBox, NcStatus, NcValueRef};
use std::sync::LazyLock;

extern crate self as fixture_borrowed_values;
test_contracts::borrowed_values!();

/// Mutable implementation state stores the application value without shared mutation.
#[com_object(IValueReceiver, ownership = exclusive)]
struct Receiver {
    /// None before the first successful acquisition; subsequent calls replace it.
    saved: Option<Message>,
}

impl IValueReceiver for Receiver {
    /// Decode before publishing so the only retained state owns its backing data.
    fn retain(&mut self, value: NcValueRef<'_, Message>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            self.saved = Some(value.to_owned()?);
            Ok(())
        })
    }

    /// Compare owned values without handing internal storage back across the ABI.
    fn matches(&self, expected: NcValueRef<'_, Message>) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            let expected = expected.to_owned()?;
            Ok(self.saved.as_ref().is_some_and(|saved| saved.entries == expected.entries))
        })
    }
}

/// Construct a real COM object so calls cross generated wrappers and entry thunks.
fn receiver() -> ComBox<IValueReceiverAbi> {
    ComBox::<IValueReceiverAbi>::new(Receiver { saved: None })
}

/// Acquired nested strings survive both guard destruction and source mutation/drop.
#[test]
fn owned_message_outlives_producer_guard_and_source() {
    let mut receiver = receiver();
    let expected = Message {
        entries: vec!["first".into(), "second".into()],
    };
    assert!(!receiver.matches(NcValueRef::new(&expected).unwrap()).into_result().unwrap());
    {
        let mut source = expected.clone();
        receiver.retain(NcValueRef::new(&source).unwrap()).into_result().unwrap();
        // The call has consumed its guard. Mutating and dropping the source must
        // not change either the receiver's sequence or its nested string storage.
        source.entries[0].replace_range(.., "changed");
        source.entries.clear();
    }
    assert!(receiver.matches(NcValueRef::new(&expected).unwrap()).into_result().unwrap());
}

/// Static application data still needs temporary producer wire storage per call.
#[test]
fn static_source_is_allowed_without_granting_a_static_receiver_borrow() {
    /// The application data lives forever; each NcValueRef still owns a fresh wire array.
    static SOURCE: LazyLock<Message> = LazyLock::new(|| Message { entries: vec!["permanent text".into()] });
    let mut receiver = receiver();
    // The restriction belongs to COM parameter declarations. A producer guard
    // may carry a static source lifetime while it owns temporary wire storage.
    let guard: NcValueRef<'static, Message> = NcValueRef::new(&*SOURCE).unwrap();
    receiver.retain(guard).into_result().unwrap();
    assert!(receiver.matches(NcValueRef::new(&*SOURCE).unwrap()).into_result().unwrap());
}

/// Empty and repeated calls each acquire a complete replacement independent of prior guards.
#[test]
fn empty_and_repeated_messages_replace_owned_state() {
    let mut receiver = receiver();
    for entries in [vec![], vec![String::new()], vec!["one".into(), "two".into()], vec![]] {
        let expected = Message { entries };
        {
            let source = expected.clone();
            receiver.retain(NcValueRef::new(&source).unwrap()).into_result().unwrap();
        }
        assert!(receiver.matches(NcValueRef::new(&expected).unwrap()).into_result().unwrap());
    }
}
