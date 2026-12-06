#[doc = "Register `DEVIER` writer"]
pub struct W(crate::W<DEVIER_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<DEVIER_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl core::ops::DerefMut for W {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl From<crate::W<DEVIER_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<DEVIER_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `SUSPES` writer - Suspend Interrupt Enable"]
pub type SUSPES_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `SOFES` writer - Start of Frame Interrupt Enable"]
pub type SOFES_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `EORSTES` writer - End of Reset Interrupt Enable"]
pub type EORSTES_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `WAKEUPES` writer - Wake-Up Interrupt Enable"]
pub type WAKEUPES_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `EORSMES` writer - End of Resume Interrupt Enable"]
pub type EORSMES_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `UPRSMES` writer - Upstream Resume Interrupt Enable"]
pub type UPRSMES_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `PEP_0` writer - Endpoint 0 Interrupt Enable"]
pub type PEP_0_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `PEP_1` writer - Endpoint 1 Interrupt Enable"]
pub type PEP_1_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `PEP_2` writer - Endpoint 2 Interrupt Enable"]
pub type PEP_2_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `PEP_3` writer - Endpoint 3 Interrupt Enable"]
pub type PEP_3_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `PEP_4` writer - Endpoint 4 Interrupt Enable"]
pub type PEP_4_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `DMA_1` writer - DMA Channel 1 Interrupt Enable"]
pub type DMA_1_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `DMA_2` writer - DMA Channel 2 Interrupt Enable"]
pub type DMA_2_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `DMA_3` writer - DMA Channel 3 Interrupt Enable"]
pub type DMA_3_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
#[doc = "Field `DMA_4` writer - DMA Channel 4 Interrupt Enable"]
pub type DMA_4_W<'a, const O: u8> = crate::BitWriter<'a, u32, DEVIER_SPEC, bool, O>;
impl W {
    #[doc = "Bit 0 - Suspend Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn suspes(&mut self) -> SUSPES_W<0> {
        SUSPES_W::new(self)
    }
    #[doc = "Bit 2 - Start of Frame Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn sofes(&mut self) -> SOFES_W<2> {
        SOFES_W::new(self)
    }
    #[doc = "Bit 3 - End of Reset Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn eorstes(&mut self) -> EORSTES_W<3> {
        EORSTES_W::new(self)
    }
    #[doc = "Bit 4 - Wake-Up Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn wakeupes(&mut self) -> WAKEUPES_W<4> {
        WAKEUPES_W::new(self)
    }
    #[doc = "Bit 5 - End of Resume Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn eorsmes(&mut self) -> EORSMES_W<5> {
        EORSMES_W::new(self)
    }
    #[doc = "Bit 6 - Upstream Resume Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn uprsmes(&mut self) -> UPRSMES_W<6> {
        UPRSMES_W::new(self)
    }
    #[doc = "Bit 12 - Endpoint 0 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn pep_0(&mut self) -> PEP_0_W<12> {
        PEP_0_W::new(self)
    }
    #[doc = "Bit 13 - Endpoint 1 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn pep_1(&mut self) -> PEP_1_W<13> {
        PEP_1_W::new(self)
    }
    #[doc = "Bit 14 - Endpoint 2 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn pep_2(&mut self) -> PEP_2_W<14> {
        PEP_2_W::new(self)
    }
    #[doc = "Bit 15 - Endpoint 3 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn pep_3(&mut self) -> PEP_3_W<15> {
        PEP_3_W::new(self)
    }
    #[doc = "Bit 16 - Endpoint 4 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn pep_4(&mut self) -> PEP_4_W<16> {
        PEP_4_W::new(self)
    }
    #[doc = "Bit 25 - DMA Channel 1 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn dma_1(&mut self) -> DMA_1_W<25> {
        DMA_1_W::new(self)
    }
    #[doc = "Bit 26 - DMA Channel 2 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn dma_2(&mut self) -> DMA_2_W<26> {
        DMA_2_W::new(self)
    }
    #[doc = "Bit 27 - DMA Channel 3 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn dma_3(&mut self) -> DMA_3_W<27> {
        DMA_3_W::new(self)
    }
    #[doc = "Bit 28 - DMA Channel 4 Interrupt Enable"]
    #[inline(always)]
    #[must_use]
    pub fn dma_4(&mut self) -> DMA_4_W<28> {
        DMA_4_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Device Global Interrupt Enable Register\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [devier](index.html) module"]
pub struct DEVIER_SPEC;
impl crate::RegisterSpec for DEVIER_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [devier::W](W) writer structure"]
impl crate::Writable for DEVIER_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
