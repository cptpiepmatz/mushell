use std::alloc::GlobalAlloc;

pub struct ModuleAlloc;

unsafe impl GlobalAlloc for ModuleAlloc {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        match crate::RUNTIME.get() {
            Some(runtime) => unsafe { (runtime.alloc.alloc)(layout.into()) },
            None => std::ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        match crate::RUNTIME.get() {
            Some(runtime) => unsafe { (runtime.alloc.dealloc)(ptr, layout.into()) },
            None => std::process::abort(),
        }
    }

    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        match crate::RUNTIME.get() {
            Some(runtime) => unsafe { (runtime.alloc.alloc_zeroed)(layout.into()) },
            None => std::ptr::null_mut(),
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        match crate::RUNTIME.get() {
            Some(runtime) => unsafe { (runtime.alloc.realloc)(ptr, layout.into(), new_size) },
            None => std::ptr::null_mut(),
        }
    }
}
