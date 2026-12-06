#[doc = "Register `SMR0` reader"]
pub struct R(crate::R<SMR0_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<SMR0_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<SMR0_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<SMR0_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `SMR0` writer"]
pub struct W(crate::W<SMR0_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SMR0_SPEC>;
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
impl From<crate::W<SMR0_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SMR0_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `LCD0` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD0_R = crate::BitReader<bool>;
#[doc = "Field `LCD0` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD0_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD1` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD1_R = crate::BitReader<bool>;
#[doc = "Field `LCD1` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD1_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD2` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD2_R = crate::BitReader<bool>;
#[doc = "Field `LCD2` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD2_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD3` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD3_R = crate::BitReader<bool>;
#[doc = "Field `LCD3` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD3_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD4` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD4_R = crate::BitReader<bool>;
#[doc = "Field `LCD4` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD4_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD5` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD5_R = crate::BitReader<bool>;
#[doc = "Field `LCD5` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD5_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD6` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD6_R = crate::BitReader<bool>;
#[doc = "Field `LCD6` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD6_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD7` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD7_R = crate::BitReader<bool>;
#[doc = "Field `LCD7` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD7_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD8` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD8_R = crate::BitReader<bool>;
#[doc = "Field `LCD8` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD8_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD9` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD9_R = crate::BitReader<bool>;
#[doc = "Field `LCD9` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD9_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD10` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD10_R = crate::BitReader<bool>;
#[doc = "Field `LCD10` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD10_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD11` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD11_R = crate::BitReader<bool>;
#[doc = "Field `LCD11` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD11_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD12` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD12_R = crate::BitReader<bool>;
#[doc = "Field `LCD12` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD12_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD13` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD13_R = crate::BitReader<bool>;
#[doc = "Field `LCD13` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD13_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD14` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD14_R = crate::BitReader<bool>;
#[doc = "Field `LCD14` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD14_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD15` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD15_R = crate::BitReader<bool>;
#[doc = "Field `LCD15` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD15_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD16` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD16_R = crate::BitReader<bool>;
#[doc = "Field `LCD16` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD16_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD17` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD17_R = crate::BitReader<bool>;
#[doc = "Field `LCD17` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD17_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD18` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD18_R = crate::BitReader<bool>;
#[doc = "Field `LCD18` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD18_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD19` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD19_R = crate::BitReader<bool>;
#[doc = "Field `LCD19` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD19_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD20` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD20_R = crate::BitReader<bool>;
#[doc = "Field `LCD20` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD20_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD21` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD21_R = crate::BitReader<bool>;
#[doc = "Field `LCD21` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD21_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD22` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD22_R = crate::BitReader<bool>;
#[doc = "Field `LCD22` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD22_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD23` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD23_R = crate::BitReader<bool>;
#[doc = "Field `LCD23` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD23_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD24` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD24_R = crate::BitReader<bool>;
#[doc = "Field `LCD24` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD24_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD25` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD25_R = crate::BitReader<bool>;
#[doc = "Field `LCD25` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD25_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD26` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD26_R = crate::BitReader<bool>;
#[doc = "Field `LCD26` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD26_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD27` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD27_R = crate::BitReader<bool>;
#[doc = "Field `LCD27` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD27_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD28` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD28_R = crate::BitReader<bool>;
#[doc = "Field `LCD28` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD28_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD29` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD29_R = crate::BitReader<bool>;
#[doc = "Field `LCD29` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD29_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD30` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD30_R = crate::BitReader<bool>;
#[doc = "Field `LCD30` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD30_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
#[doc = "Field `LCD31` reader - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD31_R = crate::BitReader<bool>;
#[doc = "Field `LCD31` writer - LCD Segment Mapped on SEGx I/O pin"]
pub type LCD31_W<'a, const O: u8> = crate::BitWriter<'a, u32, SMR0_SPEC, bool, O>;
impl R {
    #[doc = "Bit 0 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd0(&self) -> LCD0_R {
        LCD0_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd1(&self) -> LCD1_R {
        LCD1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd2(&self) -> LCD2_R {
        LCD2_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd3(&self) -> LCD3_R {
        LCD3_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd4(&self) -> LCD4_R {
        LCD4_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd5(&self) -> LCD5_R {
        LCD5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd6(&self) -> LCD6_R {
        LCD6_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd7(&self) -> LCD7_R {
        LCD7_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd8(&self) -> LCD8_R {
        LCD8_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd9(&self) -> LCD9_R {
        LCD9_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd10(&self) -> LCD10_R {
        LCD10_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd11(&self) -> LCD11_R {
        LCD11_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd12(&self) -> LCD12_R {
        LCD12_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd13(&self) -> LCD13_R {
        LCD13_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd14(&self) -> LCD14_R {
        LCD14_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd15(&self) -> LCD15_R {
        LCD15_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd16(&self) -> LCD16_R {
        LCD16_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd17(&self) -> LCD17_R {
        LCD17_R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd18(&self) -> LCD18_R {
        LCD18_R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd19(&self) -> LCD19_R {
        LCD19_R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd20(&self) -> LCD20_R {
        LCD20_R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd21(&self) -> LCD21_R {
        LCD21_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd22(&self) -> LCD22_R {
        LCD22_R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd23(&self) -> LCD23_R {
        LCD23_R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd24(&self) -> LCD24_R {
        LCD24_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd25(&self) -> LCD25_R {
        LCD25_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd26(&self) -> LCD26_R {
        LCD26_R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd27(&self) -> LCD27_R {
        LCD27_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd28(&self) -> LCD28_R {
        LCD28_R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd29(&self) -> LCD29_R {
        LCD29_R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd30(&self) -> LCD30_R {
        LCD30_R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    pub fn lcd31(&self) -> LCD31_R {
        LCD31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd0(&mut self) -> LCD0_W<0> {
        LCD0_W::new(self)
    }
    #[doc = "Bit 1 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd1(&mut self) -> LCD1_W<1> {
        LCD1_W::new(self)
    }
    #[doc = "Bit 2 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd2(&mut self) -> LCD2_W<2> {
        LCD2_W::new(self)
    }
    #[doc = "Bit 3 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd3(&mut self) -> LCD3_W<3> {
        LCD3_W::new(self)
    }
    #[doc = "Bit 4 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd4(&mut self) -> LCD4_W<4> {
        LCD4_W::new(self)
    }
    #[doc = "Bit 5 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd5(&mut self) -> LCD5_W<5> {
        LCD5_W::new(self)
    }
    #[doc = "Bit 6 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd6(&mut self) -> LCD6_W<6> {
        LCD6_W::new(self)
    }
    #[doc = "Bit 7 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd7(&mut self) -> LCD7_W<7> {
        LCD7_W::new(self)
    }
    #[doc = "Bit 8 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd8(&mut self) -> LCD8_W<8> {
        LCD8_W::new(self)
    }
    #[doc = "Bit 9 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd9(&mut self) -> LCD9_W<9> {
        LCD9_W::new(self)
    }
    #[doc = "Bit 10 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd10(&mut self) -> LCD10_W<10> {
        LCD10_W::new(self)
    }
    #[doc = "Bit 11 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd11(&mut self) -> LCD11_W<11> {
        LCD11_W::new(self)
    }
    #[doc = "Bit 12 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd12(&mut self) -> LCD12_W<12> {
        LCD12_W::new(self)
    }
    #[doc = "Bit 13 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd13(&mut self) -> LCD13_W<13> {
        LCD13_W::new(self)
    }
    #[doc = "Bit 14 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd14(&mut self) -> LCD14_W<14> {
        LCD14_W::new(self)
    }
    #[doc = "Bit 15 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd15(&mut self) -> LCD15_W<15> {
        LCD15_W::new(self)
    }
    #[doc = "Bit 16 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd16(&mut self) -> LCD16_W<16> {
        LCD16_W::new(self)
    }
    #[doc = "Bit 17 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd17(&mut self) -> LCD17_W<17> {
        LCD17_W::new(self)
    }
    #[doc = "Bit 18 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd18(&mut self) -> LCD18_W<18> {
        LCD18_W::new(self)
    }
    #[doc = "Bit 19 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd19(&mut self) -> LCD19_W<19> {
        LCD19_W::new(self)
    }
    #[doc = "Bit 20 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd20(&mut self) -> LCD20_W<20> {
        LCD20_W::new(self)
    }
    #[doc = "Bit 21 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd21(&mut self) -> LCD21_W<21> {
        LCD21_W::new(self)
    }
    #[doc = "Bit 22 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd22(&mut self) -> LCD22_W<22> {
        LCD22_W::new(self)
    }
    #[doc = "Bit 23 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd23(&mut self) -> LCD23_W<23> {
        LCD23_W::new(self)
    }
    #[doc = "Bit 24 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd24(&mut self) -> LCD24_W<24> {
        LCD24_W::new(self)
    }
    #[doc = "Bit 25 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd25(&mut self) -> LCD25_W<25> {
        LCD25_W::new(self)
    }
    #[doc = "Bit 26 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd26(&mut self) -> LCD26_W<26> {
        LCD26_W::new(self)
    }
    #[doc = "Bit 27 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd27(&mut self) -> LCD27_W<27> {
        LCD27_W::new(self)
    }
    #[doc = "Bit 28 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd28(&mut self) -> LCD28_W<28> {
        LCD28_W::new(self)
    }
    #[doc = "Bit 29 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd29(&mut self) -> LCD29_W<29> {
        LCD29_W::new(self)
    }
    #[doc = "Bit 30 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd30(&mut self) -> LCD30_W<30> {
        LCD30_W::new(self)
    }
    #[doc = "Bit 31 - LCD Segment Mapped on SEGx I/O pin"]
    #[inline(always)]
    #[must_use]
    pub fn lcd31(&mut self) -> LCD31_W<31> {
        LCD31_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SLCDC Segment Map Register 0\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [smr0](index.html) module"]
pub struct SMR0_SPEC;
impl crate::RegisterSpec for SMR0_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [smr0::R](R) reader structure"]
impl crate::Readable for SMR0_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [smr0::W](W) writer structure"]
impl crate::Writable for SMR0_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets SMR0 to value 0"]
impl crate::Resettable for SMR0_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
