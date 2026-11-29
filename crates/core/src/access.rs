//! Signed worker permissions used by generated interface bindings.

use crate::NcAbiThreadingMode;

/// A sealed compile-time witness for an interface's signed permissions.
pub trait Mode: Sized + sealed::Sealed + WeakensTo<Self> + 'static {
    /// Matching native passing descriptor value.
    const ABI_THREADING_MODE: NcAbiThreadingMode;
}

/// The source grants every permission required by the target.
pub trait WeakensTo<Target: Mode>: sealed::Sealed {}

/// Grants access on the current thread.
pub struct LocalOnly(core::marker::PhantomData<*mut ()>);

/// Grants both transfer and sharing.
pub struct Shared;

/// Grants moving a unique owner or an exclusive loan.
pub struct SendOnly;

/// Grants using shared access from another thread.
pub struct SyncOnly;

impl Mode for LocalOnly {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::LocalOnly;
}
impl Mode for Shared {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::Shared;
}
impl Mode for SendOnly {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::SendOnly;
}
impl Mode for SyncOnly {
    const ABI_THREADING_MODE: NcAbiThreadingMode = NcAbiThreadingMode::SyncOnly;
}

impl<Source: Mode> WeakensTo<LocalOnly> for Source {}
impl WeakensTo<Shared> for Shared {}
impl WeakensTo<SendOnly> for Shared {}
impl WeakensTo<SyncOnly> for Shared {}
impl WeakensTo<SendOnly> for SendOnly {}
impl WeakensTo<SyncOnly> for SyncOnly {}

mod sealed {
    use super::{LocalOnly, SendOnly, Shared, SyncOnly};

    /// Only SDK witnesses can participate in the signed permission relation.
    pub trait Sealed {}

    impl Sealed for LocalOnly {}
    impl Sealed for Shared {}
    impl Sealed for SendOnly {}
    impl Sealed for SyncOnly {}
}
