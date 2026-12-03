//! The part of OpenVM's guest API io.rs calls, for the proofs: the hint stream gives any record of up to MAX_RECORD
//! bytes, and the public output is a 32-byte window the proofs read back.
#![no_std]
extern crate alloc;

pub mod io {
    use alloc::vec::Vec;

    /// The longest record the proofs read: enough for the buffer to be kept and handed out, short enough to unwind.
    pub const MAX_RECORD: usize = 4;

    /// The 32 bytes last revealed, for the proofs to check.
    pub static mut REVEALED: [u8; 32] = [0; 32];
    /// How many records were read: read_input must read one at most.
    pub static mut RECORDS: usize = 0;

    pub fn read_vec() -> Vec<u8> {
        unsafe { RECORDS += 1 };
        let len: usize = kani::any();
        kani::assume(len <= MAX_RECORD);
        let mut v = Vec::with_capacity(len);
        for _ in 0..len {
            v.push(kani::any());
        }
        v
    }

    pub fn read_u32() -> u32 {
        kani::any()
    }

    pub fn reveal_bytes32(bytes: [u8; 32]) {
        unsafe { REVEALED = bytes };
    }
}
