#[doc = r"Register block"]
#[repr(C)]
pub struct RegisterBlock {
    #[doc = "0x00 - SLCDC Control Register"]
    pub cr: CR,
    #[doc = "0x04 - SLCDC Mode Register"]
    pub mr: MR,
    #[doc = "0x08 - SLCDC Frame Rate Register"]
    pub frr: FRR,
    #[doc = "0x0c - SLCDC Display Register"]
    pub dr: DR,
    #[doc = "0x10 - SLCDC Status Register"]
    pub sr: SR,
    _reserved5: [u8; 0x0c],
    #[doc = "0x20 - SLCDC Interrupt Enable Register"]
    pub ier: IER,
    #[doc = "0x24 - SLCDC Interrupt Disable Register"]
    pub idr: IDR,
    #[doc = "0x28 - SLCDC Interrupt Mask Register"]
    pub imr: IMR,
    #[doc = "0x2c - SLCDC Interrupt Status Register"]
    pub isr: ISR,
    #[doc = "0x30 - SLCDC Segment Map Register 0"]
    pub smr0: SMR0,
    #[doc = "0x34 - SLCDC Segment Map Register 1"]
    pub smr1: SMR1,
    _reserved11: [u8; 0xac],
    #[doc = "0xe4 - SLCDC Write Protection Mode Register"]
    pub wpmr: WPMR,
    #[doc = "0xe8 - SLCDC Write Protection Status Register"]
    pub wpsr: WPSR,
    _reserved13: [u8; 0x0114],
    #[doc = "0x200 - SLCDC LSB Memory Register (com = 0)"]
    pub lmemr0: LMEMR0,
    #[doc = "0x204 - SLCDC MSB Memory Register (com = 0)"]
    pub mmemr0: MMEMR0,
    #[doc = "0x208 - SLCDC LSB Memory Register (com = 1)"]
    pub lmemr1: LMEMR1,
    #[doc = "0x20c - SLCDC MSB Memory Register (com = 1)"]
    pub mmemr1: MMEMR1,
    #[doc = "0x210 - SLCDC LSB Memory Register (com = 2)"]
    pub lmemr2: LMEMR2,
    #[doc = "0x214 - SLCDC MSB Memory Register (com = 2)"]
    pub mmemr2: MMEMR2,
    #[doc = "0x218 - SLCDC LSB Memory Register (com = 3)"]
    pub lmemr3: LMEMR3,
    #[doc = "0x21c - SLCDC MSB Memory Register (com = 3)"]
    pub mmemr3: MMEMR3,
    #[doc = "0x220 - SLCDC LSB Memory Register (com = 4)"]
    pub lmemr4: LMEMR4,
    #[doc = "0x224 - SLCDC MSB Memory Register (com = 4)"]
    pub mmemr4: MMEMR4,
    #[doc = "0x228 - SLCDC LSB Memory Register (com = 5)"]
    pub lmemr5: LMEMR5,
    #[doc = "0x22c - SLCDC MSB Memory Register (com = 5)"]
    pub mmemr5: MMEMR5,
}
#[doc = "CR (w) register accessor: an alias for `Reg<CR_SPEC>`"]
pub type CR = crate::Reg<cr::CR_SPEC>;
#[doc = "SLCDC Control Register"]
pub mod cr;
#[doc = "MR (rw) register accessor: an alias for `Reg<MR_SPEC>`"]
pub type MR = crate::Reg<mr::MR_SPEC>;
#[doc = "SLCDC Mode Register"]
pub mod mr;
#[doc = "FRR (rw) register accessor: an alias for `Reg<FRR_SPEC>`"]
pub type FRR = crate::Reg<frr::FRR_SPEC>;
#[doc = "SLCDC Frame Rate Register"]
pub mod frr;
#[doc = "DR (rw) register accessor: an alias for `Reg<DR_SPEC>`"]
pub type DR = crate::Reg<dr::DR_SPEC>;
#[doc = "SLCDC Display Register"]
pub mod dr;
#[doc = "SR (r) register accessor: an alias for `Reg<SR_SPEC>`"]
pub type SR = crate::Reg<sr::SR_SPEC>;
#[doc = "SLCDC Status Register"]
pub mod sr;
#[doc = "IER (w) register accessor: an alias for `Reg<IER_SPEC>`"]
pub type IER = crate::Reg<ier::IER_SPEC>;
#[doc = "SLCDC Interrupt Enable Register"]
pub mod ier;
#[doc = "IDR (w) register accessor: an alias for `Reg<IDR_SPEC>`"]
pub type IDR = crate::Reg<idr::IDR_SPEC>;
#[doc = "SLCDC Interrupt Disable Register"]
pub mod idr;
#[doc = "IMR (r) register accessor: an alias for `Reg<IMR_SPEC>`"]
pub type IMR = crate::Reg<imr::IMR_SPEC>;
#[doc = "SLCDC Interrupt Mask Register"]
pub mod imr;
#[doc = "ISR (r) register accessor: an alias for `Reg<ISR_SPEC>`"]
pub type ISR = crate::Reg<isr::ISR_SPEC>;
#[doc = "SLCDC Interrupt Status Register"]
pub mod isr;
#[doc = "SMR0 (rw) register accessor: an alias for `Reg<SMR0_SPEC>`"]
pub type SMR0 = crate::Reg<smr0::SMR0_SPEC>;
#[doc = "SLCDC Segment Map Register 0"]
pub mod smr0;
#[doc = "SMR1 (rw) register accessor: an alias for `Reg<SMR1_SPEC>`"]
pub type SMR1 = crate::Reg<smr1::SMR1_SPEC>;
#[doc = "SLCDC Segment Map Register 1"]
pub mod smr1;
#[doc = "WPMR (rw) register accessor: an alias for `Reg<WPMR_SPEC>`"]
pub type WPMR = crate::Reg<wpmr::WPMR_SPEC>;
#[doc = "SLCDC Write Protection Mode Register"]
pub mod wpmr;
#[doc = "WPSR (r) register accessor: an alias for `Reg<WPSR_SPEC>`"]
pub type WPSR = crate::Reg<wpsr::WPSR_SPEC>;
#[doc = "SLCDC Write Protection Status Register"]
pub mod wpsr;
#[doc = "LMEMR0 (rw) register accessor: an alias for `Reg<LMEMR0_SPEC>`"]
pub type LMEMR0 = crate::Reg<lmemr0::LMEMR0_SPEC>;
#[doc = "SLCDC LSB Memory Register (com = 0)"]
pub mod lmemr0;
#[doc = "MMEMR0 (rw) register accessor: an alias for `Reg<MMEMR0_SPEC>`"]
pub type MMEMR0 = crate::Reg<mmemr0::MMEMR0_SPEC>;
#[doc = "SLCDC MSB Memory Register (com = 0)"]
pub mod mmemr0;
#[doc = "LMEMR1 (rw) register accessor: an alias for `Reg<LMEMR1_SPEC>`"]
pub type LMEMR1 = crate::Reg<lmemr1::LMEMR1_SPEC>;
#[doc = "SLCDC LSB Memory Register (com = 1)"]
pub mod lmemr1;
#[doc = "MMEMR1 (rw) register accessor: an alias for `Reg<MMEMR1_SPEC>`"]
pub type MMEMR1 = crate::Reg<mmemr1::MMEMR1_SPEC>;
#[doc = "SLCDC MSB Memory Register (com = 1)"]
pub mod mmemr1;
#[doc = "LMEMR2 (rw) register accessor: an alias for `Reg<LMEMR2_SPEC>`"]
pub type LMEMR2 = crate::Reg<lmemr2::LMEMR2_SPEC>;
#[doc = "SLCDC LSB Memory Register (com = 2)"]
pub mod lmemr2;
#[doc = "MMEMR2 (rw) register accessor: an alias for `Reg<MMEMR2_SPEC>`"]
pub type MMEMR2 = crate::Reg<mmemr2::MMEMR2_SPEC>;
#[doc = "SLCDC MSB Memory Register (com = 2)"]
pub mod mmemr2;
#[doc = "LMEMR3 (rw) register accessor: an alias for `Reg<LMEMR3_SPEC>`"]
pub type LMEMR3 = crate::Reg<lmemr3::LMEMR3_SPEC>;
#[doc = "SLCDC LSB Memory Register (com = 3)"]
pub mod lmemr3;
#[doc = "MMEMR3 (rw) register accessor: an alias for `Reg<MMEMR3_SPEC>`"]
pub type MMEMR3 = crate::Reg<mmemr3::MMEMR3_SPEC>;
#[doc = "SLCDC MSB Memory Register (com = 3)"]
pub mod mmemr3;
#[doc = "LMEMR4 (rw) register accessor: an alias for `Reg<LMEMR4_SPEC>`"]
pub type LMEMR4 = crate::Reg<lmemr4::LMEMR4_SPEC>;
#[doc = "SLCDC LSB Memory Register (com = 4)"]
pub mod lmemr4;
#[doc = "MMEMR4 (rw) register accessor: an alias for `Reg<MMEMR4_SPEC>`"]
pub type MMEMR4 = crate::Reg<mmemr4::MMEMR4_SPEC>;
#[doc = "SLCDC MSB Memory Register (com = 4)"]
pub mod mmemr4;
#[doc = "LMEMR5 (rw) register accessor: an alias for `Reg<LMEMR5_SPEC>`"]
pub type LMEMR5 = crate::Reg<lmemr5::LMEMR5_SPEC>;
#[doc = "SLCDC LSB Memory Register (com = 5)"]
pub mod lmemr5;
#[doc = "MMEMR5 (rw) register accessor: an alias for `Reg<MMEMR5_SPEC>`"]
pub type MMEMR5 = crate::Reg<mmemr5::MMEMR5_SPEC>;
#[doc = "SLCDC MSB Memory Register (com = 5)"]
pub mod mmemr5;
