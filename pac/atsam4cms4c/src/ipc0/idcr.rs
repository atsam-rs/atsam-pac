#[doc = "Register `IDCR` writer"]
pub struct W(crate::W<IDCR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<IDCR_SPEC>;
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
impl From<crate::W<IDCR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<IDCR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `IRQ0` writer - Interrupt Disable"]
pub type IRQ0_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ1` writer - Interrupt Disable"]
pub type IRQ1_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ2` writer - Interrupt Disable"]
pub type IRQ2_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ3` writer - Interrupt Disable"]
pub type IRQ3_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ4` writer - Interrupt Disable"]
pub type IRQ4_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ5` writer - Interrupt Disable"]
pub type IRQ5_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ6` writer - Interrupt Disable"]
pub type IRQ6_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ7` writer - Interrupt Disable"]
pub type IRQ7_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ8` writer - Interrupt Disable"]
pub type IRQ8_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ9` writer - Interrupt Disable"]
pub type IRQ9_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ10` writer - Interrupt Disable"]
pub type IRQ10_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ11` writer - Interrupt Disable"]
pub type IRQ11_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ12` writer - Interrupt Disable"]
pub type IRQ12_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ13` writer - Interrupt Disable"]
pub type IRQ13_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ14` writer - Interrupt Disable"]
pub type IRQ14_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ15` writer - Interrupt Disable"]
pub type IRQ15_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ16` writer - Interrupt Disable"]
pub type IRQ16_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ17` writer - Interrupt Disable"]
pub type IRQ17_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ18` writer - Interrupt Disable"]
pub type IRQ18_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ19` writer - Interrupt Disable"]
pub type IRQ19_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ20` writer - Interrupt Disable"]
pub type IRQ20_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ21` writer - Interrupt Disable"]
pub type IRQ21_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ22` writer - Interrupt Disable"]
pub type IRQ22_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ23` writer - Interrupt Disable"]
pub type IRQ23_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ24` writer - Interrupt Disable"]
pub type IRQ24_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ25` writer - Interrupt Disable"]
pub type IRQ25_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ26` writer - Interrupt Disable"]
pub type IRQ26_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ27` writer - Interrupt Disable"]
pub type IRQ27_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ28` writer - Interrupt Disable"]
pub type IRQ28_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ29` writer - Interrupt Disable"]
pub type IRQ29_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ30` writer - Interrupt Disable"]
pub type IRQ30_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
#[doc = "Field `IRQ31` writer - Interrupt Disable"]
pub type IRQ31_W<'a, const O: u8> = crate::BitWriter<'a, u32, IDCR_SPEC, bool, O>;
impl W {
    #[doc = "Bit 0 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq0(&mut self) -> IRQ0_W<0> {
        IRQ0_W::new(self)
    }
    #[doc = "Bit 1 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq1(&mut self) -> IRQ1_W<1> {
        IRQ1_W::new(self)
    }
    #[doc = "Bit 2 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq2(&mut self) -> IRQ2_W<2> {
        IRQ2_W::new(self)
    }
    #[doc = "Bit 3 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq3(&mut self) -> IRQ3_W<3> {
        IRQ3_W::new(self)
    }
    #[doc = "Bit 4 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq4(&mut self) -> IRQ4_W<4> {
        IRQ4_W::new(self)
    }
    #[doc = "Bit 5 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq5(&mut self) -> IRQ5_W<5> {
        IRQ5_W::new(self)
    }
    #[doc = "Bit 6 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq6(&mut self) -> IRQ6_W<6> {
        IRQ6_W::new(self)
    }
    #[doc = "Bit 7 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq7(&mut self) -> IRQ7_W<7> {
        IRQ7_W::new(self)
    }
    #[doc = "Bit 8 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq8(&mut self) -> IRQ8_W<8> {
        IRQ8_W::new(self)
    }
    #[doc = "Bit 9 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq9(&mut self) -> IRQ9_W<9> {
        IRQ9_W::new(self)
    }
    #[doc = "Bit 10 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq10(&mut self) -> IRQ10_W<10> {
        IRQ10_W::new(self)
    }
    #[doc = "Bit 11 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq11(&mut self) -> IRQ11_W<11> {
        IRQ11_W::new(self)
    }
    #[doc = "Bit 12 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq12(&mut self) -> IRQ12_W<12> {
        IRQ12_W::new(self)
    }
    #[doc = "Bit 13 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq13(&mut self) -> IRQ13_W<13> {
        IRQ13_W::new(self)
    }
    #[doc = "Bit 14 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq14(&mut self) -> IRQ14_W<14> {
        IRQ14_W::new(self)
    }
    #[doc = "Bit 15 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq15(&mut self) -> IRQ15_W<15> {
        IRQ15_W::new(self)
    }
    #[doc = "Bit 16 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq16(&mut self) -> IRQ16_W<16> {
        IRQ16_W::new(self)
    }
    #[doc = "Bit 17 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq17(&mut self) -> IRQ17_W<17> {
        IRQ17_W::new(self)
    }
    #[doc = "Bit 18 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq18(&mut self) -> IRQ18_W<18> {
        IRQ18_W::new(self)
    }
    #[doc = "Bit 19 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq19(&mut self) -> IRQ19_W<19> {
        IRQ19_W::new(self)
    }
    #[doc = "Bit 20 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq20(&mut self) -> IRQ20_W<20> {
        IRQ20_W::new(self)
    }
    #[doc = "Bit 21 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq21(&mut self) -> IRQ21_W<21> {
        IRQ21_W::new(self)
    }
    #[doc = "Bit 22 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq22(&mut self) -> IRQ22_W<22> {
        IRQ22_W::new(self)
    }
    #[doc = "Bit 23 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq23(&mut self) -> IRQ23_W<23> {
        IRQ23_W::new(self)
    }
    #[doc = "Bit 24 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq24(&mut self) -> IRQ24_W<24> {
        IRQ24_W::new(self)
    }
    #[doc = "Bit 25 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq25(&mut self) -> IRQ25_W<25> {
        IRQ25_W::new(self)
    }
    #[doc = "Bit 26 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq26(&mut self) -> IRQ26_W<26> {
        IRQ26_W::new(self)
    }
    #[doc = "Bit 27 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq27(&mut self) -> IRQ27_W<27> {
        IRQ27_W::new(self)
    }
    #[doc = "Bit 28 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq28(&mut self) -> IRQ28_W<28> {
        IRQ28_W::new(self)
    }
    #[doc = "Bit 29 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq29(&mut self) -> IRQ29_W<29> {
        IRQ29_W::new(self)
    }
    #[doc = "Bit 30 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq30(&mut self) -> IRQ30_W<30> {
        IRQ30_W::new(self)
    }
    #[doc = "Bit 31 - Interrupt Disable"]
    #[inline(always)]
    #[must_use]
    pub fn irq31(&mut self) -> IRQ31_W<31> {
        IRQ31_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Interrupt Disable Command Register\n\nThis register you can [`write_with_zero`](crate::generic::Reg::write_with_zero). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [idcr](index.html) module"]
pub struct IDCR_SPEC;
impl crate::RegisterSpec for IDCR_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [idcr::W](W) writer structure"]
impl crate::Writable for IDCR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
