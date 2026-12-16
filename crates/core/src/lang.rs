//! Core types and NCIDL declarations for the bundled generic enums.

/// Selects the structural persistence schema of a bundled enum.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NcInlineEnumSchema {
    /// Zero or one field of the first type parameter.
    Option,
    /// One field of the first or second type parameter, selected by the case.
    Result,
}

/// Declares the Rust representations and the compiler's source from the same cases.
/// The enum's declaration order sets its discriminants in NCIDL and Rust.
macro_rules! language_enums {
    (@template $name:ident<$first:ident $(,$rest:ident)*> { $($case:ident $(($payload:ident))?),+ }) => {
        // Only stringify individual names. The binding witness is independent
        // of how a Rust compiler formats punctuation in a token stream.
        concat!(
            "enum ", stringify!($name), " < ", stringify!($first),
            $(", ", stringify!($rest),)*
            " > { ", $(stringify!($case), $(" (", stringify!($payload), ")",)? ", ",)+ "}",
        )
    };
    (@has_payload $payload:ident) => { true };
    (@has_payload) => { false };
    ($(
        $schema:ident, $tag:ident =>
        $(#[$enum_doc:meta])*
        enum $name:ident<$($parameter:ident),+> {
            $($(#[$case_doc:meta])* $case:ident $(($payload:ident))?),+ $(,)?
        }
    )+) => {
        $(
            /// Discriminants shared by the typed enum and its raw and stream codecs.
            #[doc(hidden)]
            #[repr(i64)]
            pub enum $tag {
                $($(#[$case_doc])* $case,)+
            }

            $(#[$enum_doc])*
            #[repr(C, i64)]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub enum $name<$($parameter),+> {
                $($(#[$case_doc])* $case $(($payload))? = $tag::$case as i64,)+
            }

            impl<$($parameter),+> $name<$($parameter),+> {
                /// Authoritative source bytes for this open template.
                #[doc(hidden)]
                pub const __NC_IDL_TEMPLATE: &'static [u8] =
                    language_enums!(@template $name<$($parameter),+> { $($case $(($payload))?),+ }).as_bytes();

                /// Variant names and payload presence, in declaration order.
                #[doc(hidden)]
                pub const __NC_CASES: &'static [(&'static str, bool)] =
                    &[$((stringify!($case), language_enums!(@has_payload $($payload)?))),+];
            }
        )+

        /// Authoritative bundled generic enum source for the NCIDL compiler.
        #[doc(hidden)]
        pub const __NC_LANG_IDL_SOURCE: &str = concat!($(
            language_enums!(@template $name<$($parameter),+> { $($case $(($payload))?),+ }),
            "\n",
        )+);

        /// Rust name, open template bytes and structural schema for each core binding.
        #[doc(hidden)]
        pub const __NC_LANG_BINDINGS: &[(&str, &[u8], NcInlineEnumSchema)] = &[$(
            (
                stringify!($name),
                language_enums!(@template $name<$($parameter),+> { $($case $(($payload))?),+ }).as_bytes(),
                NcInlineEnumSchema::$schema,
            ),
        )+];
    };
}

include!("../schemas/neocogi/lang.rs");

impl<T> ComOption<T> {
    /// Borrows the selected value without copying its payload.
    pub const fn as_ref(&self) -> ComOption<&T> {
        match self {
            Self::None => ComOption::None,
            Self::Some(value) => ComOption::Some(value),
        }
    }
}

impl<T> From<Option<T>> for ComOption<T> {
    fn from(value: Option<T>) -> Self {
        match value {
            None => Self::None,
            Some(value) => Self::Some(value),
        }
    }
}

impl<T> From<ComOption<T>> for Option<T> {
    fn from(value: ComOption<T>) -> Self {
        match value {
            ComOption::None => None,
            ComOption::Some(value) => Some(value),
        }
    }
}

impl<T, E> ComResult<T, E> {
    /// Runs a fallible Rust operation and returns its exact COM case.
    /// This lets implementations use stable Rust's `?` inside the operation.
    pub fn from_fn(operation: impl FnOnce() -> Result<T, E>) -> Self {
        operation().into()
    }

    /// Moves the selected payload into a Rust `Result` without interpreting it.
    /// A function returning Rust `Result` can use `reply.into_result()?`.
    pub fn into_result(self) -> Result<T, E> {
        self.into()
    }

    /// Borrows the selected success or error payload.
    pub const fn as_ref(&self) -> ComResult<&T, &E> {
        match self {
            Self::Ok(value) => ComResult::Ok(value),
            Self::Err(error) => ComResult::Err(error),
        }
    }
}

impl<T, E> From<Result<T, E>> for ComResult<T, E> {
    fn from(value: Result<T, E>) -> Self {
        match value {
            Ok(value) => Self::Ok(value),
            Err(error) => Self::Err(error),
        }
    }
}

impl<T, E> From<ComResult<T, E>> for Result<T, E> {
    fn from(value: ComResult<T, E>) -> Self {
        match value {
            ComResult::Ok(value) => Ok(value),
            ComResult::Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_source_and_bindings_share_the_declared_cases() {
        let option = __NC_LANG_BINDINGS[0];
        let result = __NC_LANG_BINDINGS[1];
        assert_eq!(option, ("ComOption", ComOption::<u32>::__NC_IDL_TEMPLATE, NcInlineEnumSchema::Option));
        assert_eq!(result, ("ComResult", ComResult::<u32, u16>::__NC_IDL_TEMPLATE, NcInlineEnumSchema::Result));
        assert_eq!(ComOption::<u32>::__NC_CASES, &[("None", false), ("Some", true)]);
        assert_eq!(ComResult::<u32, u16>::__NC_CASES, &[("Ok", true), ("Err", true)]);
        let mut templates = __NC_LANG_IDL_SOURCE.lines().map(str::as_bytes);
        assert_eq!(templates.next(), Some(option.1));
        assert_eq!(templates.next(), Some(result.1));
        assert_eq!(templates.next(), None);
    }

    #[test]
    fn conversions_move_noncopy_values_and_preserve_borrows() {
        let mut byte = 7;
        let option = ComOption::from(Some(&mut byte));
        assert!(matches!(option.as_ref(), ComOption::Some(value) if **value == 7));
        let option: Option<&mut i32> = option.into();
        *option.unwrap() += 1;
        assert_eq!(byte, 8);
        assert_eq!(Option::<u32>::from(ComOption::from(None)), None);

        let result = ComResult::<&mut i32, u16>::from(Ok(&mut byte));
        assert!(matches!(result.as_ref(), ComResult::Ok(value) if **value == 8));
        *result.into_result().unwrap() += 1;

        let result = ComResult::<u16, &mut i32>::from(Err(&mut byte));
        assert!(matches!(result.as_ref(), ComResult::Err(error) if **error == 9));
        *result.into_result().unwrap_err() += 1;
        assert_eq!(byte, 10);
    }

    #[test]
    fn conversion_propagates_the_selected_case_even_for_success_status_as_data() {
        fn increment(value: ComResult<u32, crate::NcStatus>) -> Result<u32, crate::NcStatus> {
            Ok(value.into_result()? + 1)
        }

        assert_eq!(increment(ComResult::Ok(6)), Ok(7));
        assert_eq!(increment(ComResult::Err(crate::NC_E_CLOSED)), Err(crate::NC_E_CLOSED));
        assert_eq!(increment(ComResult::Err(crate::NC_OK)), Err(crate::NC_OK));
    }
}
