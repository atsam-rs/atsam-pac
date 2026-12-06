#[doc = "Register `TSTR0` reader"]
pub struct R(crate::R<TSTR0_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSTR0_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSTR0_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSTR0_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `SEC` reader - Seconds of the Tamper"]
pub type SEC_R = crate::FieldReader<u8, u8>;
#[doc = "Field `MIN` reader - Minutes of the Tamper"]
pub type MIN_R = crate::FieldReader<u8, u8>;
#[doc = "Field `HOUR` reader - Hours of the Tamper"]
pub type HOUR_R = crate::FieldReader<u8, u8>;
#[doc = "Field `AMPM` reader - AM/PM Indicator of the Tamper"]
pub type AMPM_R = crate::BitReader<bool>;
#[doc = "Field `TEVCNT` reader - Tamper Events Counter"]
pub type TEVCNT_R = crate::FieldReader<u8, u8>;
#[doc = "Field `BACKUP` reader - System Mode of the Tamper"]
pub type BACKUP_R = crate::BitReader<bool>;
impl R {
    #[doc = "Bits 0:6 - Seconds of the Tamper"]
    #[inline(always)]
    pub fn sec(&self) -> SEC_R {
        SEC_R::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 8:14 - Minutes of the Tamper"]
    #[inline(always)]
    pub fn min(&self) -> MIN_R {
        MIN_R::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bits 16:21 - Hours of the Tamper"]
    #[inline(always)]
    pub fn hour(&self) -> HOUR_R {
        HOUR_R::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 22 - AM/PM Indicator of the Tamper"]
    #[inline(always)]
    pub fn ampm(&self) -> AMPM_R {
        AMPM_R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 24:27 - Tamper Events Counter"]
    #[inline(always)]
    pub fn tevcnt(&self) -> TEVCNT_R {
        TEVCNT_R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 31 - System Mode of the Tamper"]
    #[inline(always)]
    pub fn backup(&self) -> BACKUP_R {
        BACKUP_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "TimeStamp Time Register 0\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tstr0](index.html) module"]
pub struct TSTR0_SPEC;
impl crate::RegisterSpec for TSTR0_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [tstr0::R](R) reader structure"]
impl crate::Readable for TSTR0_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets TSTR0 to value 0"]
impl crate::Resettable for TSTR0_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
