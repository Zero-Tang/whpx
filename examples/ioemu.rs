use std::{ffi::c_void, ptr::null_mut, slice, sync::{Mutex, atomic::{AtomicPtr, Ordering}}};

use whpx::{ffi::{HResult, winhvplatformdefs::{WHvMapGpaRangeFlags, WHvRunVpExitContext, WHvRunVpExitReason}}, hvemulator::Emulator, hvplatform::{HypervisorCapabilities, MemoryRegion, Partition}, init_bindings};

static PORT_BUFFER:Mutex<Vec<u8>>=Mutex::new(Vec::new());
static VIRTUAL_MEMORY:AtomicPtr<c_void>=AtomicPtr::new(null_mut());

fn inp_callback(_context:*mut c_void,port:u16,data:&mut [u8])->HResult
{
	if port==0xe9 && data.len()==1
	{
		HResult::S_OK
	}
	else
	{
		println!("Unexpected Port (0x{port:04X}, Size: {})!",data.len());
		HResult::E_NOTIMPL
	}
}

fn outp_callback(_context:*mut c_void,port:u16,data:&[u8])->HResult
{
	if port==0xe9 && data.len()==1
	{
		let mut lk=PORT_BUFFER.lock().unwrap();
		lk.push(data[0]);
		HResult::S_OK
	}
	else
	{
		println!("Unexpected Port (0x{port:04X}, Size: {})!",data.len());
		HResult::E_NOTIMPL
	}
}

fn writemem_callback(_context:*mut c_void,gpa:u64,data:&[u8])->HResult
{
	if gpa>=0xFF000 && (gpa+data.len() as u64)<0x100000
	{
		let offset=(gpa-0xff000) as usize;
		let s:&mut [u8]=unsafe{slice::from_raw_parts_mut(VIRTUAL_MEMORY.load(Ordering::Relaxed).byte_add(offset).cast(),data.len())};
		s.copy_from_slice(data);
		println!("Wrote data {data:02X?} into GPA 0x{gpa:X}!");
		HResult::S_OK
	}
	else if (0x10000..0x11000).contains(&gpa) && data.len()==2
	{
		println!("Received expected 2-byte MMIO at 0x{gpa:X}! Data={data:02X?}");
		HResult::S_OK
	}
	else
	{
		println!("Out-of-range write! GPA=0x{gpa:X}, Data={data:02X?}");
		HResult::E_FAIL
	}
}

fn readmem_callback(_context:*mut c_void,gpa:u64,data:&mut [u8])->HResult
{
	if gpa>=0xFF000 && (gpa+data.len() as u64)<0x100000
	{
		let offset=(gpa-0xff000) as usize;
		let s:&[u8]=unsafe{slice::from_raw_parts(VIRTUAL_MEMORY.load(Ordering::Relaxed).byte_add(offset).cast(),data.len())};
		data.copy_from_slice(s);
		println!("Read data {data:02X?} from GPA 0x{gpa:X}!");
		HResult::S_OK
	}
	else
	{
		println!("Out-of-range read! GPA=0x{gpa:X}, Data Length: 0x{:X}",data.len());
		HResult::E_FAIL
	}
}

fn main()
{
	init_bindings();
	// Detect WHPX capabilities. Make sure this system has all capabilities you needed!
	let _cap=HypervisorCapabilities::get().expect("Either you did not enable WHPX, or your Windows is too old!");
	// Allocate virtual memory for your guest.
	let vmmem=MemoryRegion::new(0x1000).expect("Failed to allocate memory for guest!");
	// Store it to global variable.
	VIRTUAL_MEMORY.store(vmmem.0,Ordering::Relaxed);
	// Initialize the partition.
	let mut vm=Partition::create().expect("Failed to create partition!");
	vm.set_vcpu_count(1).expect("Failed to set vCPU count!");
	vm.setup().expect("Failed to setup partition!");
	vm.create_vcpu(0).expect("Failed to create vCPU!");
	// Codes. The default vCPU state is the RESET state.
	let tail=[0xe9,0x0d,0xf0];	// Jump to F000:F000
	// These codes do some outputs and eventually halts.
	let code=
	[
		0xb0,'\n' as u8,	// mov al,'\n'
		0xe6,0xe9,			// out 0xe9,al
		0xba,0xe9,0x00,		// mov dx,0xe9
		0xb8,0x00,0xf0,		// mov ax,0xf000
		0x8e,0xd8,			// mov ds,ax
		0xbe,0x00,0xff,		// mov si,0xff00
		0xb9,0x0e,0x00,		// mov cx,14
		0xf3,0x6e,			// rep outsb
		0xb9,0x00,0x10,		// mov cx,0x1000
		0x8e,0xc1,			// mov es,cx
		0xbd,0x04,0x00,		// mov bp,4
		0xba,0xef,0xbe,		// mov dx,0xbeef
		0x26,0x89,0x56,0x00,// mov es:[bp],dx
		0xf4				// hlt
	];
	unsafe
	{
		// Map to Guest Memory.
		vm.map_gpa_range(0xFF000,vmmem.0,0x1000,WHvMapGpaRangeFlags::READ|WHvMapGpaRangeFlags::WRITE|WHvMapGpaRangeFlags::EXECUTE).expect("Failed to map GPA Range!");
		// Copy codes and data into guest memory.
		let s:&mut [u8]=slice::from_raw_parts_mut(vmmem.0.cast(),0x1000);
		s[..code.len()].copy_from_slice(&code);
		s[0xff0..0xff3].copy_from_slice(&tail);
		s[0xf00..0xf0e].copy_from_slice("Hello, World!\n".as_bytes());
	}
	// Initialize the emulator. It will aid us emulating I/O operations.
	let emu=Emulator::new(null_mut(),Some(inp_callback),Some(outp_callback),Some(readmem_callback),Some(writemem_callback)).expect("Failed to create emulator!");
	let mut exit_ctxt=WHvRunVpExitContext::default();
	// The vCPU Run-loop.
	loop
	{
		vm.run_vcpu(0,&mut exit_ctxt).expect("Failed to run virtual processor!");
		// At this point, VM-Exit happened! Handle them properly.
		match exit_ctxt.exit_reason
		{
			WHvRunVpExitReason::MEMORY_ACCESS=>
			{
				let mem_info=unsafe{&exit_ctxt.exit_context.memory_access};
				println!("Memory-access exit! MemInfo: {mem_info:X?}, VpInfo: {:X?}",&exit_ctxt.vp_context);
				let st=emu.try_mmio_emulation(&vm,0,&exit_ctxt).expect("Failed to emulate MMIO access!");
				assert!(st.emulation_successful(),"MMIO Emulation failed! Status=0x{st:?}");
			}
			WHvRunVpExitReason::X64_IO_PORT_ACCESS=>
			{
				let io_info=unsafe{&mut exit_ctxt.exit_context.io_port_access};
				println!("I/O Exit! cs:ip={:04X}:{:04X}, Info: {io_info:X?}",exit_ctxt.vp_context.cs.selector,exit_ctxt.vp_context.rip);
				let st=emu.try_io_emulation(&vm,0,&exit_ctxt).expect("Failed to emulate I/O Port access!");
				assert!(st.emulation_successful(),"I/O Port Emulation failed! Status={st:?}");
			}
			WHvRunVpExitReason::X64_HALT=>
			{
				println!("vCPU halted at cs:ip={:04X}:{:04X}!",exit_ctxt.vp_context.cs.selector,exit_ctxt.vp_context.rip);
				break;
			}
			_=>panic!("Unexpected Exit-Reason: 0x{:X}!",exit_ctxt.exit_reason.0)
		}
	}
	print!("Completed Execution! Dumping guest output:");
	let lk=PORT_BUFFER.lock().unwrap();
	let s=unsafe{str::from_utf8_unchecked(lk.as_slice())};
	print!("{s}");
}
