#[doc = "Register `LMEMR4` reader"]
pub struct R(crate::R<LMEMR4_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<LMEMR4_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<LMEMR4_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<LMEMR4_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `LMEMR4` writer"]
pub struct W(crate::W<LMEMR4_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<LMEMR4_SPEC>;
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
impl From<crate::W<LMEMR4_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<LMEMR4_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `LPIXEL` reader - LSB Pixels pattern associated to COMx terminal"]
pub type LPIXEL_R = crate::FieldReader<u32, u32>;
#[doc = "Field `LPIXEL` writer - LSB Pixels pattern associated to COMx terminal"]
pub type LPIXEL_W<'a, const O: u8> = crate::FieldWriter<'a, u32, LMEMR4_SPEC, u32, u32, 32, O>;
impl R {
    #[doc = "Bits 0:31 - LSB Pixels pattern associated to COMx terminal"]
    #[inline(always)]
    pub fn lpixel(&self) -> LPIXEL_R {
        LPIXEL_R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - LSB Pixels pattern associated to COMx terminal"]
    #[inline(always)]
    #[must_use]
    pub fn lpixel(&mut self) -> LPIXEL_W<0> {
        LPIXEL_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SLCDC LSB Memory Register (com = 4)\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [lmemr4](index.html) module"]
pub struct LMEMR4_SPEC;
impl crate::RegisterSpec for LMEMR4_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [lmemr4::R](R) reader structure"]
impl crate::Readable for LMEMR4_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [lmemr4::W](W) writer structure"]
impl crate::Writable for LMEMR4_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets LMEMR4 to value 0"]
impl crate::Resettable for LMEMR4_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
