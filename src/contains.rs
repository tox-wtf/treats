//! The [`Contains`] convenience trait for [`Option`]s and [`Result`]s

pub trait Contains<T> {
    fn contains<U>(&self, value: &U) -> bool
    where
        T: PartialEq<U>;
}

impl<T> Contains<T> for Option<T> {
    /// Checks if this option is `Some(value)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use treats::Contains;
    ///
    /// fn contrivance() {
    ///     let x: Option<u8> = Some(42);
    ///
    ///     assert! { x.contains(&42) }
    ///     assert! { !x.contains(&32) }
    ///
    ///     let x: Option<u8> = None;
    ///
    ///     assert! { !x.contains(&42) }
    /// }
    /// ```
    #[inline]
    fn contains<U>(&self, value: &U) -> bool
    where
        T: PartialEq<U>,
    {
        self.as_ref().is_some_and(|v| v == value)
    }
}

impl<T, E> Contains<T> for Result<T, E> {
    /// Checks if this option is `Some(value)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use treats::Contains;
    ///
    /// fn contrivance() {
    ///     let x: Result<u8, ()> = Ok(42);
    ///
    ///     assert! { x.contains(&42) }
    ///     assert! { !x.contains(&32) }
    ///
    ///     let x: Result<u8, ()> = Err(());
    ///
    ///     assert! { !x.contains(&42) }
    /// }
    /// ```
    #[inline]
    fn contains<U>(&self, value: &U) -> bool
    where
        T: PartialEq<U>,
    {
        self.as_ref().is_ok_and(|v| v == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_contains() {
        let x = Some(42);

        assert! { x.contains(&42) }
        assert! { !x.contains(&32) }

        let x: Option<u8> = None;

        assert! { !x.contains(&42) }
    }

    #[test]
    fn result_contains() {
        let x: Result<u8, ()> = Ok(42);

        assert! { x.contains(&42) }
        assert! { !x.contains(&32) }

        let x: Result<u8, ()> = Err(());

        assert! { !x.contains(&42) }
    }
}
