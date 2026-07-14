// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::perf_timer::{
    CS_RUNNING, CS_STOPPED, NANOSECONDS_PER_SECOND, PERFTIMERRESULTS, PERFTIMERSTATE, PERFTIMERTIME,
};
use crate::{Bool, FALSE, TRUE};

extern "C" {
    fn clock() -> libc::clock_t;
}

const CLOCKS_PER_SEC: libc::clock_t = 1_000_000;

/// Original function: `AccumulateTime` at `original/jxrlib/image/sys/perfTimerANSI.c:44`.
pub unsafe fn accumulate_time(
    p_state: *mut PERFTIMERSTATE,
    pt_accumulator: *mut PERFTIMERTIME,
) -> Bool {
    let mut f_result = FALSE;
    let i_stop_time = clock();

    if i_stop_time == -1 {
        return f_result;
    }

    let i_interval_time = i_stop_time - (*p_state).iPrevStartTime as libc::clock_t;

    if i_interval_time == 0 {
        (*p_state).iZeroTimeIntervals += 1;
    }

    *pt_accumulator += i_interval_time as PERFTIMERTIME;
    f_result = TRUE;

    f_result
}

/// Original function: `PerfTimerNew` at `original/jxrlib/image/sys/perfTimerANSI.c:78`.
pub unsafe fn perf_timer_new(pp_new_perf_timer: *mut *mut PERFTIMERSTATE) -> Bool {
    let mut f_result = FALSE;
    let mut p_state: *mut PERFTIMERSTATE = std::ptr::null_mut();

    let ct_result = clock();
    if ct_result == -1 {
        return f_result;
    }

    p_state = libc::malloc(std::mem::size_of::<PERFTIMERSTATE>()) as *mut PERFTIMERSTATE;
    if p_state.is_null() {
        return f_result;
    }
    std::ptr::write_bytes(
        p_state.cast::<u8>(),
        0,
        std::mem::size_of::<PERFTIMERSTATE>(),
    );
    (*p_state).eState = CS_STOPPED;
    (*p_state).iElapsedTime = 0;
    (*p_state).iPrevStartTime = 0;
    (*p_state).iZeroTimeIntervals = 0;

    *pp_new_perf_timer = p_state;
    f_result = TRUE;

    f_result
}

/// Original function: `PerfTimerDelete` at `original/jxrlib/image/sys/perfTimerANSI.c:114`.
pub unsafe fn perf_timer_delete(p_state: *mut PERFTIMERSTATE) {
    libc::free(p_state.cast::<libc::c_void>());
}

/// Original function: `PerfTimerStart` at `original/jxrlib/image/sys/perfTimerANSI.c:121`.
pub unsafe fn perf_timer_start(p_state: *mut PERFTIMERSTATE) -> Bool {
    let mut f_result = FALSE;

    if p_state.is_null() {
        return f_result;
    }

    if CS_STOPPED != (*p_state).eState {
        return f_result;
    }

    let start = clock();
    (*p_state).iPrevStartTime = start as PERFTIMERTIME;

    if start == -1 {
        return f_result;
    }

    (*p_state).eState = CS_RUNNING;
    f_result = TRUE;

    f_result
}

/// Original function: `PerfTimerStop` at `original/jxrlib/image/sys/perfTimerANSI.c:157`.
pub unsafe fn perf_timer_stop(p_state: *mut PERFTIMERSTATE) -> Bool {
    let mut f_result = FALSE;

    if p_state.is_null() {
        return f_result;
    }

    if CS_RUNNING != (*p_state).eState {
        return f_result;
    }

    f_result = accumulate_time(p_state, std::ptr::addr_of_mut!((*p_state).iElapsedTime));
    (*p_state).eState = CS_STOPPED;
    f_result = TRUE;

    f_result
}

/// Original function: `PerfTimerGetResults` at `original/jxrlib/image/sys/perfTimerANSI.c:185`.
pub unsafe fn perf_timer_get_results(
    p_state: *mut PERFTIMERSTATE,
    p_results: *mut PERFTIMERRESULTS,
) -> Bool {
    let mut f_result = FALSE;

    if p_state.is_null() {
        return f_result;
    }

    if CS_STOPPED != (*p_state).eState && CS_RUNNING != (*p_state).eState {
        return f_result;
    }

    let mut i_elapsed_time = (*p_state).iElapsedTime;
    if CS_RUNNING == (*p_state).eState {
        f_result = accumulate_time(p_state, std::ptr::addr_of_mut!(i_elapsed_time));
        if f_result == FALSE {
            return f_result;
        }
    }

    (*p_results).iElapsedTime = ((i_elapsed_time as libc::c_float)
        * (NANOSECONDS_PER_SECOND as libc::c_float / CLOCKS_PER_SEC as libc::c_float))
        as PERFTIMERTIME;
    (*p_results).iTicksPerSecond = CLOCKS_PER_SEC as PERFTIMERTIME;
    (*p_results).iZeroTimeIntervals = (*p_state).iZeroTimeIntervals;
    f_result = TRUE;

    f_result
}

/// Original function: `PerfTimerCopyStartTime` at `original/jxrlib/image/sys/perfTimerANSI.c:229`.
pub unsafe fn perf_timer_copy_start_time(
    p_dest_perf_timer: *mut PERFTIMERSTATE,
    p_src_perf_timer: *mut PERFTIMERSTATE,
) -> Bool {
    let mut f_result = FALSE;

    if p_dest_perf_timer.is_null() {
        return f_result;
    }

    if p_src_perf_timer.is_null() {
        return f_result;
    }

    if CS_RUNNING != (*p_dest_perf_timer).eState {
        return f_result;
    }

    if CS_RUNNING != (*p_src_perf_timer).eState {
        return f_result;
    }

    if 0 != (*p_dest_perf_timer).iElapsedTime {
        return f_result;
    }

    (*p_dest_perf_timer).iPrevStartTime = (*p_src_perf_timer).iPrevStartTime;
    f_result = TRUE;

    f_result
}
