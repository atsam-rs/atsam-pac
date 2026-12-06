#[doc = "Register `DEVIMR` reader"]
pub struct R(crate::R<DEVIMR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<DEVIMR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<DEVIMR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<DEVIMR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `SUSPE` reader - Suspend Interrupt Mask"]
pub type SUSPE_R = crate::BitReader<bool>;
#[doc = "Field `SOFE` reader - Start of Frame Interrupt Mask"]
pub type SOFE_R = crate::BitReader<bool>;
#[doc = "Field `EORSTE` reader - End of Reset Interrupt Mask"]
pub type EORSTE_R = crate::BitReader<bool>;
#[doc = "Field `WAKEUPE` reader - Wake-Up Interrupt Mask"]
pub type WAKEUPE_R = crate::BitReader<bool>;
#[doc = "Field `EORSME` reader - End of Resume Interrupt Mask"]
pub type EORSME_R = crate::BitReader<bool>;
#[doc = "Field `UPRSME` reader - Upstream Resume Interrupt Mask"]
pub type UPRSME_R = crate::BitReader<bool>;
#[doc = "Field `PEP_0` reader - Endpoint 0 Interrupt Mask"]
pub type PEP_0_R = crate::BitReader<bool>;
#[doc = "Field `PEP_1` reader - Endpoint 1 Interrupt Mask"]
pub type PEP_1_R = crate::BitReader<bool>;
#[doc = "Field `PEP_2` reader - Endpoint 2 Interrupt Mask"]
pub type PEP_2_R = crate::BitReader<bool>;
#[doc = "Field `PEP_3` reader - Endpoint 3 Interrupt Mask"]
pub type PEP_3_R = crate::BitReader<bool>;
#[doc = "Field `PEP_4` reader - Endpoint 4 Interrupt Mask"]
pub type PEP_4_R = crate::BitReader<bool>;
#[doc = "Field `DMA_1` reader - DMA Channel 1 Interrupt Mask"]
pub type DMA_1_R = crate::BitReader<bool>;
#[doc = "Field `DMA_2` reader - DMA Channel 2 Interrupt Mask"]
pub type DMA_2_R = crate::BitReader<bool>;
#[doc = "Field `DMA_3` reader - DMA Channel 3 Interrupt Mask"]
pub type DMA_3_R = crate::BitReader<bool>;
#[doc = "Field `DMA_4` reader - DMA Channel 4 Interrupt Mask"]
pub type DMA_4_R = crate::BitReader<bool>;
impl R {
    #[doc = "Bit 0 - Suspend Interrupt Mask"]
    #[inline(always)]
    pub fn suspe(&self) -> SUSPE_R {
        SUSPE_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - Start of Frame Interrupt Mask"]
    #[inline(always)]
    pub fn sofe(&self) -> SOFE_R {
        SOFE_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - End of Reset Interrupt Mask"]
    #[inline(always)]
    pub fn eorste(&self) -> EORSTE_R {
        EORSTE_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Wake-Up Interrupt Mask"]
    #[inline(always)]
    pub fn wakeupe(&self) -> WAKEUPE_R {
        WAKEUPE_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - End of Resume Interrupt Mask"]
    #[inline(always)]
    pub fn eorsme(&self) -> EORSME_R {
        EORSME_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Upstream Resume Interrupt Mask"]
    #[inline(always)]
    pub fn uprsme(&self) -> UPRSME_R {
        UPRSME_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 12 - Endpoint 0 Interrupt Mask"]
    #[inline(always)]
    pub fn pep_0(&self) -> PEP_0_R {
        PEP_0_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Endpoint 1 Interrupt Mask"]
    #[inline(always)]
    pub fn pep_1(&self) -> PEP_1_R {
        PEP_1_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Endpoint 2 Interrupt Mask"]
    #[inline(always)]
    pub fn pep_2(&self) -> PEP_2_R {
        PEP_2_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Endpoint 3 Interrupt Mask"]
    #[inline(always)]
    pub fn pep_3(&self) -> PEP_3_R {
        PEP_3_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Endpoint 4 Interrupt Mask"]
    #[inline(always)]
    pub fn pep_4(&self) -> PEP_4_R {
        PEP_4_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 25 - DMA Channel 1 Interrupt Mask"]
    #[inline(always)]
    pub fn dma_1(&self) -> DMA_1_R {
        DMA_1_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - DMA Channel 2 Interrupt Mask"]
    #[inline(always)]
    pub fn dma_2(&self) -> DMA_2_R {
        DMA_2_R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - DMA Channel 3 Interrupt Mask"]
    #[inline(always)]
    pub fn dma_3(&self) -> DMA_3_R {
        DMA_3_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - DMA Channel 4 Interrupt Mask"]
    #[inline(always)]
    pub fn dma_4(&self) -> DMA_4_R {
        DMA_4_R::new(((self.bits >> 28) & 1) != 0)
    }
}
#[doc = "Device Global Interrupt Mask Register\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [devimr](index.html) module"]
pub struct DEVIMR_SPEC;
impl crate::RegisterSpec for DEVIMR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [devimr::R](R) reader structure"]
impl crate::Readable for DEVIMR_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets DEVIMR to value 0"]
impl crate::Resettable for DEVIMR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
