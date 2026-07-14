// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::ULong;

pub type PERFTIMERTIME = ULong;
pub const NANOSECONDS_PER_SECOND: PERFTIMERTIME = 1_000_000_000;

pub const CS_UNINIT: libc::c_int = 0;
pub const CS_RUNNING: libc::c_int = 1;
pub const CS_STOPPED: libc::c_int = 2;

/// Original struct: `PERFTIMERRESULTS` at `original/jxrlib/image/sys/perfTimer.h:73`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PERFTIMERRESULTS {
    pub iElapsedTime: PERFTIMERTIME,
    pub iTicksPerSecond: PERFTIMERTIME,
    pub iZeroTimeIntervals: PERFTIMERTIME,
}

/// Original struct: `PERFTIMERSTATE` at `original/jxrlib/image/sys/perfTimer.h:94`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PERFTIMERSTATE {
    pub eState: libc::c_int,
    pub iElapsedTime: PERFTIMERTIME,
    pub iPrevStartTime: PERFTIMERTIME,
    pub iZeroTimeIntervals: PERFTIMERTIME,
}
