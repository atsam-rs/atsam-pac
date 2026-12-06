#[doc = "Register `TSSR1` reader"]
pub struct R(crate::R<TSSR1_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSSR1_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSSR1_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSSR1_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `TSRC` reader - Tamper Source"]
pub type TSRC_R = crate::FieldReader<u8, u8>;
impl R {
    #[doc = "Bits 0:1 - Tamper Source"]
    #[inline(always)]
    pub fn tsrc(&self) -> TSRC_R {
        TSRC_R::new((self.bits & 3) as u8)
    }
}
#[doc = "TimeStamp Source Register 1\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tssr1](index.html) module"]
pub struct TSSR1_SPEC;
impl crate::RegisterSpec for TSSR1_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [tssr1::R](R) reader structure"]
impl crate::Readable for TSSR1_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets TSSR1 to value 0"]
impl crate::Resettable for TSSR1_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
