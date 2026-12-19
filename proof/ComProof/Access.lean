import Std

namespace ComProof.Borrow

/-- Shared authority permits shared receiver methods, including interior mutation.
Exclusive authority also permits whole-value mutable receiver methods. -/
inductive Access where
  | shared
  | exclusive
  deriving DecidableEq, Repr

/-- Independent evidence for exclusive transfer and shared use on another thread. -/
structure Threading where
  /-- The implementation's value and applicable destruction can move to another thread. -/
  send : Bool
  /-- The implementation permits a shared reference to be used from another thread. -/
  sync : Bool
  deriving DecidableEq, Repr

end ComProof.Borrow
