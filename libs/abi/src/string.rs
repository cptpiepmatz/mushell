use std::fmt;
use std::mem::ManuallyDrop;
use std::ops::Deref;

/// An owned UTF-8 string with a C-compatible layout.
///
/// Conversions transfer the allocation without copying. When transferred across
/// the plugin boundary, both sides must use the shared runtime allocator so the
/// allocation is released by the same allocator that created it.
#[repr(C)]
pub struct String {
    ptr: *mut u8,
    len: usize,
    capacity: usize,
}

impl Clone for String {
    fn clone(&self) -> Self {
        self.deref().to_owned().into()
    }
}

impl Default for String {
    fn default() -> Self {
        std::string::String::new().into()
    }
}

impl fmt::Debug for String {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.deref(), f)
    }
}

impl PartialEq for String {
    fn eq(&self, other: &Self) -> bool {
        self.deref() == other.deref()
    }
}

impl Eq for String {}

impl From<std::string::String> for String {
    fn from(value: std::string::String) -> Self {
        let (ptr, len, capacity) = value.into_raw_parts();
        Self { ptr, len, capacity }
    }
}

impl From<String> for std::string::String {
    fn from(value: String) -> Self {
        let value = ManuallyDrop::new(value);
        // SAFETY: private fields preserve the original string's allocation and UTF-8;
        // ManuallyDrop prevents the ABI string from releasing the transferred allocation
        unsafe { Self::from_raw_parts(value.ptr, value.len, value.capacity) }
    }
}

impl Deref for String {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        // SAFETY: the fields originate from an owned string and remain unchanged;
        // its initialized bytes are valid UTF-8 and stay alive for this borrow
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.ptr, self.len)) }
    }
}

impl Drop for String {
    fn drop(&mut self) {
        // SAFETY: private fields preserve the original allocation and UTF-8;
        // reconstructing its sole owner releases the allocation exactly once
        drop(unsafe { std::string::String::from_raw_parts(self.ptr, self.len, self.capacity) });
    }
}
