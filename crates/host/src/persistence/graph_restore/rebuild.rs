//! Construct private owners from validated values. The format session has
//! already finished. A constructor can consume only its own record in order.

use super::*;

/// Keeps an assignment alive even when a field moves during construction.
struct PendingWeak {
    /// Index of a validated definition, possibly later in the document.
    target: usize,
    /// Independent credit for the field's assignment storage.
    assignment: ComArc<IWeakAssignmentAbi>,
}

/// Storage for one private graph. Each definition has one owner here until
/// all links are complete. Ordinary owner destruction handles partial failure.
struct Rebuild<'s, 'context> {
    /// Preorder values borrowed for the duration of this restore.
    nodes: &'s [Node<'s>],
    /// Exact UTF-8 payloads admitted during validation.
    text: &'s [u8],
    /// Reader selected for each file class, including historical aliases.
    classes: &'s [RegisteredObjectType],
    /// Optional application service borrowed for this restore.
    context: Option<SharedBorrow<'context, IUnknown>>,
    /// Complete, distinct earlier definitions in file order.
    owners: Vec<ComArc<IUnknown>>,
    /// Weak links become usable only after the complete root exists.
    pending: Vec<PendingWeak>,
    /// Reuse the same bounded stack across constructors, including inline boxes.
    frames: Vec<Frame<'s>>,
}

/// Rebuilds each shared definition once. Validation proved the ownership
/// paths, release bounds and reachability. Typed consumption below prevents
/// reading any occurrence twice or following another path through these nodes.
pub(super) fn rebuild(doc: &Validated<'_>, classes: &[RegisteredObjectType], context: Option<SharedBorrow<'_, IUnknown>>) -> Result<RestoredRoot, NcStatus> {
    let mut graph = Rebuild {
        nodes: &doc.nodes,
        text: &doc.text,
        classes,
        context,
        owners: Vec::new(),
        pending: Vec::new(),
        frames: Vec::new(),
    };
    graph.owners.try_reserve_exact(doc.definitions.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    let mut allocations = HashSet::new();
    allocations.try_reserve(doc.definitions.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    for definition in &doc.definitions {
        let RestoredRoot::Arc(owner) = graph.construct(definition.class, definition.fields)? else {
            return Err(NC_E_INVALID_ARG);
        };
        if !allocations.insert(SharedBorrow::from_arc(&owner).allocation_key()) {
            return Err(NC_E_INVALID_ARG);
        }
        graph.owners.push(owner);
    }
    drop(allocations);

    let boxed_root = match doc.root {
        Root::Arc => None,
        Root::Box(index) => {
            let Value::Box(class) = graph.nodes[index].value else {
                return Err(NC_E_INVALID_ARG);
            };
            Some(graph.construct(class, index + 1)?)
        }
    };
    // Keep every shared target alive until the last assignment has succeeded.
    // A refusal drops the private root and all remaining credits.
    for pending in graph.pending {
        pending.assignment.assign(SharedBorrow::from_arc(&graph.owners[pending.target])).into_result()?;
    }
    // A shared root is the final definition. Transfer its existing credit
    // after the last assignment has finished using the indexed owners.
    Ok(boxed_root.unwrap_or_else(|| RestoredRoot::Arc(graph.owners.pop().expect("validated shared root is the last definition"))))
}

impl Rebuild<'_, '_> {
    /// Enter a validated node. Each push advances through a strict subtree.
    /// Reserve before pushing so refusal cannot expose an incomplete frame.
    fn enter(&mut self, index: usize) -> Result<(), NcStatus> {
        if self.frames.len() >= MAX_ACTIVE_DEPTH {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.frames.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
        let node = self.nodes[index];
        self.frames.push(Frame {
            next: index + 1,
            end: node.end,
            state: State::Unread(node.value),
        });
        Ok(())
    }

    /// Let the registered reader borrow its body record. A nested constructor
    /// cannot pop that record or reach its caller's suspended frames.
    fn construct(&mut self, class: usize, fields: usize) -> Result<RestoredRoot, NcStatus> {
        let entry = self.classes[class];
        let base = self.frames.len();
        self.enter(fields)?;
        let mut scoped = ScopedComObject::new(Reader { graph: self, base, failure: None });
        let result = {
            let reader = ScopedObjectReader::borrow_mut(&mut scoped);
            // SAFETY: The generated exclusive scope lives through this synchronous call.
            unsafe { call(entry, reader.as_raw()) }
        };
        let Reader { graph, failure, .. } = scoped.into_inner();
        let complete = graph.frames.len() == base + 1 && graph.frames[base].complete();
        graph.frames.truncate(base);
        // A provider may return a genuine owner after ignoring a reader error.
        // Always adopt and check the transfer in call(), then prefer the first failure.
        if let Some(status) = failure {
            return Err(status);
        }
        let owner = result?;
        if !complete {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(owner)
    }
}

/// Calls a process-lived, admitted constructor and verifies the completed owner.
///
/// # Safety
/// The raw reader is an exact, live mutable call-scoped view for the duration.
unsafe fn call(entry: RegisteredObjectType, reader: ComRaw<IObjectReaderAbi>) -> Result<RestoredRoot, NcStatus> {
    match entry.constructor {
        RegisteredFactory::Arc(construct) => {
            let mut output = NcRawSharedOwner::null();
            let status = unsafe { construct(reader, &mut output) };
            if status.is_err() {
                return Err(status);
            }
            let owner = unsafe { ComArc::<IUnknown>::try_from_raw(output) }?;
            // SAFETY: The adopted shared credit keeps its complete class catalog live.
            unsafe { entry.verify_class(SharedBorrow::from_arc(&owner).type_info()) }?;
            Ok(RestoredRoot::Arc(owner))
        }
        RegisteredFactory::Box(construct) => {
            let mut output = ComRaw::null();
            let status = unsafe { construct(reader, &mut output) };
            if status.is_err() {
                return Err(status);
            }
            let owner = unsafe { ComBox::<IUnknown>::try_from_raw(output) }?;
            // SAFETY: The adopted unique owner keeps its complete class catalog live.
            unsafe { entry.verify_class(BoxBorrow::from_box(&owner).type_info()) }?;
            Ok(RestoredRoot::Box(owner))
        }
    }
}

/// A value scope. The exclusive end also bounds its immediate children.
/// Entering a child advances `next` over the complete subtree. The parent
/// stays suspended until that child has been fully consumed and left.
struct Frame<'s> {
    /// First child not yet entered, or the end of this subtree.
    next: usize,
    /// Exclusive end of this value's validated subtree.
    end: usize,
    /// Operation allowed by the value and the preceding reader calls.
    state: State<'s>,
}

/// A probe can inspect an unread variant without consuming it. All other
/// successful reads either finish the value or select one continuation.
#[derive(Clone, Copy)]
enum State<'s> {
    /// Freshly entered value, including the constructor's initial record.
    Unread(Value<'s>),
    /// The byte count was returned. Only a copy can consume the text.
    Text(&'s [u8]),
    /// Remaining named fields awaiting a matching field request.
    Record(&'s [SchemaField<'static>]),
    /// A field was selected. Enter it before requesting any remaining names.
    Selected(&'s [SchemaField<'static>]),
    /// Sequence elements or a variant's payload, delimited by the subtree end.
    Ordered,
    /// A scalar, copied string or graph reference was consumed.
    Done,
}

impl Frame<'_> {
    /// Empty aggregates still require a successful opening operation.
    fn complete(&self) -> bool {
        self.next == self.end && matches!(self.state, State::Done | State::Ordered | State::Record([]))
    }
}

/// Exclusive native reader for one constructor invocation.
struct Reader<'r, 's, 'context> {
    /// Construction graph holding every live owner and all reader scopes.
    graph: &'r mut Rebuild<'s, 'context>,
    /// Index of this constructor's host-entered record.
    base: usize,
    /// First refusal across all operations and temporary borrows of this reader.
    failure: Option<NcStatus>,
}

impl<'s> Reader<'_, 's, '_> {
    /// A failed scope cannot run a second operation, even after a reborrow.
    fn attempt<R>(&mut self, run: impl FnOnce(&mut Self) -> Result<R, NcStatus>) -> Result<R, NcStatus> {
        if let Some(status) = self.failure {
            return Err(status);
        }
        run(self).map_err(|status| {
            let status = status.normalize_error();
            self.failure = Some(status);
            status
        })
    }

    /// The host opens the initial frame and only the host may remove it.
    fn current(&mut self) -> &mut Frame<'s> {
        self.graph.frames.last_mut().expect("active constructor has a record")
    }

    /// A typed operation may choose a representation only once per scope.
    fn unread(&mut self) -> Result<Value<'s>, NcStatus> {
        match self.current().state {
            State::Unread(value) => Ok(value),
            _ => Err(NC_E_INVALID_ARG),
        }
    }
}

/// Names use full UTF-8 buffers. The selected codec has already resolved
/// physical order to declaration order in the validated document.
fn checked_name(value: NcCopyFromBufferOffset<'_, u8>) -> Result<&str, NcStatus> {
    if value.offset() != 0 {
        return Err(NC_E_INVALID_ARG);
    }
    core::str::from_utf8(value.as_slice()).map_err(|_| NC_E_INVALID_ARG)
}

/// Exact scalar matches avoid narrowing values or accepting a different width.
macro_rules! scalar_reader {
    ($($method:ident -> $ty:ty = $case:ident),* $(,)?) => {$(
        fn $method(&mut self) -> ComResult<$ty, NcStatus> {
            self.attempt(|this| {
                let Value::$case(value) = this.unread()? else {
                    return Err(NC_E_INVALID_ARG);
                };
                this.current().state = State::Done;
                Ok(value)
            }).into()
        }
    )*};
}

impl IDeserializer for Reader<'_, '_, '_> {
    scalar_reader!(
        deserialize_bool -> bool = Bool,
        deserialize_u8 -> u8 = U8, deserialize_u16 -> u16 = U16,
        deserialize_u32 -> u32 = U32, deserialize_u64 -> u64 = U64,
        deserialize_i8 -> i8 = I8, deserialize_i16 -> i16 = I16,
        deserialize_i32 -> i32 = I32, deserialize_i64 -> i64 = I64,
        deserialize_f32 -> f32 = F32, deserialize_f64 -> f64 = F64,
    );

    fn deserialize_unit(&mut self) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            let Value::Unit = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            this.current().state = State::Done;
            Ok(())
        })
        .into()
    }

    fn enter_value(&mut self) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            let parent = this.current();
            if parent.next >= parent.end {
                return Err(NC_E_INVALID_ARG);
            }
            match parent.state {
                State::Selected(rest) => parent.state = State::Record(rest),
                State::Ordered => {}
                _ => return Err(NC_E_INVALID_ARG),
            }
            let index = parent.next;
            let end = this.graph.nodes[index].end;
            this.current().next = end;
            this.graph.enter(index)
        })
        .into()
    }

    fn leave_value(&mut self) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            if this.graph.frames.len() == this.base + 1 || !this.current().complete() {
                return Err(NC_E_INVALID_ARG);
            }
            this.graph.frames.pop();
            Ok(())
        })
        .into()
    }

    fn string_len(&mut self) -> ComResult<u32, NcStatus> {
        self.attempt(|this| {
            let Value::Text { start, len } = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            let bytes = &this.graph.text[start..start + len];
            this.current().state = State::Text(bytes);
            u32::try_from(len).map_err(|_| NC_E_OUT_OF_RANGE)
        })
        .into()
    }

    fn copy_string(&mut self, mut output: NcOutputWriter<'_, u8>) -> ComResult<u32, NcStatus> {
        self.attempt(|this| {
            let State::Text(bytes) = this.current().state else {
                return Err(NC_E_INVALID_ARG);
            };
            if output.offset() != 0 {
                return Err(NC_E_INVALID_ARG);
            }
            output.extend_from_slice(bytes)?;
            this.current().state = State::Done;
            Ok(bytes.len() as u32)
        })
        .into()
    }

    fn read_record(&mut self, maximum: u32) -> ComResult<u32, NcStatus> {
        self.attempt(|this| {
            let Value::Record(fields) = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            if fields.len() > maximum as usize {
                return Err(NC_E_INVALID_ARG);
            }
            this.current().state = State::Record(fields);
            Ok(fields.len() as u32)
        })
        .into()
    }

    fn field(&mut self, name: NcCopyFromBufferOffset<'_, u8>) -> ComResult<bool, NcStatus> {
        self.attempt(|this| {
            let State::Record([field, rest @ ..]) = this.current().state else {
                return Err(NC_E_INVALID_ARG);
            };
            if field.name != checked_name(name)? {
                return Err(NC_E_INVALID_ARG);
            }
            this.current().state = State::Selected(rest);
            Ok(true)
        })
        .into()
    }

    fn read_sequence(&mut self) -> ComResult<u32, NcStatus> {
        self.attempt(|this| {
            let Value::Sequence(count) = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            this.current().state = State::Ordered;
            Ok(count)
        })
        .into()
    }

    fn variant_is(&mut self, index: u32, case: NcCopyFromBufferOffset<'_, u8>, has_payload: bool) -> ComResult<bool, NcStatus> {
        self.attempt(|this| {
            let Value::Variant { ordinal, name, payload } = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            let case = checked_name(case)?;
            if index != ordinal {
                return Ok(false);
            }
            if case != name || has_payload != payload {
                return Err(NC_E_INVALID_ARG);
            }
            this.current().state = State::Ordered;
            Ok(true)
        })
        .into()
    }

    fn read_map(&mut self) -> ComResult<u32, NcStatus> {
        self.attempt(|_| Err(NC_E_INVALID_ARG)).into()
    }

    fn read_option(&mut self) -> ComResult<bool, NcStatus> {
        ComResult::from_fn(|| {
            // Persisted options have tagged cases and require variant_is.
            self.attempt(|_| Err(NC_E_INVALID_ARG))
        })
    }

    fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> ComResult<(), NcStatus> {
        self.attempt(|_| Err(status)).into()
    }

    fn finish(&mut self) -> ComResult<(), NcStatus> {
        self.attempt(|_| Err(NC_E_INVALID_ARG)).into()
    }
}

impl IObjectReader for Reader<'_, '_, '_> {
    fn read_arc(&mut self) -> ComResult<ComArc<IUnknown>, NcStatus> {
        self.attempt(|this| {
            let Value::Arc(index) = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            let owner = this.graph.owners.get(index).ok_or(NC_E_INVALID_ARG)?.try_clone()?;
            this.current().state = State::Done;
            Ok(owner)
        })
        .into()
    }

    fn read_box(&mut self) -> ComResult<ComBox<IUnknown>, NcStatus> {
        self.attempt(|this| {
            let Value::Box(class) = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            let fields = this.current().next;
            let RestoredRoot::Box(owner) = this.graph.construct(class, fields)? else {
                return Err(NC_E_INVALID_ARG);
            };
            // The nested reader consumed the entire child record. The outer
            // constructor receives a single owner and cannot read the record again.
            let frame = this.current();
            frame.next = frame.end;
            frame.state = State::Done;
            Ok(owner)
        })
        .into()
    }

    fn read_weak_into(&mut self, assignment: SharedBorrow<'_, IWeakAssignmentAbi>) -> ComResult<(), NcStatus> {
        self.attempt(|this| {
            let Value::Weak(target) = this.unread()? else {
                return Err(NC_E_INVALID_ARG);
            };
            this.graph.pending.try_reserve(1).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            this.graph.pending.push(PendingWeak {
                target,
                assignment: assignment.try_retain()?,
            });
            this.current().state = State::Done;
            Ok(())
        })
        .into()
    }

    fn construction_context(&mut self) -> ComResult<ComOption<ComArc<IUnknown>>, NcStatus> {
        self.attempt(|this| this.graph.context.as_ref().map(SharedBorrow::try_retain).transpose().map(Into::into))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neocogi_com_sdk::NC_E_CLOSED;

    /// Starts at a single value, below the enclosing constructor record.
    /// No format, class or owner is needed to exercise the read transitions.
    fn with_value(nodes: &[Node<'_>], check: impl FnOnce(&mut Reader<'_, '_, '_>)) {
        let mut graph = Rebuild {
            nodes,
            text: b"abc",
            classes: &[],
            context: None,
            owners: Vec::new(),
            pending: Vec::new(),
            frames: Vec::new(),
        };
        graph.enter(0).unwrap();
        check(&mut Reader {
            graph: &mut graph,
            base: 0,
            failure: None,
        });
    }

    /// One variant carrying a single integer payload.
    fn variant() -> [Node<'static>; 2] {
        [
            Node {
                end: 2,
                value: Value::Variant { ordinal: 1, name: "Some", payload: true },
            },
            Node { end: 2, value: Value::U16(17) },
        ]
    }

    #[test]
    fn variant_probes_preserve_the_payload_until_an_exact_match() {
        with_value(&variant(), |reader| {
            assert_eq!(reader.variant_is(0, text("None"), false), neocogi_com_sdk::ComResult::Ok(false));
            assert_eq!(reader.variant_is(1, text("Some"), true), neocogi_com_sdk::ComResult::Ok(true));
            assert!(!reader.current().complete());
            reader.enter_value().into_result().unwrap();
            assert_eq!(reader.deserialize_u16(), neocogi_com_sdk::ComResult::Ok(17));
            reader.leave_value().into_result().unwrap();
            assert!(reader.current().complete());
            assert_eq!(reader.enter_value(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        });
        for (name, payload) in [("None", true), ("Some", false)] {
            with_value(&variant(), |reader| {
                assert_eq!(reader.variant_is(1, text(name), payload), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
                assert_eq!(reader.variant_is(1, text("Some"), true), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
            });
        }
    }

    #[test]
    fn typed_reader_rejects_wrong_width_and_keeps_the_first_error() {
        with_value(&variant(), |reader| {
            reader.variant_is(1, text("Some"), true).into_result().unwrap();
            reader.enter_value().into_result().unwrap();
            assert_eq!(reader.deserialize_u32(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
            assert_eq!(reader.fail(NC_E_CLOSED, text("ignored")), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
            assert_eq!(reader.deserialize_u16(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
        });
    }

    #[test]
    fn a_pending_string_or_incomplete_child_cannot_be_left() {
        let nodes = [
            Node { end: 2, value: Value::Sequence(1) },
            Node {
                end: 2,
                value: Value::Text { start: 0, len: 3 },
            },
        ];
        for read_length in [false, true] {
            with_value(&nodes, |reader| {
                assert_eq!(reader.read_sequence(), neocogi_com_sdk::ComResult::Ok(1));
                reader.enter_value().into_result().unwrap();
                if read_length {
                    assert_eq!(reader.string_len(), neocogi_com_sdk::ComResult::Ok(3));
                }
                assert_eq!(reader.leave_value(), neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG));
            });
        }
        with_value(&[Node { end: 1, value: Value::Record(&[]) }], |reader| {
            assert_eq!(reader.read_record(0), neocogi_com_sdk::ComResult::Ok(0));
            assert!(reader.current().complete());
            assert_eq!(
                reader.leave_value(),
                neocogi_com_sdk::ComResult::Err(NC_E_INVALID_ARG),
                "only the host may leave the constructor body"
            );
        });
    }
}
