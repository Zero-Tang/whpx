// Windows Hypervisor Platform

use core::{mem::MaybeUninit, ptr::null_mut};

use bitfield_struct::bitfield;
use paste::paste;

use crate::ffi::{winhvplatform::get_capability, winhvplatformdefs::*};

#[bitfield(u64)] struct PresentFields
{
	x64_msr_exit_bitmap:bool,
	gpa_range_population_flags:bool,
	scheduler_features:bool,
	processor_xsave_features:bool,
	processor_clock_frequency:bool,
	interrupt_clock_frequency:bool,
	processor_feature_banks:bool,
	processor_frequency_cap:bool,
	processor_perfmon_features:bool,
	physical_address_width:bool,
	#[bits(54)] rsvd:u64
}

/// # `HypervisorCapabilities` Structure
/// This structure lists all available WHPX features known by this crate. \
/// Invoke `HypervisorCapabilities::get()` method to obtain a copy of this structure.
#[derive(Debug, Default)]
pub struct HypervisorCapabilities
{
	present_fields:PresentFields,
	pub features:WHvCapabilityFeatures,
	pub extended_vm_exits:WHvExtendedVmExits,
	#[cfg(target_arch="x86_64")]
	pub exception_bitmap:WHvExceptionBitmap,
	#[cfg(target_arch="x86_64")]
	x64_msr_exit_bitmap:WHvX64MsrExitBitmap,
	gpa_range_population_flags:WHvAdviseGpaRangePopulateFlag,
	scheduler_features:WHvSchedulerFeatures,
	pub vendor_id:WHvProcessorVendor,
	#[cfg(target_arch="x86_64")]
	pub processor_features:WHvX64ProcessorFeatures,
	pub clflush_size:u8,
	#[cfg(target_arch="x86_64")]
	processor_xsave_features:WHvProcessorXsaveFeatures,
	processor_feature_banks:WHvProcessorFeatureBanks,
	processor_clock_frequency:u64,
	#[cfg(target_arch="x86_64")]
	interrupt_clock_frequency:u64,
	processor_frequency_cap:WHvCapabilityProcessorFrequencyCap,
	#[cfg(target_arch="x86_64")]
	processor_perfmon_features:WHvProcessorPerfmonFeatures,
	physical_address_width:u32
}

macro_rules! define_cap_fn
{
	($name:tt,$type:ty)=>
	{
		paste!
		{
			pub fn [<get_ $name:lower>](&self)->Option<$type>
			{
				if self.present_fields.$name()
				{
					Some(self.$name)
				}
				else
				{
					None
				}
			}
		}
	};
}

impl HypervisorCapabilities
{
	/// # Query WHPX Capabilities
	/// This method invokes `WHvGetCapability` API to query all 
	pub fn get()->Option<Self>
	{
		let mut cap:MaybeUninit<WHvCapability>=MaybeUninit::uninit();
		const WHV_CAP_SIZE:u32=size_of::<WHvCapability>() as u32;
		macro_rules! get_cap
		{
			($name:tt,$field:tt)=>
			{
				match get_capability(WHvCapabilityCode::$name,cap.as_mut_ptr(),WHV_CAP_SIZE,null_mut())
				{
					Ok(_)=>Some(cap.assume_init_ref().$field),
					Err(_)=>None
				}
			};
		}
		match unsafe{get_cap!(HYPERVISOR_PRESENT,hypervisor_present)}
		{
			Some(true)=>
			{
				let mut ret:MaybeUninit<HypervisorCapabilities>=MaybeUninit::uninit();
				unsafe
				{
					let r=ret.assume_init_mut();
					r.present_fields=PresentFields::new();
					r.features=get_cap!(FEATURES,features).unwrap();
					r.extended_vm_exits=get_cap!(EXTENDED_VM_EXITS,extended_vm_exits).unwrap();
					macro_rules! set_cap
					{
						($name:tt)=>
						{
							paste!
							{
								if let Some(f)=get_cap!([<$name:upper>],$name)
								{
									r.$name=f;
									r.present_fields.[<set_ $name>](true);
								}
							}
						};
					}
					#[cfg(target_arch="x86_64")]
					{
						r.exception_bitmap=get_cap!(EXCEPTION_EXIT_BITMAP,exception_exit_bitmap).unwrap();
						set_cap!(x64_msr_exit_bitmap);
						set_cap!(processor_xsave_features);
						set_cap!(interrupt_clock_frequency);
						set_cap!(processor_perfmon_features);
					}
					set_cap!(gpa_range_population_flags);
					set_cap!(scheduler_features);
					set_cap!(processor_clock_frequency);
					set_cap!(processor_feature_banks);
					set_cap!(processor_frequency_cap);
					set_cap!(physical_address_width);
				}
				Some(unsafe{ret.assume_init()})
			}
			Some(false)|None=>None
		}
	}

	define_cap_fn!(gpa_range_population_flags,WHvAdviseGpaRangePopulateFlag);
	define_cap_fn!(scheduler_features,WHvSchedulerFeatures);
	define_cap_fn!(processor_clock_frequency,u64);
	define_cap_fn!(processor_feature_banks,WHvProcessorFeatureBanks);
	define_cap_fn!(processor_frequency_cap,WHvCapabilityProcessorFrequencyCap);
	define_cap_fn!(physical_address_width,u32);
	#[cfg(target_arch="x86_64")]
	define_cap_fn!(processor_perfmon_features,WHvProcessorPerfmonFeatures);
	#[cfg(target_arch="x86_64")]
	define_cap_fn!(x64_msr_exit_bitmap,WHvX64MsrExitBitmap);
	#[cfg(target_arch="x86_64")]
	define_cap_fn!(processor_xsave_features,WHvProcessorXsaveFeatures);
	#[cfg(target_arch="x86_64")]
	define_cap_fn!(interrupt_clock_frequency,u64);
}