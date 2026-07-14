// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::PixelI;

/// Original function: `strDCT2x2dn` at `original/jxrlib/image/sys/strTransform.c:35`.
pub unsafe fn str_dct2x2dn(pa: *mut PixelI, pb: *mut PixelI, pc: *mut PixelI, pd: *mut PixelI) {
    let mut a = *pa;
    let mut b = *pb;
    let c_orig = *pc;
    let mut d = *pd;

    a += d;
    b -= c_orig;
    let t = (a - b) >> 1;
    let c = t - d;
    d = t - c_orig;
    a -= d;
    b += c;

    *pa = a;
    *pb = b;
    *pc = c;
    *pd = d;
}

/// Original function: `strDCT2x2up` at `original/jxrlib/image/sys/strTransform.c:57`.
pub unsafe fn str_dct2x2up(pa: *mut PixelI, pb: *mut PixelI, pc: *mut PixelI, pd: *mut PixelI) {
    let mut a = *pa;
    let mut b = *pb;
    let c_orig = *pc;
    let mut d = *pd;

    a += d;
    b -= c_orig;
    let t = (a - b + 1) >> 1;
    let c = t - d;
    d = t - c_orig;
    a -= d;
    b += c;

    *pa = a;
    *pb = b;
    *pc = c;
    *pd = d;
}

/// Original function: `FOURBUTTERFLY_HARDCODED1` at `original/jxrlib/image/sys/strTransform.c:79`.
pub unsafe fn fourbutterfly_hardcoded1(p: *mut PixelI) {
    str_dct2x2dn(p.add(0), p.add(4), p.add(8), p.add(12));
    str_dct2x2dn(p.add(1), p.add(5), p.add(9), p.add(13));
    str_dct2x2dn(p.add(2), p.add(6), p.add(10), p.add(14));
    str_dct2x2dn(p.add(3), p.add(7), p.add(11), p.add(15));
}
