#[doc = r"Register block"]
#[repr(C)]
pub struct RegisterBlock {
    #[doc = "0x00 - Interrupt Set Command Register"]
    pub iscr: ISCR,
    #[doc = "0x04 - Interrupt Clear Command Register"]
    pub iccr: ICCR,
    #[doc = "0x08 - Interrupt Pending Register"]
    pub ipr: IPR,
    #[doc = "0x0c - Interrupt Enable Command Register"]
    pub iecr: IECR,
    #[doc = "0x10 - Interrupt Disable Command Register"]
    pub idcr: IDCR,
    #[doc = "0x14 - Interrupt Mask Register"]
    pub imr: IMR,
    #[doc = "0x18 - Interrupt Status Register"]
    pub isr: ISR,
}
#[doc = "ISCR (w) register accessor: an alias for `Reg<ISCR_SPEC>`"]
pub type ISCR = crate::Reg<iscr::ISCR_SPEC>;
#[doc = "Interrupt Set Command Register"]
pub mod iscr;
#[doc = "ICCR (w) register accessor: an alias for `Reg<ICCR_SPEC>`"]
pub type ICCR = crate::Reg<iccr::ICCR_SPEC>;
#[doc = "Interrupt Clear Command Register"]
pub mod iccr;
#[doc = "IPR (r) register accessor: an alias for `Reg<IPR_SPEC>`"]
pub type IPR = crate::Reg<ipr::IPR_SPEC>;
#[doc = "Interrupt Pending Register"]
pub mod ipr;
#[doc = "IECR (w) register accessor: an alias for `Reg<IECR_SPEC>`"]
pub type IECR = crate::Reg<iecr::IECR_SPEC>;
#[doc = "Interrupt Enable Command Register"]
pub mod iecr;
#[doc = "IDCR (w) register accessor: an alias for `Reg<IDCR_SPEC>`"]
pub type IDCR = crate::Reg<idcr::IDCR_SPEC>;
#[doc = "Interrupt Disable Command Register"]
pub mod idcr;
#[doc = "IMR (r) register accessor: an alias for `Reg<IMR_SPEC>`"]
pub type IMR = crate::Reg<imr::IMR_SPEC>;
#[doc = "Interrupt Mask Register"]
pub mod imr;
#[doc = "ISR (r) register accessor: an alias for `Reg<ISR_SPEC>`"]
pub type ISR = crate::Reg<isr::ISR_SPEC>;
#[doc = "Interrupt Status Register"]
pub mod isr;
