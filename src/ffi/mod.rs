// Windows Hypervisor Platform FFI Bindings

pub mod winhvplatformdefs;
pub mod winhvplatform;
pub mod winhvemulation;

#[repr(C)] pub struct HResult(pub u32);