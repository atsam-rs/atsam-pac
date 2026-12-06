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
#[doc = "Field `OPT_EN` reader - UART Optical Interface Enable"]
pub type OPT_EN_R = crate::BitReader<OPT_EN_A>;
#[doc = "UART Optical Interface Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OPT_EN_A {
    #[doc = "0: The UART transmitter data is not inverted before modulation."]
    DISABLED = 0,
    #[doc = "1: The UART transmitter data is inverted before modulation."]
    ENABLED = 1,
}
impl From<OPT_EN_A> for bool {
    #[inline(always)]
    fn from(variant: OPT_EN_A) -> Self {
        variant as u8 != 0
    }
}
impl OPT_EN_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> OPT_EN_A {
        match self.bits {
            false => OPT_EN_A::DISABLED,
            true => OPT_EN_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == OPT_EN_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == OPT_EN_A::ENABLED
    }
}
#[doc = "Field `OPT_EN` writer - UART Optical Interface Enable"]
pub type OPT_EN_W<'a, const O: u8> = crate::BitWriter<'a, u32, MR_SPEC, OPT_EN_A, O>;
impl<'a, const O: u8> OPT_EN_W<'a, O> {
    #[doc = "The UART transmitter data is not inverted before modulation."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(OPT_EN_A::DISABLED)
    }
    #[doc = "The UART transmitter data is inverted before modulation."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(OPT_EN_A::ENABLED)
    }
}
#[doc = "Field `OPT_RXINV` reader - UART Receive Data Inverted"]
pub type OPT_RXINV_R = crate::BitReader<OPT_RXINV_A>;
#[doc = "UART Receive Data Inverted\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OPT_RXINV_A {
    #[doc = "0: The comparator data output is not inverted before entering UART."]
    DISABLED = 0,
    #[doc = "1: The comparator data output is inverted before entering UART."]
    ENABLED = 1,
}
impl From<OPT_RXINV_A> for bool {
    #[inline(always)]
    fn from(variant: OPT_RXINV_A) -> Self {
        variant as u8 != 0
    }
}
impl OPT_RXINV_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> OPT_RXINV_A {
        match self.bits {
            false => OPT_RXINV_A::DISABLED,
            true => OPT_RXINV_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == OPT_RXINV_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == OPT_RXINV_A::ENABLED
    }
}
#[doc = "Field `OPT_RXINV` writer - UART Receive Data Inverted"]
pub type OPT_RXINV_W<'a, const O: u8> = crate::BitWriter<'a, u32, MR_SPEC, OPT_RXINV_A, O>;
impl<'a, const O: u8> OPT_RXINV_W<'a, O> {
    #[doc = "The comparator data output is not inverted before entering UART."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(OPT_RXINV_A::DISABLED)
    }
    #[doc = "The comparator data output is inverted before entering UART."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(OPT_RXINV_A::ENABLED)
    }
}
#[doc = "Field `OPT_MDINV` reader - UART Modulated Data Inverted"]
pub type OPT_MDINV_R = crate::BitReader<OPT_MDINV_A>;
#[doc = "UART Modulated Data Inverted\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OPT_MDINV_A {
    #[doc = "0: The output of the modulator is not inverted."]
    DISABLED = 0,
    #[doc = "1: The output of the modulator is inverted."]
    ENABLED = 1,
}
impl From<OPT_MDINV_A> for bool {
    #[inline(always)]
    fn from(variant: OPT_MDINV_A) -> Self {
        variant as u8 != 0
    }
}
impl OPT_MDINV_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> OPT_MDINV_A {
        match self.bits {
            false => OPT_MDINV_A::DISABLED,
            true => OPT_MDINV_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == OPT_MDINV_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == OPT_MDINV_A::ENABLED
    }
}
#[doc = "Field `OPT_MDINV` writer - UART Modulated Data Inverted"]
pub type OPT_MDINV_W<'a, const O: u8> = crate::BitWriter<'a, u32, MR_SPEC, OPT_MDINV_A, O>;
impl<'a, const O: u8> OPT_MDINV_W<'a, O> {
    #[doc = "The output of the modulator is not inverted."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(OPT_MDINV_A::DISABLED)
    }
    #[doc = "The output of the modulator is inverted."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(OPT_MDINV_A::ENABLED)
    }
}
#[doc = "Field `FILTER` reader - Receiver Digital Filter"]
pub type FILTER_R = crate::BitReader<FILTER_A>;
#[doc = "Receiver Digital Filter\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FILTER_A {
    #[doc = "0: UART does not filter the receive line."]
    DISABLED = 0,
    #[doc = "1: UART filters the receive line using a three-sample filter (16x-bit clock) (2 over 3 majority)."]
    ENABLED = 1,
}
impl From<FILTER_A> for bool {
    #[inline(always)]
    fn from(variant: FILTER_A) -> Self {
        variant as u8 != 0
    }
}
impl FILTER_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> FILTER_A {
        match self.bits {
            false => FILTER_A::DISABLED,
            true => FILTER_A::ENABLED,
        }
    }
    #[doc = "Checks if the value of the field is `DISABLED`"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == FILTER_A::DISABLED
    }
    #[doc = "Checks if the value of the field is `ENABLED`"]
    #[inline(always)]
    pub fn is_enabled(&self) -> bool {
        *self == FILTER_A::ENABLED
    }
}
#[doc = "Field `FILTER` writer - Receiver Digital Filter"]
pub type FILTER_W<'a, const O: u8> = crate::BitWriter<'a, u32, MR_SPEC, FILTER_A, O>;
impl<'a, const O: u8> FILTER_W<'a, O> {
    #[doc = "UART does not filter the receive line."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut W {
        self.variant(FILTER_A::DISABLED)
    }
    #[doc = "UART filters the receive line using a three-sample filter (16x-bit clock) (2 over 3 majority)."]
    #[inline(always)]
    pub fn enabled(self) -> &'a mut W {
        self.variant(FILTER_A::ENABLED)
    }
}
#[doc = "Field `PAR` reader - Parity Type"]
pub type PAR_R = crate::FieldReader<u8, PAR_A>;
#[doc = "Parity Type\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PAR_A {
    #[doc = "0: Even Parity"]
    EVEN = 0,
    #[doc = "1: Odd Parity"]
    ODD = 1,
    #[doc = "2: Space: parity forced to 0"]
    SPACE = 2,
    #[doc = "3: Mark: parity forced to 1"]
    MARK = 3,
    #[doc = "4: No parity"]
    NO = 4,
}
impl From<PAR_A> for u8 {
    #[inline(always)]
    fn from(variant: PAR_A) -> Self {
        variant as _
    }
}
impl PAR_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<PAR_A> {
        match self.bits {
            0 => Some(PAR_A::EVEN),
            1 => Some(PAR_A::ODD),
            2 => Some(PAR_A::SPACE),
            3 => Some(PAR_A::MARK),
            4 => Some(PAR_A::NO),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `EVEN`"]
    #[inline(always)]
    pub fn is_even(&self) -> bool {
        *self == PAR_A::EVEN
    }
    #[doc = "Checks if the value of the field is `ODD`"]
    #[inline(always)]
    pub fn is_odd(&self) -> bool {
        *self == PAR_A::ODD
    }
    #[doc = "Checks if the value of the field is `SPACE`"]
    #[inline(always)]
    pub fn is_space(&self) -> bool {
        *self == PAR_A::SPACE
    }
    #[doc = "Checks if the value of the field is `MARK`"]
    #[inline(always)]
    pub fn is_mark(&self) -> bool {
        *self == PAR_A::MARK
    }
    #[doc = "Checks if the value of the field is `NO`"]
    #[inline(always)]
    pub fn is_no(&self) -> bool {
        *self == PAR_A::NO
    }
}
#[doc = "Field `PAR` writer - Parity Type"]
pub type PAR_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, PAR_A, 3, O>;
impl<'a, const O: u8> PAR_W<'a, O> {
    #[doc = "Even Parity"]
    #[inline(always)]
    pub fn even(self) -> &'a mut W {
        self.variant(PAR_A::EVEN)
    }
    #[doc = "Odd Parity"]
    #[inline(always)]
    pub fn odd(self) -> &'a mut W {
        self.variant(PAR_A::ODD)
    }
    #[doc = "Space: parity forced to 0"]
    #[inline(always)]
    pub fn space(self) -> &'a mut W {
        self.variant(PAR_A::SPACE)
    }
    #[doc = "Mark: parity forced to 1"]
    #[inline(always)]
    pub fn mark(self) -> &'a mut W {
        self.variant(PAR_A::MARK)
    }
    #[doc = "No parity"]
    #[inline(always)]
    pub fn no(self) -> &'a mut W {
        self.variant(PAR_A::NO)
    }
}
#[doc = "Field `CHMODE` reader - Channel Mode"]
pub type CHMODE_R = crate::FieldReader<u8, CHMODE_A>;
#[doc = "Channel Mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CHMODE_A {
    #[doc = "0: Normal mode"]
    NORMAL = 0,
    #[doc = "1: Automatic echo"]
    AUTOMATIC = 1,
    #[doc = "2: Local loopback"]
    LOCAL_LOOPBACK = 2,
    #[doc = "3: Remote loopback"]
    REMOTE_LOOPBACK = 3,
}
impl From<CHMODE_A> for u8 {
    #[inline(always)]
    fn from(variant: CHMODE_A) -> Self {
        variant as _
    }
}
impl CHMODE_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> CHMODE_A {
        match self.bits {
            0 => CHMODE_A::NORMAL,
            1 => CHMODE_A::AUTOMATIC,
            2 => CHMODE_A::LOCAL_LOOPBACK,
            3 => CHMODE_A::REMOTE_LOOPBACK,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `NORMAL`"]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == CHMODE_A::NORMAL
    }
    #[doc = "Checks if the value of the field is `AUTOMATIC`"]
    #[inline(always)]
    pub fn is_automatic(&self) -> bool {
        *self == CHMODE_A::AUTOMATIC
    }
    #[doc = "Checks if the value of the field is `LOCAL_LOOPBACK`"]
    #[inline(always)]
    pub fn is_local_loopback(&self) -> bool {
        *self == CHMODE_A::LOCAL_LOOPBACK
    }
    #[doc = "Checks if the value of the field is `REMOTE_LOOPBACK`"]
    #[inline(always)]
    pub fn is_remote_loopback(&self) -> bool {
        *self == CHMODE_A::REMOTE_LOOPBACK
    }
}
#[doc = "Field `CHMODE` writer - Channel Mode"]
pub type CHMODE_W<'a, const O: u8> = crate::FieldWriterSafe<'a, u32, MR_SPEC, u8, CHMODE_A, 2, O>;
impl<'a, const O: u8> CHMODE_W<'a, O> {
    #[doc = "Normal mode"]
    #[inline(always)]
    pub fn normal(self) -> &'a mut W {
        self.variant(CHMODE_A::NORMAL)
    }
    #[doc = "Automatic echo"]
    #[inline(always)]
    pub fn automatic(self) -> &'a mut W {
        self.variant(CHMODE_A::AUTOMATIC)
    }
    #[doc = "Local loopback"]
    #[inline(always)]
    pub fn local_loopback(self) -> &'a mut W {
        self.variant(CHMODE_A::LOCAL_LOOPBACK)
    }
    #[doc = "Remote loopback"]
    #[inline(always)]
    pub fn remote_loopback(self) -> &'a mut W {
        self.variant(CHMODE_A::REMOTE_LOOPBACK)
    }
}
#[doc = "Field `OPT_CLKDIV` reader - Optical Link Clock Divider"]
pub type OPT_CLKDIV_R = crate::FieldReader<u8, u8>;
#[doc = "Field `OPT_CLKDIV` writer - Optical Link Clock Divider"]
pub type OPT_CLKDIV_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, u8, 5, O>;
#[doc = "Field `OPT_DUTY` reader - Optical Link Modulation Clock Duty Cycle"]
pub type OPT_DUTY_R = crate::FieldReader<u8, OPT_DUTY_A>;
#[doc = "Optical Link Modulation Clock Duty Cycle\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OPT_DUTY_A {
    #[doc = "0: Modulation clock duty cycle Is 50%."]
    DUTY_50 = 0,
    #[doc = "1: Modulation clock duty cycle Is 43.75%."]
    DUTY_43P75 = 1,
    #[doc = "2: Modulation clock duty cycle Is 37.5%."]
    DUTY_37P5 = 2,
    #[doc = "3: Modulation clock duty cycle Is 31.75%."]
    DUTY_31P25 = 3,
    #[doc = "4: Modulation clock duty cycle Is 25%."]
    DUTY_25 = 4,
    #[doc = "5: Modulation clock duty cycle Is 18.75%."]
    DUTY_18P75 = 5,
    #[doc = "6: Modulation clock duty cycle Is 12.5%."]
    DUTY_12P5 = 6,
    #[doc = "7: Modulation clock duty cycle Is 6.25%."]
    DUTY_6P25 = 7,
}
impl From<OPT_DUTY_A> for u8 {
    #[inline(always)]
    fn from(variant: OPT_DUTY_A) -> Self {
        variant as _
    }
}
impl OPT_DUTY_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> OPT_DUTY_A {
        match self.bits {
            0 => OPT_DUTY_A::DUTY_50,
            1 => OPT_DUTY_A::DUTY_43P75,
            2 => OPT_DUTY_A::DUTY_37P5,
            3 => OPT_DUTY_A::DUTY_31P25,
            4 => OPT_DUTY_A::DUTY_25,
            5 => OPT_DUTY_A::DUTY_18P75,
            6 => OPT_DUTY_A::DUTY_12P5,
            7 => OPT_DUTY_A::DUTY_6P25,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `DUTY_50`"]
    #[inline(always)]
    pub fn is_duty_50(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_50
    }
    #[doc = "Checks if the value of the field is `DUTY_43P75`"]
    #[inline(always)]
    pub fn is_duty_43p75(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_43P75
    }
    #[doc = "Checks if the value of the field is `DUTY_37P5`"]
    #[inline(always)]
    pub fn is_duty_37p5(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_37P5
    }
    #[doc = "Checks if the value of the field is `DUTY_31P25`"]
    #[inline(always)]
    pub fn is_duty_31p25(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_31P25
    }
    #[doc = "Checks if the value of the field is `DUTY_25`"]
    #[inline(always)]
    pub fn is_duty_25(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_25
    }
    #[doc = "Checks if the value of the field is `DUTY_18P75`"]
    #[inline(always)]
    pub fn is_duty_18p75(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_18P75
    }
    #[doc = "Checks if the value of the field is `DUTY_12P5`"]
    #[inline(always)]
    pub fn is_duty_12p5(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_12P5
    }
    #[doc = "Checks if the value of the field is `DUTY_6P25`"]
    #[inline(always)]
    pub fn is_duty_6p25(&self) -> bool {
        *self == OPT_DUTY_A::DUTY_6P25
    }
}
#[doc = "Field `OPT_DUTY` writer - Optical Link Modulation Clock Duty Cycle"]
pub type OPT_DUTY_W<'a, const O: u8> =
    crate::FieldWriterSafe<'a, u32, MR_SPEC, u8, OPT_DUTY_A, 3, O>;
impl<'a, const O: u8> OPT_DUTY_W<'a, O> {
    #[doc = "Modulation clock duty cycle Is 50%."]
    #[inline(always)]
    pub fn duty_50(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_50)
    }
    #[doc = "Modulation clock duty cycle Is 43.75%."]
    #[inline(always)]
    pub fn duty_43p75(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_43P75)
    }
    #[doc = "Modulation clock duty cycle Is 37.5%."]
    #[inline(always)]
    pub fn duty_37p5(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_37P5)
    }
    #[doc = "Modulation clock duty cycle Is 31.75%."]
    #[inline(always)]
    pub fn duty_31p25(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_31P25)
    }
    #[doc = "Modulation clock duty cycle Is 25%."]
    #[inline(always)]
    pub fn duty_25(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_25)
    }
    #[doc = "Modulation clock duty cycle Is 18.75%."]
    #[inline(always)]
    pub fn duty_18p75(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_18P75)
    }
    #[doc = "Modulation clock duty cycle Is 12.5%."]
    #[inline(always)]
    pub fn duty_12p5(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_12P5)
    }
    #[doc = "Modulation clock duty cycle Is 6.25%."]
    #[inline(always)]
    pub fn duty_6p25(self) -> &'a mut W {
        self.variant(OPT_DUTY_A::DUTY_6P25)
    }
}
#[doc = "Field `OPT_CMPTH` reader - Receive Path Comparator Threshold"]
pub type OPT_CMPTH_R = crate::FieldReader<u8, OPT_CMPTH_A>;
#[doc = "Receive Path Comparator Threshold\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OPT_CMPTH_A {
    #[doc = "0: Comparator threshold is VDDIO/2 volts."]
    VDDIO_DIV2 = 0,
    #[doc = "1: Comparator threshold is VDDIO/2.5 volts."]
    VDDIO_DIV2P5 = 1,
    #[doc = "2: Comparator threshold is VDDIO/3.3 volts."]
    VDDIO_DIV3P3 = 2,
    #[doc = "3: Comparator threshold is VDDIO/5 volts."]
    VDDIO_DIV5 = 3,
    #[doc = "4: Comparator threshold is VDDIO/10 volts."]
    VDDIO_DIV10 = 4,
}
impl From<OPT_CMPTH_A> for u8 {
    #[inline(always)]
    fn from(variant: OPT_CMPTH_A) -> Self {
        variant as _
    }
}
impl OPT_CMPTH_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> Option<OPT_CMPTH_A> {
        match self.bits {
            0 => Some(OPT_CMPTH_A::VDDIO_DIV2),
            1 => Some(OPT_CMPTH_A::VDDIO_DIV2P5),
            2 => Some(OPT_CMPTH_A::VDDIO_DIV3P3),
            3 => Some(OPT_CMPTH_A::VDDIO_DIV5),
            4 => Some(OPT_CMPTH_A::VDDIO_DIV10),
            _ => None,
        }
    }
    #[doc = "Checks if the value of the field is `VDDIO_DIV2`"]
    #[inline(always)]
    pub fn is_vddio_div2(&self) -> bool {
        *self == OPT_CMPTH_A::VDDIO_DIV2
    }
    #[doc = "Checks if the value of the field is `VDDIO_DIV2P5`"]
    #[inline(always)]
    pub fn is_vddio_div2p5(&self) -> bool {
        *self == OPT_CMPTH_A::VDDIO_DIV2P5
    }
    #[doc = "Checks if the value of the field is `VDDIO_DIV3P3`"]
    #[inline(always)]
    pub fn is_vddio_div3p3(&self) -> bool {
        *self == OPT_CMPTH_A::VDDIO_DIV3P3
    }
    #[doc = "Checks if the value of the field is `VDDIO_DIV5`"]
    #[inline(always)]
    pub fn is_vddio_div5(&self) -> bool {
        *self == OPT_CMPTH_A::VDDIO_DIV5
    }
    #[doc = "Checks if the value of the field is `VDDIO_DIV10`"]
    #[inline(always)]
    pub fn is_vddio_div10(&self) -> bool {
        *self == OPT_CMPTH_A::VDDIO_DIV10
    }
}
#[doc = "Field `OPT_CMPTH` writer - Receive Path Comparator Threshold"]
pub type OPT_CMPTH_W<'a, const O: u8> = crate::FieldWriter<'a, u32, MR_SPEC, u8, OPT_CMPTH_A, 3, O>;
impl<'a, const O: u8> OPT_CMPTH_W<'a, O> {
    #[doc = "Comparator threshold is VDDIO/2 volts."]
    #[inline(always)]
    pub fn vddio_div2(self) -> &'a mut W {
        self.variant(OPT_CMPTH_A::VDDIO_DIV2)
    }
    #[doc = "Comparator threshold is VDDIO/2.5 volts."]
    #[inline(always)]
    pub fn vddio_div2p5(self) -> &'a mut W {
        self.variant(OPT_CMPTH_A::VDDIO_DIV2P5)
    }
    #[doc = "Comparator threshold is VDDIO/3.3 volts."]
    #[inline(always)]
    pub fn vddio_div3p3(self) -> &'a mut W {
        self.variant(OPT_CMPTH_A::VDDIO_DIV3P3)
    }
    #[doc = "Comparator threshold is VDDIO/5 volts."]
    #[inline(always)]
    pub fn vddio_div5(self) -> &'a mut W {
        self.variant(OPT_CMPTH_A::VDDIO_DIV5)
    }
    #[doc = "Comparator threshold is VDDIO/10 volts."]
    #[inline(always)]
    pub fn vddio_div10(self) -> &'a mut W {
        self.variant(OPT_CMPTH_A::VDDIO_DIV10)
    }
}
impl R {
    #[doc = "Bit 0 - UART Optical Interface Enable"]
    #[inline(always)]
    pub fn opt_en(&self) -> OPT_EN_R {
        OPT_EN_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - UART Receive Data Inverted"]
    #[inline(always)]
    pub fn opt_rxinv(&self) -> OPT_RXINV_R {
        OPT_RXINV_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - UART Modulated Data Inverted"]
    #[inline(always)]
    pub fn opt_mdinv(&self) -> OPT_MDINV_R {
        OPT_MDINV_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Receiver Digital Filter"]
    #[inline(always)]
    pub fn filter(&self) -> FILTER_R {
        FILTER_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 9:11 - Parity Type"]
    #[inline(always)]
    pub fn par(&self) -> PAR_R {
        PAR_R::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 14:15 - Channel Mode"]
    #[inline(always)]
    pub fn chmode(&self) -> CHMODE_R {
        CHMODE_R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:20 - Optical Link Clock Divider"]
    #[inline(always)]
    pub fn opt_clkdiv(&self) -> OPT_CLKDIV_R {
        OPT_CLKDIV_R::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:26 - Optical Link Modulation Clock Duty Cycle"]
    #[inline(always)]
    pub fn opt_duty(&self) -> OPT_DUTY_R {
        OPT_DUTY_R::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Receive Path Comparator Threshold"]
    #[inline(always)]
    pub fn opt_cmpth(&self) -> OPT_CMPTH_R {
        OPT_CMPTH_R::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - UART Optical Interface Enable"]
    #[inline(always)]
    #[must_use]
    pub fn opt_en(&mut self) -> OPT_EN_W<0> {
        OPT_EN_W::new(self)
    }
    #[doc = "Bit 1 - UART Receive Data Inverted"]
    #[inline(always)]
    #[must_use]
    pub fn opt_rxinv(&mut self) -> OPT_RXINV_W<1> {
        OPT_RXINV_W::new(self)
    }
    #[doc = "Bit 2 - UART Modulated Data Inverted"]
    #[inline(always)]
    #[must_use]
    pub fn opt_mdinv(&mut self) -> OPT_MDINV_W<2> {
        OPT_MDINV_W::new(self)
    }
    #[doc = "Bit 4 - Receiver Digital Filter"]
    #[inline(always)]
    #[must_use]
    pub fn filter(&mut self) -> FILTER_W<4> {
        FILTER_W::new(self)
    }
    #[doc = "Bits 9:11 - Parity Type"]
    #[inline(always)]
    #[must_use]
    pub fn par(&mut self) -> PAR_W<9> {
        PAR_W::new(self)
    }
    #[doc = "Bits 14:15 - Channel Mode"]
    #[inline(always)]
    #[must_use]
    pub fn chmode(&mut self) -> CHMODE_W<14> {
        CHMODE_W::new(self)
    }
    #[doc = "Bits 16:20 - Optical Link Clock Divider"]
    #[inline(always)]
    #[must_use]
    pub fn opt_clkdiv(&mut self) -> OPT_CLKDIV_W<16> {
        OPT_CLKDIV_W::new(self)
    }
    #[doc = "Bits 24:26 - Optical Link Modulation Clock Duty Cycle"]
    #[inline(always)]
    #[must_use]
    pub fn opt_duty(&mut self) -> OPT_DUTY_W<24> {
        OPT_DUTY_W::new(self)
    }
    #[doc = "Bits 28:30 - Receive Path Comparator Threshold"]
    #[inline(always)]
    #[must_use]
    pub fn opt_cmpth(&mut self) -> OPT_CMPTH_W<28> {
        OPT_CMPTH_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "Mode Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [mr](index.html) module"]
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
#[doc = "`reset()` method sets MR to value 0x0013_0000"]
impl crate::Resettable for MR_SPEC {
    const RESET_VALUE: Self::Ux = 0x0013_0000;
}
