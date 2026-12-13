pub mod alloc;

pub fn runtime() -> mu_abi::Runtime {
    mu_abi::Runtime {
        alloc: alloc::ALLOC,
    }
}
