# Rust Windows Hypervisor Platform
This crate serves as the safe and idiomatic wrapper of [Windows Hypervisor Platform API](https://learn.microsoft.com/en-us/virtualization/api/hypervisor-platform/hypervisor-platform) and also [Hypervisor Instruction Emulator API](https://learn.microsoft.com/en-us/virtualization/api/hypervisor-instruction-emulator/hypervisor-instruction-emulator).

This crate supports `#![no_std]` and does not incur any static WHPX-related DLL imports. All WHPX APIs shall be dynamically imported with `LoadLibraryA` and `GetProcAddress`. As such, the binary executable file can run on older systems like Windows 7 and even Windows XP, allowing your VMM to choose other solutions to run your guests.

Side note: if you wish to run your VMM with `std` in older platforms such as Windows XP, you should import [YY-Thunks](https://github.com/Chuyu-Team/YY-Thunks) repository or its rust crate [thunk-rs](https://crates.io/crates/thunk-rs) so that aggresive DLL imports such as `api-ms-win-core-sync-l1-2-0` will be mitigated.

Currently, this crate only supports virtualizing x64 guests.

## License
This crate is licensed under the [MIT License](./license.txt).