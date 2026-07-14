// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::image::sys::strcodec::{idx_cc, tagPostProcInfo, MAX_CHANNELS};
use crate::{Bool, Int, PixelI, ICERR_ERROR, ICERR_OK, U8};

/// Original function: `smoothMB` at `original/jxrlib/image/decode/postprocess.c:32`.
pub unsafe fn smooth_mb(p1: *mut PixelI, p0: *mut PixelI, q0: *mut PixelI, q1: *mut PixelI) {
    let delta = (((*q0 - *p0) << 2) + (*p1 - *q1)) >> 3;

    *q0 -= delta;
    *p0 += delta;
}

/// Original function: `smooth` at `original/jxrlib/image/decode/postprocess.c:41`.
pub unsafe fn smooth(
    p2: *mut PixelI,
    p1: *mut PixelI,
    p0: *mut PixelI,
    q0: *mut PixelI,
    q1: *mut PixelI,
    q2: *mut PixelI,
) {
    let delta = (((*q0 - *p0) << 2) + (*p1 - *q1)) >> 3;

    *q0 -= delta;
    *p0 += delta;

    *p1 = (*p1 >> 1) + ((*p0 + *p2) >> 2);
    *q1 = (*q1 >> 1) + ((*q0 + *q2) >> 2);
}

/// Original function: `initPostProc` at `original/jxrlib/image/decode/postprocess.c:53`.
pub unsafe fn init_post_proc(
    str_post_proc_info: *mut [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
    mb_width: usize,
    i_num_channels: usize,
) -> Int {
    let str_post_proc_info = &mut *str_post_proc_info;
    let b32bit = std::mem::size_of::<libc::c_int>() == 4;

    let mut j = 0;
    while j < i_num_channels {
        let mut i = 0;
        while i < 2 {
            if b32bit
                && ((((mb_width + 2) >> 16).wrapping_mul(std::mem::size_of::<tagPostProcInfo>()))
                    & 0xffff0000)
                    != 0
            {
                return ICERR_ERROR;
            }

            str_post_proc_info[j][i] =
                libc::malloc((mb_width + 2).wrapping_mul(std::mem::size_of::<tagPostProcInfo>()))
                    .cast::<tagPostProcInfo>();
            debug_assert!(!str_post_proc_info[j][i].is_null());
            if str_post_proc_info[j][i].is_null() {
                return ICERR_ERROR;
            }
            str_post_proc_info[j][i] = str_post_proc_info[j][i].add(1);

            (*str_post_proc_info[j][i].offset(-1)).ucMBTexture = 3;
            let mut l = 0;
            while l < 4 {
                let mut k = 0;
                while k < 4 {
                    (*str_post_proc_info[j][i].offset(-1)).ucBlockTexture[l][k] = 3;
                    k += 1;
                }
                l += 1;
            }
            *str_post_proc_info[j][i].add(mb_width) = *str_post_proc_info[j][i].offset(-1);

            i += 1;
        }
        j += 1;
    }

    ICERR_OK
}

/// Original function: `termPostProc` at `original/jxrlib/image/decode/postprocess.c:87`.
pub unsafe fn term_post_proc(
    str_post_proc_info: *mut [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
    i_num_channels: usize,
) {
    let str_post_proc_info = &mut *str_post_proc_info;
    let mut j = 0;

    while j < i_num_channels {
        let mut i = 0;
        while i < 2 {
            if !str_post_proc_info[j][i].is_null() {
                libc::free(str_post_proc_info[j][i].offset(-1).cast::<libc::c_void>());
            }
            i += 1;
        }
        j += 1;
    }
}

/// Original function: `slideOneMBRow` at `original/jxrlib/image/decode/postprocess.c:100`.
pub unsafe fn slide_one_mb_row(
    str_post_proc_info: *mut [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
    i_num_channels: usize,
    mb_width: usize,
    top: Bool,
    bottom: Bool,
) {
    let str_post_proc_info = &mut *str_post_proc_info;
    let mut i = 0;
    while i < i_num_channels {
        let bar = str_post_proc_info[i][0];
        str_post_proc_info[i][0] = str_post_proc_info[i][1];
        str_post_proc_info[i][1] = bar;

        if top != 0 {
            let mut j = 0;
            while j < mb_width {
                *str_post_proc_info[i][0].add(j) = *str_post_proc_info[i][0].offset(-1);
                j += 1;
            }
        }

        if bottom != 0 {
            let mut j = 0;
            while j < mb_width {
                *str_post_proc_info[i][1].add(j) = *str_post_proc_info[i][1].offset(-1);
                j += 1;
            }
        }
        i += 1;
    }
}

/// Original function: `updatePostProcInfo` at `original/jxrlib/image/decode/postprocess.c:126`.
pub unsafe fn update_post_proc_info(
    str_post_proc_info: *mut [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
    p_mb: *mut PixelI,
    mb_x: usize,
    cc: usize,
) {
    let str_post_proc_info = &mut *str_post_proc_info;
    let p_mb_info = str_post_proc_info[cc][1].add(mb_x);

    (*p_mb_info).iMBDC = *p_mb.add(0);

    (*p_mb_info).ucMBTexture = 0;
    let mut i = 16;
    while i < 256 {
        if *p_mb.add(i) != 0 {
            (*p_mb_info).ucMBTexture = 3;
            break;
        }
        i += 16;
    }

    let mut j = 0;
    while j < 4 {
        let mut i = 0;
        while i < 4 {
            let p = p_mb.add(i * 64 + j * 16);
            (*p_mb_info).ucBlockTexture[j][i] = 0;
            let mut k = 1;
            while k < 16 {
                if *p.add(k) != 0 {
                    (*p_mb_info).ucBlockTexture[j][i] = 3;
                    break;
                }
                k += 1;
            }
            i += 1;
        }
        j += 1;
    }
}

/// Original function: `postProcMB` at `original/jxrlib/image/decode/postprocess.c:164`.
pub unsafe fn post_proc_mb(
    str_post_proc_info: *mut [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
    p0: *mut PixelI,
    p1: *mut PixelI,
    mb_x: usize,
    cc: usize,
    threshold: Int,
) {
    let str_post_proc_info = &mut *str_post_proc_info;
    let p_mbb = str_post_proc_info[cc][0].add(mb_x);
    let p_mba = p_mbb.offset(-1);
    let p_mbd = str_post_proc_info[cc][1].add(mb_x);
    let p_mbc = p_mbd.offset(-1);

    if (*p_mba).ucMBTexture as Int + (*p_mbc).ucMBTexture as Int == 0
        && ((*p_mba).iMBDC - (*p_mbc).iMBDC).abs() <= threshold
    {
        smooth_mb(
            p0.offset(-256 + 10 * 16),
            p0.offset(-256 + 11 * 16),
            p1.offset(-256 + 8 * 16),
            p1.offset(-256 + 9 * 16),
        );
        smooth_mb(
            p0.offset(-256 + 14 * 16),
            p0.offset(-256 + 15 * 16),
            p1.offset(-256 + 12 * 16),
            p1.offset(-256 + 13 * 16),
        );
    }

    if (*p_mbb).ucMBTexture as Int + (*p_mbd).ucMBTexture as Int == 0
        && ((*p_mbb).iMBDC - (*p_mbd).iMBDC).abs() <= threshold
    {
        smooth_mb(p0.add(2 * 16), p0.add(3 * 16), p1.add(0), p1.add(16));
        smooth_mb(
            p0.add(6 * 16),
            p0.add(7 * 16),
            p1.add(4 * 16),
            p1.add(5 * 16),
        );
    }

    if (*p_mba).ucMBTexture as Int + (*p_mbb).ucMBTexture as Int == 0
        && ((*p_mba).iMBDC - (*p_mbb).iMBDC).abs() <= threshold
    {
        smooth_mb(
            p0.offset(-256 + 10 * 16),
            p0.offset(-256 + 14 * 16),
            p0.add(2 * 16),
            p0.add(6 * 16),
        );
        smooth_mb(
            p0.offset(-256 + 11 * 16),
            p0.offset(-256 + 15 * 16),
            p0.add(3 * 16),
            p0.add(7 * 16),
        );
    }

    if (*p_mbc).ucMBTexture as Int + (*p_mbd).ucMBTexture as Int == 0
        && ((*p_mbc).iMBDC - (*p_mbd).iMBDC).abs() <= threshold
    {
        smooth_mb(
            p1.offset(-256 + 8 * 16),
            p1.offset(-256 + 12 * 16),
            p1.add(0),
            p1.add(4 * 16),
        );
        smooth_mb(
            p1.offset(-256 + 9 * 16),
            p1.offset(-256 + 13 * 16),
            p1.add(16),
            p1.add(5 * 16),
        );
    }

    (*p_mbd).iBlockDC[0][0] = *p1.add(0);
    (*p_mbd).iBlockDC[0][1] = *p1.add(4 * 16);
    (*p_mbd).iBlockDC[1][0] = *p1.add(16);
    (*p_mbd).iBlockDC[1][1] = *p1.add(5 * 16);

    (*p_mbb).iBlockDC[2][0] = *p0.add(2 * 16);
    (*p_mbb).iBlockDC[2][1] = *p0.add(6 * 16);
    (*p_mbb).iBlockDC[3][0] = *p0.add(3 * 16);
    (*p_mbb).iBlockDC[3][1] = *p0.add(7 * 16);

    (*p_mbc).iBlockDC[0][2] = *p1.offset(8 * 16 - 256);
    (*p_mbc).iBlockDC[0][3] = *p1.offset(12 * 16 - 256);
    (*p_mbc).iBlockDC[1][2] = *p1.offset(9 * 16 - 256);
    (*p_mbc).iBlockDC[1][3] = *p1.offset(13 * 16 - 256);

    (*p_mba).iBlockDC[2][2] = *p0.offset(10 * 16 - 256);
    (*p_mba).iBlockDC[2][3] = *p0.offset(14 * 16 - 256);
    (*p_mba).iBlockDC[3][2] = *p0.offset(11 * 16 - 256);
    (*p_mba).iBlockDC[3][3] = *p0.offset(15 * 16 - 256);
}

/// Original function: `postProcBlock` at `original/jxrlib/image/decode/postprocess.c:231`.
pub unsafe fn post_proc_block(
    str_post_proc_info: *mut [[*mut tagPostProcInfo; 2]; MAX_CHANNELS],
    p0: *mut PixelI,
    p1: *mut PixelI,
    mb_x: usize,
    cc: usize,
    threshold: Int,
) {
    let mut dc = [[0 as Int; 5]; 5];
    let mut texture = [[0 as U8; 5]; 5];
    let str_post_proc_info = &mut *str_post_proc_info;
    let p_mbb = str_post_proc_info[cc][0].add(mb_x);
    let p_mba = p_mbb.offset(-1);
    let p_mbd = str_post_proc_info[cc][1].add(mb_x);
    let p_mbc = p_mbd.offset(-1);

    let mut j = 0;
    while j < 4 {
        let mut i = 0;
        while i < 4 {
            dc[j][i] = (*p_mba).iBlockDC[j][i];
            texture[j][i] = (*p_mba).ucBlockTexture[j][i];
            i += 1;
        }

        dc[4][j] = (*p_mbc).iBlockDC[0][j];
        texture[4][j] = (*p_mbc).ucBlockTexture[0][j];

        dc[j][4] = (*p_mbb).iBlockDC[j][0];
        texture[j][4] = (*p_mbb).ucBlockTexture[j][0];
        j += 1;
    }

    dc[4][4] = (*p_mbd).iBlockDC[0][0];
    texture[4][4] = (*p_mbd).ucBlockTexture[0][0];

    let mut j = 0;
    while j < 4 {
        let mut i = 0;
        while i < 4 {
            let pc = p0.offset(-256 + (i * 64 + j * 16) as isize);

            if (texture[j][i] as Int + texture[j + 1][i] as Int) < 3
                && (dc[j][i] - dc[j + 1][i]).abs() <= threshold
            {
                let pt = if j < 3 {
                    pc.add(16)
                } else {
                    p1.offset(-256 + (i * 64) as isize)
                };
                let mut k = 0;
                while k < 4 {
                    smooth(
                        pc.add(idx_cc[1][k] as usize),
                        pc.add(idx_cc[2][k] as usize),
                        pc.add(idx_cc[3][k] as usize),
                        pt.add(idx_cc[0][k] as usize),
                        pt.add(idx_cc[1][k] as usize),
                        pt.add(idx_cc[2][k] as usize),
                    );
                    k += 1;
                }
            }

            if (texture[j][i] as Int + texture[j][i + 1] as Int) < 3
                && (dc[j][i] - dc[j][i + 1]).abs() <= threshold
            {
                let pt = pc.add(64);
                let mut k = 0;
                while k < 4 {
                    smooth(
                        pc.add(idx_cc[k][1] as usize),
                        pc.add(idx_cc[k][2] as usize),
                        pc.add(idx_cc[k][3] as usize),
                        pt.add(idx_cc[k][0] as usize),
                        pt.add(idx_cc[k][1] as usize),
                        pt.add(idx_cc[k][2] as usize),
                    );
                    k += 1;
                }
            }
            i += 1;
        }
        j += 1;
    }
}
