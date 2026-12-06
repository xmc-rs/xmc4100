#[doc = "Register `PDISC` reader"]
pub type R = crate::R<PDISC_SPEC>;
#[doc = "Register `PDISC` writer"]
pub type W = crate::W<PDISC_SPEC>;
#[doc = "Disable the digital pad on this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PDIS_A {
    #[doc = "0: Digital Pad input is enabled. Analog and digital input path active."]
    VALUE1 = 0,
    #[doc = "1: Digital Pad input is disabled. Analog input path active. (default)"]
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
    #[doc = "Digital Pad input is enabled. Analog and digital input path active."]
    #[inline(always)]
    pub fn is_value1(&self) -> bool {
        *self == PDIS_A::VALUE1
    }
    #[doc = "Digital Pad input is disabled. Analog input path active. (default)"]
    #[inline(always)]
    pub fn is_value2(&self) -> bool {
        *self == PDIS_A::VALUE2
    }
}
#[doc = "Field `PDIS(0-15)` writer - Disable the digital pad on this pin"]
pub type PDIS_W<'a, REG> = crate::BitWriter<'a, REG, PDIS_A>;
impl<'a, REG> PDIS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Digital Pad input is enabled. Analog and digital input path active."]
    #[inline(always)]
    pub fn value1(self) -> &'a mut crate::W<REG> {
        self.variant(PDIS_A::VALUE1)
    }
    #[doc = "Digital Pad input is disabled. Analog input path active. (default)"]
    #[inline(always)]
    pub fn value2(self) -> &'a mut crate::W<REG> {
        self.variant(PDIS_A::VALUE2)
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
impl W {
    #[doc = "Disable the digital pad on this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PDIS0` field.</div>"]
    #[inline(always)]
    pub fn pdis(&mut self, n: u8) -> PDIS_W<'_, PDISC_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        PDIS_W::new(self, n)
    }
    #[doc = "Bit 0 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis0(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 0)
    }
    #[doc = "Bit 1 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis1(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 1)
    }
    #[doc = "Bit 2 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis2(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 2)
    }
    #[doc = "Bit 3 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis3(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 3)
    }
    #[doc = "Bit 4 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis4(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 4)
    }
    #[doc = "Bit 5 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis5(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 5)
    }
    #[doc = "Bit 6 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis6(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 6)
    }
    #[doc = "Bit 7 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis7(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 7)
    }
    #[doc = "Bit 8 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis8(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 8)
    }
    #[doc = "Bit 9 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis9(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 9)
    }
    #[doc = "Bit 10 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis10(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 10)
    }
    #[doc = "Bit 11 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis11(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 11)
    }
    #[doc = "Bit 12 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis12(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 12)
    }
    #[doc = "Bit 13 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis13(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 13)
    }
    #[doc = "Bit 14 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis14(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 14)
    }
    #[doc = "Bit 15 - Disable the digital pad on this pin"]
    #[inline(always)]
    pub fn pdis15(&mut self) -> PDIS_W<'_, PDISC_SPEC> {
        PDIS_W::new(self, 15)
    }
}
#[doc = "Port 14 Pin Function Decision Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`pdisc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdisc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PDISC_SPEC;
impl crate::RegisterSpec for PDISC_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdisc::R`](R) reader structure"]
impl crate::Readable for PDISC_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pdisc::W`](W) writer structure"]
impl crate::Writable for PDISC_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PDISC to value 0"]
impl crate::Resettable for PDISC_SPEC {}
