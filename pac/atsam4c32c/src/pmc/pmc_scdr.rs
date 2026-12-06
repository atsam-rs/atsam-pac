#[doc = "Register `PMC_SCDR` writer"]
pub struct W(crate::W<PMC_SCDR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<PMC_SCDR_SPEC>;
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
impl From<crate::W<PMC_SCDR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<PMC_SCDR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `UHDP` writer - USB Host/Device Port Clock Disable"]
pub type UHDP_W<'a, const O: u8> = crate::BitWriter<'a, u32, PMC_SCDR_SPEC, bool, O>;
#[doc = "Field `PCK0` writer - Programmable Clock 0 Output Disable"]
pub type PCK0_W<'a, const O: u8> = crate::BitWriter<'a, u32, PMC_SCDR_SPEC, bool, O>;
#[doc = "Field `PCK1` writer - Programmable Clock 1 Output Disable"]
pub type PCK1_W<'a, const O: u8> = crate::BitWriter<'a, u32, PMC_SCDR_SPEC, bool, O>;
#[doc = "Field `PCK2` writer - Programmable Clock 2 Output Disable"]
pub type PCK2_W<'a, const O: u8> = crate::BitWriter<'a, u32, PMC_SCDR_SPEC, bool, O>;
#[doc = "Field `CPCK` writer - Coprocessor Clocks Disable"]
pub type CPCK_W<'a, const O: u8> = crate::BitWriter<'a, u32, PMC_SCDR_SPEC, bool, O>;
#[doc = "Field `CPBMCK` writer - Coprocessor Bus Master Clocks Disable"]
pub type CPBMCK_W<'a, const O: u8> = crate::BitWriter<'a, u32, PMC_SCDR_SPEC, bool, O>;
#[doc = "Coprocessor Clocks Disable Key"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CPKEY_AW {
    #[doc = "10: This field must be written to 0xA in order to validate CPCK field."]
    PASSWD = 10,
}
impl From<CPKEY_AW> for u8 {
    #[inline(always)]
    fn from(variant: CPKEY_AW) -> Self {
        variant as _
    }
}
#[doc = "Field `CPKEY` writer - Coprocessor Clocks Disable Key"]
pub type CPKEY_W<'a, const O: u8> = crate::FieldWriter<'a, u32, PMC_SCDR_SPEC, u8, CPKEY_AW, 4, O>;
impl<'a, const O: u8> CPKEY_W<'a, O> {
    #[doc = "This field must be written to 0xA in order to validate CPCK field."]
    #[inline(always)]
    pub fn passwd(self) -> &'a mut W {
        self.variant(CPKEY_AW::PASSWD)
    }
}
impl W {
    #[doc = "Bit 7 - USB Host/Device Port Clock Disable"]
    #[inline(always)]
    #[must_use]
    pub fn uhdp(&mut self) -> UHDP_W<7> {
        UHDP_W::new(self)
    }
    #[doc = "Bit 8 - Programmable Clock 0 Output Disable"]
    #[inline(always)]
    #[must_use]
    pub fn pck0(&mut self) -> PCK0_W<8> {
        PCK0_W::new(self)
    }
    #[doc = "Bit 9 - Programmable Clock 1 Output Disable"]
    #[inline(always)]
    #[must_use]
    pub fn pck1(&mut self) -> PCK1_W<9> {
        PCK1_W::new(self)
    }
    #[doc = "Bit 10 - Programmable Clock 2 Output Disable"]
    #[inline(always)]
    #[must_use]
    pub fn pck2(&mut self) -> PCK2_W<10> {
        PCK2_W::new(self)
    }
    #[doc = "Bit 16 - Coprocessor Clocks Disable"]
    #[inline(always)]
    #[must_use]
    pub fn cpck(&mut self) -> CPCK_W<16> {
        CPCK_W::new(self)
    }
    #[doc = "Bit 17 - Coprocessor Bus Master Clocks Disable"]
    #[inline(always)]
    #[must_use]
    pub fn cpbmck(&mut self) -> CPBMCK_W<17> {
        CPBMCK_W::new(self)
    }
    #[doc = "Bits 20:23 - Coprocessor Clocks Disable Key"]
    #[inline(always)]
    #[must_use]
    pub fn cpkey(&mut self) -> CPKEY_W<20> {
        CPKEY_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "System Clock Disable Register\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [pmc_scdr](index.html) module"]
pub struct PMC_SCDR_SPEC;
impl crate::RegisterSpec for PMC_SCDR_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [pmc_scdr::W](W) writer structure"]
impl crate::Writable for PMC_SCDR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
