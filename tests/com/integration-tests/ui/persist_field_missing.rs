//! Missing persistence support must fail even for uninhabited field occurrences.
use neocogi_com_sdk::{ComWeak, IUnknown, Persisted, com_object};

// Rust 1.85 can merge repeated trait errors for the same type. Give each
// occurrence its own missing bound so we can check every primary field span.
struct Missing;
struct MissingInAlias;
struct MissingInArray;
struct MissingInTuple;
struct MissingInResult;
type Alias = Vec<Option<MissingInAlias>>;

#[com_object]
struct Owner {
    direct: Missing,
    alias: Alias,
    empty: [MissingInArray; 0],
    weak: ComWeak<IUnknown>,
}

#[derive(Persisted)]
enum Choice {
    Active,
    Inactive(MissingInTuple),
    Other { failure: Result<u32, MissingInResult> },
}

struct NoDefault;
#[com_object]
struct Unfinished {
    #[com_persist(skip)]
    skipped: NoDefault,
}

fn main() {}
