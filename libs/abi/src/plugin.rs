use std::ffi::CString;

use crate::version::Version;

#[repr(C)]
pub struct Plugin {
    pub name: CString,
    pub description: CString,
    pub version: Version,
}