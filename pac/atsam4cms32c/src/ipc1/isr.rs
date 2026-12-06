#[doc = "Register `ISR` reader"]
pub struct R(crate::R<ISR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<ISR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<ISR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<ISR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `IRQ0` reader - Current Interrupt Identifier"]
pub type IRQ0_R = crate::BitReader<bool>;
#[doc = "Field `IRQ1` reader - Current Interrupt Identifier"]
pub type IRQ1_R = crate::BitReader<bool>;
#[doc = "Field `IRQ2` reader - Current Interrupt Identifier"]
pub type IRQ2_R = crate::BitReader<bool>;
#[doc = "Field `IRQ3` reader - Current Interrupt Identifier"]
pub type IRQ3_R = crate::BitReader<bool>;
#[doc = "Field `IRQ4` reader - Current Interrupt Identifier"]
pub type IRQ4_R = crate::BitReader<bool>;
#[doc = "Field `IRQ5` reader - Current Interrupt Identifier"]
pub type IRQ5_R = crate::BitReader<bool>;
#[doc = "Field `IRQ6` reader - Current Interrupt Identifier"]
pub type IRQ6_R = crate::BitReader<bool>;
#[doc = "Field `IRQ7` reader - Current Interrupt Identifier"]
pub type IRQ7_R = crate::BitReader<bool>;
#[doc = "Field `IRQ8` reader - Current Interrupt Identifier"]
pub type IRQ8_R = crate::BitReader<bool>;
#[doc = "Field `IRQ9` reader - Current Interrupt Identifier"]
pub type IRQ9_R = crate::BitReader<bool>;
#[doc = "Field `IRQ10` reader - Current Interrupt Identifier"]
pub type IRQ10_R = crate::BitReader<bool>;
#[doc = "Field `IRQ11` reader - Current Interrupt Identifier"]
pub type IRQ11_R = crate::BitReader<bool>;
#[doc = "Field `IRQ12` reader - Current Interrupt Identifier"]
pub type IRQ12_R = crate::BitReader<bool>;
#[doc = "Field `IRQ13` reader - Current Interrupt Identifier"]
pub type IRQ13_R = crate::BitReader<bool>;
#[doc = "Field `IRQ14` reader - Current Interrupt Identifier"]
pub type IRQ14_R = crate::BitReader<bool>;
#[doc = "Field `IRQ15` reader - Current Interrupt Identifier"]
pub type IRQ15_R = crate::BitReader<bool>;
#[doc = "Field `IRQ16` reader - Current Interrupt Identifier"]
pub type IRQ16_R = crate::BitReader<bool>;
#[doc = "Field `IRQ17` reader - Current Interrupt Identifier"]
pub type IRQ17_R = crate::BitReader<bool>;
#[doc = "Field `IRQ18` reader - Current Interrupt Identifier"]
pub type IRQ18_R = crate::BitReader<bool>;
#[doc = "Field `IRQ19` reader - Current Interrupt Identifier"]
pub type IRQ19_R = crate::BitReader<bool>;
#[doc = "Field `IRQ20` reader - Current Interrupt Identifier"]
pub type IRQ20_R = crate::BitReader<bool>;
#[doc = "Field `IRQ21` reader - Current Interrupt Identifier"]
pub type IRQ21_R = crate::BitReader<bool>;
#[doc = "Field `IRQ22` reader - Current Interrupt Identifier"]
pub type IRQ22_R = crate::BitReader<bool>;
#[doc = "Field `IRQ23` reader - Current Interrupt Identifier"]
pub type IRQ23_R = crate::BitReader<bool>;
#[doc = "Field `IRQ24` reader - Current Interrupt Identifier"]
pub type IRQ24_R = crate::BitReader<bool>;
#[doc = "Field `IRQ25` reader - Current Interrupt Identifier"]
pub type IRQ25_R = crate::BitReader<bool>;
#[doc = "Field `IRQ26` reader - Current Interrupt Identifier"]
pub type IRQ26_R = crate::BitReader<bool>;
#[doc = "Field `IRQ27` reader - Current Interrupt Identifier"]
pub type IRQ27_R = crate::BitReader<bool>;
#[doc = "Field `IRQ28` reader - Current Interrupt Identifier"]
pub type IRQ28_R = crate::BitReader<bool>;
#[doc = "Field `IRQ29` reader - Current Interrupt Identifier"]
pub type IRQ29_R = crate::BitReader<bool>;
#[doc = "Field `IRQ30` reader - Current Interrupt Identifier"]
pub type IRQ30_R = crate::BitReader<bool>;
#[doc = "Field `IRQ31` reader - Current Interrupt Identifier"]
pub type IRQ31_R = crate::BitReader<bool>;
impl R {
    #[doc = "Bit 0 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq0(&self) -> IRQ0_R {
        IRQ0_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq1(&self) -> IRQ1_R {
        IRQ1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq2(&self) -> IRQ2_R {
        IRQ2_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq3(&self) -> IRQ3_R {
        IRQ3_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq4(&self) -> IRQ4_R {
        IRQ4_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq5(&self) -> IRQ5_R {
        IRQ5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq6(&self) -> IRQ6_R {
        IRQ6_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq7(&self) -> IRQ7_R {
        IRQ7_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq8(&self) -> IRQ8_R {
        IRQ8_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq9(&self) -> IRQ9_R {
        IRQ9_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq10(&self) -> IRQ10_R {
        IRQ10_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq11(&self) -> IRQ11_R {
        IRQ11_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq12(&self) -> IRQ12_R {
        IRQ12_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq13(&self) -> IRQ13_R {
        IRQ13_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq14(&self) -> IRQ14_R {
        IRQ14_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq15(&self) -> IRQ15_R {
        IRQ15_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq16(&self) -> IRQ16_R {
        IRQ16_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq17(&self) -> IRQ17_R {
        IRQ17_R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq18(&self) -> IRQ18_R {
        IRQ18_R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq19(&self) -> IRQ19_R {
        IRQ19_R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq20(&self) -> IRQ20_R {
        IRQ20_R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq21(&self) -> IRQ21_R {
        IRQ21_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq22(&self) -> IRQ22_R {
        IRQ22_R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq23(&self) -> IRQ23_R {
        IRQ23_R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq24(&self) -> IRQ24_R {
        IRQ24_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq25(&self) -> IRQ25_R {
        IRQ25_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq26(&self) -> IRQ26_R {
        IRQ26_R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq27(&self) -> IRQ27_R {
        IRQ27_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq28(&self) -> IRQ28_R {
        IRQ28_R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq29(&self) -> IRQ29_R {
        IRQ29_R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq30(&self) -> IRQ30_R {
        IRQ30_R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Current Interrupt Identifier"]
    #[inline(always)]
    pub fn irq31(&self) -> IRQ31_R {
        IRQ31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "Interrupt Status Register\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [isr](index.html) module"]
pub struct ISR_SPEC;
impl crate::RegisterSpec for ISR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [isr::R](R) reader structure"]
impl crate::Readable for ISR_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets ISR to value 0"]
impl crate::Resettable for ISR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
