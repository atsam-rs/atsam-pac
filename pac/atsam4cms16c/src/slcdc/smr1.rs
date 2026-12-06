#[doc = "Register `SMR1` reader"]
pub struct R(crate::R<SMR1_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<SMR1_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<SMR1_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<SMR1_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `SMR1` writer"]
pub struct W(crate::W<SMR1_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SMR1_SPEC>;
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
impl From<crate::W<SMR1_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SMR1_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `LCD32` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD32_R = crate::BitReader<bool>;
#[doc = "Field `LCD32` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD32_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD33` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD33_R = crate::BitReader<bool>;
#[doc = "Field `LCD33` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD33_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD34` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD34_R = crate::BitReader<bool>;
#[doc = "Field `LCD34` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD34_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD35` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD35_R = crate::BitReader<bool>;
#[doc = "Field `LCD35` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD35_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD36` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD36_R = crate::BitReader<bool>;
#[doc = "Field `LCD36` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD36_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD37` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD37_R = crate::BitReader<bool>;
#[doc = "Field `LCD37` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD37_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD38` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD38_R = crate::BitReader<bool>;
#[doc = "Field `LCD38` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD38_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD39` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD39_R = crate::BitReader<bool>;
#[doc = "Field `LCD39` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD39_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD40` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD40_R = crate::BitReader<bool>;
#[doc = "Field `LCD40` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD40_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD41` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD41_R = crate::BitReader<bool>;
#[doc = "Field `LCD41` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD41_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD42` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD42_R = crate::BitReader<bool>;
#[doc = "Field `LCD42` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD42_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD43` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD43_R = crate::BitReader<bool>;
#[doc = "Field `LCD43` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD43_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD44` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD44_R = crate::BitReader<bool>;
#[doc = "Field `LCD44` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD44_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD45` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD45_R = crate::BitReader<bool>;
#[doc = "Field `LCD45` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD45_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD46` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD46_R = crate::BitReader<bool>;
#[doc = "Field `LCD46` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD46_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD47` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD47_R = crate::BitReader<bool>;
#[doc = "Field `LCD47` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD47_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD48` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD48_R = crate::BitReader<bool>;
#[doc = "Field `LCD48` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD48_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
#[doc = "Field `LCD49` reader - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD49_R = crate::BitReader<bool>;
#[doc = "Field `LCD49` writer - LCD Segment Mapped on SEGx I/O Pin"]
pub type LCD49_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR1_SPEC, bool, O>;
impl R {
    #[doc = "Bit 0 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd32(&self) -> LCD32_R {
        LCD32_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd33(&self) -> LCD33_R {
        LCD33_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd34(&self) -> LCD34_R {
        LCD34_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd35(&self) -> LCD35_R {
        LCD35_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd36(&self) -> LCD36_R {
        LCD36_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd37(&self) -> LCD37_R {
        LCD37_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd38(&self) -> LCD38_R {
        LCD38_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd39(&self) -> LCD39_R {
        LCD39_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd40(&self) -> LCD40_R {
        LCD40_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd41(&self) -> LCD41_R {
        LCD41_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd42(&self) -> LCD42_R {
        LCD42_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd43(&self) -> LCD43_R {
        LCD43_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd44(&self) -> LCD44_R {
        LCD44_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd45(&self) -> LCD45_R {
        LCD45_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd46(&self) -> LCD46_R {
        LCD46_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd47(&self) -> LCD47_R {
        LCD47_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd48(&self) -> LCD48_R {
        LCD48_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    pub fn lcd49(&self) -> LCD49_R {
        LCD49_R::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd32(&mut self) -> LCD32_W<0> {
        LCD32_W::new(self)
    }
    #[doc = "Bit 1 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd33(&mut self) -> LCD33_W<1> {
        LCD33_W::new(self)
    }
    #[doc = "Bit 2 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd34(&mut self) -> LCD34_W<2> {
        LCD34_W::new(self)
    }
    #[doc = "Bit 3 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd35(&mut self) -> LCD35_W<3> {
        LCD35_W::new(self)
    }
    #[doc = "Bit 4 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd36(&mut self) -> LCD36_W<4> {
        LCD36_W::new(self)
    }
    #[doc = "Bit 5 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd37(&mut self) -> LCD37_W<5> {
        LCD37_W::new(self)
    }
    #[doc = "Bit 6 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd38(&mut self) -> LCD38_W<6> {
        LCD38_W::new(self)
    }
    #[doc = "Bit 7 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd39(&mut self) -> LCD39_W<7> {
        LCD39_W::new(self)
    }
    #[doc = "Bit 8 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd40(&mut self) -> LCD40_W<8> {
        LCD40_W::new(self)
    }
    #[doc = "Bit 9 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd41(&mut self) -> LCD41_W<9> {
        LCD41_W::new(self)
    }
    #[doc = "Bit 10 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd42(&mut self) -> LCD42_W<10> {
        LCD42_W::new(self)
    }
    #[doc = "Bit 11 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd43(&mut self) -> LCD43_W<11> {
        LCD43_W::new(self)
    }
    #[doc = "Bit 12 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd44(&mut self) -> LCD44_W<12> {
        LCD44_W::new(self)
    }
    #[doc = "Bit 13 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd45(&mut self) -> LCD45_W<13> {
        LCD45_W::new(self)
    }
    #[doc = "Bit 14 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd46(&mut self) -> LCD46_W<14> {
        LCD46_W::new(self)
    }
    #[doc = "Bit 15 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd47(&mut self) -> LCD47_W<15> {
        LCD47_W::new(self)
    }
    #[doc = "Bit 16 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd48(&mut self) -> LCD48_W<16> {
        LCD48_W::new(self)
    }
    #[doc = "Bit 17 - LCD Segment Mapped on SEGx I/O Pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd49(&mut self) -> LCD49_W<17> {
        LCD49_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SLCDC Segment Map Register 1\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [smr1](index.html) module"]
pub struct SMR1_SPEC;
impl crate::RegisterSpec for SMR1_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [smr1::R](R) reader structure"]
impl crate::Readable for SMR1_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [smr1::W](W) writer structure"]
impl crate::Writable for SMR1_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets SMR1 to value 0"]
impl crate::Resettable for SMR1_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
