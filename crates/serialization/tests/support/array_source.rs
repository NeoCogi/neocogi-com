//! Fault injection wraps a real owning NCB COM session; data/framing stays real.
use neocogi_com_sdk::ComResult;
use neocogi_com_sdk::{ComBox, NcStatus, NcCopyFromBufferOffset, NcOutputWriter, NC_E_INVALID_ARG, NC_E_BUSY, NC_E_CLOSED, NC_E_NOT_FOUND, NC_E_OUT_OF_RANGE};
use neocogi_com_sdk::serialization::{IDeserializer, IDeserializerAbi, Limits};

/// One controlled failure boundary; the first failure remains terminal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    /// No fault; inspect cardinality errors and successful completion.
    None,
    /// Fail before returning the collection count.
    Begin,
    /// Fail at the sequence's value leave, after all children exist.
    SequenceLeave,
    /// Fail when leaving the complete root, not individual children.
    Leave,
    /// Fail after successful root acquisition.
    Finish,
    /// Report an inconsistent count and fail completion with a distinct status.
    RecordLeaveFailure,
    /// Report an inconsistent count and allow completion and failure requests.
    RecordRemainder,
}
impl Stage {
    /// Distinct statuses expose replacement by a later schema failure.
    pub(super) fn status(self) -> NcStatus {
        match self {
            Self::None | Self::RecordRemainder => NC_E_INVALID_ARG,
            Self::Begin => NC_E_BUSY,
            Self::SequenceLeave | Self::RecordLeaveFailure => NC_E_CLOSED,
            Self::Leave => NC_E_NOT_FOUND,
            Self::Finish => NC_E_OUT_OF_RANGE,
        }
    }
}
/// Concrete decorator invoked through the ordinary scoped COM vtable.
pub(super) struct FaultSource {
    /// Real implementation owns input, framing, budgets and normal diagnostics.
    inner: ComBox<IDeserializerAbi>,
    /// Only this boundary receives an injected error.
    stage: Stage,
    /// Value nesting identifies root leave without failing child completion.
    depth: usize,
    /// Depth of the sequence selected for the completion fault.
    sequence_depth: Option<usize>,
    /// Successful unit acquisitions; inspect after recovering the scoped implementation.
    pub(super) units: usize,
    /// Completion and failure calls for the record controls, in order.
    pub(super) record_calls: Vec<&'static str>,
    /// First status prevents all later operations from succeeding.
    failed: Option<NcStatus>,
}
impl FaultSource {
    /// Admits real bytes through the production owning NCB factory.
    pub(super) fn new(bytes: Vec<u8>, stage: Stage) -> Self {
        Self {
            inner: neocogi_com_serialization::ncb::NcbDeserializer::create(bytes, Limits::default()).unwrap(),
            stage,
            depth: 0,
            sequence_depth: None,
            units: 0,
            record_calls: Vec::new(),
            failed: None,
        }
    }
    /// Preserves a terminal status without changing successful implementation behavior.
    fn admit(&self) -> Result<(), NcStatus> {
        match self.failed {
            Some(status) => Err(status),
            None => Ok(()),
        }
    }
    /// Whether the record count deliberately disagrees with the real implementation.
    fn wrong_record_count(&self) -> bool {
        matches!(self.stage, Stage::RecordLeaveFailure | Stage::RecordRemainder)
    }
    /// Records the selected boundary failure once.
    fn inject(&mut self, stage: Stage) -> Result<(), NcStatus> {
        self.admit()?;
        if self.stage == stage {
            let status = stage.status();
            self.failed = Some(status);
            Err(status)
        } else {
            Ok(())
        }
    }
}
impl IDeserializer for FaultSource {
    /// Delegates to the real NCB session after failure admission.
    fn enter_value(&mut self) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.enter_value().into_result()?;
            self.depth += 1;
            Ok(())
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn leave_value(&mut self) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            if self.wrong_record_count() {
                self.record_calls.push("leave_value");
            }
            self.admit()?;
            if self.sequence_depth == Some(self.depth) {
                self.inject(Stage::SequenceLeave)?;
            }
            if self.depth == 1 {
                self.inject(Stage::Leave)?;
                self.inject(Stage::RecordLeaveFailure)?;
            }
            self.inner.leave_value().into_result()?;
            self.depth -= 1;
            Ok(())
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_unit(&mut self) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_unit().into_result()?;
            self.units += 1;
            Ok(())
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_bool(&mut self) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_bool().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_u8(&mut self) -> ComResult<u8, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_u8().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_u16(&mut self) -> ComResult<u16, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_u16().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_u32(&mut self) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_u32().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_u64(&mut self) -> ComResult<u64, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_u64().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_i8(&mut self) -> ComResult<i8, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_i8().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_i16(&mut self) -> ComResult<i16, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_i16().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_i32(&mut self) -> ComResult<i32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_i32().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_i64(&mut self) -> ComResult<i64, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_i64().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_f32(&mut self) -> ComResult<f32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_f32().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn deserialize_f64(&mut self) -> ComResult<f64, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.deserialize_f64().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn string_len(&mut self) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.string_len().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn copy_string(&mut self, output: NcOutputWriter<'_, u8>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.copy_string(output.forward()?).into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn read_option(&mut self) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.read_option().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn read_record(&mut self, maximum: u32) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            let count = self.inner.read_record(maximum).into_result()?;
            if self.wrong_record_count() {
                assert_eq!(count, 0);
                return Ok(1);
            }
            Ok(count)
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.field(name).into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn read_sequence(&mut self) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.inject(Stage::Begin)?;
            let count = self.inner.read_sequence().into_result()?;
            if self.stage == Stage::SequenceLeave {
                self.sequence_depth = Some(self.depth);
            }
            Ok(count)
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn read_map(&mut self) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.read_map().into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn variant_is(&mut self, index: u32, name: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            self.admit()?;
            self.inner.variant_is(index, name, has_payload).into_result()
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn fail(&mut self, status: NcStatus, message: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            if self.wrong_record_count() {
                self.record_calls.push(match message.as_slice() {
                    b"unconsumed record fields" => "remainder failure",
                    b"invalid persistent value" => "generic failure",
                    _ => "unexpected failure",
                });
                return match self.stage {
                    Stage::RecordLeaveFailure => Err(NC_E_BUSY),
                    _ => Ok(()),
                };
            }
            if let Some(status) = self.failed {
                return Err(status);
            }
            let status = self.inner.fail(status, message).into_result().err().unwrap_or(NC_E_INVALID_ARG);
            self.failed = Some(status);
            Err(status)
        })
    }
    /// Delegates to the real NCB session after failure admission.
    fn finish(&mut self) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            if self.wrong_record_count() {
                self.record_calls.push("finish");
            }
            self.inject(Stage::Finish)?;
            self.inner.finish().into_result()
        })
    }
}
