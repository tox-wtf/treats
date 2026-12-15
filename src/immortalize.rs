//! The [`Immmortalize`] convenience trait for strings.

#[cfg(not(feature = "std"))]
extern crate alloc;
#[cfg(not(feature = "std"))]
use alloc::{borrow::Cow, boxed::Box, string::String};
#[cfg(feature = "std")]
use std::borrow::Cow;

pub trait Immortalize {
    fn immortalize(self) -> &'static str;
}

macro_rules! impl_immortalize_str {
    ($($t:ty),* $(,)?) => {
        $(
            impl Immortalize for $t {
                /// Immortalize a string.
                ///
                /// # Examples
                /// ```
                /// use treats::Immortalize;
                ///
                /// fn get_log_level() -> &'static str {
                ///     std::env::var("LOG_LEVEL")
                ///         .ok()
                ///         .map(String::immortalize)
                ///         .or(option_env!("DEFAULT_LOG_LEVEL"))
                ///         .unwrap_or("info")
                /// }
                /// ```
                #[inline]
                fn immortalize(self) -> &'static str {
                    Box::leak(Box::<str>::from(self))
                }
            }
        )*
    };
}

impl_immortalize_str!(String, &str, Box<str>, Cow<'_, str>);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immortalize_outlives_scope() {
        let eternal;

        {
            let s = String::from("hi");
            eternal = s.immortalize();
        }

        // not destroyed by the scope ending
        assert_eq! { eternal, "hi" }
    }
}
