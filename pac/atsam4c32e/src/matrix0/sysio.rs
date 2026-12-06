#[doc = "Register `SYSIO` reader"]
pub struct R(crate::R<SYSIO_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<SYSIO_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<SYSIO_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<SYSIO_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `SYSIO` writer"]
pub struct W(crate::W<SYSIO_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SYSIO_SPEC>;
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
impl From<crate::W<SYSIO_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SYSIO_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `SYSIO0` reader - PB0 or TDI Assignment"]
pub type SYSIO0_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO0` writer - PB0 or TDI Assignment"]
pub type SYSIO0_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
#[doc = "Field `SYSIO1` reader - PB1 or TDO/TRACESWO Assignment"]
pub type SYSIO1_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO1` writer - PB1 or TDO/TRACESWO Assignment"]
pub type SYSIO1_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
#[doc = "Field `SYSIO2` reader - PB2 or TMS/SWDIO Assignment"]
pub type SYSIO2_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO2` writer - PB2 or TMS/SWDIO Assignment"]
pub type SYSIO2_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
#[doc = "Field `SYSIO3` reader - PB3 or TCK/SWCLK Assignment"]
pub type SYSIO3_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO3` writer - PB3 or TCK/SWCLK Assignment"]
pub type SYSIO3_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
#[doc = "Field `SYSIO9` reader - PC9 or ERASE Assignment"]
pub type SYSIO9_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO9` writer - PC9 or ERASE Assignment"]
pub type SYSIO9_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
#[doc = "Field `SYSIO10` reader - PD0 or DDM Assignment"]
pub type SYSIO10_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO10` writer - PD0 or DDM Assignment"]
pub type SYSIO10_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
#[doc = "Field `SYSIO11` reader - PD1 or DDP Assignment"]
pub type SYSIO11_R = crate::BitReader<bool>;
#[doc = "Field `SYSIO11` writer - PD1 or DDP Assignment"]
pub type SYSIO11_W<'a, const O: u8> = crate::BitWriter<'a, u32, SYSIO_SPEC, bool, O>;
impl R {
    #[doc = "Bit 0 - PB0 or TDI Assignment"]
    #[inline(always)]
    pub fn sysio0(&self) -> SYSIO0_R {
        SYSIO0_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - PB1 or TDO/TRACESWO Assignment"]
    #[inline(always)]
    pub fn sysio1(&self) -> SYSIO1_R {
        SYSIO1_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - PB2 or TMS/SWDIO Assignment"]
    #[inline(always)]
    pub fn sysio2(&self) -> SYSIO2_R {
        SYSIO2_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - PB3 or TCK/SWCLK Assignment"]
    #[inline(always)]
    pub fn sysio3(&self) -> SYSIO3_R {
        SYSIO3_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 9 - PC9 or ERASE Assignment"]
    #[inline(always)]
    pub fn sysio9(&self) -> SYSIO9_R {
        SYSIO9_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - PD0 or DDM Assignment"]
    #[inline(always)]
    pub fn sysio10(&self) -> SYSIO10_R {
        SYSIO10_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - PD1 or DDP Assignment"]
    #[inline(always)]
    pub fn sysio11(&self) -> SYSIO11_R {
        SYSIO11_R::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - PB0 or TDI Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio0(&mut self) -> SYSIO0_W<0> {
        SYSIO0_W::new(self)
    }
    #[doc = "Bit 1 - PB1 or TDO/TRACESWO Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio1(&mut self) -> SYSIO1_W<1> {
        SYSIO1_W::new(self)
    }
    #[doc = "Bit 2 - PB2 or TMS/SWDIO Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio2(&mut self) -> SYSIO2_W<2> {
        SYSIO2_W::new(self)
    }
    #[doc = "Bit 3 - PB3 or TCK/SWCLK Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio3(&mut self) -> SYSIO3_W<3> {
        SYSIO3_W::new(self)
    }
    #[doc = "Bit 9 - PC9 or ERASE Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio9(&mut self) -> SYSIO9_W<9> {
        SYSIO9_W::new(self)
    }
    #[doc = "Bit 10 - PD0 or DDM Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio10(&mut self) -> SYSIO10_W<10> {
        SYSIO10_W::new(self)
    }
    #[doc = "Bit 11 - PD1 or DDP Assignment"]
    #[inline(always)]
    #[must_use]
    pub fn sysio11(&mut self) -> SYSIO11_W<11> {
        SYSIO11_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "System I/O Configuration Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [sysio](index.html) module"]
pub struct SYSIO_SPEC;
impl crate::RegisterSpec for SYSIO_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [sysio::R](R) reader structure"]
impl crate::Readable for SYSIO_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [sysio::W](W) writer structure"]
impl crate::Writable for SYSIO_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets SYSIO to value 0"]
impl crate::Resettable for SYSIO_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
