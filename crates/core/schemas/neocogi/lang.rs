language_enums! {
    Option, ComOptionTag =>
    /// An optional COM value. The selected payload follows its own passing contract.
    enum ComOption<T> {
        /// No value is present.
        None,
        /// Contains the present value.
        Some(T),
    }

    Result, ComResultTag =>
    /// A COM value with separate success and application error cases.
    /// The outer COM call status independently reports whether this value was delivered.
    #[must_use = "a ComResult may contain an error that must be handled"]
    enum ComResult<T, E> {
        /// Contains the successful result.
        Ok(T),
        /// Contains the application error value.
        Err(E),
    }
}
