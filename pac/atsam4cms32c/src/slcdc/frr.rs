#[doc = "Register `FRR` reader"]
pub struct R(crate::R<FRR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<FRR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<FRR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<FRR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `FRR` writer"]
pub struct W(crate::W<FRR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<FRR_SPEC>;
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
impl From<crate::W<FRR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<FRR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `PRESC` reader - Clock Prescaler"]
pub type PRESC_R = crate::FieldReader<u8, PRESC_A>;
#[doc = "Clock Prescaler\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PRESC_A {
    #[doc = "0: slow clock is divided by 8"]
    SCLK_DIV8 = 0,
    #[doc = "1: slow clock is divided by 16"]
    SCLK_DIV16 = 1,
    #[doc = "2: slow clock is divided by 32"]
    SCLK_DIV32 = 2,
    #[doc = "3: slow clock is divided by 64"]
    SCLK_DIV64 = 3,
    #[doc = "4: slow clock is divided by 128"]
    SCLK_DIV128 = 4,
    #[doc = "5: slow clock is divided by 256"]
    SCLK_DIV256 = 5,
    #[doc = "6: slow clock is divided by 512"]
    SCLK_DIV512 = 6,
    #[doc = "7: slow clock is divided by 1024"]
    SCLK_DIV1024 = 7,
}
impl From<PRESC_A> for u8 {
    #[inline(always)]
    fn from(variant: PRESC_A) -> Self {
        variant as _
    }
}
impl PRESC_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> PRESC_A {
        match self.bits {
            0 => PRESC_A::SCLK_DIV8,
            1 => PRESC_A::SCLK_DIV16,
            2 => PRESC_A::SCLK_DIV32,
            3 => PRESC_A::SCLK_DIV64,
            4 => PRESC_A::SCLK_DIV128,
            5 => PRESC_A::SCLK_DIV256,
            6 => PRESC_A::SCLK_DIV512,
            7 => PRESC_A::SCLK_DIV1024,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV8`"]
    #[inline(always)]
    pub fn is_sclk_div8(&self) -> bool {
        *self == PRESC_A::SCLK_DIV8
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV16`"]
    #[inline(always)]
    pub fn is_sclk_div16(&self) -> bool {
        *self == PRESC_A::SCLK_DIV16
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV32`"]
    #[inline(always)]
    pub fn is_sclk_div32(&self) -> bool {
        *self == PRESC_A::SCLK_DIV32
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV64`"]
    #[inline(always)]
    pub fn is_sclk_div64(&self) -> bool {
        *self == PRESC_A::SCLK_DIV64
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV128`"]
    #[inline(always)]
    pub fn is_sclk_div128(&self) -> bool {
        *self == PRESC_A::SCLK_DIV128
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV256`"]
    #[inline(always)]
    pub fn is_sclk_div256(&self) -> bool {
        *self == PRESC_A::SCLK_DIV256
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV512`"]
    #[inline(always)]
    pub fn is_sclk_div512(&self) -> bool {
        *self == PRESC_A::SCLK_DIV512
    }
    #[doc = "Checks if the value of the field is `SCLK_DIV1024`"]
    #[inline(always)]
    pub fn is_sclk_div1024(&self) -> bool {
        *self == PRESC_A::SCLK_DIV1024
    }
}
#[doc = "Field `PRESC` writer - Clock Prescaler"]
pub type PRESC_W<'a, const O: u8> = crate::FieldWriterSafe<'a, u32, FRR_SPEC, u8, PRESC_A, 3, O>;
impl<'a, const O: u8> PRESC_W<'a, O> {
    #[doc = "slow clock is divided by 8"]
    #[inline(always)]
    pub fn sclk_div8(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV8)
    }
    #[doc = "slow clock is divided by 16"]
    #[inline(always)]
    pub fn sclk_div16(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV16)
    }
    #[doc = "slow clock is divided by 32"]
    #[inline(always)]
    pub fn sclk_div32(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV32)
    }
    #[doc = "slow clock is divided by 64"]
    #[inline(always)]
    pub fn sclk_div64(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV64)
    }
    #[doc = "slow clock is divided by 128"]
    #[inline(always)]
    pub fn sclk_div128(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV128)
    }
    #[doc = "slow clock is divided by 256"]
    #[inline(always)]
    pub fn sclk_div256(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV256)
    }
    #[doc = "slow clock is divided by 512"]
    #[inline(always)]
    pub fn sclk_div512(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV512)
    }
    #[doc = "slow clock is divided by 1024"]
    #[inline(always)]
    pub fn sclk_div1024(self) -> &'a mut W {
        self.variant(PRESC_A::SCLK_DIV1024)
    }
}
#[doc = "Field `DIV` reader - Clock Division"]
pub type DIV_R = crate::FieldReader<u8, DIV_A>;
#[doc = "Clock Division\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DIV_A {
    #[doc = "0: clock output from prescaler is divided by 1"]
    PRESC_CLK_DIV1 = 0,
    #[doc = "1: clock output from prescaler is divided by 2"]
    PRESC_CLK_DIV2 = 1,
    #[doc = "2: clock output from prescaler is divided by 3"]
    PRESC_CLK_DIV3 = 2,
    #[doc = "3: clock output from prescaler is divided by 4"]
    PRESC_CLK_DIV4 = 3,
    #[doc = "4: clock output from prescaler is divided by 5"]
    PRESC_CLK_DIV5 = 4,
    #[doc = "5: clock output from prescaler is divided by 6"]
    PRESC_CLK_DIV6 = 5,
    #[doc = "6: clock output from prescaler is divided by 7"]
    PRESC_CLK_DIV7 = 6,
    #[doc = "7: clock output from prescaler is divided by 8"]
    PRESC_CLK_DIV8 = 7,
}
impl From<DIV_A> for u8 {
    #[inline(always)]
    fn from(variant: DIV_A) -> Self {
        variant as _
    }
}
impl DIV_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DIV_A {
        match self.bits {
            0 => DIV_A::PRESC_CLK_DIV1,
            1 => DIV_A::PRESC_CLK_DIV2,
            2 => DIV_A::PRESC_CLK_DIV3,
            3 => DIV_A::PRESC_CLK_DIV4,
            4 => DIV_A::PRESC_CLK_DIV5,
            5 => DIV_A::PRESC_CLK_DIV6,
            6 => DIV_A::PRESC_CLK_DIV7,
            7 => DIV_A::PRESC_CLK_DIV8,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV1`"]
    #[inline(always)]
    pub fn is_presc_clk_div1(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV1
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV2`"]
    #[inline(always)]
    pub fn is_presc_clk_div2(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV2
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV3`"]
    #[inline(always)]
    pub fn is_presc_clk_div3(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV3
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV4`"]
    #[inline(always)]
    pub fn is_presc_clk_div4(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV4
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV5`"]
    #[inline(always)]
    pub fn is_presc_clk_div5(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV5
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV6`"]
    #[inline(always)]
    pub fn is_presc_clk_div6(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV6
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV7`"]
    #[inline(always)]
    pub fn is_presc_clk_div7(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV7
    }
    #[doc = "Checks if the value of the field is `PRESC_CLK_DIV8`"]
    #[inline(always)]
    pub fn is_presc_clk_div8(&self) -> bool {
        *self == DIV_A::PRESC_CLK_DIV8
    }
}
#[doc = "Field `DIV` writer - Clock Division"]
pub type DIV_W<'a, const O: u8> = crate::FieldWriterSafe<'a, u32, FRR_SPEC, u8, DIV_A, 3, O>;
impl<'a, const O: u8> DIV_W<'a, O> {
    #[doc = "clock output from prescaler is divided by 1"]
    #[inline(always)]
    pub fn presc_clk_div1(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV1)
    }
    #[doc = "clock output from prescaler is divided by 2"]
    #[inline(always)]
    pub fn presc_clk_div2(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV2)
    }
    #[doc = "clock output from prescaler is divided by 3"]
    #[inline(always)]
    pub fn presc_clk_div3(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV3)
    }
    #[doc = "clock output from prescaler is divided by 4"]
    #[inline(always)]
    pub fn presc_clk_div4(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV4)
    }
    #[doc = "clock output from prescaler is divided by 5"]
    #[inline(always)]
    pub fn presc_clk_div5(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV5)
    }
    #[doc = "clock output from prescaler is divided by 6"]
    #[inline(always)]
    pub fn presc_clk_div6(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV6)
    }
    #[doc = "clock output from prescaler is divided by 7"]
    #[inline(always)]
    pub fn presc_clk_div7(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV7)
    }
    #[doc = "clock output from prescaler is divided by 8"]
    #[inline(always)]
    pub fn presc_clk_div8(self) -> &'a mut W {
        self.variant(DIV_A::PRESC_CLK_DIV8)
    }
}
impl R {
    #[doc = "Bits 0:2 - Clock Prescaler"]
    #[inline(always)]
    pub fn presc(&self) -> PRESC_R {
        PRESC_R::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 8:10 - Clock Division"]
    #[inline(always)]
    pub fn div(&self) -> DIV_R {
        DIV_R::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Clock Prescaler"]
    #[inline(always)]
    #[must_use]
    pub fn presc(&mut self) -> PRESC_W<0> {
        PRESC_W::new(self)
    }
    #[doc = "Bits 8:10 - Clock Division"]
    #[inline(always)]
    #[must_use]
    pub fn div(&mut self) -> DIV_W<8> {
        DIV_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SLCDC Frame Rate Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [frr](index.html) module"]
pub struct FRR_SPEC;
impl crate::RegisterSpec for FRR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [frr::R](R) reader structure"]
impl crate::Readable for FRR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [frr::W](W) writer structure"]
impl crate::Writable for FRR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets FRR to value 0"]
impl crate::Resettable for FRR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
