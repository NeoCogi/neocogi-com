use neocogi_com_sdk::{ComResult, ComValue, ComArc, ComOption, ComRef, IUnknown, NC_E_INVALID_TAG, NcStatus, com_object};

// Contract identity and wire codecs are compiled from examples/schemas/nc/examples/tree.ncidl.
#[allow(dead_code, unused_imports)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/example_tree.rs"));
}
use bindings::*;

#[com_object(interfaces(IElement))]
pub struct Element {
    kind: NodeKind,
    children: Vec<ComArc<IElementAbi>>,
}

impl Element {
    fn create_element(kind: NodeKind, children: Vec<ComArc<IElementAbi>>) -> ComArc<IElementAbi> {
        let unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(Self { kind, children });
        unknown.query::<IElementAbi>().expect("Element exposes IElement")
    }
}

impl IElement for Element {
    fn kind(&self) -> ComResult<NodeKind, NcStatus> {
        ComResult::Ok(self.kind)
    }

    fn child_count(&self) -> i32 {
        self.children.len() as i32
    }

    fn first_child(&self) -> ComOption<ComRef<'_, IElementAbi>> {
        self.children.first().map(ComArc::as_com_ref).into()
    }
}

#[com_object(interfaces(IDocument))]
pub struct Document {
    root: ComArc<IElementAbi>,
}

impl Document {
    fn create_document(root: ComArc<IElementAbi>) -> ComArc<IDocumentAbi> {
        let unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(Self { root });
        unknown.query::<IDocumentAbi>().expect("Document exposes IDocument")
    }
}

impl IDocument for Document {
    fn root_kind(&self) -> ComResult<NodeKind, NcStatus> {
        self.root.kind()
    }

    fn root_child_count(&self) -> i32 {
        self.root.child_count()
    }
}

fn main() -> Result<(), NcStatus> {
    let button = Element::create_element(NodeKind::Button, Vec::new());
    let span = Element::create_element(NodeKind::Span, Vec::new());
    let body = Element::create_element(NodeKind::Body, vec![button.clone(), span.clone()]);
    let document = Document::create_document(body.clone());

    println!("document root kind = {:?}", document.root_kind().into_result()?);
    println!("document root child count = {}", document.root_child_count());
    let first = Option::<ComRef<'_, IElementAbi>>::from(body.first_child()).expect("body holds a button");
    assert!(first.same_object(button.as_com_ref()));
    println!("body first child kind = {:?}", first.kind().into_result()?);
    println!("button child count = {}", button.child_count());
    assert!(matches!(button.first_child(), ComOption::None));

    let body_unknown = body.query::<IUnknown>()?;
    println!("body as IUnknown: {body_unknown:?}");

    let body_again = body_unknown.query::<IElementAbi>()?;
    println!("IUnknown -> IElementAbi kind = {:?}", body_again.kind().into_result()?);

    let future_kind = NodeKind::from_raw(99);
    let future_parent = Element::create_element(NodeKind::Body, vec![Element::create_element(future_kind, Vec::new())]);
    let future_child = Option::<ComRef<'_, IElementAbi>>::from(future_parent.first_child()).expect("the borrow is present regardless of its kind");
    assert_eq!(future_child.kind(), ComResult::Err(NC_E_INVALID_TAG));
    println!("future node kind {} is known? {}", future_kind.raw(), future_kind.is_known());

    let mutation = TreeMutation::AttributeChanged { element: 42, name_id: 7 };
    let (wire, _storage) = mutation.encode_value(&mut Default::default())?;
    println!("mutation wire tag = {}", wire.tag);
    // SAFETY: the checked encoder supplied this self-contained raw value.
    let decoded = unsafe { TreeMutation::decode_value(&wire, &mut Default::default()) }?;
    println!("mutation round trip = {decoded:?}");

    let _ = NodeKind::Document;
    Ok(())
}
