#[doc = "Register `CKGR_PLLBR` reader"]
pub struct R(crate::R<CKGR_PLLBR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<CKGR_PLLBR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<CKGR_PLLBR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<CKGR_PLLBR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `CKGR_PLLBR` writer"]
pub struct W(crate::W<CKGR_PLLBR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<CKGR_PLLBR_SPEC>;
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
impl From<crate::W<CKGR_PLLBR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<CKGR_PLLBR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `DIVB` reader - PLLB Front-End Divider"]
pub type DIVB_R = crate::FieldReader<u8, u8>;
#[doc = "Field `DIVB` writer - PLLB Front-End Divider"]
pub type DIVB_W<'a, const O: u8> = crate::FieldWriter<'a, u32, CKGR_PLLBR_SPEC, u8, u8, 8, O>;
#[doc = "Field `PLLBCOUNT` reader - PLLB Counter"]
pub type PLLBCOUNT_R = crate::FieldReader<u8, u8>;
#[doc = "Field `PLLBCOUNT` writer - PLLB Counter"]
pub type PLLBCOUNT_W<'a, const O: u8> = crate::FieldWriter<'a, u32, CKGR_PLLBR_SPEC, u8, u8, 6, O>;
#[doc = "Field `MULB` reader - PLLB Multiplier"]
pub type MULB_R = crate::FieldReader<u16, u16>;
#[doc = "Field `MULB` writer - PLLB Multiplier"]
pub type MULB_W<'a, const O: u8> = crate::FieldWriter<'a, u32, CKGR_PLLBR_SPEC, u16, u16, 11, O>;
#[doc = "Field `SRCB` reader - Source for PLLB"]
pub type SRCB_R = crate::BitReader<SRCB_A>;
#[doc = "Source for PLLB\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SRCB_A {
    #[doc = "0: The PLLB input clock is Main Clock"]
    MAINCK_IN_PLLB = 0,
    #[doc = "1: The PLLB input clock is PLLA output. MAIN CK is PLLA output"]
    PLLA_IN_PLLB = 1,
}
impl From<SRCB_A> for bool {
    #[inline(always)]
    fn from(variant: SRCB_A) -> Self {
        variant as u8 != 0
    }
}
impl SRCB_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> SRCB_A {
        match self.bits {
            false => SRCB_A::MAINCK_IN_PLLB,
            true => SRCB_A::PLLA_IN_PLLB,
        }
    }
    #[doc = "Checks if the value of the field is `MAINCK_IN_PLLB`"]
    #[inline(always)]
    pub fn is_mainck_in_pllb(&self) -> bool {
        *self == SRCB_A::MAINCK_IN_PLLB
    }
    #[doc = "Checks if the value of the field is `PLLA_IN_PLLB`"]
    #[inline(always)]
    pub fn is_plla_in_pllb(&self) -> bool {
        *self == SRCB_A::PLLA_IN_PLLB
    }
}
#[doc = "Field `SRCB` writer - Source for PLLB"]
pub type SRCB_W<'a, const O: u8> = crate::BitWriter<'a, u32, CKGR_PLLBR_SPEC, SRCB_A, O>;
impl<'a, const O: u8> SRCB_W<'a, O> {
    #[doc = "The PLLB input clock is Main Clock"]
    #[inline(always)]
    pub fn mainck_in_pllb(self) -> &'a mut W {
        self.variant(SRCB_A::MAINCK_IN_PLLB)
    }
    #[doc = "The PLLB input clock is PLLA output. MAIN CK is PLLA output"]
    #[inline(always)]
    pub fn plla_in_pllb(self) -> &'a mut W {
        self.variant(SRCB_A::PLLA_IN_PLLB)
    }
}
impl R {
    #[doc = "Bits 0:7 - PLLB Front-End Divider"]
    #[inline(always)]
    pub fn divb(&self) -> DIVB_R {
        DIVB_R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13 - PLLB Counter"]
    #[inline(always)]
    pub fn pllbcount(&self) -> PLLBCOUNT_R {
        PLLBCOUNT_R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 16:26 - PLLB Multiplier"]
    #[inline(always)]
    pub fn mulb(&self) -> MULB_R {
        MULB_R::new(((self.bits >> 16) & 0x07ff) as u16)
    }
    #[doc = "Bit 29 - Source for PLLB"]
    #[inline(always)]
    pub fn srcb(&self) -> SRCB_R {
        SRCB_R::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - PLLB Front-End Divider"]
    #[inline(always)]
    #[must_use]
    pub fn divb(&mut self) -> DIVB_W<0> {
        DIVB_W::new(self)
    }
    #[doc = "Bits 8:13 - PLLB Counter"]
    #[inline(always)]
    #[must_use]
    pub fn pllbcount(&mut self) -> PLLBCOUNT_W<8> {
        PLLBCOUNT_W::new(self)
    }
    #[doc = "Bits 16:26 - PLLB Multiplier"]
    #[inline(always)]
    #[must_use]
    pub fn mulb(&mut self) -> MULB_W<16> {
        MULB_W::new(self)
    }
    #[doc = "Bit 29 - Source for PLLB"]
    #[inline(always)]
    #[must_use]
    pub fn srcb(&mut self) -> SRCB_W<29> {
        SRCB_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "PLLB Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [ckgr_pllbr](index.html) module"]
pub struct CKGR_PLLBR_SPEC;
impl crate::RegisterSpec for CKGR_PLLBR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [ckgr_pllbr::R](R) reader structure"]
impl crate::Readable for CKGR_PLLBR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [ckgr_pllbr::W](W) writer structure"]
impl crate::Writable for CKGR_PLLBR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets CKGR_PLLBR to value 0x3f00"]
impl crate::Resettable for CKGR_PLLBR_SPEC {
    const RESET_VALUE: Self::Ux = 0x3f00;
}
