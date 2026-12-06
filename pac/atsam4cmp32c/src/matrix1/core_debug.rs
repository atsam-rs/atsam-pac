#[doc = "Register `CORE_DEBUG` reader"]
pub struct R(crate::R<CORE_DEBUG_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<CORE_DEBUG_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<CORE_DEBUG_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<CORE_DEBUG_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `CORE_DEBUG` writer"]
pub struct W(crate::W<CORE_DEBUG_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<CORE_DEBUG_SPEC>;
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
impl From<crate::W<CORE_DEBUG_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<CORE_DEBUG_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `CROSS_TRG1` reader - "]
pub type CROSS_TRG1_R = crate::BitReader<bool>;
#[doc = "Field `CROSS_TRG1` writer - "]
pub type CROSS_TRG1_W<'a, const O: u8> = crate::BitWriter<'a, u32, CORE_DEBUG_SPEC, bool, O>;
#[doc = "Field `CROSS_TRG0` reader - "]
pub type CROSS_TRG0_R = crate::BitReader<bool>;
#[doc = "Field `CROSS_TRG0` writer - "]
pub type CROSS_TRG0_W<'a, const O: u8> = crate::BitWriter<'a, u32, CORE_DEBUG_SPEC, bool, O>;
impl R {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cross_trg1(&self) -> CROSS_TRG1_R {
        CROSS_TRG1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cross_trg0(&self) -> CROSS_TRG0_R {
        CROSS_TRG0_R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1"]
    #[inline(always)]
    #[must_use]
    pub fn cross_trg1(&mut self) -> CROSS_TRG1_W<1> {
        CROSS_TRG1_W::new(self)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    #[must_use]
    pub fn cross_trg0(&mut self) -> CROSS_TRG0_W<2> {
        CROSS_TRG0_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Core Debug Configuration Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [core_debug](index.html) module"]
pub struct CORE_DEBUG_SPEC;
impl crate::RegisterSpec for CORE_DEBUG_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [core_debug::R](R) reader structure"]
impl crate::Readable for CORE_DEBUG_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [core_debug::W](W) writer structure"]
impl crate::Writable for CORE_DEBUG_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets CORE_DEBUG to value 0"]
impl crate::Resettable for CORE_DEBUG_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
