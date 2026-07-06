use core::arch::asm;

unsafe fn syscall4(rax: u64, rdi: u64, rsi: u64, rdx: u64) -> Result<u64, i64> {
    let result: u64;
    unsafe {
    asm!(
        "syscall",
        inout("rax") rax => result,
        in("rdi") rdi,
        in("rsi") rsi,
        in("rdx") rdx,
        options(nostack, preserves_flags),
    ); 
    }

    if result > u64::MAX / 2 {
        Err(-(result as i64))
    } else {
        Ok(result)
    }
}

pub const STDIN_FILENO: u64 = 0;
pub const STDOUT_FILENO: u64 = 1;
pub const STDERR_FILENO: u64 = 2;

const SYS_WRITE: u64 = 1;
const SYS_OPEN: u64 = 2;

pub const O_RDONLY: u64 = 0;
pub const O_WRONLY: u64 = 1;

pub fn open(path: &str, flags: u64, mode: u64) -> Result<u64, i64> {
    unsafe { syscall4(SYS_OPEN, path.as_ptr() as u64, flags, mode) }
}

pub fn write(fd: u64, buf: & [u8]) -> Result<u64, i64> {
    unsafe { syscall4(SYS_WRITE, fd, buf.as_ptr() as u64, buf.len() as u64) }
}
