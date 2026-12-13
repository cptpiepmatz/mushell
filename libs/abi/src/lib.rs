//! Minimal shared types for the FFI boundary.
//!
//! Keep this crate dependency-free and restrict boundary types to ABI-safe layouts.

use std::ffi::CStr;

pub mod alloc;

#[repr(C)]
pub struct Version {
    major: usize,
    minor: usize,
    patch: usize,
    pre: &'static CStr
}

include!(concat!(env!("OUT_DIR"), "/version.rs"));

#[repr(C)]
pub struct Runtime {
    pub alloc: alloc::Alloc,
}

pub type Init = unsafe extern "C" fn(runtime: Runtime) -> bool;

unsafe extern "C" {
    #[link_name = "mu_init"]
    pub fn init(runtime: Runtime) -> bool;
}
