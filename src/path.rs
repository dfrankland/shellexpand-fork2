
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
    fn into_winput(&self) -> Cow<'_, RawOsStr> { RawOsStr::new(self.as_ref().as_os_str()) }
    fn into_ocow(&self) -> Cow<'_, Path> { self.as_ref().into() }
}

impl WstrCommon for RawOsStr {
    fn as_str(&self) -> Option<&str> { self.to_str() }
}

impl<'s> WstrRefCommon for &'s RawOsStr {
}

impl OStringCommon for OsString {
    fn push_str(&mut self, x: &str) { self.push(x) }
    fn push_wstr(&mut self, x: &RawOsStr) { self.push(x.to_os_str()) }
    fn push_xstr(&mut self, x: &Path) { self.push(x.as_os_str()) }
    fn into_ocow(self) -> Cow<'static, Path> { PathBuf::from(self).into() }
}

impl PathBufExt for PathBuf {
    fn hopefully_into_xstring(self) -> Option<PathBuf> { Some(self) }
}
