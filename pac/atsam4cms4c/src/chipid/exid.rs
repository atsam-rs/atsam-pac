#[doc = "Register `EXID` reader"]
pub struct R(crate::R<EXID_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<EXID_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<EXID_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<EXID_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `EXID` reader - Chip ID Extension"]
pub type EXID_R = crate::FieldReader<u32, EXID_A>;
#[doc = "Chip ID Extension"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum EXID_A {
    #[doc = "1: SAM4C + 3-phase EMAFE"]
    SAM4CMP = 1,
    #[doc = "2: SAM4C + 2-phase EMAFE"]
    SAM4CMS = 2,
}
impl From<EXID_A> for u32 {
    #[inline(always)]
    fn from(variant: EXID_A) -> Self {
        variant as _
    }
}
impl EXID_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<EXID_A> {
        match self.bits {
            1 => Some(EXID_A::SAM4CMP),
            2 => Some(EXID_A::SAM4CMS),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `SAM4CMP`"]
    #[inline(always)]
    pub fn is_sam4cmp(&self) -> bool {
        *self == EXID_A::SAM4CMP
    }
    #[doc = "Checks if the value of the field is `SAM4CMS`"]
    #[inline(always)]
    pub fn is_sam4cms(&self) -> bool {
        *self == EXID_A::SAM4CMS
    }
}
impl R {
    #[doc = "Bits 0:31 - Chip ID Extension"]
    #[inline(always)]
    pub fn exid(&self) -> EXID_R {
        EXID_R::new(self.bits)
    }
}
#[doc = "Chip ID Extension Register\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [exid](index.html) module"]
pub struct EXID_SPEC;
impl crate::RegisterSpec for EXID_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [exid::R](R) reader structure"]
impl crate::Readable for EXID_SPEC {
    type Reader = R;
}
