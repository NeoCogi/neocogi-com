//! Missing persistence support must fail even for uninhabited field occurrences.
use neocogi_com_sdk::{ComWeak, IUnknown, Persisted, com_object};

struct Missing;
type Alias = Vec<Option<Missing>>;

#[com_object]
struct Owner {
    direct: Missing,
    alias: Alias,
    empty: [Missing; 0],
    weak: ComWeak<IUnknown>,
}

#[derive(Persisted)]
enum Choice {
    Active,
    Inactive(Missing),
    Other { failure: Result<u32, Missing> },
}

struct NoDefault;
#[com_object]
struct Unfinished {
    #[com_persist(skip)]
    skipped: NoDefault,
}

fn main() {}
