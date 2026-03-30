// Windows Hypervisor Platform APIs

use core::ffi::c_void;

use super::{winhvplatformdefs::*, HResult};

#[derive(Default, Debug, Clone, Copy)]
#[repr(C)] pub struct WHvPartitionHandle(*mut c_void);

#[derive(Default, Debug, Clone, Copy)]
#[repr(C)] pub struct WHvTriggerHandle(*mut c_void);

#[derive(Default, Debug, Clone, Copy)]
#[repr(C)] pub struct WHvNotificationPortHandle(*mut c_void);

// Platform Capabilities
pub type WHvGetCapability=unsafe extern "system" fn (capability_code:WHvCapabilityCode,capability_buffer:*mut WHvCapability,buffer_size:u32,written_size:*mut u32)->HResult;

// Partition Management
pub type WHvCreatePartition=unsafe extern "system" fn (partition:*mut WHvPartitionHandle)->HResult;
pub type WHvSetupPartition=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvResetPartition=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvDeletePartition=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvGetPartitionProperty=unsafe extern "system" fn (partition:WHvPartitionHandle,property_code:WHvPartitionPropertyCode,property_buffer:*mut WHVPartitionProperty,buffer_size:u32,written_size:*mut u32)->HResult;
pub type WHvSetPartitionProperty=unsafe extern "system" fn (partition:WHvPartitionHandle,property_code:WHvPartitionPropertyCode,property_buffer:*const WHVPartitionProperty,buffer_size:u32)->HResult;
pub type WHvSuspendPartitionTime=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvResumePartitionTime=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvGetPartitionCounters=unsafe extern "system" fn (partition:WHvPartitionHandle,counter_set:WHvPartitionCounterSet,counters_buffer:*mut c_void,buffer_size:u32,written_size:*mut u32)->HResult;
pub type WHvRegisterPartitionDoorbellEvent=unsafe extern "system" fn (partition:WHvPartitionHandle,match_data:*const WHvDoorbellMatchData,event_handle:*mut c_void)->HResult;
pub type WHvUnregisterPartitionDoorbellEvent=unsafe extern "system" fn (partition:WHvPartitionHandle,match_data:*const WHvDoorbellMatchData)->HResult;

// Memory Management
pub type WHvMapGpaRange=unsafe extern "system" fn (partition:WHvPartitionHandle,source_address:*mut c_void,guest_address:u64,size_in_bytes:u64,flags:WHvMapGpaRangeFlags)->HResult;
pub type WHvUnmapGpaRange=unsafe extern "system" fn (partition:WHvPartitionHandle,guest_address:u64,size_in_bytes:u64)->HResult;
pub type WHvMapGpaRange2=unsafe extern "system" fn (partition:WHvPartitionHandle,process:*mut c_void,source_address:*mut c_void,guest_address:u64,size_in_bytes:u64,flags:WHvMapGpaRangeFlags)->HResult;
pub type WHvTranslateGva=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,gva:u64,translation_flags:WHvTranslateGvaFlags,translation_result:*mut WHvTranslateGvaResult,gpa:*mut u64)->HResult;
pub type WHvAdviseGpaRange=unsafe extern "system" fn (partition:WHvPartitionHandle,gpa_ranges:*const WHvMemoryRangeEntry,gpa_range_count:u32,advice_buffer:*const c_void,advice_size:u32)->HResult;
pub type WHvReadGpaRange=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,guest_address:u64,controls:WHvAccessGpaControls,buffer:*mut c_void,size_in_bytes:u64)->HResult;
pub type WHvWriteGpaRange=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,guest_address:u64,controls:WHvAccessGpaControls,buffer:*const c_void,size_in_bytes:u64)->HResult;

// Virtual Processor Management
pub type WHvCreateVirtualProcessor=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,flags:u32)->HResult;
pub type WHvCreateVirtualProcessor2=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,flags:u32,properties:*const WHvVirtualProcessorProperty,property_count:u32)->HResult;
pub type WHvDeleteVirtualProcessor=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32)->HResult;
pub type WHvRunVirtualProcessor=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,exit_context:*mut WHvRunVpExitContext,exit_context_size:u32)->HResult;
pub type WHvCancelVirtualProcessorRun=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,flags:u32)->HResult;
pub type WHvGetVirtualProcessorRegisters=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,register_name:*const WHvRegisterName,register_count:u32,register_values:*mut WHvRegisterValue)->HResult;
pub type WHvSetVirtualProcessorRegisters=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,register_name:*const WHvRegisterName,register_count:u32,register_values:*const WHvRegisterValue)->HResult;
pub type WHvGetVirtualProcessorInterruptControllerState=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,state:*mut c_void,state_size:u32,written_size:*mut u32)->HResult;
pub type WHvSetVirtualProcessorInterruptControllerState=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,state:*const WHvX64InterruptControl,state_size:u32)->HResult;
pub type WHvRequestInterrupt=unsafe extern "system" fn (partition:WHvPartitionHandle,interrupt:*const WHvX64InterruptControl,interrupt_control_size:u32)->HResult;
pub type WHvGetVirtualProcessorXsaveState=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,xsave_state:*mut c_void,xsave_state_size:u32,written_size:*mut u32)->HResult;
pub type WHvSetVirtualProcessorXsaveState=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,xsave_state:*const c_void,xsave_state_size:u32)->HResult;
pub type WHvGetVirtualProcessorCounters=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,counter_set:WHvProcessorCounterSet,counters_buffer:*mut c_void,buffer_size:u32,written_size:*mut u32)->HResult;
pub type WHvGetVirtualProcessorInterruptControllerState2=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,state:*mut c_void,state_size:u32,written_size:*mut u32)->HResult;
pub type WHvSetVirtualProcessorInterruptControllerState2=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,state:*const c_void,state_size:u32)->HResult;
pub type WHvSignalVirtualProcessorSynicEvent=unsafe extern "system" fn (partition:WHvPartitionHandle,synic_event:WHvSynicEventParameters,newly_signaled:*mut bool)->HResult;
pub type WHvGetVirtualProcessorState=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,state_type:WHvVirtualProcessorStateType,state_buffer:*mut c_void,state_buffer_size:u32,written_size:*mut u32)->HResult;
pub type WHvSetVirtualProcessorState=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,state_type:WHvVirtualProcessorStateType,state_buffer:*const c_void,state_buffer_size:u32)->HResult;
pub type WHvGetVirtualProcessorCpuidOutput=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,eax:u32,ecx:u32,cpuid_output:*mut WHvCpuidOutput)->HResult;
pub type WHvGetInterruptTargetVpSet=unsafe extern "system" fn (partition:WHvPartitionHandle,destination:u64,destination_mode:u32,target_vps:*mut u32,vp_count:u32,target_vp_count:*mut u32)->HResult;
pub type WHvPostVirtualProcessorSynicMessage=unsafe extern "system" fn (partition:WHvPartitionHandle,vp_index:u32,sint_index:u32,message:*const c_void,message_size:u32)->HResult;

// Virtual PCI
pub type WHvAllocateVpciResource=unsafe extern "system" fn (provider:*const c_void,flags:WHvAllocateVpciResourceFlags,resource_descriptor:*const c_void,resource_descriptor_size_in_bytes:u32,vpci_resource:*mut *mut c_void)->HResult;
pub type WHvCreateVpciDevice=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,vpci_resource:*mut c_void,flags:WHvCreateVpciDeviceFlags,notification_event:*mut c_void)->HResult;
pub type WHvDeleteVpciDevice=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64)->HResult;
pub type WHvGetVpciDeviceProperty=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,property_code:WHvVpciDevicePropertyCode,property_buffer:*mut c_void,size_in_bytes:u32,written_size:*mut u32)->HResult;
pub type WHvGetVpciDeviceNotification=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,notification:*mut WHvVpciDeviceNotification,notification_size_in_bytes:u32)->HResult;
pub type WHvMapVpciDeviceMmioRanges=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,mapping_count:*mut u32,mappings:*mut *mut WHvVpciMmioMapping)->HResult;
pub type WHvUnmapVpciDeviceMmioRanges=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64)->HResult;
pub type WHvSetVpciDevicePowerState=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,power_state:DevicePowerState)->HResult;
pub type WHvReadVpciDeviceRegister=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,register:*const WHvVpciDeviceRegister,data:*mut c_void)->HResult;
pub type WHvWriteVpciDeviceRegister=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,register:*const WHvVpciDeviceRegister,data:*const c_void)->HResult;
pub type WHvMapVpciDeviceInterrupt=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,index:u32,message_count:u32,target:*const WHvVpciInterruptTarget,msi_address:*mut u64,msi_data:*mut u32)->HResult;
pub type WHvUnmapVpciDeviceInterrupt=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,index:u32)->HResult;
pub type WHvRetargetVpciDeviceInterrupt=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,msi_address:u64,msi_data:u32,target:*const WHvVpciInterruptTarget)->HResult;
pub type WHvRequestVpciDeviceInterrupt=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,msi_address:u64,msi_data:u32)->HResult;
pub type WHvGetVpciDeviceInterruptTarget=unsafe extern "system" fn (partition:WHvPartitionHandle,logical_device_id:u64,index:u32,multi_message_number:u32,target:*mut WHvVpciInterruptTarget,target_size_in_bytes:u32,bytes_written:*mut u32)->HResult;


// Triggers
pub type WHvCreateTrigger=unsafe extern "system" fn (partition:WHvPartitionHandle,parameters:*const WHvTriggerParameters,trigger:*mut WHvTriggerHandle,event_handle:*mut *mut c_void)->HResult;
pub type WHvDeleteTrigger=unsafe extern "system" fn (partition:WHvPartitionHandle,trigger:WHvTriggerHandle)->HResult;
pub type WHvUpdateTriggerParameters=unsafe extern "system" fn (partition:WHvPartitionHandle,parameters:*const WHvTriggerParameters,trigger:WHvTriggerHandle)->HResult;

// Notification Ports
pub type WHvCreateNotificationPort=unsafe extern "system" fn (partition:WHvPartitionHandle,parameters:*const WHvNotificationPortParameters,event_handle:*mut c_void,port:*mut WHvNotificationPortHandle)->HResult;
pub type WHvDeleteNotificationPort=unsafe extern "system" fn (partition:WHvPartitionHandle,port:WHvNotificationPortHandle)->HResult;
pub type WHvSetNotificationPortProperty=unsafe extern "system" fn (partition:WHvPartitionHandle,port:WHvNotificationPortHandle,property_code:WHvNotificationPortPropertyCode,property_value:WHvNotificationPortProperty)->HResult;

// Migration
pub type WHvStartPartitionMigration=unsafe extern "system" fn (partition:WHvPartitionHandle,migration_handle:*mut *mut c_void)->HResult;
pub type WHvCancelPartitionMigration=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvCompletePartitionMigration=unsafe extern "system" fn (partition:WHvPartitionHandle)->HResult;
pub type WHvAcceptPartitionMigration=unsafe extern "system" fn (migration_handle:*mut c_void,partition:*mut WHvPartitionHandle)->HResult;