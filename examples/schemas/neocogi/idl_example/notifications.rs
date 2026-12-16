//! Domain-specific construction-bound observation, without a generic event system.
use super::{ExampleObjectAbi, Extent, ExtentBinding, ExtentNotification, IExtentObserverAbi};
use neocogi_com_sdk::{ComArc, NcStatus, NcValueRef, ComWeak};
use std::{cell::OnceCell, rc::Rc};

/// One factory-selected observer and its matching weak producer identity.
pub enum ExtentDelivery {
    /// Updates remain ordinary object mutations with no notification allocation.
    Unobserved,
    /// The observer may outlive the producer; its identity owns no producer value.
    Observed {
        /// Shared destination retained at construction.
        observer: ComArc<IExtentObserverAbi>,
        /// Exact concrete source capability; not a generic root projection.
        source: Rc<OnceCell<ComWeak<ExampleObjectAbi>>>,
    },
}
impl ExtentDelivery {
    /// Builds the exact producer and completes its private origin before publication.
    pub fn build(binding: ExtentBinding, make: impl FnOnce(Self) -> ComArc<ExampleObjectAbi>) -> Result<ComArc<ExampleObjectAbi>, NcStatus> {
        match binding {
            ExtentBinding::Unobserved => Ok(make(Self::Unobserved)),
            ExtentBinding::Observed(observer) => {
                let source = Rc::new(OnceCell::new());
                let owner = make(Self::Observed { observer, source: source.clone() });
                assert!(source.set(owner.downgrade()).is_ok(), "new delivery has no origin");
                Ok(owner)
            }
        }
    }
    /// Sends a copied domain fact after the caller commits the new dimensions.
    /// Receiver errors propagate without rolling back producer state.
    pub fn changed(&self, extent: Extent) -> Result<(), NcStatus> {
        match self {
            Self::Unobserved => Ok(()),
            Self::Observed { observer, source } => {
                let notification = ExtentNotification {
                    source: source.get().expect("factory connected delivery before publication").clone(),
                    extent,
                };
                observer.changed(NcValueRef::new(&notification)?).into_result()
            }
        }
    }
}
