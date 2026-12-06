#[doc = "Register `DR` reader"]
pub struct R(crate::R<DR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<DR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<DR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<DR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `DR` writer"]
pub struct W(crate::W<DR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<DR_SPEC>;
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
impl From<crate::W<DR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<DR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `DISPMODE` reader - Display Mode Register"]
pub type DISPMODE_R = crate::FieldReader<u8, DISPMODE_A>;
#[doc = "Display Mode Register\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DISPMODE_A {
    #[doc = "0: Normal Mode: Latched data are displayed."]
    NORMAL = 0,
    #[doc = "1: Force Off Mode: All pixels are invisible. (The SLCDC memory is unchanged.)"]
    FORCE_OFF = 1,
    #[doc = "2: Force On Mode All pixels are visible. (The SLCDC memory is unchanged.)"]
    FORCE_ON = 2,
    #[doc = "3: Blinking Mode: All pixels are alternately turned off to the predefined state in SLCDC memory at LCDBLKFREQ frequency. (The SLCDC memory is unchanged.)"]
    BLINKING = 3,
    #[doc = "4: Inverted Mode: All pixels are set in the inverted state as defined in SLCDC memory. (The SLCDC memory is unchanged.)"]
    INVERTED = 4,
    #[doc = "5: Inverted Blinking Mode: All pixels are alternately turned off to the predefined opposite state in SLCDC memory at LCDBLKFREQ frequency. (The SLCDC memory is unchanged.)"]
    INVERTED_BLINK = 5,
    #[doc = "6: User Buffer Only Load Mode: Blocks the automatic transfer from User Buffer to Display Buffer."]
    USER_BUFFER_LOAD = 6,
    #[doc = "7: Buffer Swap Mode: All pixels are alternatively assigned to the state defined in the User Buffer, then to the state defined in the Display Buffer at LCDBLKFREQ frequency."]
    BUFFERS_SWAP = 7,
}
impl From<DISPMODE_A> for u8 {
    #[inline(always)]
    fn from(variant: DISPMODE_A) -> Self {
        variant as _
    }
}
impl DISPMODE_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DISPMODE_A {
        match self.bits {
            0 => DISPMODE_A::NORMAL,
            1 => DISPMODE_A::FORCE_OFF,
            2 => DISPMODE_A::FORCE_ON,
            3 => DISPMODE_A::BLINKING,
            4 => DISPMODE_A::INVERTED,
            5 => DISPMODE_A::INVERTED_BLINK,
            6 => DISPMODE_A::USER_BUFFER_LOAD,
            7 => DISPMODE_A::BUFFERS_SWAP,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `NORMAL`"]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == DISPMODE_A::NORMAL
    }
    #[doc = "Checks if the value of the field is `FORCE_OFF`"]
    #[inline(always)]
    pub fn is_force_off(&self) -> bool {
        *self == DISPMODE_A::FORCE_OFF
    }
    #[doc = "Checks if the value of the field is `FORCE_ON`"]
    #[inline(always)]
    pub fn is_force_on(&self) -> bool {
        *self == DISPMODE_A::FORCE_ON
    }
    #[doc = "Checks if the value of the field is `BLINKING`"]
    #[inline(always)]
    pub fn is_blinking(&self) -> bool {
        *self == DISPMODE_A::BLINKING
    }
    #[doc = "Checks if the value of the field is `INVERTED`"]
    #[inline(always)]
    pub fn is_inverted(&self) -> bool {
        *self == DISPMODE_A::INVERTED
    }
    #[doc = "Checks if the value of the field is `INVERTED_BLINK`"]
    #[inline(always)]
    pub fn is_inverted_blink(&self) -> bool {
        *self == DISPMODE_A::INVERTED_BLINK
    }
    #[doc = "Checks if the value of the field is `USER_BUFFER_LOAD`"]
    #[inline(always)]
    pub fn is_user_buffer_load(&self) -> bool {
        *self == DISPMODE_A::USER_BUFFER_LOAD
    }
    #[doc = "Checks if the value of the field is `BUFFERS_SWAP`"]
    #[inline(always)]
    pub fn is_buffers_swap(&self) -> bool {
        *self == DISPMODE_A::BUFFERS_SWAP
    }
}
#[doc = "Field `DISPMODE` writer - Display Mode Register"]
pub type DISPMODE_W<'a, const O: u8> =
    crate::FieldWriterSafe<'a, u32, DR_SPEC, u8, DISPMODE_A, 3, O>;
impl<'a, const O: u8> DISPMODE_W<'a, O> {
    #[doc = "Normal Mode: Latched data are displayed."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut W {
        self.variant(DISPMODE_A::NORMAL)
    }
    #[doc = "Force Off Mode: All pixels are invisible. (The SLCDC memory is unchanged.)"]
    #[inline(always)]
    pub fn force_off(self) -> &'a mut W {
        self.variant(DISPMODE_A::FORCE_OFF)
    }
    #[doc = "Force On Mode All pixels are visible. (The SLCDC memory is unchanged.)"]
    #[inline(always)]
    pub fn force_on(self) -> &'a mut W {
        self.variant(DISPMODE_A::FORCE_ON)
    }
    #[doc = "Blinking Mode: All pixels are alternately turned off to the predefined state in SLCDC memory at LCDBLKFREQ frequency. (The SLCDC memory is unchanged.)"]
    #[inline(always)]
    pub fn blinking(self) -> &'a mut W {
        self.variant(DISPMODE_A::BLINKING)
    }
    #[doc = "Inverted Mode: All pixels are set in the inverted state as defined in SLCDC memory. (The SLCDC memory is unchanged.)"]
    #[inline(always)]
    pub fn inverted(self) -> &'a mut W {
        self.variant(DISPMODE_A::INVERTED)
    }
    #[doc = "Inverted Blinking Mode: All pixels are alternately turned off to the predefined opposite state in SLCDC memory at LCDBLKFREQ frequency. (The SLCDC memory is unchanged.)"]
    #[inline(always)]
    pub fn inverted_blink(self) -> &'a mut W {
        self.variant(DISPMODE_A::INVERTED_BLINK)
    }
    #[doc = "User Buffer Only Load Mode: Blocks the automatic transfer from User Buffer to Display Buffer."]
    #[inline(always)]
    pub fn user_buffer_load(self) -> &'a mut W {
        self.variant(DISPMODE_A::USER_BUFFER_LOAD)
    }
    #[doc = "Buffer Swap Mode: All pixels are alternatively assigned to the state defined in the User Buffer, then to the state defined in the Display Buffer at LCDBLKFREQ frequency."]
    #[inline(always)]
    pub fn buffers_swap(self) -> &'a mut W {
        self.variant(DISPMODE_A::BUFFERS_SWAP)
    }
}
#[doc = "Field `LCDBLKFREQ` reader - LCD Blinking Frequency Selection"]
pub type LCDBLKFREQ_R = crate::FieldReader<u8, u8>;
#[doc = "Field `LCDBLKFREQ` writer - LCD Blinking Frequency Selection"]
pub type LCDBLKFREQ_W<'a, const O: u8> = crate::FieldWriter<'a, u32, DR_SPEC, u8, u8, 8, O>;
impl R {
    #[doc = "Bits 0:2 - Display Mode Register"]
    #[inline(always)]
    pub fn dispmode(&self) -> DISPMODE_R {
        DISPMODE_R::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 8:15 - LCD Blinking Frequency Selection"]
    #[inline(always)]
    pub fn lcdblkfreq(&self) -> LCDBLKFREQ_R {
        LCDBLKFREQ_R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Display Mode Register"]
    #[inline(always)]
    #[must_use]
    pub fn dispmode(&mut self) -> DISPMODE_W<0> {
        DISPMODE_W::new(self)
    }
    #[doc = "Bits 8:15 - LCD Blinking Frequency Selection"]
    #[inline(always)]
    #[must_use]
    pub fn lcdblkfreq(&mut self) -> LCDBLKFREQ_W<8> {
        LCDBLKFREQ_W::new(self)
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SLCDC Display Register\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [dr](index.html) module"]
pub struct DR_SPEC;
impl crate::RegisterSpec for DR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [dr::R](R) reader structure"]
impl crate::Readable for DR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [dr::W](W) writer structure"]
impl crate::Writable for DR_SPEC {
    type Writer = W;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: Self::Ux = 0;
}
#[doc = "`reset()` method sets DR to value 0"]
impl crate::Resettable for DR_SPEC {
    const RESET_VALUE: Self::Ux = 0;
}
