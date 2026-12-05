#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(env!("NC_COM_TEST_CONTRACTS"));
}
use neocogi_com_sdk::{ComBox, ComMut, ComArc, ComRef, NcStatus};

extern crate self as fixture_ui_interface_inherited_lookup;
test_contracts::ui_interface_inherited_lookup!();

/// Type-checks every canonical call shape without importing an extension trait.
fn call_owned_and_borrowed(
    mut owned: ComBox<IDerivedLookupAbi>,
    mut borrowed: ComMut<'_, IDerivedLookupAbi>,
    source: ComRef<'_, IBaseLookupAbi>,
) -> Result<ComArc<IBaseLookupAbi>, NcStatus> {
    // `ComBox` provides the derived wrapper, whose Deref chain supplies the base
    // method before the local mutable method is selected.
    let owned_value = owned.value()?;
    owned.set_value(owned_value)?;

    // Both borrows use the same wrapper hierarchy and handle method lookup.
    let borrowed_value = borrowed.as_com_ref().value()?;
    borrowed.set_value(borrowed_value)?;
    // The final call covers checked borrowed arguments and owned COM returns.
    borrowed.echo(source)
}

/// Compile-test entry point; this fixture is validated by type checking.
fn main() {}
