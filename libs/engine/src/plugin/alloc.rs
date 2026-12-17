use mu_abi::alloc::{Alloc, Layout};

pub const ALLOC: Alloc = Alloc {
    alloc,
    dealloc,
    alloc_zeroed,
    realloc,
};

unsafe extern "C" fn alloc(layout: Layout) -> *mut u8 {
    unsafe { std::alloc::alloc(layout.into()) }
}

unsafe extern "C" fn dealloc(ptr: *mut u8, layout: Layout) {
    unsafe { std::alloc::dealloc(ptr, layout.into()) }
}

unsafe extern "C" fn alloc_zeroed(layout: Layout) -> *mut u8 {
    unsafe { std::alloc::alloc_zeroed(layout.into()) }
}

unsafe extern "C" fn realloc(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    unsafe { std::alloc::realloc(ptr, layout.into(), new_size) }
}
