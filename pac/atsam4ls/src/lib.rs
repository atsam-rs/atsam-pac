//! Peripheral access for ATSAM4LS2, ATSAM4LS4, and ATSAM4LS8 microcontrollers.
//!
//! This crate re-exports the shared peripheral and interrupt API. Set memory
//! sizes and linker layout for the specific chip in the firmware project.

#![no_std]

#[doc(no_inline)]
pub use atsam4ls8c_pac::*;
