//! Peripheral access for ATSAM4LC2, ATSAM4LC4, and ATSAM4LC8 microcontrollers.
//!
//! This crate re-exports the shared peripheral and interrupt API. Set memory
//! sizes and linker layout for the specific chip in the firmware project.

#![no_std]

#[doc(no_inline)]
pub use atsam4lc8c_pac::*;
