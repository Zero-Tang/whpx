// Windows Hypervisor Platform FFI Bindings

use core::ffi::c_void;

pub mod winhvplatformdefs;
pub mod winhvplatform;
pub mod winhvemulation;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(C)] pub struct HResult(pub u32);

impl HResult
{
	pub const S_OK:Self=Self(0x00000000);
	pub const E_NOTIMPL:Self=Self(0x80004001);
	pub const E_FAIL:Self=Self(0x80004005);
}

unsafe extern "system"
{
	fn LoadLibraryA(image_name:*const i8)->*mut c_void;
	fn GetProcAddress(image_base:*mut c_void,procedure_name:*const i8)->*const c_void;
	pub(super) fn GetLastError()->u32;
	pub(super) fn VirtualAlloc(address:*mut c_void,size:usize,allocation_type:u32,protect:u32)->*mut c_void;
	pub(super) fn VirtualFree(address:*mut c_void,size:usize,free_type:u32)->bool;
}

pub(super) const MEM_COMMIT:u32=0x1000;
pub(super) const MEM_RELEASE:u32=0x8000;
pub(super) const PAGE_READWRITE:u32=0x4;

// Binding helpers
macro_rules! whv_binding
{
	($static_name:ident,$type_name:ident,$default_name:ident,$sig:tt) =>
	{
		pub type $type_name=unsafe extern "system" fn $sig->HResult;
		pub(super) static mut $static_name:$type_name=$default_name;
		#[allow(unused_variables)]
		unsafe extern "system" fn $default_name $sig -> HResult
		{
			HResult::E_NOTIMPL
		}
	};
}

// Export macro to self.
use whv_binding;

/// Initializes Bindings to Windows Hypervisor Platform APIs and Windows Hypervisor Instruction Emulation APIs.
/// 
/// This is the fundamental initialization routine that you must call before using any functionality of this crate.
pub fn init_bindings()
{
	winhvemulation::init_bindings();
	winhvplatform::init_bindings();
}
