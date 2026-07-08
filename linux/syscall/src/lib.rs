use core::arch::asm;

pub struct File {
    fd: u64,
}

impl File {
    pub fn open(name: &[u8], flags: u64, mode: u64) -> Result<Self, i64> {
        let fd = open(name, flags, mode)?;
        Ok(Self { fd })
    }

    pub fn read(&self, buf: &mut [u8]) -> Result<u64, i64> {
        read(self.fd, buf)
    }

    pub fn write(&self, buf: &[u8]) -> Result<u64, i64> {
        write(self.fd, buf)
    }
}

impl std::ops::Drop for File {
    fn drop(&mut self) {
        let _ = close(self.fd);
    }
}

pub fn print(data: &[u8]) -> Result<u64, i64> {
    write(STDOUT_FILENO, data)
}

pub fn println(data: &[u8]) -> Result<u64, i64> {
    print(data)?;
    print("\n".as_bytes())
}

pub fn eprint(data: &[u8]) -> Result<u64, i64> {
    write(STDERR_FILENO, data)
}

pub fn eprintln(data: &[u8]) -> Result<u64, i64> {
    eprint(data)?;
    eprint("\n".as_bytes())
}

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

pub const PATH_MAX: u32 = 4096;

pub const STDIN_FILENO: u64 = 0;
pub const STDOUT_FILENO: u64 = 1;
pub const STDERR_FILENO: u64 = 2;

const SYS_READ: u64 = 0;
const SYS_WRITE: u64 = 1;
const SYS_OPEN: u64 = 2;
const SYS_CLOSE: u64 = 3;

pub const O_RDONLY: u64 = 0;
pub const O_WRONLY: u64 = 1;
pub const O_CREAT: u64 = 64;
pub const O_TRUNC: u64 = 521;

pub fn open(path: &[u8], flags: u64, mode: u64) -> Result<u64, i64> {
    unsafe { syscall4(SYS_OPEN, path.as_ptr() as u64, flags, mode) }
}

pub fn write(fd: u64, buf: &[u8]) -> Result<u64, i64> {
    unsafe { syscall4(SYS_WRITE, fd, buf.as_ptr() as u64, buf.len() as u64) }
}

pub fn read(fd: u64, buf: &mut [u8]) -> Result<u64, i64> {
    unsafe { syscall4(SYS_READ, fd, buf.as_ptr() as u64, buf.len() as u64) }
}

pub fn close(fd: u64) -> Result<u64, i64> {
    unsafe { syscall4(SYS_CLOSE, fd, 0, 0) }
}
