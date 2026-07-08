use std::env;
use syscall;

fn write_err(err_str: &str, errno: i64) {
    let mut tmp = [0u8; 1024];
    tmp[..err_str.len()].copy_from_slice(err_str.as_bytes());
    let errno_str = errno.to_string();
    tmp[err_str.len()..err_str.len() + errno_str.len()].copy_from_slice(errno_str.as_bytes());
    tmp[err_str.len() + errno_str.len()] = b'\0';
    let _ = syscall::eprintln(tmp.as_slice());
}

fn main() {
    let args = env::args().collect::<Vec<String>>();
    if args.len() < 2 {
        let _ = syscall::eprintln("Invalid args count\0".as_bytes());
        return;
    }

    let mut buf = [0u8; syscall::PATH_MAX as usize];
    let first_file = &args[1];
    buf[..first_file.len()].copy_from_slice(first_file.as_bytes());
    buf[first_file.len()] = b'\0';
    let from_file = {
        match syscall::File::open(buf.as_slice(), syscall::O_RDONLY, 0) {
            Ok(file) => file,
            Err(e) => {
                write_err("failed to open file: ", e);
                return;
            }
        }
    };

    loop {
        match from_file.read(&mut buf) {
            Ok(len) => {
                if len == 0 {
                    break;
                }
                if let Err(err) = syscall::print(&buf[..len as usize]) {
                    write_err("failed to write: ", err);
                    return;
                }
            }
            Err(e) => {
                write_err("failed to read: ", e);
                return;
            }
        }
    }
}
