//! Type aliases and trait definitions for internal traits - **instantiated twice**
//!
//! Like `funcs`, this is instantiated twice, as
//! [`crate::strings::wtraits`] and [`crate::path::wtraits`].
//!
//! He type aliases, and even traits, here,
//! are all different, in the two contexts.

pub(crate) use std::borrow::Cow;
pub(crate) use std::fmt;
pub(crate) use std::path::PathBuf;

/// External borrowed form; inputs are generally of type `AsRef<Xstr>`
///
/// `str` for strings; [`Path`](std::path::Path) for paths.
pub(crate) type Xstr = super::Xstr;

/// Working, possibly-owned, form of the input
///
/// Usually converted from `AsRef<`[`Xstr`]`>`,
/// using [`.into_winput()`](AsRefXstrCommon::into_winput).
///
/// For strings, this is simply `&'s str`; 
///
/// For paths, it can be necessary to copy-convert the input to a new owned form,
/// namely `Cow<'s, RawOsStr>`.
/// That's what this type is.
pub(crate) type WInput<'s> = super::WInput<'s>;

/// Working, definitely-borrowed, form of the input
///
/// Most input-processing, such as slicing up the input, is done with this type.
///
/// `str` for strings, `RawOsStr` for paths.
pub(crate) type Wstr = super::Wstr;

/// Output accumulator (owned)
///
/// As we process input chunks, we add them to this.
///
/// This type doesn't provide an easy way to rescan it again -
/// but we generally only want to scan things once.
///
/// `String`, or [`OsString`](std::ffi::OsString).
pub(crate) type OString = super::OString;

/// Owned version of Xstr
///
/// `String`, or `PathBuf`.
///
/// Currently used only as the return value from `home_dir()`.
pub(crate) type XString = <Xstr as ToOwned>::Owned;

/// Owned version of Wstr
///
/// `String` or `Restring`.
///
/// Currently used only for the variable name in  `home_dir()`.
///
/// XXX should not exist since we don't want RawOsString in our public API
pub(crate) type WString = <Wstr as ToOwned>::Owned;

/// Extra bounds on [`Xstr`] (and hence, restrictions on [`XString`])
///
/// This is implemented only for the single type `Xstr` (ie, for `str`, or `Path`).
///
/// The bound `str: AsRef<self>`
/// ensures that we can cheaply borrow a normal string as an `Xstr`.
///
/// The bound `PathBuf: `[`PathBufExt`]
/// ensures that `Pathbuf.`[`hopefully_into_xstring()`](PathBufExt::hopefully_into_xstring) is available -
/// ie, that you can try to obtain an `XString` from a `PathBuf`,
/// which is relevant for home directories and tilde substitution.
pub(crate) trait XstrCommon: AsRefXstrCommon where str: AsRef<Self>, PathBuf: PathBufExt {
}

/// Extra methods on `AsRef<`[`Xstr`]`>`
///
/// This is implemented for `S: AsRef<Xstr>`
/// (separately for the two versions of `Xstr`).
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
