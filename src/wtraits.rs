
pub use std::borrow::Cow;
pub use std::fmt;
pub use std::path::PathBuf;

/// External borrowed form; inputs are generally of tyep AsRef<Xstr>
pub type Xstr = super::Xstr;

/// Working form of the input
///
/// Usually converted from `AsRef<Xstr)`.
/// This is different from `Wstr` because it might need to have copied the input,
/// in which case the working `Wstr` need to borrow from it.
///
/// Either `Wstr`, or something which derefs to it
pub type WInput<'s> = super::WInput<'s>;

/// Working purely-borrowed form
pub type Wstr = super::Wstr;

/// Output accumulator
///
/// This is awkward to read through again - but we generally only want to scan things once.
pub type OString = super::OString;

/// Owned version of Xstr
pub(crate) type XString = <Xstr as ToOwned>::Owned;

/// Owned version of Wstr
pub(crate) type WString = <Wstr as ToOwned>::Owned;

/// Extra methods (and requirements) on `Xstr` and `XString`
pub(crate) trait XstrCommon: AsRefXstrCommon where str: AsRef<Self>, PathBuf: PathBufExt {
    fn from_str(s: &str) -> &Self { s.as_ref() }
}

pub(crate) trait AsRefXstrCommon {
    /// Convert an input string into our working (possibly buffered) form
    fn into_winput(&self) -> WInput;

    /// Convert an unmodified input string back into the public output type
    fn into_ocow(&self) -> Cow<'_, Xstr>;
}

pub(crate) trait PathBufExt {
    /// Converts a `PathBuf` into an `XString` (input string type), if possible
    ///
    /// Our input string type might not be able to represent a non-Unicode path.
    /// In that case, this function returns `None`.
    fn hopefully_into_xstring(self) -> Option<XString>;
}

/// Extra methods (and requirements) on `Wstr`
pub(crate) trait WstrCommon: where for <'s> &'s Self: WstrRefCommon {
    /// Turn something which might be ` derefs to a `Wstr` into a `Wstr`
    ///
    /// We want this at call sites that have `Winput`, which don't otherwise know whether to deref.
    fn as_wstr(&self) -> &Self { self }

    /// Get this bit of the input as a plain string, if it is Unicode
    ///
    /// Used for variable name lookups.  Our variable lookup API passes Unicode variable names
    /// to the caller.  (Any non-Unicode we find is therefore, by definition, an undefined variable).
    fn as_str(&self) -> Option<&str>;

    /// Length, in a form suitable for slicing
    fn len(&self) -> usize;

    /// Write this input string in a possibly-lossy way, for use in error messages
    fn display_possibly_lossy(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

pub(crate) trait WstrRefCommon {
    type Chars: Iterator<Item=char> + CharsCommon;

    /// Iterate over, roughly, characters
    ///
    /// This is not guaranteed to work very well in the presence of non-Unicode input,
    /// or strange encodings.
    ///
    /// The properties we rely on are:
    ///
    ///  * Where the input contains ASCII characters `$` `{` `}` `~` `/` `\\`,
    ///    they come out of the iterator in the right place.
    ///
    ///  * Where the input contains characters that are found in variable names the user
    ///    wants to substitute, they come out properly in the right place,
    ///    and they are recognised as Unicode letters.
    ///
    ///  * The return value from `wstr_len` can be used in slicing calculations.
    fn chars_approx(self) -> Self::Chars;
}

pub(crate) trait CharsCommon {
    fn wstr_len(&self) -> usize;
}

/// Extra methods on `OString`
pub(crate) trait OStringCommon {
    /// Append a plain `str` (used for literal text)
    fn push_str(&mut self, x: &str);

    /// Append a `Wstr` (used for copying through pieces of the input)
    fn push_wstr(&mut self, x: &Wstr);

    /// Append an `Xstr` (used for copying through variable lookup results)
    fn push_xstr(&mut self, x: &Xstr);

    /// Convert an output string we have been accumulating into the public output type
    fn into_ocow(self) -> Cow<'static, Xstr>;
}
