//! Kani proofs of src/accel-rs/src/io.rs and sync.rs, the guest support library's own unsafe code, compiled for the
//! host as they are, against stubs of the OpenVM API they call (stubs/). Run: verify/run_kani.sh.
//!
//! - sync: every `__sync_*` builtin returns the value before the operation and leaves the operation's result, for
//!   every value of every width; `__sync_bool_compare_and_swap_*` says whether it swapped.
//! - io: `write_output` appends, so that the 32 bytes revealed are the bytes written so far, in order, then zeros,
//!   for any calls whose total is at most 32 bytes, with no access out of bounds; a total over 32 panics, as does a
//!   null buffer; `read_input` reads one record however often it is called, and hands back the same buffer and length
//!   each time; a null out-parameter panics.
//!
//! The RV32 line's read_record (an aligned buffer filled by hint stores) is not proved: Kani builds for the host,
//! which is 64-bit.
#![no_std]
#![allow(clippy::missing_safety_doc)]

#[path = "../../../src/accel-rs/src/io.rs"]
pub mod io;
#[path = "../../../src/accel-rs/src/sync.rs"]
pub mod sync;

#[cfg(kani)]
mod proofs {
    use crate::io::{read_input, write_output};
    use crate::sync::*;
    use openvm::io::{RECORDS, REVEALED};

    macro_rules! rmw_proof {
        ($name:ident, $f:ident, $ty:ty, $op:expr) => {
            #[kani::proof]
            fn $name() {
                let mut x: $ty = kani::any();
                let v: $ty = kani::any();
                let old = x;
                let r = unsafe { $f(&mut x, v) };
                assert_eq!(r, old);
                assert_eq!(x, $op(old, v));
            }
        };
    }

    macro_rules! width_proofs {
        ($ty:ty, $val_cas:ident, $bool_cas:ident, $tas:ident, $add:ident, $sub:ident, $and:ident, $or:ident,
         $xor:ident, $nand:ident, $p_cas:ident, $p_bcas:ident, $p_tas:ident, $p_add:ident, $p_sub:ident,
         $p_and:ident, $p_or:ident, $p_xor:ident, $p_nand:ident) => {
            #[kani::proof]
            fn $p_cas() {
                let mut x: $ty = kani::any();
                let (old, new): ($ty, $ty) = (kani::any(), kani::any());
                let before = x;
                let r = unsafe { $val_cas(&mut x, old, new) };
                assert_eq!(r, before);
                assert_eq!(x, if before == old { new } else { before });
            }
            #[kani::proof]
            fn $p_bcas() {
                let mut x: $ty = kani::any();
                let (old, new): ($ty, $ty) = (kani::any(), kani::any());
                let before = x;
                let swapped = unsafe { $bool_cas(&mut x, old, new) };
                assert_eq!(swapped, before == old);
                assert_eq!(x, if swapped { new } else { before });
            }
            #[kani::proof]
            fn $p_tas() {
                let mut x: $ty = kani::any();
                let v: $ty = kani::any();
                let before = x;
                assert_eq!(unsafe { $tas(&mut x, v) }, before);
                assert_eq!(x, v);
            }
            rmw_proof!($p_add, $add, $ty, |a: $ty, b: $ty| a.wrapping_add(b));
            rmw_proof!($p_sub, $sub, $ty, |a: $ty, b: $ty| a.wrapping_sub(b));
            rmw_proof!($p_and, $and, $ty, |a: $ty, b: $ty| a & b);
            rmw_proof!($p_or, $or, $ty, |a: $ty, b: $ty| a | b);
            rmw_proof!($p_xor, $xor, $ty, |a: $ty, b: $ty| a ^ b);
            rmw_proof!($p_nand, $nand, $ty, |a: $ty, b: $ty| !(a & b));
        };
    }

    width_proofs!(u8, __sync_val_compare_and_swap_1, __sync_bool_compare_and_swap_1, __sync_lock_test_and_set_1,
        __sync_fetch_and_add_1, __sync_fetch_and_sub_1, __sync_fetch_and_and_1, __sync_fetch_and_or_1,
        __sync_fetch_and_xor_1, __sync_fetch_and_nand_1, cas_1, bcas_1, tas_1, add_1, sub_1, and_1, or_1, xor_1, nand_1);
    width_proofs!(u16, __sync_val_compare_and_swap_2, __sync_bool_compare_and_swap_2, __sync_lock_test_and_set_2,
        __sync_fetch_and_add_2, __sync_fetch_and_sub_2, __sync_fetch_and_and_2, __sync_fetch_and_or_2,
        __sync_fetch_and_xor_2, __sync_fetch_and_nand_2, cas_2, bcas_2, tas_2, add_2, sub_2, and_2, or_2, xor_2, nand_2);
    width_proofs!(u32, __sync_val_compare_and_swap_4, __sync_bool_compare_and_swap_4, __sync_lock_test_and_set_4,
        __sync_fetch_and_add_4, __sync_fetch_and_sub_4, __sync_fetch_and_and_4, __sync_fetch_and_or_4,
        __sync_fetch_and_xor_4, __sync_fetch_and_nand_4, cas_4, bcas_4, tas_4, add_4, sub_4, and_4, or_4, xor_4, nand_4);
    width_proofs!(u64, __sync_val_compare_and_swap_8, __sync_bool_compare_and_swap_8, __sync_lock_test_and_set_8,
        __sync_fetch_and_add_8, __sync_fetch_and_sub_8, __sync_fetch_and_and_8, __sync_fetch_and_or_8,
        __sync_fetch_and_xor_8, __sync_fetch_and_nand_8, cas_8, bcas_8, tas_8, add_8, sub_8, and_8, or_8, xor_8, nand_8);

    #[kani::proof]
    fn synchronize() {
        __sync_synchronize();
    }

    /// Up to three writes whose total is at most 32 bytes: the revealed window is their concatenation, then zeros.
    #[kani::proof]
    #[kani::unwind(34)]
    fn write_output_appends() {
        let data: [u8; 32] = kani::any();
        let (a, b, c): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
        kani::assume(a <= 32 && b <= 32 - a && c <= 32 - a - b);
        unsafe {
            write_output(data.as_ptr(), a);
            write_output(data.as_ptr().add(a), b);
            write_output(data.as_ptr().add(a + b), c);
        }
        let total = a + b + c;
        if total > 0 {
            let revealed = unsafe { REVEALED };
            let i: usize = kani::any();
            kani::assume(i < 32);
            assert_eq!(revealed[i], if i < total { data[i] } else { 0 });
        }
    }

    /// A write past the 32 bytes panics, rather than dropping bytes.
    #[kani::proof]
    #[kani::should_panic]
    #[kani::unwind(34)]
    fn write_output_refuses_more_than_32() {
        let data: [u8; 33] = kani::any();
        let (a, b): (usize, usize) = (kani::any(), kani::any());
        kani::assume(a <= 32 && b <= 33 && a + b > 32);
        unsafe {
            write_output(data.as_ptr(), a);
            write_output(data.as_ptr().add(a), b);
        }
    }

    /// A null buffer with bytes to write panics; with none, nothing happens.
    #[kani::proof]
    #[kani::should_panic]
    fn write_output_refuses_null() {
        let size: usize = kani::any();
        kani::assume(size > 0 && size <= 32);
        unsafe { write_output(core::ptr::null(), size) };
    }

    /// Two calls read one record and hand back the same buffer and length; the buffer holds the record.
    #[kani::proof]
    #[kani::unwind(6)]
    fn read_input_is_idempotent() {
        let (mut p1, mut n1): (*const u8, usize) = (core::ptr::null(), 0);
        let (mut p2, mut n2): (*const u8, usize) = (core::ptr::null(), 0);
        unsafe {
            read_input(&mut p1, &mut n1);
            read_input(&mut p2, &mut n2);
        }
        assert_eq!(unsafe { RECORDS }, 1);
        assert_eq!(p1, p2);
        assert_eq!(n1, n2);
        assert!(n1 <= openvm::io::MAX_RECORD);
        if n1 > 0 {
            let i: usize = kani::any();
            kani::assume(i < n1);
            let _byte = unsafe { *p1.add(i) };
        }
    }

    /// A null out-parameter panics.
    #[kani::proof]
    #[kani::should_panic]
    #[kani::unwind(6)]
    fn read_input_refuses_null() {
        let mut n: usize = 0;
        unsafe { read_input(core::ptr::null_mut(), &mut n) };
    }
}
