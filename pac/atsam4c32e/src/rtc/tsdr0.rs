#[doc = "Register `TSDR0` reader"]
pub struct R(crate::R<TSDR0_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<TSDR0_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<TSDR0_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<TSDR0_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `CENT` reader - Century of the tamper"]
pub type CENT_R = crate::FieldReader<u8, u8>;
#[doc = "Field `YEAR` reader - Year of the tamper"]
pub type YEAR_R = crate::FieldReader<u8, u8>;
#[doc = "Field `MONTH` reader - Month of the tamper"]
pub type MONTH_R = crate::FieldReader<u8, u8>;
#[doc = "Field `DAY` reader - Day of the tamper"]
pub type DAY_R = crate::FieldReader<u8, u8>;
#[doc = "Field `DATE` reader - Date of the tamper"]
pub type DATE_R = crate::FieldReader<u8, u8>;
impl R {
    #[doc = "Bits 0:6 - Century of the tamper"]
    #[inline(always)]
    pub fn cent(&self) -> CENT_R {
        CENT_R::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 8:15 - Year of the tamper"]
    #[inline(always)]
    pub fn year(&self) -> YEAR_R {
        YEAR_R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:20 - Month of the tamper"]
    #[inline(always)]
    pub fn month(&self) -> MONTH_R {
        MONTH_R::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 21:23 - Day of the tamper"]
    #[inline(always)]
    pub fn day(&self) -> DAY_R {
        DAY_R::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bits 24:29 - Date of the tamper"]
    #[inline(always)]
    pub fn date(&self) -> DATE_R {
        DATE_R::new(((self.bits >> 24) & 0x3f) as u8)
    }
}
#[doc = "TimeStamp Date Register 0\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [tsdr0](index.html) module"]
pub struct TSDR0_SPEC;
impl crate::RegisterSpec for TSDR0_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [tsdr0::R](R) reader structure"]
impl crate::Readable for TSDR0_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets TSDR0 to value 0"]
impl crate::Resettable for TSDR0_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
