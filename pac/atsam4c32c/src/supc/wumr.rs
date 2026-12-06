#[doc = "Register `WUMR` reader"]
pub struct R(crate::R<WUMR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<WUMR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<WUMR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<WUMR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `WUMR` writer"]
pub struct W(crate::W<WUMR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<WUMR_SPEC>;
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
impl From<crate::W<WUMR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<WUMR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `FWUPEN` reader - Force Wake-up Enable"]
pub type FWUPEN_R = crate::BitReader<FWUPEN_A>;
#[doc = "Force Wake-up Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FWUPEN_A {
    #[doc = "0: The force wake-up pin has no wake-up effect."]
    NOT_ENABLE = 0,
    #[doc = "1: The force wake-up pin low forces a system wake-up."]
    ENABLE = 1,
}
impl From<FWUPEN_A> for bool {
    #[inline(always)]
    fn from(variant: FWUPEN_A) -> Self {
        variant as u8 != 0
    }
}
impl FWUPEN_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> FWUPEN_A {
        match self.bits {
            false => FWUPEN_A::NOT_ENABLE,
            true => FWUPEN_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == FWUPEN_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == FWUPEN_A::ENABLE
    }
}
#[doc = "Field `FWUPEN` writer - Force Wake-up Enable"]
pub type FWUPEN_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, FWUPEN_A, O>;
impl<'a, const O: u8> FWUPEN_W<'a, O> {
    #[doc = "The force wake-up pin has no wake-up effect."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(FWUPEN_A::NOT_ENABLE)
    }
    #[doc = "The force wake-up pin low forces a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(FWUPEN_A::ENABLE)
    }
}
#[doc = "Field `SMEN` reader - Supply Monitor Wake-up Enable"]
pub type SMEN_R = crate::BitReader<SMEN_A>;
#[doc = "Supply Monitor Wake-up Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SMEN_A {
    #[doc = "0: The supply monitor detection has no wake-up effect."]
    NOT_ENABLE = 0,
    #[doc = "1: The supply monitor detection forces a system wake-up."]
    ENABLE = 1,
}
impl From<SMEN_A> for bool {
    #[inline(always)]
    fn from(variant: SMEN_A) -> Self {
        variant as u8 != 0
    }
}
impl SMEN_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> SMEN_A {
        match self.bits {
            false => SMEN_A::NOT_ENABLE,
            true => SMEN_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == SMEN_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == SMEN_A::ENABLE
    }
}
#[doc = "Field `SMEN` writer - Supply Monitor Wake-up Enable"]
pub type SMEN_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, SMEN_A, O>;
impl<'a, const O: u8> SMEN_W<'a, O> {
    #[doc = "The supply monitor detection has no wake-up effect."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(SMEN_A::NOT_ENABLE)
    }
    #[doc = "The supply monitor detection forces a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(SMEN_A::ENABLE)
    }
}
#[doc = "Field `RTTEN` reader - Real-time Timer Wake-up Enable"]
pub type RTTEN_R = crate::BitReader<RTTEN_A>;
#[doc = "Real-time Timer Wake-up Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RTTEN_A {
    #[doc = "0: The RTT alarm signal has no wake-up effect."]
    NOT_ENABLE = 0,
    #[doc = "1: The RTT alarm signal forces a system wake-up."]
    ENABLE = 1,
}
impl From<RTTEN_A> for bool {
    #[inline(always)]
    fn from(variant: RTTEN_A) -> Self {
        variant as u8 != 0
    }
}
impl RTTEN_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> RTTEN_A {
        match self.bits {
            false => RTTEN_A::NOT_ENABLE,
            true => RTTEN_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == RTTEN_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == RTTEN_A::ENABLE
    }
}
#[doc = "Field `RTTEN` writer - Real-time Timer Wake-up Enable"]
pub type RTTEN_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, RTTEN_A, O>;
impl<'a, const O: u8> RTTEN_W<'a, O> {
    #[doc = "The RTT alarm signal has no wake-up effect."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(RTTEN_A::NOT_ENABLE)
    }
    #[doc = "The RTT alarm signal forces a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(RTTEN_A::ENABLE)
    }
}
#[doc = "Field `RTCEN` reader - Real-time Clock Wake-up Enable"]
pub type RTCEN_R = crate::BitReader<RTCEN_A>;
#[doc = "Real-time Clock Wake-up Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RTCEN_A {
    #[doc = "0: The RTC alarm signal has no wake-up effect."]
    NOT_ENABLE = 0,
    #[doc = "1: The RTC alarm signal forces a system wake-up."]
    ENABLE = 1,
}
impl From<RTCEN_A> for bool {
    #[inline(always)]
    fn from(variant: RTCEN_A) -> Self {
        variant as u8 != 0
    }
}
impl RTCEN_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> RTCEN_A {
        match self.bits {
            false => RTCEN_A::NOT_ENABLE,
            true => RTCEN_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == RTCEN_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == RTCEN_A::ENABLE
    }
}
#[doc = "Field `RTCEN` writer - Real-time Clock Wake-up Enable"]
pub type RTCEN_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, RTCEN_A, O>;
impl<'a, const O: u8> RTCEN_W<'a, O> {
    #[doc = "The RTC alarm signal has no wake-up effect."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(RTCEN_A::NOT_ENABLE)
    }
    #[doc = "The RTC alarm signal forces a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(RTCEN_A::ENABLE)
    }
}
#[doc = "Field `LPDBCEN0` reader - Low-Power Debouncer Enable WKUP0/TMP0"]
pub type LPDBCEN0_R = crate::BitReader<LPDBCEN0_A>;
#[doc = "Low-Power Debouncer Enable WKUP0/TMP0\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LPDBCEN0_A {
    #[doc = "0: The WKUP0/TMP0 input pin is not connected to the low-power debouncer."]
    NOT_ENABLE = 0,
    #[doc = "1: The WKUP0/TMP0 input pin is connected to the low-power debouncer and can force a system wake-up."]
    ENABLE = 1,
}
impl From<LPDBCEN0_A> for bool {
    #[inline(always)]
    fn from(variant: LPDBCEN0_A) -> Self {
        variant as u8 != 0
    }
}
impl LPDBCEN0_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> LPDBCEN0_A {
        match self.bits {
            false => LPDBCEN0_A::NOT_ENABLE,
            true => LPDBCEN0_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == LPDBCEN0_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LPDBCEN0_A::ENABLE
    }
}
#[doc = "Field `LPDBCEN0` writer - Low-Power Debouncer Enable WKUP0/TMP0"]
pub type LPDBCEN0_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, LPDBCEN0_A, O>;
impl<'a, const O: u8> LPDBCEN0_W<'a, O> {
    #[doc = "The WKUP0/TMP0 input pin is not connected to the low-power debouncer."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(LPDBCEN0_A::NOT_ENABLE)
    }
    #[doc = "The WKUP0/TMP0 input pin is connected to the low-power debouncer and can force a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(LPDBCEN0_A::ENABLE)
    }
}
#[doc = "Field `LPDBCEN1` reader - Low-Power Debouncer Enable WKUP10/TMP1"]
pub type LPDBCEN1_R = crate::BitReader<LPDBCEN1_A>;
#[doc = "Low-Power Debouncer Enable WKUP10/TMP1\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LPDBCEN1_A {
    #[doc = "0: The WKUP10/TMP1 input pin is not connected to the low-power debouncer."]
    NOT_ENABLE = 0,
    #[doc = "1: The WKUP10/TMP1 input pin is connected to the low-power debouncer and can force a system wake-up."]
    ENABLE = 1,
}
impl From<LPDBCEN1_A> for bool {
    #[inline(always)]
    fn from(variant: LPDBCEN1_A) -> Self {
        variant as u8 != 0
    }
}
impl LPDBCEN1_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> LPDBCEN1_A {
        match self.bits {
            false => LPDBCEN1_A::NOT_ENABLE,
            true => LPDBCEN1_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == LPDBCEN1_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LPDBCEN1_A::ENABLE
    }
}
#[doc = "Field `LPDBCEN1` writer - Low-Power Debouncer Enable WKUP10/TMP1"]
pub type LPDBCEN1_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, LPDBCEN1_A, O>;
impl<'a, const O: u8> LPDBCEN1_W<'a, O> {
    #[doc = "The WKUP10/TMP1 input pin is not connected to the low-power debouncer."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(LPDBCEN1_A::NOT_ENABLE)
    }
    #[doc = "The WKUP10/TMP1 input pin is connected to the low-power debouncer and can force a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(LPDBCEN1_A::ENABLE)
    }
}
#[doc = "Field `LPDBCCLR` reader - Low-Power Debouncer Clear"]
pub type LPDBCCLR_R = crate::BitReader<LPDBCCLR_A>;
#[doc = "Low-Power Debouncer Clear\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LPDBCCLR_A {
    #[doc = "0: A low-power debounce event does not create an immediate clear on the first half of GPBR registers."]
    NOT_ENABLE = 0,
    #[doc = "1: A low-power debounce event on WKUP0/TMP0 or WKUP10/14/15/TMP1/2/3 (if DISTMPCLR1/2/3 is cleared) generates an immediate clear on the first half of GPBR registers."]
    ENABLE = 1,
}
impl From<LPDBCCLR_A> for bool {
    #[inline(always)]
    fn from(variant: LPDBCCLR_A) -> Self {
        variant as u8 != 0
    }
}
impl LPDBCCLR_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> LPDBCCLR_A {
        match self.bits {
            false => LPDBCCLR_A::NOT_ENABLE,
            true => LPDBCCLR_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == LPDBCCLR_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LPDBCCLR_A::ENABLE
    }
}
#[doc = "Field `LPDBCCLR` writer - Low-Power Debouncer Clear"]
pub type LPDBCCLR_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, LPDBCCLR_A, O>;
impl<'a, const O: u8> LPDBCCLR_W<'a, O> {
    #[doc = "A low-power debounce event does not create an immediate clear on the first half of GPBR registers."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(LPDBCCLR_A::NOT_ENABLE)
    }
    #[doc = "A low-power debounce event on WKUP0/TMP0 or WKUP10/14/15/TMP1/2/3 (if DISTMPCLR1/2/3 is cleared) generates an immediate clear on the first half of GPBR registers."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(LPDBCCLR_A::ENABLE)
    }
}
#[doc = "Field `FWUPDBC` reader - Force Wake-up Debouncer Period"]
pub type FWUPDBC_R = crate::FieldReader<u8, FWUPDBC_A>;
#[doc = "Force Wake-up Debouncer Period\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FWUPDBC_A {
    #[doc = "0: Immediate, no debouncing, detected active at least on one Slow Clock edge."]
    IMMEDIATE = 0,
    #[doc = "1: FWUP shall be low for at least 3 SLCK periods"]
    _3_SCLK = 1,
    #[doc = "2: FWUP shall be low for at least 32 SLCK periods"]
    _32_SCLK = 2,
    #[doc = "3: FWUP shall be low for at least 512 SLCK periods"]
    _512_SCLK = 3,
    #[doc = "4: FWUP shall be low for at least 4,096 SLCK periods"]
    _4096_SCLK = 4,
    #[doc = "5: FWUP shall be low for at least 32,768 SLCK periods"]
    _32768_SCLK = 5,
}
impl From<FWUPDBC_A> for u8 {
    #[inline(always)]
    fn from(variant: FWUPDBC_A) -> Self {
        variant as _
    }
}
impl FWUPDBC_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<FWUPDBC_A> {
        match self.bits {
            0 => Some(FWUPDBC_A::IMMEDIATE),
            1 => Some(FWUPDBC_A::_3_SCLK),
            2 => Some(FWUPDBC_A::_32_SCLK),
            3 => Some(FWUPDBC_A::_512_SCLK),
            4 => Some(FWUPDBC_A::_4096_SCLK),
            5 => Some(FWUPDBC_A::_32768_SCLK),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `IMMEDIATE`"]
    #[inline(always)]
    pub fn is_immediate(&self) -> bool {
        *self == FWUPDBC_A::IMMEDIATE
    }
    #[doc = "Checks if the value of the field is `_3_SCLK`"]
    #[inline(always)]
    pub fn is_3_sclk(&self) -> bool {
        *self == FWUPDBC_A::_3_SCLK
    }
    #[doc = "Checks if the value of the field is `_32_SCLK`"]
    #[inline(always)]
    pub fn is_32_sclk(&self) -> bool {
        *self == FWUPDBC_A::_32_SCLK
    }
    #[doc = "Checks if the value of the field is `_512_SCLK`"]
    #[inline(always)]
    pub fn is_512_sclk(&self) -> bool {
        *self == FWUPDBC_A::_512_SCLK
    }
    #[doc = "Checks if the value of the field is `_4096_SCLK`"]
    #[inline(always)]
    pub fn is_4096_sclk(&self) -> bool {
        *self == FWUPDBC_A::_4096_SCLK
    }
    #[doc = "Checks if the value of the field is `_32768_SCLK`"]
    #[inline(always)]
    pub fn is_32768_sclk(&self) -> bool {
        *self == FWUPDBC_A::_32768_SCLK
    }
}
#[doc = "Field `FWUPDBC` writer - Force Wake-up Debouncer Period"]
pub type FWUPDBC_W<'a, const O: u8> = crate::FieldWriter<'a, u32, WUMR_SPEC, u8, FWUPDBC_A, 3, O>;
impl<'a, const O: u8> FWUPDBC_W<'a, O> {
    #[doc = "Immediate, no debouncing, detected active at least on one Slow Clock edge."]
    #[inline(always)]
    pub fn immediate(self) -> &'a mut W {
        self.variant(FWUPDBC_A::IMMEDIATE)
    }
    #[doc = "FWUP shall be low for at least 3 SLCK periods"]
    #[inline(always)]
    pub fn _3_sclk(self) -> &'a mut W {
        self.variant(FWUPDBC_A::_3_SCLK)
    }
    #[doc = "FWUP shall be low for at least 32 SLCK periods"]
    #[inline(always)]
    pub fn _32_sclk(self) -> &'a mut W {
        self.variant(FWUPDBC_A::_32_SCLK)
    }
    #[doc = "FWUP shall be low for at least 512 SLCK periods"]
    #[inline(always)]
    pub fn _512_sclk(self) -> &'a mut W {
        self.variant(FWUPDBC_A::_512_SCLK)
    }
    #[doc = "FWUP shall be low for at least 4,096 SLCK periods"]
    #[inline(always)]
    pub fn _4096_sclk(self) -> &'a mut W {
        self.variant(FWUPDBC_A::_4096_SCLK)
    }
    #[doc = "FWUP shall be low for at least 32,768 SLCK periods"]
    #[inline(always)]
    pub fn _32768_sclk(self) -> &'a mut W {
        self.variant(FWUPDBC_A::_32768_SCLK)
    }
}
#[doc = "Field `WKUPDBC` reader - Wake-up Inputs Debouncer Period"]
pub type WKUPDBC_R = crate::FieldReader<u8, WKUPDBC_A>;
#[doc = "Wake-up Inputs Debouncer Period\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WKUPDBC_A {
    #[doc = "0: Immediate, no debouncing, detected active at least on one Slow Clock edge."]
    IMMEDIATE = 0,
    #[doc = "1: WKUPx shall be in its active state for at least 3 SLCK periods"]
    _3_SCLK = 1,
    #[doc = "2: WKUPx shall be in its active state for at least 32 SLCK periods"]
    _32_SCLK = 2,
    #[doc = "3: WKUPx shall be in its active state for at least 512 SLCK periods"]
    _512_SCLK = 3,
    #[doc = "4: WKUPx shall be in its active state for at least 4,096 SLCK periods"]
    _4096_SCLK = 4,
    #[doc = "5: WKUPx shall be in its active state for at least 32,768 SLCK periods"]
    _32768_SCLK = 5,
}
impl From<WKUPDBC_A> for u8 {
    #[inline(always)]
    fn from(variant: WKUPDBC_A) -> Self {
        variant as _
    }
}
impl WKUPDBC_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<WKUPDBC_A> {
        match self.bits {
            0 => Some(WKUPDBC_A::IMMEDIATE),
            1 => Some(WKUPDBC_A::_3_SCLK),
            2 => Some(WKUPDBC_A::_32_SCLK),
            3 => Some(WKUPDBC_A::_512_SCLK),
            4 => Some(WKUPDBC_A::_4096_SCLK),
            5 => Some(WKUPDBC_A::_32768_SCLK),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `IMMEDIATE`"]
    #[inline(always)]
    pub fn is_immediate(&self) -> bool {
        *self == WKUPDBC_A::IMMEDIATE
    }
    #[doc = "Checks if the value of the field is `_3_SCLK`"]
    #[inline(always)]
    pub fn is_3_sclk(&self) -> bool {
        *self == WKUPDBC_A::_3_SCLK
    }
    #[doc = "Checks if the value of the field is `_32_SCLK`"]
    #[inline(always)]
    pub fn is_32_sclk(&self) -> bool {
        *self == WKUPDBC_A::_32_SCLK
    }
    #[doc = "Checks if the value of the field is `_512_SCLK`"]
    #[inline(always)]
    pub fn is_512_sclk(&self) -> bool {
        *self == WKUPDBC_A::_512_SCLK
    }
    #[doc = "Checks if the value of the field is `_4096_SCLK`"]
    #[inline(always)]
    pub fn is_4096_sclk(&self) -> bool {
        *self == WKUPDBC_A::_4096_SCLK
    }
    #[doc = "Checks if the value of the field is `_32768_SCLK`"]
    #[inline(always)]
    pub fn is_32768_sclk(&self) -> bool {
        *self == WKUPDBC_A::_32768_SCLK
    }
}
#[doc = "Field `WKUPDBC` writer - Wake-up Inputs Debouncer Period"]
pub type WKUPDBC_W<'a, const O: u8> = crate::FieldWriter<'a, u32, WUMR_SPEC, u8, WKUPDBC_A, 3, O>;
impl<'a, const O: u8> WKUPDBC_W<'a, O> {
    #[doc = "Immediate, no debouncing, detected active at least on one Slow Clock edge."]
    #[inline(always)]
    pub fn immediate(self) -> &'a mut W {
        self.variant(WKUPDBC_A::IMMEDIATE)
    }
    #[doc = "WKUPx shall be in its active state for at least 3 SLCK periods"]
    #[inline(always)]
    pub fn _3_sclk(self) -> &'a mut W {
        self.variant(WKUPDBC_A::_3_SCLK)
    }
    #[doc = "WKUPx shall be in its active state for at least 32 SLCK periods"]
    #[inline(always)]
    pub fn _32_sclk(self) -> &'a mut W {
        self.variant(WKUPDBC_A::_32_SCLK)
    }
    #[doc = "WKUPx shall be in its active state for at least 512 SLCK periods"]
    #[inline(always)]
    pub fn _512_sclk(self) -> &'a mut W {
        self.variant(WKUPDBC_A::_512_SCLK)
    }
    #[doc = "WKUPx shall be in its active state for at least 4,096 SLCK periods"]
    #[inline(always)]
    pub fn _4096_sclk(self) -> &'a mut W {
        self.variant(WKUPDBC_A::_4096_SCLK)
    }
    #[doc = "WKUPx shall be in its active state for at least 32,768 SLCK periods"]
    #[inline(always)]
    pub fn _32768_sclk(self) -> &'a mut W {
        self.variant(WKUPDBC_A::_32768_SCLK)
    }
}
#[doc = "Field `LPDBC` reader - Low Power Debouncer Period"]
pub type LPDBC_R = crate::FieldReader<u8, LPDBC_A>;
#[doc = "Low Power Debouncer Period\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LPDBC_A {
    #[doc = "0: Disable the low-power debouncers."]
    DISABLE = 0,
    #[doc = "1: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 2 RTCOUT0 periods"]
    _2_RTCOUT0 = 1,
    #[doc = "2: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 3 RTCOUT0 periods"]
    _3_RTCOUT0 = 2,
    #[doc = "3: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 4 RTCOUT0 periods"]
    _4_RTCOUT0 = 3,
    #[doc = "4: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 5 RTCOUT0 periods"]
    _5_RTCOUT0 = 4,
    #[doc = "5: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 6 RTCOUT0 periods"]
    _6_RTCOUT0 = 5,
    #[doc = "6: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 7 RTCOUT0 periods"]
    _7_RTCOUT0 = 6,
    #[doc = "7: WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 8 RTCOUT0 periods"]
    _8_RTCOUT0 = 7,
}
impl From<LPDBC_A> for u8 {
    #[inline(always)]
    fn from(variant: LPDBC_A) -> Self {
        variant as _
    }
}
impl LPDBC_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> LPDBC_A {
        match self.bits {
            0 => LPDBC_A::DISABLE,
            1 => LPDBC_A::_2_RTCOUT0,
            2 => LPDBC_A::_3_RTCOUT0,
            3 => LPDBC_A::_4_RTCOUT0,
            4 => LPDBC_A::_5_RTCOUT0,
            5 => LPDBC_A::_6_RTCOUT0,
            6 => LPDBC_A::_7_RTCOUT0,
            7 => LPDBC_A::_8_RTCOUT0,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == LPDBC_A::DISABLE
    }
    #[doc = "Checks if the value of the field is `_2_RTCOUT0`"]
    #[inline(always)]
    pub fn is_2_rtcout0(&self) -> bool {
        *self == LPDBC_A::_2_RTCOUT0
    }
    #[doc = "Checks if the value of the field is `_3_RTCOUT0`"]
    #[inline(always)]
    pub fn is_3_rtcout0(&self) -> bool {
        *self == LPDBC_A::_3_RTCOUT0
    }
    #[doc = "Checks if the value of the field is `_4_RTCOUT0`"]
    #[inline(always)]
    pub fn is_4_rtcout0(&self) -> bool {
        *self == LPDBC_A::_4_RTCOUT0
    }
    #[doc = "Checks if the value of the field is `_5_RTCOUT0`"]
    #[inline(always)]
    pub fn is_5_rtcout0(&self) -> bool {
        *self == LPDBC_A::_5_RTCOUT0
    }
    #[doc = "Checks if the value of the field is `_6_RTCOUT0`"]
    #[inline(always)]
    pub fn is_6_rtcout0(&self) -> bool {
        *self == LPDBC_A::_6_RTCOUT0
    }
    #[doc = "Checks if the value of the field is `_7_RTCOUT0`"]
    #[inline(always)]
    pub fn is_7_rtcout0(&self) -> bool {
        *self == LPDBC_A::_7_RTCOUT0
    }
    #[doc = "Checks if the value of the field is `_8_RTCOUT0`"]
    #[inline(always)]
    pub fn is_8_rtcout0(&self) -> bool {
        *self == LPDBC_A::_8_RTCOUT0
    }
}
#[doc = "Field `LPDBC` writer - Low Power Debouncer Period"]
pub type LPDBC_W<'a, const O: u8> = crate::FieldWriterSafe<'a, u32, WUMR_SPEC, u8, LPDBC_A, 3, O>;
impl<'a, const O: u8> LPDBC_W<'a, O> {
    #[doc = "Disable the low-power debouncers."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(LPDBC_A::DISABLE)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 2 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _2_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_2_RTCOUT0)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 3 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _3_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_3_RTCOUT0)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 4 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _4_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_4_RTCOUT0)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 5 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _5_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_5_RTCOUT0)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 6 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _6_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_6_RTCOUT0)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 7 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _7_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_7_RTCOUT0)
    }
    #[doc = "WKUP0/10/14/15/TMP0/1/2/3 in active state for at least 8 RTCOUT0 periods"]
    #[inline(always)]
    pub fn _8_rtcout0(self) -> &'a mut W {
        self.variant(LPDBC_A::_8_RTCOUT0)
    }
}
#[doc = "Field `LPDBCEN2` reader - Low Power Debouncer Enable WKUP14/TMP2"]
pub type LPDBCEN2_R = crate::BitReader<LPDBCEN2_A>;
#[doc = "Low Power Debouncer Enable WKUP14/TMP2\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LPDBCEN2_A {
    #[doc = "0: The WKUP14/TMP2 input pin is not connected to the low-power debouncer."]
    NOT_ENABLE = 0,
    #[doc = "1: The WKUP14/TMP2 input pin is connected to the low-power debouncer and can force a system wake-up."]
    ENABLE = 1,
}
impl From<LPDBCEN2_A> for bool {
    #[inline(always)]
    fn from(variant: LPDBCEN2_A) -> Self {
        variant as u8 != 0
    }
}
impl LPDBCEN2_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> LPDBCEN2_A {
        match self.bits {
            false => LPDBCEN2_A::NOT_ENABLE,
            true => LPDBCEN2_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == LPDBCEN2_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LPDBCEN2_A::ENABLE
    }
}
#[doc = "Field `LPDBCEN2` writer - Low Power Debouncer Enable WKUP14/TMP2"]
pub type LPDBCEN2_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, LPDBCEN2_A, O>;
impl<'a, const O: u8> LPDBCEN2_W<'a, O> {
    #[doc = "The WKUP14/TMP2 input pin is not connected to the low-power debouncer."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(LPDBCEN2_A::NOT_ENABLE)
    }
    #[doc = "The WKUP14/TMP2 input pin is connected to the low-power debouncer and can force a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(LPDBCEN2_A::ENABLE)
    }
}
#[doc = "Field `LPDBCEN3` reader - Low Power Debouncer Enable WKUP15/TMP3"]
pub type LPDBCEN3_R = crate::BitReader<LPDBCEN3_A>;
#[doc = "Low Power Debouncer Enable WKUP15/TMP3\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LPDBCEN3_A {
    #[doc = "0: The WKUP15/TMP3 input pin is not connected to the low-power debouncer."]
    NOT_ENABLE = 0,
    #[doc = "1: The WKUP15/TMP3 input pin is connected to the low-power debouncer and can force a system wake-up."]
    ENABLE = 1,
}
impl From<LPDBCEN3_A> for bool {
    #[inline(always)]
    fn from(variant: LPDBCEN3_A) -> Self {
        variant as u8 != 0
    }
}
impl LPDBCEN3_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> LPDBCEN3_A {
        match self.bits {
            false => LPDBCEN3_A::NOT_ENABLE,
            true => LPDBCEN3_A::ENABLE,
        }
    }
    #[doc = "Checks if the value of the field is `NOT_ENABLE`"]
    #[inline(always)]
    pub fn is_not_enable(&self) -> bool {
        *self == LPDBCEN3_A::NOT_ENABLE
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LPDBCEN3_A::ENABLE
    }
}
#[doc = "Field `LPDBCEN3` writer - Low Power Debouncer Enable WKUP15/TMP3"]
pub type LPDBCEN3_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, LPDBCEN3_A, O>;
impl<'a, const O: u8> LPDBCEN3_W<'a, O> {
    #[doc = "The WKUP15/TMP3 input pin is not connected to the low-power debouncer."]
    #[inline(always)]
    pub fn not_enable(self) -> &'a mut W {
        self.variant(LPDBCEN3_A::NOT_ENABLE)
    }
    #[doc = "The WKUP15/TMP3 input pin is connected to the low-power debouncer and can force a system wake-up."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(LPDBCEN3_A::ENABLE)
    }
}
#[doc = "Field `DISTMPCLR1` reader - Disable GPBR Clear Command from WKUP10/TMP1 pin"]
pub type DISTMPCLR1_R = crate::BitReader<DISTMPCLR1_A>;
#[doc = "Disable GPBR Clear Command from WKUP10/TMP1 pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DISTMPCLR1_A {
    #[doc = "0: The WKUP10/TMP1 input pin can clear the GPBR (if LPDBCCLR is enabled) when tamper is detected."]
    ENABLE = 0,
    #[doc = "1: The WKUP10/TMP1 input pin has no effect on the GPBR value (no clear on tamper detection)."]
    DISABLE = 1,
}
impl From<DISTMPCLR1_A> for bool {
    #[inline(always)]
    fn from(variant: DISTMPCLR1_A) -> Self {
        variant as u8 != 0
    }
}
impl DISTMPCLR1_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISTMPCLR1_A {
        match self.bits {
            false => DISTMPCLR1_A::ENABLE,
            true => DISTMPCLR1_A::DISABLE,
        }
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DISTMPCLR1_A::ENABLE
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DISTMPCLR1_A::DISABLE
    }
}
#[doc = "Field `DISTMPCLR1` writer - Disable GPBR Clear Command from WKUP10/TMP1 pin"]
pub type DISTMPCLR1_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, DISTMPCLR1_A, O>;
impl<'a, const O: u8> DISTMPCLR1_W<'a, O> {
    #[doc = "The WKUP10/TMP1 input pin can clear the GPBR (if LPDBCCLR is enabled) when tamper is detected."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(DISTMPCLR1_A::ENABLE)
    }
    #[doc = "The WKUP10/TMP1 input pin has no effect on the GPBR value (no clear on tamper detection)."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(DISTMPCLR1_A::DISABLE)
    }
}
#[doc = "Field `DISTMPCLR2` reader - Disable GPBR Clear Command from WKUP14/TMP2 Pin"]
pub type DISTMPCLR2_R = crate::BitReader<DISTMPCLR2_A>;
#[doc = "Disable GPBR Clear Command from WKUP14/TMP2 Pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DISTMPCLR2_A {
    #[doc = "0: The WKUP14/TMP2 input pin can clear the GPBR (if LPDBCCLR is enabled) when tamper is detected."]
    ENABLE = 0,
    #[doc = "1: The WKUP14/TMP2 input pin has no effect on the GPBR value (no clear on tamper detection)."]
    DISABLE = 1,
}
impl From<DISTMPCLR2_A> for bool {
    #[inline(always)]
    fn from(variant: DISTMPCLR2_A) -> Self {
        variant as u8 != 0
    }
}
impl DISTMPCLR2_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISTMPCLR2_A {
        match self.bits {
            false => DISTMPCLR2_A::ENABLE,
            true => DISTMPCLR2_A::DISABLE,
        }
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DISTMPCLR2_A::ENABLE
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DISTMPCLR2_A::DISABLE
    }
}
#[doc = "Field `DISTMPCLR2` writer - Disable GPBR Clear Command from WKUP14/TMP2 Pin"]
pub type DISTMPCLR2_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, DISTMPCLR2_A, O>;
impl<'a, const O: u8> DISTMPCLR2_W<'a, O> {
    #[doc = "The WKUP14/TMP2 input pin can clear the GPBR (if LPDBCCLR is enabled) when tamper is detected."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(DISTMPCLR2_A::ENABLE)
    }
    #[doc = "The WKUP14/TMP2 input pin has no effect on the GPBR value (no clear on tamper detection)."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(DISTMPCLR2_A::DISABLE)
    }
}
#[doc = "Field `DISTMPCLR3` reader - Disable GPBR Clear Command from WKUP15/TMP3 Pin"]
pub type DISTMPCLR3_R = crate::BitReader<DISTMPCLR3_A>;
#[doc = "Disable GPBR Clear Command from WKUP15/TMP3 Pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DISTMPCLR3_A {
    #[doc = "0: The WKUP15/TMP3 input pin can clear the GPBR (if LPDBCCLR is enabled) when tamper is detected."]
    ENABLE = 0,
    #[doc = "1: The WKUP15/TMP3 input pin has no effect on the GPBR value (no clear on tamper detection)."]
    DISABLE = 1,
}
impl From<DISTMPCLR3_A> for bool {
    #[inline(always)]
    fn from(variant: DISTMPCLR3_A) -> Self {
        variant as u8 != 0
    }
}
impl DISTMPCLR3_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISTMPCLR3_A {
        match self.bits {
            false => DISTMPCLR3_A::ENABLE,
            true => DISTMPCLR3_A::DISABLE,
        }
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DISTMPCLR3_A::ENABLE
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DISTMPCLR3_A::DISABLE
    }
}
#[doc = "Field `DISTMPCLR3` writer - Disable GPBR Clear Command from WKUP15/TMP3 Pin"]
pub type DISTMPCLR3_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, DISTMPCLR3_A, O>;
impl<'a, const O: u8> DISTMPCLR3_W<'a, O> {
    #[doc = "The WKUP15/TMP3 input pin can clear the GPBR (if LPDBCCLR is enabled) when tamper is detected."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(DISTMPCLR3_A::ENABLE)
    }
    #[doc = "The WKUP15/TMP3 input pin has no effect on the GPBR value (no clear on tamper detection)."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(DISTMPCLR3_A::DISABLE)
    }
}
#[doc = "Field `DISTSTMP1` reader - Disable Timestamp from WKUP10/TMP1 Pin"]
pub type DISTSTMP1_R = crate::BitReader<DISTSTMP1_A>;
#[doc = "Disable Timestamp from WKUP10/TMP1 Pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DISTSTMP1_A {
    #[doc = "0: A tamper detection on WKUP10/TMP1 pin generates a timestamp."]
    ENABLE = 0,
    #[doc = "1: A tamper detection on WKUP10/TMP1 does NOT generate a report in timestamp register."]
    DISABLE = 1,
}
impl From<DISTSTMP1_A> for bool {
    #[inline(always)]
    fn from(variant: DISTSTMP1_A) -> Self {
        variant as u8 != 0
    }
}
impl DISTSTMP1_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISTSTMP1_A {
        match self.bits {
            false => DISTSTMP1_A::ENABLE,
            true => DISTSTMP1_A::DISABLE,
        }
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DISTSTMP1_A::ENABLE
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DISTSTMP1_A::DISABLE
    }
}
#[doc = "Field `DISTSTMP1` writer - Disable Timestamp from WKUP10/TMP1 Pin"]
pub type DISTSTMP1_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, DISTSTMP1_A, O>;
impl<'a, const O: u8> DISTSTMP1_W<'a, O> {
    #[doc = "A tamper detection on WKUP10/TMP1 pin generates a timestamp."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(DISTSTMP1_A::ENABLE)
    }
    #[doc = "A tamper detection on WKUP10/TMP1 does NOT generate a report in timestamp register."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(DISTSTMP1_A::DISABLE)
    }
}
#[doc = "Field `DISTSTMP2` reader - Disable Timestamp from WKUP14/TMP2 Pin"]
pub type DISTSTMP2_R = crate::BitReader<DISTSTMP2_A>;
#[doc = "Disable Timestamp from WKUP14/TMP2 Pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DISTSTMP2_A {
    #[doc = "0: A tamper detection on WKUP14/TMP2 pin generates a timestamp."]
    ENABLE = 0,
    #[doc = "1: A tamper detection on WKUP14/TMP2 does NOT generate a report in timestamp register."]
    DISABLE = 1,
}
impl From<DISTSTMP2_A> for bool {
    #[inline(always)]
    fn from(variant: DISTSTMP2_A) -> Self {
        variant as u8 != 0
    }
}
impl DISTSTMP2_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISTSTMP2_A {
        match self.bits {
            false => DISTSTMP2_A::ENABLE,
            true => DISTSTMP2_A::DISABLE,
        }
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DISTSTMP2_A::ENABLE
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DISTSTMP2_A::DISABLE
    }
}
#[doc = "Field `DISTSTMP2` writer - Disable Timestamp from WKUP14/TMP2 Pin"]
pub type DISTSTMP2_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, DISTSTMP2_A, O>;
impl<'a, const O: u8> DISTSTMP2_W<'a, O> {
    #[doc = "A tamper detection on WKUP14/TMP2 pin generates a timestamp."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(DISTSTMP2_A::ENABLE)
    }
    #[doc = "A tamper detection on WKUP14/TMP2 does NOT generate a report in timestamp register."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(DISTSTMP2_A::DISABLE)
    }
}
#[doc = "Field `DISTSTMP3` reader - Disable Timestamp from WKUP15/TMP3 Pin"]
pub type DISTSTMP3_R = crate::BitReader<DISTSTMP3_A>;
#[doc = "Disable Timestamp from WKUP15/TMP3 Pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DISTSTMP3_A {
    #[doc = "0: A tamper detection on WKUP15/TMP3 pin generates a timestamp."]
    ENABLE = 0,
    #[doc = "1: A tamper detection on WKUP15/TMP3 does NOT generate a report in timestamp register."]
    DISABLE = 1,
}
impl From<DISTSTMP3_A> for bool {
    #[inline(always)]
    fn from(variant: DISTSTMP3_A) -> Self {
        variant as u8 != 0
    }
}
impl DISTSTMP3_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISTSTMP3_A {
        match self.bits {
            false => DISTSTMP3_A::ENABLE,
            true => DISTSTMP3_A::DISABLE,
        }
    }
    #[doc = "Checks if the value of the field is `ENABLE`"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DISTSTMP3_A::ENABLE
    }
    #[doc = "Checks if the value of the field is `DISABLE`"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DISTSTMP3_A::DISABLE
    }
}
#[doc = "Field `DISTSTMP3` writer - Disable Timestamp from WKUP15/TMP3 Pin"]
pub type DISTSTMP3_W<'a, const O: u8> = crate::BitWriter<'a, u32, WUMR_SPEC, DISTSTMP3_A, O>;
impl<'a, const O: u8> DISTSTMP3_W<'a, O> {
    #[doc = "A tamper detection on WKUP15/TMP3 pin generates a timestamp."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut W {
        self.variant(DISTSTMP3_A::ENABLE)
    }
    #[doc = "A tamper detection on WKUP15/TMP3 does NOT generate a report in timestamp register."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut W {
        self.variant(DISTSTMP3_A::DISABLE)
    }
}
impl R {
    #[doc = "Bit 0 - Force Wake-up Enable"]
    #[inline(always)]
    pub fn fwupen(&self) -> FWUPEN_R {
        FWUPEN_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Supply Monitor Wake-up Enable"]
    #[inline(always)]
    pub fn smen(&self) -> SMEN_R {
        SMEN_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Real-time Timer Wake-up Enable"]
    #[inline(always)]
    pub fn rtten(&self) -> RTTEN_R {
        RTTEN_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Real-time Clock Wake-up Enable"]
    #[inline(always)]
    pub fn rtcen(&self) -> RTCEN_R {
        RTCEN_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5 - Low-Power Debouncer Enable WKUP0/TMP0"]
    #[inline(always)]
    pub fn lpdbcen0(&self) -> LPDBCEN0_R {
        LPDBCEN0_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Low-Power Debouncer Enable WKUP10/TMP1"]
    #[inline(always)]
    pub fn lpdbcen1(&self) -> LPDBCEN1_R {
        LPDBCEN1_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Low-Power Debouncer Clear"]
    #[inline(always)]
    pub fn lpdbcclr(&self) -> LPDBCCLR_R {
        LPDBCCLR_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Force Wake-up Debouncer Period"]
    #[inline(always)]
    pub fn fwupdbc(&self) -> FWUPDBC_R {
        FWUPDBC_R::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:14 - Wake-up Inputs Debouncer Period"]
    #[inline(always)]
    pub fn wkupdbc(&self) -> WKUPDBC_R {
        WKUPDBC_R::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 16:18 - Low Power Debouncer Period"]
    #[inline(always)]
    pub fn lpdbc(&self) -> LPDBC_R {
        LPDBC_R::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 20 - Low Power Debouncer Enable WKUP14/TMP2"]
    #[inline(always)]
    pub fn lpdbcen2(&self) -> LPDBCEN2_R {
        LPDBCEN2_R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Low Power Debouncer Enable WKUP15/TMP3"]
    #[inline(always)]
    pub fn lpdbcen3(&self) -> LPDBCEN3_R {
        LPDBCEN3_R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - Disable GPBR Clear Command from WKUP10/TMP1 pin"]
    #[inline(always)]
    pub fn distmpclr1(&self) -> DISTMPCLR1_R {
        DISTMPCLR1_R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Disable GPBR Clear Command from WKUP14/TMP2 Pin"]
    #[inline(always)]
    pub fn distmpclr2(&self) -> DISTMPCLR2_R {
        DISTMPCLR2_R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Disable GPBR Clear Command from WKUP15/TMP3 Pin"]
    #[inline(always)]
    pub fn distmpclr3(&self) -> DISTMPCLR3_R {
        DISTMPCLR3_R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - Disable Timestamp from WKUP10/TMP1 Pin"]
    #[inline(always)]
    pub fn diststmp1(&self) -> DISTSTMP1_R {
        DISTSTMP1_R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Disable Timestamp from WKUP14/TMP2 Pin"]
    #[inline(always)]
    pub fn diststmp2(&self) -> DISTSTMP2_R {
        DISTSTMP2_R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Disable Timestamp from WKUP15/TMP3 Pin"]
    #[inline(always)]
    pub fn diststmp3(&self) -> DISTSTMP3_R {
        DISTSTMP3_R::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Force Wake-up Enable"]
    #[inline(always)]
    #[must_use]
    pub fn fwupen(&mut self) -> FWUPEN_W<0> {
        FWUPEN_W::new(self)
    }
    #[doc = "Bit 1 - Supply Monitor Wake-up Enable"]
    #[inline(always)]
    #[must_use]
    pub fn smen(&mut self) -> SMEN_W<1> {
        SMEN_W::new(self)
    }
    #[doc = "Bit 2 - Real-time Timer Wake-up Enable"]
    #[inline(always)]
    #[must_use]
    pub fn rtten(&mut self) -> RTTEN_W<2> {
        RTTEN_W::new(self)
    }
    #[doc = "Bit 3 - Real-time Clock Wake-up Enable"]
    #[inline(always)]
    #[must_use]
    pub fn rtcen(&mut self) -> RTCEN_W<3> {
        RTCEN_W::new(self)
    }
    #[doc = "Bit 5 - Low-Power Debouncer Enable WKUP0/TMP0"]
    #[inline(always)]
    #[must_use]
    pub fn lpdbcen0(&mut self) -> LPDBCEN0_W<5> {
        LPDBCEN0_W::new(self)
    }
    #[doc = "Bit 6 - Low-Power Debouncer Enable WKUP10/TMP1"]
    #[inline(always)]
    #[must_use]
    pub fn lpdbcen1(&mut self) -> LPDBCEN1_W<6> {
        LPDBCEN1_W::new(self)
    }
    #[doc = "Bit 7 - Low-Power Debouncer Clear"]
    #[inline(always)]
    #[must_use]
    pub fn lpdbcclr(&mut self) -> LPDBCCLR_W<7> {
        LPDBCCLR_W::new(self)
    }
    #[doc = "Bits 8:10 - Force Wake-up Debouncer Period"]
    #[inline(always)]
    #[must_use]
    pub fn fwupdbc(&mut self) -> FWUPDBC_W<8> {
        FWUPDBC_W::new(self)
    }
    #[doc = "Bits 12:14 - Wake-up Inputs Debouncer Period"]
    #[inline(always)]
    #[must_use]
    pub fn wkupdbc(&mut self) -> WKUPDBC_W<12> {
        WKUPDBC_W::new(self)
    }
    #[doc = "Bits 16:18 - Low Power Debouncer Period"]
    #[inline(always)]
    #[must_use]
    pub fn lpdbc(&mut self) -> LPDBC_W<16> {
        LPDBC_W::new(self)
    }
    #[doc = "Bit 20 - Low Power Debouncer Enable WKUP14/TMP2"]
    #[inline(always)]
    #[must_use]
    pub fn lpdbcen2(&mut self) -> LPDBCEN2_W<20> {
        LPDBCEN2_W::new(self)
    }
    #[doc = "Bit 21 - Low Power Debouncer Enable WKUP15/TMP3"]
    #[inline(always)]
    #[must_use]
    pub fn lpdbcen3(&mut self) -> LPDBCEN3_W<21> {
        LPDBCEN3_W::new(self)
    }
    #[doc = "Bit 24 - Disable GPBR Clear Command from WKUP10/TMP1 pin"]
    #[inline(always)]
    #[must_use]
    pub fn distmpclr1(&mut self) -> DISTMPCLR1_W<24> {
        DISTMPCLR1_W::new(self)
    }
    #[doc = "Bit 25 - Disable GPBR Clear Command from WKUP14/TMP2 Pin"]
    #[inline(always)]
    #[must_use]
    pub fn distmpclr2(&mut self) -> DISTMPCLR2_W<25> {
        DISTMPCLR2_W::new(self)
    }
    #[doc = "Bit 26 - Disable GPBR Clear Command from WKUP15/TMP3 Pin"]
    #[inline(always)]
    #[must_use]
    pub fn distmpclr3(&mut self) -> DISTMPCLR3_W<26> {
        DISTMPCLR3_W::new(self)
    }
    #[doc = "Bit 28 - Disable Timestamp from WKUP10/TMP1 Pin"]
    #[inline(always)]
    #[must_use]
    pub fn diststmp1(&mut self) -> DISTSTMP1_W<28> {
        DISTSTMP1_W::new(self)
    }
    #[doc = "Bit 29 - Disable Timestamp from WKUP14/TMP2 Pin"]
    #[inline(always)]
    #[must_use]
    pub fn diststmp2(&mut self) -> DISTSTMP2_W<29> {
        DISTSTMP2_W::new(self)
    }
    #[doc = "Bit 30 - Disable Timestamp from WKUP15/TMP3 Pin"]
    #[inline(always)]
    #[must_use]
    pub fn diststmp3(&mut self) -> DISTSTMP3_W<30> {
        DISTSTMP3_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Supply Controller Wake-up Mode Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [wumr](index.html) module"]
pub struct WUMR_SPEC;
impl crate::RegisterSpec for WUMR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [wumr::R](R) reader structure"]
impl crate::Readable for WUMR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [wumr::W](W) writer structure"]
impl crate::Writable for WUMR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets WUMR to value 0"]
impl crate::Resettable for WUMR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
