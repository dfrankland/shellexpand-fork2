
#![allow(dead_code)]

#[path="wtraits.rs"]
pub mod wtraits;
use wtraits::*;

#[path="funcs.rs"]
pub mod funcs;

pub type Xstr = str;

pub type WInput<'x> = &'x str;

pub type Wstr = str;

pub type OString = String;

/// Extra requirements on `Xstr`
impl XstrCommon for str {
}

impl<S: AsRef<str> + ?Sized> AsRefXstrCommon for S {
    fn into_winput(&self) -> &str { self.as_ref() }
    fn into_ocow(&self) -> Cow<'_, str> { self.as_ref().into() }
}

impl WstrCommon for str {
    fn as_str(&self) -> Option<&str> { Some(self) }
}

impl<'s> WstrRefCommon for &'s str {
}

impl OStringCommon for String {
    fn push_str(&mut self, x: &str) { self.push_str(x) }
    fn push_wstr(&mut self, x: &str) { self.push_str(x) }
    fn push_xstr(&mut self, x: &str) { self.push_str(x) }
    fn into_ocow(self) -> Cow<'static, str> { self.into() }
}

impl PathBufExt for PathBuf {
    fn hopefully_into_xstring(self) -> Option<String> {
        self.into_os_string().into_string().ok()
    }
}
