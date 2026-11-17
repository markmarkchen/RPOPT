//! Hardware counters of the calling thread by perf_event_open (Linux x86_64), one fd per event, user mode only. Measurement helper of examples/hw_profile.rs.
#![allow(dead_code)]

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
unsafe extern "C" {
    fn syscall(num: i64, ...) -> i64;
    fn ioctl(fd: i32, req: u64, ...) -> i32;
    fn read(fd: i32, buf: *mut u8, n: usize) -> isize;
    fn close(fd: i32) -> i32;
}

/// (name, type, config): type 0 = hardware, 3 = hardware cache. Cache configs are id | op << 8 | result << 16 (L1D = 0, LL = 2, DTLB = 3; read = 0; access = 0, miss = 1).
pub const CYCLES: (&str, u32, u64) = ("cycles", 0, 0);
pub const INSTR: (&str, u32, u64) = ("instructions", 0, 1);
pub const BRANCHES: (&str, u32, u64) = ("branches", 0, 4);
pub const BRANCH_MISS: (&str, u32, u64) = ("branch_misses", 0, 5);
pub const CACHE_MISS: (&str, u32, u64) = ("cache_misses_hw", 0, 3);
pub const CACHE_REF: (&str, u32, u64) = ("cache_refs_hw", 0, 2);
pub const L1D_ACCESS: (&str, u32, u64) = ("l1d_accesses", 3, 0);
pub const L1D_MISS: (&str, u32, u64) = ("l1d_misses", 3, 0x10000);
pub const DTLB_MISS: (&str, u32, u64) = ("dtlb_misses", 3, 0x10003);
pub const LL_MISS: (&str, u32, u64) = ("ll_read_misses", 3, 0x10002);

pub struct Group {
    fds: Vec<i32>,
    pub names: Vec<&'static str>,
}

/// Result of one measured interval: counter values by name, and the enabled and running times (ns) of the group (equal when no multiplexing).
pub struct Reading {
    pub values: Vec<(&'static str, u64)>,
    pub enabled: u64,
    pub running: u64,
}

impl Group {
    /// Opens the events (each starts disabled). Returns Err(name of the event that failed) when one cannot be opened.
    pub fn open(events: &[(&'static str, u32, u64)]) -> Result<Group, String> {
        let mut fds: Vec<i32> = vec![];
        let mut names = vec![];
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        unsafe {
            for (k, &(name, ty, cfg)) in events.iter().enumerate() {
                let mut attr = [0u64; 16];
                attr[0] = (ty as u64) | (128u64 << 32);
                attr[1] = cfg;
                attr[4] = 1 | 2; // read_format: total time enabled, total time running (one event per fd)
                attr[5] = 1 | 4 | 32 | 64; // disabled until started, pinned (always on the PMU), user mode only
                let _ = k;
                let fd = syscall(298, attr.as_ptr(), 0i32, -1i32, -1i32, 0u64);
                if fd < 0 {
                    for f in &fds {
                        close(*f);
                    }
                    return Err(name.to_string());
                }
                fds.push(fd as i32);
                names.push(name);
            }
        }
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        {
            let _ = events;
            return Err("platform".into());
        }
        Ok(Group { fds, names })
    }
    pub fn start(&self) {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        unsafe {
            for f in &self.fds {
                ioctl(*f, 0x2403, 0u64); // RESET
            }
            for f in &self.fds {
                ioctl(*f, 0x2400, 0u64); // ENABLE
            }
        }
    }
    pub fn stop(&self) -> Reading {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        unsafe {
            for f in &self.fds {
                ioctl(*f, 0x2401, 0u64); // DISABLE
            }
            let mut values = vec![];
            let (mut en, mut run) = (0u64, u64::MAX);
            for (i, f) in self.fds.iter().enumerate() {
                let mut buf = [0u64; 3];
                let r = read(*f, buf.as_mut_ptr() as *mut u8, 24);
                assert!(r > 0, "perf read failed");
                values.push((self.names[i], buf[0]));
                en = en.max(buf[1]);
                run = run.min(buf[2]);
            }
            return Reading { values, enabled: en, running: run };
        }
        #[allow(unreachable_code)]
        Reading { values: vec![], enabled: 0, running: 0 }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        for f in &self.fds {
            unsafe {
                close(*f);
            }
        }
    }
}
