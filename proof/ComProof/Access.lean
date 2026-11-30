import Std

namespace ComProof.Borrow

/-- Shared authority permits shared receiver methods, including interior mutation.
Exclusive authority also permits whole-value mutable receiver methods. -/
inductive Access where
  | shared
  | exclusive
  deriving DecidableEq, Repr

end ComProof.Borrow
