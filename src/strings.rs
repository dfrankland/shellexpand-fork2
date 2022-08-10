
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
}

impl WstrCommon for str {
}

impl<'s> WstrRefCommon for &'s str {
}

impl OStringCommon for String {
}

impl PathBufExt for PathBuf {
}
