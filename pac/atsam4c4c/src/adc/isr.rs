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
#[doc = "Field `EOC0` reader - End of Conversion 0 (automatically set/cleared)"]
pub type EOC0_R = crate::BitReader<bool>;
#[doc = "Field `EOC1` reader - End of Conversion 1 (automatically set/cleared)"]
pub type EOC1_R = crate::BitReader<bool>;
#[doc = "Field `EOC2` reader - End of Conversion 2 (automatically set/cleared)"]
pub type EOC2_R = crate::BitReader<bool>;
#[doc = "Field `EOC3` reader - End of Conversion 3 (automatically set/cleared)"]
pub type EOC3_R = crate::BitReader<bool>;
#[doc = "Field `EOC4` reader - End of Conversion 4 (automatically set/cleared)"]
pub type EOC4_R = crate::BitReader<bool>;
#[doc = "Field `EOC5` reader - End of Conversion 5 (automatically set/cleared)"]
pub type EOC5_R = crate::BitReader<bool>;
#[doc = "Field `EOC6` reader - End of Conversion 6 (automatically set/cleared)"]
pub type EOC6_R = crate::BitReader<bool>;
#[doc = "Field `EOC7` reader - End of Conversion 7 (automatically set/cleared)"]
pub type EOC7_R = crate::BitReader<bool>;
#[doc = "Field `TEMPCHG` reader - Temperature Change (cleared on read)"]
pub type TEMPCHG_R = crate::BitReader<bool>;
#[doc = "Field `DRDY` reader - Data Ready (automatically set/cleared)"]
pub type DRDY_R = crate::BitReader<bool>;
#[doc = "Field `GOVRE` reader - General Overrun Error (cleared on read)"]
pub type GOVRE_R = crate::BitReader<bool>;
#[doc = "Field `COMPE` reader - Comparison Event (cleared on read)"]
pub type COMPE_R = crate::BitReader<bool>;
#[doc = "Field `ENDRX` reader - End of Receive Transfer (automatically set/cleared)"]
pub type ENDRX_R = crate::BitReader<bool>;
#[doc = "Field `RXBUFF` reader - Receive Buffer Full (automatically set/cleared)"]
pub type RXBUFF_R = crate::BitReader<bool>;
impl R {
    #[doc = "Bit 0 - End of Conversion 0 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc0(&self) -> EOC0_R {
        EOC0_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - End of Conversion 1 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc1(&self) -> EOC1_R {
        EOC1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - End of Conversion 2 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc2(&self) -> EOC2_R {
        EOC2_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - End of Conversion 3 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc3(&self) -> EOC3_R {
        EOC3_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - End of Conversion 4 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc4(&self) -> EOC4_R {
        EOC4_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - End of Conversion 5 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc5(&self) -> EOC5_R {
        EOC5_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - End of Conversion 6 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc6(&self) -> EOC6_R {
        EOC6_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - End of Conversion 7 (automatically set/cleared)"]
    #[inline(always)]
    pub fn eoc7(&self) -> EOC7_R {
        EOC7_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 19 - Temperature Change (cleared on read)"]
    #[inline(always)]
    pub fn tempchg(&self) -> TEMPCHG_R {
        TEMPCHG_R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 24 - Data Ready (automatically set/cleared)"]
    #[inline(always)]
    pub fn drdy(&self) -> DRDY_R {
        DRDY_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - General Overrun Error (cleared on read)"]
    #[inline(always)]
    pub fn govre(&self) -> GOVRE_R {
        GOVRE_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Comparison Event (cleared on read)"]
    #[inline(always)]
    pub fn compe(&self) -> COMPE_R {
        COMPE_R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - End of Receive Transfer (automatically set/cleared)"]
    #[inline(always)]
    pub fn endrx(&self) -> ENDRX_R {
        ENDRX_R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Receive Buffer Full (automatically set/cleared)"]
    #[inline(always)]
    pub fn rxbuff(&self) -> RXBUFF_R {
        RXBUFF_R::new(((self.bits >> 28) & 1) != 0)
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
