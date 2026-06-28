use std::ffi::c_void;

// AddVectoredExceptionHandler is missing from windows-sys 0.52
#[link(name = "kernel32")]
extern "system" {
    fn AddVectoredExceptionHandler(
        first: u32,
        handler: Option<unsafe extern "system" fn(*mut c_void) -> i32>,
    ) -> *mut c_void;
    fn RemoveVectoredExceptionHandler(handle: *mut c_void) -> u32;
}

const EXCEPTION_SINGLE_STEP: u32 = 0x80000004;
const EXCEPTION_CONTINUE_EXECUTION: i32 = -1;
const EXCEPTION_CONTINUE_SEARCH: i32 = 0;

// x86_64 CONTEXT offsets for debug registers
const CTX_DR0_OFFSET: usize = 0x048;
const CTX_DR7_OFFSET: usize = 0x070;

static mut VEH_HANDLE: *mut c_void = std::ptr::null_mut();

pub fn install_veh() {
    unsafe {
        VEH_HANDLE = AddVectoredExceptionHandler(1, Some(veh_handler));
    }
}

#[allow(dead_code)]
pub fn remove_veh() {
    unsafe {
        if !VEH_HANDLE.is_null() {
            RemoveVectoredExceptionHandler(VEH_HANDLE);
            VEH_HANDLE = std::ptr::null_mut();
        }
    }
}

/// VEH handler receives *mut EXCEPTION_POINTERS.
/// EXCEPTION_POINTERS layout:
///   [0..8]  = *mut EXCEPTION_RECORD
///   [8..16] = *mut CONTEXT
/// EXCEPTION_RECORD first field (offset 0) = ExceptionCode (u32)
/// CONTEXT.Dr0 = offset 0x048, CONTEXT.Dr7 = offset 0x070 (x86_64)
unsafe extern "system" fn veh_handler(info: *mut c_void) -> i32 {
    let ptrs = info as *const [*mut u8; 2];
    let record_ptr = (*ptrs)[0];
    let context_ptr = (*ptrs)[1];

    if record_ptr.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }

    let exception_code = *(record_ptr as *const u32);

    if exception_code == EXCEPTION_SINGLE_STEP {
        if !context_ptr.is_null() {
            // Clear Dr0
            let dr0 = context_ptr.add(CTX_DR0_OFFSET) as *mut u64;
            *dr0 = 0;
            // Clear Dr7 bit 0 (disable local breakpoint 0)
            let dr7 = context_ptr.add(CTX_DR7_OFFSET) as *mut u64;
            *dr7 &= !1u64;
        }
        return EXCEPTION_CONTINUE_EXECUTION;
    }

    EXCEPTION_CONTINUE_SEARCH
}
