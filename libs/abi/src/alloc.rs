pub type AllocFn = unsafe extern "C" fn(layout: Layout) -> *mut u8;
pub type DeallocFn = unsafe extern "C" fn(ptr: *mut u8, layout: Layout);
pub type AllocZeroedFn = unsafe extern "C" fn(layout: Layout) -> *mut u8;
pub type ReallocFn = unsafe extern "C" fn(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Alloc {
    pub alloc: AllocFn,
    pub dealloc: DeallocFn,
    pub alloc_zeroed: AllocZeroedFn,
    pub realloc: ReallocFn,
}

#[repr(C)]
pub struct Layout {
    size: usize,
    align: usize,
}

impl From<std::alloc::Layout> for Layout {
    fn from(layout: std::alloc::Layout) -> Self {
        Self {
            size: layout.size(),
            align: layout.align(),
        }
    }
}

impl From<Layout> for std::alloc::Layout {
    fn from(layout: Layout) -> Self {
        // SAFETY: `Layout` is only constructed from a valid `std::alloc::Layout`,
        // and its size and alignment are never modified.
        unsafe { std::alloc::Layout::from_size_align_unchecked(layout.size, layout.align) }
    }
}
