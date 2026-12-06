#[doc = "Register `PDISC` reader"]
pub type R = crate::R<PDISC_SPEC>;
#[doc = "Disable the digital pad on this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PDIS_A {
    #[doc = "0: Pad Pn.x is enabled."]
    VALUE1 = 0,
    #[doc = "1: Pad Pn.x is disabled."]
    VALUE2 = 1,
}
impl From<PDIS_A> for bool {
    #[inline(always)]
    fn from(variant: PDIS_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDIS(0-15)` reader - Disable the digital pad on this pin"]
pub type PDIS_R = crate::BitReader<PDIS_A>;
impl PDIS_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PDIS_A {
        match self.bits {
            false => PDIS_A::VALUE1,
            true => PDIS_A::VALUE2,
        }
    }
    #[doc = "Pad Pn.x is enabled."]
    #[inline(always)]
    pub fn is_value1(&self) -> bool {
        *self == PDIS_A::VALUE1
    }
    #[doc = "Pad Pn.x is disabled."]
    #[inline(always)]
    pub fn is_value2(&self) -> bool {
        *self == PDIS_A::VALUE2
    }
}
impl R {
    #[doc = "Disable the digital pad on this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PDIS0` field.</div>"]
    #[inline(always)]
    pub fn pdis(&self, n: u8) -> PDIS_R {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        PDIS_R::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis_iter(&self) -> impl Iterator<Item = PDIS_R> + '_ {
        (0..16).map(move |n| PDIS_R::new(((self.bits >> n) & 1) != 0))
    }
    #[doc = "Bit 0 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis0(&self) -> PDIS_R {
        PDIS_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis1(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis2(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis3(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis4(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis5(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis6(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis7(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis8(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis9(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis10(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis11(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis12(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis13(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis14(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis15(&self) -> PDIS_R {
        PDIS_R::new(((self.bits >> 15) & 1) != 0)
    }
}
#[doc = "Port 0 Pin Function Decision Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`pdisc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PDISC_SPEC;
impl crate::RegisterSpec for PDISC_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdisc::R`](R) reader structure"]
impl crate::Readable for PDISC_SPEC {}
#[doc = "`reset()` method sets PDISC to value 0"]
impl crate::Resettable for PDISC_SPEC {}
