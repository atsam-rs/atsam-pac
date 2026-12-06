#[doc = "Register `MR` reader"]
pub struct R(crate::R<MR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<MR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<MR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<MR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `MR` writer"]
pub struct W(crate::W<MR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<MR_SPEC>;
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
impl From<crate::W<MR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<MR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `COMSEL` reader - Selection of the Number of Commons"]
pub type COMSEL_R = crate::FieldReader<u8, COMSEL_A>;
#[doc = "Selection of the Number of Commons\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum COMSEL_A {
    #[doc = "0: COM0 is driven by SLCDC, COM1:5 are driven by digital function"]
    COM_0 = 0,
    #[doc = "1: COM0:1 are driven by SLCDC, COM2:5 are driven by digital function"]
    COM_0TO1 = 1,
    #[doc = "2: COM0:2 are driven by SLCDC, COM3:5 are driven by digital function"]
    COM_0TO2 = 2,
    #[doc = "3: COM0:3 are driven by SLCDC, COM4:5 are driven by digital function"]
    COM_0TO3 = 3,
    #[doc = "4: COM0:4 are driven by SLCDC, COM5 is driven by digital function"]
    COM_0TO4 = 4,
    #[doc = "5: COM0:5 are driven by SLCDC, No COM pin driven by digital function"]
    COM_0TO5 = 5,
}
impl From<COMSEL_A> for u8 {
    #[inline(always)]
    fn from(variant: COMSEL_A) -> Self {
        variant as _
    }
}
impl COMSEL_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<COMSEL_A> {
        match self.bits {
            0 => Some(COMSEL_A::COM_0),
            1 => Some(COMSEL_A::COM_0TO1),
            2 => Some(COMSEL_A::COM_0TO2),
            3 => Some(COMSEL_A::COM_0TO3),
            4 => Some(COMSEL_A::COM_0TO4),
            5 => Some(COMSEL_A::COM_0TO5),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `COM_0`"]
    #[inline(always)]
    pub fn is_com_0(&self) -> bool {
        *self == COMSEL_A::COM_0
    }
    #[doc = "Checks if the value of the field is `COM_0TO1`"]
    #[inline(always)]
    pub fn is_com_0to1(&self) -> bool {
        *self == COMSEL_A::COM_0TO1
    }
    #[doc = "Checks if the value of the field is `COM_0TO2`"]
    #[inline(always)]
    pub fn is_com_0to2(&self) -> bool {
        *self == COMSEL_A::COM_0TO2
    }
    #[doc = "Checks if the value of the field is `COM_0TO3`"]
    #[inline(always)]
    pub fn is_com_0to3(&self) -> bool {
        *self == COMSEL_A::COM_0TO3
    }
    #[doc = "Checks if the value of the field is `COM_0TO4`"]
    #[inline(always)]
    pub fn is_com_0to4(&self) -> bool {
        *self == COMSEL_A::COM_0TO4
    }
    #[doc = "Checks if the value of the field is `COM_0TO5`"]
    #[inline(always)]
    pub fn is_com_0to5(&self) -> bool {
        *self == COMSEL_A::COM_0TO5
    }
}
#[doc = "Field `COMSEL` writer - Selection of the Number of Commons"]
pub type COMSEL_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, COMSEL_A, 3, O>;
impl<'a, const O: u8> COMSEL_W<'a, O> {
    #[doc = "COM0 is driven by SLCDC, COM1:5 are driven by digital function"]
    #[inline(always)]
    pub fn com_0(self) -> &'a mut W {
        self.variant(COMSEL_A::COM_0)
    }
    #[doc = "COM0:1 are driven by SLCDC, COM2:5 are driven by digital function"]
    #[inline(always)]
    pub fn com_0to1(self) -> &'a mut W {
        self.variant(COMSEL_A::COM_0TO1)
    }
    #[doc = "COM0:2 are driven by SLCDC, COM3:5 are driven by digital function"]
    #[inline(always)]
    pub fn com_0to2(self) -> &'a mut W {
        self.variant(COMSEL_A::COM_0TO2)
    }
    #[doc = "COM0:3 are driven by SLCDC, COM4:5 are driven by digital function"]
    #[inline(always)]
    pub fn com_0to3(self) -> &'a mut W {
        self.variant(COMSEL_A::COM_0TO3)
    }
    #[doc = "COM0:4 are driven by SLCDC, COM5 is driven by digital function"]
    #[inline(always)]
    pub fn com_0to4(self) -> &'a mut W {
        self.variant(COMSEL_A::COM_0TO4)
    }
    #[doc = "COM0:5 are driven by SLCDC, No COM pin driven by digital function"]
    #[inline(always)]
    pub fn com_0to5(self) -> &'a mut W {
        self.variant(COMSEL_A::COM_0TO5)
    }
}
#[doc = "Field `SEGSEL` reader - Selection of the Number of Segments"]
pub type SEGSEL_R = crate::FieldReader<u8, u8>;
#[doc = "Field `SEGSEL` writer - Selection of the Number of Segments"]
pub type SEGSEL_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, u8, 6, O>;
#[doc = "Field `BUFTIME` reader - Buffer On-Time"]
pub type BUFTIME_R = crate::FieldReader<u8, BUFTIME_A>;
#[doc = "Buffer On-Time\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BUFTIME_A {
    #[doc = "0: Nominal drive time is 0% of SCLK period"]
    OFF = 0,
    #[doc = "1: Nominal drive time is 2 periods of SCLK clock"]
    X2_SCLK_PERIOD = 1,
    #[doc = "2: Nominal drive time is 4 periods of SCLK clock"]
    X4_SCLK_PERIOD = 2,
    #[doc = "3: Nominal drive time is 8 periods of SCLK clock"]
    X8_SCLK_PERIOD = 3,
    #[doc = "4: Nominal drive time is 16 periods of SCLK clock"]
    X16_SCLK_PERIOD = 4,
    #[doc = "5: Nominal drive time is 32 periods of SCLK clock"]
    X32_SCLK_PERIOD = 5,
    #[doc = "6: Nominal drive time is 64 periods of SCLK clock"]
    X64_SCLK_PERIOD = 6,
    #[doc = "7: Nominal drive time is 128 periods of SCLK clock"]
    X128_SCLK_PERIOD = 7,
    #[doc = "8: Nominal drive time is 50% of SCLK period"]
    PERCENT_50 = 8,
    #[doc = "9: Nominal drive time is 100% of SCLK period"]
    PERCENT_100 = 9,
}
impl From<BUFTIME_A> for u8 {
    #[inline(always)]
    fn from(variant: BUFTIME_A) -> Self {
        variant as _
    }
}
impl BUFTIME_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<BUFTIME_A> {
        match self.bits {
            0 => Some(BUFTIME_A::OFF),
            1 => Some(BUFTIME_A::X2_SCLK_PERIOD),
            2 => Some(BUFTIME_A::X4_SCLK_PERIOD),
            3 => Some(BUFTIME_A::X8_SCLK_PERIOD),
            4 => Some(BUFTIME_A::X16_SCLK_PERIOD),
            5 => Some(BUFTIME_A::X32_SCLK_PERIOD),
            6 => Some(BUFTIME_A::X64_SCLK_PERIOD),
            7 => Some(BUFTIME_A::X128_SCLK_PERIOD),
            8 => Some(BUFTIME_A::PERCENT_50),
            9 => Some(BUFTIME_A::PERCENT_100),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `OFF`"]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == BUFTIME_A::OFF
    }
    #[doc = "Checks if the value of the field is `X2_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x2_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X2_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `X4_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x4_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X4_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `X8_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x8_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X8_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `X16_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x16_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X16_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `X32_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x32_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X32_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `X64_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x64_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X64_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `X128_SCLK_PERIOD`"]
    #[inline(always)]
    pub fn is_x128_sclk_period(&self) -> bool {
        *self == BUFTIME_A::X128_SCLK_PERIOD
    }
    #[doc = "Checks if the value of the field is `PERCENT_50`"]
    #[inline(always)]
    pub fn is_percent_50(&self) -> bool {
        *self == BUFTIME_A::PERCENT_50
    }
    #[doc = "Checks if the value of the field is `PERCENT_100`"]
    #[inline(always)]
    pub fn is_percent_100(&self) -> bool {
        *self == BUFTIME_A::PERCENT_100
    }
}
#[doc = "Field `BUFTIME` writer - Buffer On-Time"]
pub type BUFTIME_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, BUFTIME_A, 4, O>;
impl<'a, const O: u8> BUFTIME_W<'a, O> {
    #[doc = "Nominal drive time is 0% of SCLK period"]
    #[inline(always)]
    pub fn off(self) -> &'a mut W {
        self.variant(BUFTIME_A::OFF)
    }
    #[doc = "Nominal drive time is 2 periods of SCLK clock"]
    #[inline(always)]
    pub fn x2_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X2_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 4 periods of SCLK clock"]
    #[inline(always)]
    pub fn x4_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X4_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 8 periods of SCLK clock"]
    #[inline(always)]
    pub fn x8_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X8_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 16 periods of SCLK clock"]
    #[inline(always)]
    pub fn x16_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X16_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 32 periods of SCLK clock"]
    #[inline(always)]
    pub fn x32_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X32_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 64 periods of SCLK clock"]
    #[inline(always)]
    pub fn x64_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X64_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 128 periods of SCLK clock"]
    #[inline(always)]
    pub fn x128_sclk_period(self) -> &'a mut W {
        self.variant(BUFTIME_A::X128_SCLK_PERIOD)
    }
    #[doc = "Nominal drive time is 50% of SCLK period"]
    #[inline(always)]
    pub fn percent_50(self) -> &'a mut W {
        self.variant(BUFTIME_A::PERCENT_50)
    }
    #[doc = "Nominal drive time is 100% of SCLK period"]
    #[inline(always)]
    pub fn percent_100(self) -> &'a mut W {
        self.variant(BUFTIME_A::PERCENT_100)
    }
}
#[doc = "Field `BIAS` reader - LCD Display Configuration"]
pub type BIAS_R = crate::FieldReader<u8, BIAS_A>;
#[doc = "LCD Display Configuration\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BIAS_A {
    #[doc = "0: static"]
    STATIC = 0,
    #[doc = "1: bias 1/2"]
    BIAS_1_2 = 1,
    #[doc = "2: bias 1/3"]
    BIAS_1_3 = 2,
}
impl From<BIAS_A> for u8 {
    #[inline(always)]
    fn from(variant: BIAS_A) -> Self {
        variant as _
    }
}
impl BIAS_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<BIAS_A> {
        match self.bits {
            0 => Some(BIAS_A::STATIC),
            1 => Some(BIAS_A::BIAS_1_2),
            2 => Some(BIAS_A::BIAS_1_3),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `STATIC`"]
    #[inline(always)]
    pub fn is_static(&self) -> bool {
        *self == BIAS_A::STATIC
    }
    #[doc = "Checks if the value of the field is `BIAS_1_2`"]
    #[inline(always)]
    pub fn is_bias_1_2(&self) -> bool {
        *self == BIAS_A::BIAS_1_2
    }
    #[doc = "Checks if the value of the field is `BIAS_1_3`"]
    #[inline(always)]
    pub fn is_bias_1_3(&self) -> bool {
        *self == BIAS_A::BIAS_1_3
    }
}
#[doc = "Field `BIAS` writer - LCD Display Configuration"]
pub type BIAS_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, BIAS_A, 2, O>;
impl<'a, const O: u8> BIAS_W<'a, O> {
    #[doc = "static"]
    #[inline(always)]
    pub fn static_(self) -> &'a mut W {
        self.variant(BIAS_A::STATIC)
    }
    #[doc = "bias 1/2"]
    #[inline(always)]
    pub fn bias_1_2(self) -> &'a mut W {
        self.variant(BIAS_A::BIAS_1_2)
    }
    #[doc = "bias 1/3"]
    #[inline(always)]
    pub fn bias_1_3(self) -> &'a mut W {
        self.variant(BIAS_A::BIAS_1_3)
    }
}
#[doc = "Field `LPMODE` reader - Low Power Mode (Taken into account from the next begin of frame.)"]
pub type LPMODE_R = crate::BitReader<bool>;
#[doc = "Field `LPMODE` writer - Low Power Mode (Taken into account from the next begin of frame.)"]
pub type LPMODE_W<'a, const O: u8> = crate::BitWriter<'a, u32, MR_SPEC, bool, O>;
impl R {
    #[doc = "Bits 0:2 - Selection of the Number of Commons"]
    #[inline(always)]
    pub fn comsel(&self) -> COMSEL_R {
        COMSEL_R::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 8:13 - Selection of the Number of Segments"]
    #[inline(always)]
    pub fn segsel(&self) -> SEGSEL_R {
        SEGSEL_R::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 16:19 - Buffer On-Time"]
    #[inline(always)]
    pub fn buftime(&self) -> BUFTIME_R {
        BUFTIME_R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:21 - LCD Display Configuration"]
    #[inline(always)]
    pub fn bias(&self) -> BIAS_R {
        BIAS_R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 24 - Low Power Mode (Taken into account from the next begin of frame.)"]
    #[inline(always)]
    pub fn lpmode(&self) -> LPMODE_R {
        LPMODE_R::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Selection of the Number of Commons"]
    #[inline(always)]
    #[must_use]
    pub fn comsel(&mut self) -> COMSEL_W<0> {
        COMSEL_W::new(self)
    }
    #[doc = "Bits 8:13 - Selection of the Number of Segments"]
    #[inline(always)]
    #[must_use]
    pub fn segsel(&mut self) -> SEGSEL_W<8> {
        SEGSEL_W::new(self)
    }
    #[doc = "Bits 16:19 - Buffer On-Time"]
    #[inline(always)]
    #[must_use]
    pub fn buftime(&mut self) -> BUFTIME_W<16> {
        BUFTIME_W::new(self)
    }
    #[doc = "Bits 20:21 - LCD Display Configuration"]
    #[inline(always)]
    #[must_use]
    pub fn bias(&mut self) -> BIAS_W<20> {
        BIAS_W::new(self)
    }
    #[doc = "Bit 24 - Low Power Mode (Taken into account from the next begin of frame.)"]
    #[inline(always)]
    #[must_use]
    pub fn lpmode(&mut self) -> LPMODE_W<24> {
        LPMODE_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SLCDC Mode Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [mr](index.html) module"]
pub struct MR_SPEC;
impl crate::RegisterSpec for MR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [mr::R](R) reader structure"]
impl crate::Readable for MR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [mr::W](W) writer structure"]
impl crate::Writable for MR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets MR to value 0"]
impl crate::Resettable for MR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
