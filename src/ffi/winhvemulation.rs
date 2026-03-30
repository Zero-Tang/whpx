// Windows Hypervisor Instruction Emulator APIs

use core::ffi::c_void;

use bitfield_struct::bitfield;

use crate::ffi::{HResult, winhvplatformdefs::{WHvMemoryAccessContext, WHvRegisterName, WHvRegisterValue, WHvTranslateGvaResultCode, WHvX64IoPortAccessContext, WHvX64VpExitContext}};

#[bitfield(u32)] pub struct WHvEmulatorStatus
{
	pub emulation_successful:bool,
	pub internal_emulation_failure:bool,
	pub io_port_callback_failed:bool,
	pub memory_callback_failed:bool,
	pub translate_gva_page_callback_failed:bool,
	pub translate_gva_page_callback_gpa_is_not_aligned:bool,
	pub get_virtual_processor_registers_callback_failed:bool,
	pub set_virtual_processor_registers_callback_failed:bool,
	pub interrupt_caused_intercept:bool,
	pub guest_cannot_be_faulted:bool,
	#[bits(22)] rsvd:u32
}

#[derive(Default, Debug)]
#[repr(C)] pub struct WHvEmulatorMemoryAccessInfo
{
	pub gpa:u64,
	pub direction:bool,
	pub access_size:u8,
	pub data:[u8;8]
}

#[derive(Default, Debug)]
#[repr(C,align(4))] pub struct WHvEmulatorIoAccessInfo
{
	pub direction:bool,
	pub port:u16,
	pub access_size:u16,
	pub data:[u8;4]
}

pub type WHvEmulatorIoPortCallback=unsafe extern "system" fn (context:*const c_void,io_access:*mut WHvEmulatorIoAccessInfo)->HResult;
pub type WHvEmulatorMemoryCallback=unsafe extern "system" fn (context:*const c_void,memory_access:*mut WHvEmulatorMemoryAccessInfo)->HResult;
pub type WHvEmulatorGetVirtualRegisterCallback=unsafe extern "system" fn (context:*const c_void,register_name:*const WHvRegisterName,register_count:u32,register_values:*mut WHvRegisterValue)->HResult;
pub type WHvEmulatorSetVirtualRegisterCallback=unsafe extern "system" fn (context:*const c_void,register_name:*const WHvRegisterName,register_count:u32,register_values:*const WHvRegisterValue)->HResult;
pub type WHvEmulatorTranslateGvaPageCallback=unsafe extern "system" fn (context:*const c_void,gva:u64,translate_flags:u32,result_code:*mut WHvTranslateGvaResultCode,gpa:*mut u64)->HResult;

#[derive(Default, Debug, Clone)]
#[repr(C)] pub struct WHvEmulatorCallbacks
{
	pub size:u32,
	pub reserved:u32,
	pub io_port_callback:Option<WHvEmulatorIoPortCallback>,
	pub memory_callback:Option<WHvEmulatorMemoryCallback>,
	pub get_virtual_register_callback:Option<WHvEmulatorGetVirtualRegisterCallback>,
	pub set_virtual_register_callback:Option<WHvEmulatorSetVirtualRegisterCallback>,
	pub translate_gva_page_callback:Option<WHvEmulatorTranslateGvaPageCallback>
}

#[derive(Default, Debug, Clone, Copy)]
#[repr(C)] pub struct WHvEmulatorHandle(*mut c_void);

pub type WHvEmulatorCreateEmulator=unsafe extern "system" fn (callbacks:*const WHvEmulatorCallbacks,emulator:*mut WHvEmulatorHandle)->HResult;
pub type WHvEmulatorDestroyEmulator=unsafe extern "system" fn (emulator:WHvEmulatorHandle)->HResult;
pub type WHvEmulatorTryIoEmulation=unsafe extern "system" fn (emulator:WHvEmulatorHandle,context:*const c_void,vp_context:*const WHvX64VpExitContext,io_context:*const WHvX64IoPortAccessContext,emulator_status:*mut WHvEmulatorStatus)->HResult;
pub type WHvEmulatorTryMmioEmulation=unsafe extern "system" fn (emulator:WHvEmulatorHandle,context:*const c_void,vp_context:*const WHvX64VpExitContext,mmio_context:*const WHvMemoryAccessContext,emulator_status:*mut WHvEmulatorStatus)->HResult;
