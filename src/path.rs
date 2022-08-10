
#![allow(dead_code)]
#![allow(unused_imports)]

use std::ffi::OsString;
use std::path::Path;

use bstr::ByteSlice as _;

#[path="wtraits.rs"]
pub(crate) mod wtraits;
use wtraits::*;

// We will include funcs again here.  But we can't do that until all the varying
// pieces are in place, and it has been taught to use them all.
//#[path="funcs.rs"]
//pub(crate) mod funcs;
//pub use funcs::*;

use os_str_bytes::RawOsStr;

type Xstr = std::path::Path;

pub(crate) type WInput<'x> = Cow<'x, RawOsStr>;

pub(crate) type Wstr = RawOsStr;

pub(crate) type OString = OsString;

impl XstrCommon for Path {
}

impl<P: AsRef<Path> + ?Sized> AsRefXstrCommon for P {
}

impl WstrCommon for RawOsStr {
}

impl<'s> WstrRefCommon for &'s RawOsStr {
}

impl OStringCommon for OsString {
}

impl PathBufExt for PathBuf {
}
