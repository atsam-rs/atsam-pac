#[doc = "Register `IMR` reader"]
pub struct R(crate::R<IMR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<IMR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<IMR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<IMR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `ENDFRAME` reader - End of Frame Interrupt Mask"]
pub type ENDFRAME_R = crate::BitReader<bool>;
#[doc = "Field `DIS` reader - SLCDC Disable Completion Interrupt Mask"]
pub type DIS_R = crate::BitReader<bool>;
impl R {
    #[doc = "Bit 0 - End of Frame Interrupt Mask"]
    #[inline(always)]
    pub fn endframe(&self) -> ENDFRAME_R {
        ENDFRAME_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - SLCDC Disable Completion Interrupt Mask"]
    #[inline(always)]
    pub fn dis(&self) -> DIS_R {
        DIS_R::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "SLCDC Interrupt Mask Register\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [imr](index.html) module"]
pub struct IMR_SPEC;
impl crate::RegisterSpec for IMR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [imr::R](R) reader structure"]
impl crate::Readable for IMR_SPEC {
    type Reader = R;
}
