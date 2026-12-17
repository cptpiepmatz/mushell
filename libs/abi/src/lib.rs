//! Minimal shared types for the FFI boundary.
//!
//! Keep this crate dependency-free and restrict boundary types to ABI-safe layouts.

pub mod alloc;
pub mod plugin;
mod string;
pub mod version;

pub use string::String;

#[repr(C)]
pub struct Runtime {
    pub alloc: alloc::Alloc,
}

pub type Init = unsafe extern "C" fn(runtime: Runtime) -> bool;

unsafe extern "C" {
    #[link_name = "mu_init"]
    pub fn init(runtime: Runtime) -> bool;
}
