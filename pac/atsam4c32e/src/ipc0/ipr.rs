#[doc = "Register `IPR` reader"]
pub struct R(crate::R<IPR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<IPR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<IPR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<IPR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Field `IRQ0` reader - Interrupt Pending"]
pub type IRQ0_R = crate::BitReader<bool>;
#[doc = "Field `IRQ1` reader - Interrupt Pending"]
pub type IRQ1_R = crate::BitReader<bool>;
#[doc = "Field `IRQ2` reader - Interrupt Pending"]
pub type IRQ2_R = crate::BitReader<bool>;
#[doc = "Field `IRQ3` reader - Interrupt Pending"]
pub type IRQ3_R = crate::BitReader<bool>;
#[doc = "Field `IRQ4` reader - Interrupt Pending"]
pub type IRQ4_R = crate::BitReader<bool>;
#[doc = "Field `IRQ5` reader - Interrupt Pending"]
pub type IRQ5_R = crate::BitReader<bool>;
#[doc = "Field `IRQ6` reader - Interrupt Pending"]
pub type IRQ6_R = crate::BitReader<bool>;
#[doc = "Field `IRQ7` reader - Interrupt Pending"]
pub type IRQ7_R = crate::BitReader<bool>;
#[doc = "Field `IRQ8` reader - Interrupt Pending"]
pub type IRQ8_R = crate::BitReader<bool>;
#[doc = "Field `IRQ9` reader - Interrupt Pending"]
pub type IRQ9_R = crate::BitReader<bool>;
#[doc = "Field `IRQ10` reader - Interrupt Pending"]
pub type IRQ10_R = crate::BitReader<bool>;
#[doc = "Field `IRQ11` reader - Interrupt Pending"]
pub type IRQ11_R = crate::BitReader<bool>;
#[doc = "Field `IRQ12` reader - Interrupt Pending"]
pub type IRQ12_R = crate::BitReader<bool>;
#[doc = "Field `IRQ13` reader - Interrupt Pending"]
pub type IRQ13_R = crate::BitReader<bool>;
#[doc = "Field `IRQ14` reader - Interrupt Pending"]
pub type IRQ14_R = crate::BitReader<bool>;
#[doc = "Field `IRQ15` reader - Interrupt Pending"]
pub type IRQ15_R = crate::BitReader<bool>;
#[doc = "Field `IRQ16` reader - Interrupt Pending"]
pub type IRQ16_R = crate::BitReader<bool>;
#[doc = "Field `IRQ17` reader - Interrupt Pending"]
pub type IRQ17_R = crate::BitReader<bool>;
#[doc = "Field `IRQ18` reader - Interrupt Pending"]
pub type IRQ18_R = crate::BitReader<bool>;
#[doc = "Field `IRQ19` reader - Interrupt Pending"]
pub type IRQ19_R = crate::BitReader<bool>;
#[doc = "Field `IRQ20` reader - Interrupt Pending"]
pub type IRQ20_R = crate::BitReader<bool>;
#[doc = "Field `IRQ21` reader - Interrupt Pending"]
pub type IRQ21_R = crate::BitReader<bool>;
#[doc = "Field `IRQ22` reader - Interrupt Pending"]
pub type IRQ22_R = crate::BitReader<bool>;
#[doc = "Field `IRQ23` reader - Interrupt Pending"]
pub type IRQ23_R = crate::BitReader<bool>;
#[doc = "Field `IRQ24` reader - Interrupt Pending"]
pub type IRQ24_R = crate::BitReader<bool>;
#[doc = "Field `IRQ25` reader - Interrupt Pending"]
pub type IRQ25_R = crate::BitReader<bool>;
#[doc = "Field `IRQ26` reader - Interrupt Pending"]
pub type IRQ26_R = crate::BitReader<bool>;
#[doc = "Field `IRQ27` reader - Interrupt Pending"]
pub type IRQ27_R = crate::BitReader<bool>;
#[doc = "Field `IRQ28` reader - Interrupt Pending"]
pub type IRQ28_R = crate::BitReader<bool>;
#[doc = "Field `IRQ29` reader - Interrupt Pending"]
pub type IRQ29_R = crate::BitReader<bool>;
#[doc = "Field `IRQ30` reader - Interrupt Pending"]
pub type IRQ30_R = crate::BitReader<bool>;
#[doc = "Field `IRQ31` reader - Interrupt Pending"]
pub type IRQ31_R = crate::BitReader<bool>;
impl R {
    #[doc = "Bit 0 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq0(&self) -> IRQ0_R {
        IRQ0_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq1(&self) -> IRQ1_R {
        IRQ1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq2(&self) -> IRQ2_R {
        IRQ2_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq3(&self) -> IRQ3_R {
        IRQ3_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq4(&self) -> IRQ4_R {
        IRQ4_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq5(&self) -> IRQ5_R {
        IRQ5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq6(&self) -> IRQ6_R {
        IRQ6_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq7(&self) -> IRQ7_R {
        IRQ7_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq8(&self) -> IRQ8_R {
        IRQ8_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq9(&self) -> IRQ9_R {
        IRQ9_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq10(&self) -> IRQ10_R {
        IRQ10_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq11(&self) -> IRQ11_R {
        IRQ11_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq12(&self) -> IRQ12_R {
        IRQ12_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq13(&self) -> IRQ13_R {
        IRQ13_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq14(&self) -> IRQ14_R {
        IRQ14_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq15(&self) -> IRQ15_R {
        IRQ15_R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq16(&self) -> IRQ16_R {
        IRQ16_R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq17(&self) -> IRQ17_R {
        IRQ17_R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq18(&self) -> IRQ18_R {
        IRQ18_R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq19(&self) -> IRQ19_R {
        IRQ19_R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq20(&self) -> IRQ20_R {
        IRQ20_R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq21(&self) -> IRQ21_R {
        IRQ21_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq22(&self) -> IRQ22_R {
        IRQ22_R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq23(&self) -> IRQ23_R {
        IRQ23_R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq24(&self) -> IRQ24_R {
        IRQ24_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq25(&self) -> IRQ25_R {
        IRQ25_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq26(&self) -> IRQ26_R {
        IRQ26_R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq27(&self) -> IRQ27_R {
        IRQ27_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq28(&self) -> IRQ28_R {
        IRQ28_R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq29(&self) -> IRQ29_R {
        IRQ29_R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq30(&self) -> IRQ30_R {
        IRQ30_R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Interrupt Pending"]
    #[inline(always)]
    pub fn irq31(&self) -> IRQ31_R {
        IRQ31_R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "Interrupt Pending Register\n\nThis register you can [`read`](crate::generic::Reg::read). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [ipr](index.html) module"]
pub struct IPR_SPEC;
impl crate::RegisterSpec for IPR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [ipr::R](R) reader structure"]
impl crate::Readable for IPR_SPEC {
    type Reader = R;
}
#[doc = "`reset()` method sets IPR to value 0"]
impl crate::Resettable for IPR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
