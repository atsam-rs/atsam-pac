#[doc = r"Register block"]
#[repr(C)]
pub struct RegisterBlock {
    #[doc = "0x00 - Control Register"]
    pub cr: CR,
    #[doc = "0x04 - Mode Register"]
    pub mr: MR,
    #[doc = "0x08 - Time Register"]
    pub timr: TIMR,
    #[doc = "0x0c - Calendar Register"]
    pub calr: CALR,
    #[doc = "0x10 - Time Alarm Register"]
    pub timalr: TIMALR,
    #[doc = "0x14 - Calendar Alarm Register"]
    pub calalr: CALALR,
    #[doc = "0x18 - Status Register"]
    pub sr: SR,
    #[doc = "0x1c - Status Clear Command Register"]
    pub sccr: SCCR,
    #[doc = "0x20 - Interrupt Enable Register"]
    pub ier: IER,
    #[doc = "0x24 - Interrupt Disable Register"]
    pub idr: IDR,
    #[doc = "0x28 - Interrupt Mask Register"]
    pub imr: IMR,
    #[doc = "0x2c - Valid Entry Register"]
    pub ver: VER,
    _reserved12: [u8; 0x80],
    #[doc = "0xb0 - TimeStamp Time Register 0"]
    pub tstr0: TSTR0,
    #[doc = "0xb4 - TimeStamp Date Register 0"]
    pub tsdr0: TSDR0,
    #[doc = "0xb8 - TimeStamp Source Register 0"]
    pub tssr0: TSSR0,
    #[doc = "0xbc - TimeStamp Time Register 1"]
    pub tstr1: TSTR1,
    #[doc = "0xc0 - TimeStamp Date Register 1"]
    pub tsdr1: TSDR1,
    #[doc = "0xc4 - TimeStamp Source Register 1"]
    pub tssr1: TSSR1,
    _reserved18: [u8; 0x1c],
    #[doc = "0xe4 - Write Protection Mode Register"]
    pub wpmr: WPMR,
}
#[doc = "CR (rw) register accessor: an alias for `Reg<CR_SPEC>`"]
pub type CR = crate::Reg<cr::CR_SPEC>;
#[doc = "Control Register"]
pub mod cr;
#[doc = "MR (rw) register accessor: an alias for `Reg<MR_SPEC>`"]
pub type MR = crate::Reg<mr::MR_SPEC>;
#[doc = "Mode Register"]
pub mod mr;
#[doc = "TIMR (rw) register accessor: an alias for `Reg<TIMR_SPEC>`"]
pub type TIMR = crate::Reg<timr::TIMR_SPEC>;
#[doc = "Time Register"]
pub mod timr;
#[doc = "CALR (rw) register accessor: an alias for `Reg<CALR_SPEC>`"]
pub type CALR = crate::Reg<calr::CALR_SPEC>;
#[doc = "Calendar Register"]
pub mod calr;
#[doc = "TIMALR (rw) register accessor: an alias for `Reg<TIMALR_SPEC>`"]
pub type TIMALR = crate::Reg<timalr::TIMALR_SPEC>;
#[doc = "Time Alarm Register"]
pub mod timalr;
#[doc = "CALALR (rw) register accessor: an alias for `Reg<CALALR_SPEC>`"]
pub type CALALR = crate::Reg<calalr::CALALR_SPEC>;
#[doc = "Calendar Alarm Register"]
pub mod calalr;
#[doc = "SR (r) register accessor: an alias for `Reg<SR_SPEC>`"]
pub type SR = crate::Reg<sr::SR_SPEC>;
#[doc = "Status Register"]
pub mod sr;
#[doc = "SCCR (w) register accessor: an alias for `Reg<SCCR_SPEC>`"]
pub type SCCR = crate::Reg<sccr::SCCR_SPEC>;
#[doc = "Status Clear Command Register"]
pub mod sccr;
#[doc = "IER (w) register accessor: an alias for `Reg<IER_SPEC>`"]
pub type IER = crate::Reg<ier::IER_SPEC>;
#[doc = "Interrupt Enable Register"]
pub mod ier;
#[doc = "IDR (w) register accessor: an alias for `Reg<IDR_SPEC>`"]
pub type IDR = crate::Reg<idr::IDR_SPEC>;
#[doc = "Interrupt Disable Register"]
pub mod idr;
#[doc = "IMR (r) register accessor: an alias for `Reg<IMR_SPEC>`"]
pub type IMR = crate::Reg<imr::IMR_SPEC>;
#[doc = "Interrupt Mask Register"]
pub mod imr;
#[doc = "VER (r) register accessor: an alias for `Reg<VER_SPEC>`"]
pub type VER = crate::Reg<ver::VER_SPEC>;
#[doc = "Valid Entry Register"]
pub mod ver;
#[doc = "TSTR0 (r) register accessor: an alias for `Reg<TSTR0_SPEC>`"]
pub type TSTR0 = crate::Reg<tstr0::TSTR0_SPEC>;
#[doc = "TimeStamp Time Register 0"]
pub mod tstr0;
#[doc = "TSDR0 (r) register accessor: an alias for `Reg<TSDR0_SPEC>`"]
pub type TSDR0 = crate::Reg<tsdr0::TSDR0_SPEC>;
#[doc = "TimeStamp Date Register 0"]
pub mod tsdr0;
#[doc = "TSSR0 (r) register accessor: an alias for `Reg<TSSR0_SPEC>`"]
pub type TSSR0 = crate::Reg<tssr0::TSSR0_SPEC>;
#[doc = "TimeStamp Source Register 0"]
pub mod tssr0;
#[doc = "TSTR1 (r) register accessor: an alias for `Reg<TSTR1_SPEC>`"]
pub type TSTR1 = crate::Reg<tstr1::TSTR1_SPEC>;
#[doc = "TimeStamp Time Register 1"]
pub mod tstr1;
#[doc = "TSDR1 (r) register accessor: an alias for `Reg<TSDR1_SPEC>`"]
pub type TSDR1 = crate::Reg<tsdr1::TSDR1_SPEC>;
#[doc = "TimeStamp Date Register 1"]
pub mod tsdr1;
#[doc = "TSSR1 (r) register accessor: an alias for `Reg<TSSR1_SPEC>`"]
pub type TSSR1 = crate::Reg<tssr1::TSSR1_SPEC>;
#[doc = "TimeStamp Source Register 1"]
pub mod tssr1;
#[doc = "WPMR (rw) register accessor: an alias for `Reg<WPMR_SPEC>`"]
pub type WPMR = crate::Reg<wpmr::WPMR_SPEC>;
#[doc = "Write Protection Mode Register"]
pub mod wpmr;
