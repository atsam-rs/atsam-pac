#[doc = "Register `CPMR` reader"]
pub struct R(crate::R<CPMR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<CPMR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<CPMR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<CPMR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `CPMR` writer"]
pub struct W(crate::W<CPMR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<CPMR_SPEC>;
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
impl From<crate::W<CPMR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<CPMR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `CPROCEN` reader - Coprocessor (Second Processor) Enable"]
pub type CPROCEN_R = crate::BitReader<bool>;
#[doc = "Field `CPROCEN` writer - Coprocessor (Second Processor) Enable"]
pub type CPROCEN_W<'a, const O: u8> = crate::BitWriter<'a, u32, CPMR_SPEC, bool, O>;
#[doc = "Field `CPEREN` reader - Coprocessor Peripheral Enable"]
pub type CPEREN_R = crate::BitReader<bool>;
#[doc = "Field `CPEREN` writer - Coprocessor Peripheral Enable"]
pub type CPEREN_W<'a, const O: u8> = crate::BitWriter<'a, u32, CPMR_SPEC, bool, O>;
#[doc = "Field `CPKEY` reader - Coprocessor System Enable Key"]
pub type CPKEY_R = crate::FieldReader<u8, CPKEY_A>;
#[doc = "Coprocessor System Enable Key\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CPKEY_A {
    #[doc = "90: Writing any other value in this field aborts the write operation."]
    PASSWD = 90,
}
impl From<CPKEY_A> for u8 {
    #[inline(always)]
    fn from(variant: CPKEY_A) -> Self {
        variant as _
    }
}
impl CPKEY_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<CPKEY_A> {
        match self.bits {
            90 => Some(CPKEY_A::PASSWD),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `PASSWD`"]
    #[inline(always)]
    pub fn is_passwd(&self) -> bool {
        *self == CPKEY_A::PASSWD
    }
}
#[doc = "Field `CPKEY` writer - Coprocessor System Enable Key"]
pub type CPKEY_W<'a, const O: u8> = crate::FieldWriter<'a, u32, CPMR_SPEC, u8, CPKEY_A, 8, O>;
impl<'a, const O: u8> CPKEY_W<'a, O> {
    #[doc = "Writing any other value in this field aborts the write operation."]
    #[inline(always)]
    pub fn passwd(self) -> &'a mut W {
        self.variant(CPKEY_A::PASSWD)
    }
}
impl R {
    #[doc = "Bit 0 - Coprocessor (Second Processor) Enable"]
    #[inline(always)]
    pub fn cprocen(&self) -> CPROCEN_R {
        CPROCEN_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - Coprocessor Peripheral Enable"]
    #[inline(always)]
    pub fn cperen(&self) -> CPEREN_R {
        CPEREN_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 24:31 - Coprocessor System Enable Key"]
    #[inline(always)]
    pub fn cpkey(&self) -> CPKEY_R {
        CPKEY_R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Coprocessor (Second Processor) Enable"]
    #[inline(always)]
    #[must_use]
    pub fn cprocen(&mut self) -> CPROCEN_W<0> {
        CPROCEN_W::new(self)
    }
    #[doc = "Bit 4 - Coprocessor Peripheral Enable"]
    #[inline(always)]
    #[must_use]
    pub fn cperen(&mut self) -> CPEREN_W<4> {
        CPEREN_W::new(self)
    }
    #[doc = "Bits 24:31 - Coprocessor System Enable Key"]
    #[inline(always)]
    #[must_use]
    pub fn cpkey(&mut self) -> CPKEY_W<24> {
        CPKEY_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Coprocessor Mode Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [cpmr](index.html) module"]
pub struct CPMR_SPEC;
impl crate::RegisterSpec for CPMR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [cpmr::R](R) reader structure"]
impl crate::Readable for CPMR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [cpmr::W](W) writer structure"]
impl crate::Writable for CPMR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets CPMR to value 0"]
impl crate::Resettable for CPMR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
