//! Either derive must diagnose ignored helpers at their source, even when used together.
use neocogi_com_sdk::{ComDeserialize, ComSerialize};

#[derive(ComSerialize, ComDeserialize)]
struct Settings {
    #[com_deserialize(rename = "old_gain")]
    gain: u8,
    #[com_deserialize(default)]
    enabled: bool,
}

#[derive(ComSerialize)]
struct WriteOnly(#[com_deserialize(default)] bool);

#[derive(ComDeserialize)]
struct ReadOnly {
    #[r#com_deserialize(default)]
    enabled: bool,
}

#[derive(ComSerialize)]
enum WriteMode {
    #[com_deserialize(rename_all = "snake_case")]
    FastMode {
        #[com_deserialize(rename = "samples")]
        count: u8,
    },
}

#[derive(ComDeserialize)]
enum ReadMode {
    #[com_deserialize(default)]
    Slow,
    Fast(#[com_deserialize(default)] u8),
}

#[derive(ComSerialize, ComDeserialize)]
enum Mode {
    #[com_deserialize(rename = "fast")]
    Fast(#[com_deserialize(default)] u8),
}

#[derive(ComSerialize)]
#[com_deserialize(default)]
struct Tuple(u8);

#[derive(ComSerialize)]
#[com_deserialize(default)]
struct Unit;

#[derive(ComDeserialize)]
#[com_deserialize(default)]
struct Pair(u8, u8);

#[derive(ComSerialize, ComDeserialize)]
#[com_deserialize(default)]
enum Choice {
    First,
}

#[derive(ComDeserialize, Default)]
#[com_deserialize(default)]
#[r#com_deserialize(default)]
struct Duplicate {
    count: u8,
}

#[derive(ComSerialize)]
#[com_deserialize()]
struct EmptyOption(u8);

#[derive(ComDeserialize, Default)]
#[com_deserialize(default)]
#[com_deserialize()]
struct ExtraEmptyOption {
    count: u8,
}

fn main() {}
