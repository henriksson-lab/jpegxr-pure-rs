// Auto-generated scaffold for a faithful JXRLib translation restart.
// Keep one Rust item per original C item; replace stubs bottom-up.

use crate::{Bool, FALSE, TRUE, U16, U32, U8};

/// Original struct: `_GUID` at `original/jxrlib/common/include/guiddef.h:43`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GUID {
    pub Data1: U32,
    pub Data2: U16,
    pub Data3: U16,
    pub Data4: [U8; 8],
}

/// Original function: `InlineIsEqualGUID` at `original/jxrlib/common/include/guiddef.h:176`.
pub unsafe fn inline_is_equal_guid(rguid1: *const GUID, rguid2: *const GUID) -> Bool {
    if (*rguid1).Data1 == (*rguid2).Data1
        && (*rguid1).Data2 == (*rguid2).Data2
        && (*rguid1).Data3 == (*rguid2).Data3
        && (*rguid1).Data4 == (*rguid2).Data4
    {
        TRUE
    } else {
        FALSE
    }
}

/// Original function: `IsEqualGUID` at `original/jxrlib/common/include/guiddef.h:185`.
pub unsafe fn is_equal_guid(rguid1: *const GUID, rguid2: *const GUID) -> Bool {
    if std::ptr::addr_of!(*rguid1).cast::<U8>().read()
        == std::ptr::addr_of!(*rguid2).cast::<U8>().read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(1).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(1).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(2).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(2).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(3).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(3).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(4).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(4).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(5).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(5).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(6).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(6).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(7).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(7).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(8).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(8).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(9).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(9).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(10).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(10).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(11).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(11).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(12).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(12).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(13).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(13).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(14).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(14).read()
        && std::ptr::addr_of!(*rguid1).cast::<U8>().add(15).read()
            == std::ptr::addr_of!(*rguid2).cast::<U8>().add(15).read()
    {
        TRUE
    } else {
        FALSE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guid_equality_compares_all_fields() {
        let one = GUID {
            Data1: 0x6fddc324,
            Data2: 0x4e03,
            Data3: 0x4bfe,
            Data4: [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0c],
        };
        let mut two = one;

        unsafe {
            assert_eq!(inline_is_equal_guid(&one, &two), TRUE);
            assert_eq!(is_equal_guid(&one, &two), TRUE);
        }

        two.Data4[7] ^= 1;
        unsafe {
            assert_eq!(inline_is_equal_guid(&one, &two), FALSE);
            assert_eq!(is_equal_guid(&one, &two), FALSE);
        }
    }

    #[test]
    fn guid_layout_is_16_bytes() {
        assert_eq!(std::mem::size_of::<GUID>(), 16);
    }
}
