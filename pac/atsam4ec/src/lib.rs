//! Peripheral access for ATSAM4E8C and ATSAM4E16C microcontrollers.
//!
//! This crate re-exports the shared peripheral and interrupt API. Set memory
//! sizes and linker layout for the specific chip in the firmware project.

#![no_std]

#[doc(no_inline)]
pub use atsam4e16c_pac::*;
