use std::ffi::{c_char, c_int};

#[allow(non_camel_case_types)]
pub type pid_t = i32;

pub type SigHandler = extern "C" fn(c_int);

/// Same value on both macOS and Linux.
pub const SIGPIPE: c_int = 13;

unsafe extern "C" {
    #[cfg(test)]
    pub fn getpid() -> pid_t;
    pub fn fork() -> pid_t;
    pub fn waitpid(pid: pid_t, stat_loc: *mut i32, options: i32) -> pid_t;
    pub fn execvp(file: *const c_char, argv: *const *const c_char) -> c_int;
    pub fn _exit(status: c_int) -> !;
    pub fn pipe(fds: *mut c_int) -> c_int;
    pub fn dup2(old_fd: c_int, new_fd: c_int) -> c_int;
    pub fn close(fildes: c_int) -> c_int;
    // `None` encodes SIG_DFL (the null function pointer), which is all we need here.
    pub fn signal(sig: c_int, handler: Option<SigHandler>) -> Option<SigHandler>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_pid() {
        let result = unsafe { getpid() };
        let expected: i32 = std::process::id().try_into().unwrap();
        assert_eq!(expected, result);
    }

    #[test]
    fn test_signal_round_trip() {
        let prev = unsafe { signal(SIGPIPE, None) };
        unsafe { signal(SIGPIPE, prev) };
    }
}
