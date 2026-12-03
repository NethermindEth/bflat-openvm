//! The RV32 hint calls io.rs makes on OpenVM's 32-bit line, which the host build of the proofs (64-bit) leaves out.
#![no_std]
pub fn hint_input() {}
pub unsafe fn hint_buffer_chunked(_ptr: *mut u8, _words: usize) {}
