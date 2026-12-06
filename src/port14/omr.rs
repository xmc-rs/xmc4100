#[doc = "Register `OMR` writer"]
pub type W = crate::W<OMR_SPEC>;
#[doc = "Field `PS(0-15)` writer - Set this pin"]
pub type PS_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PR(0-15)` writer - Reset this pin"]
pub type PR_W<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Set this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PS0` field.</div>"]
    #[inline(always)]
    pub fn ps(&mut self, n: u8) -> PS_W<'_, OMR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        PS_W::new(self, n)
    }
    #[doc = "Bit 0 - Set this pin"]
    #[inline(always)]
    pub fn ps0(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 0)
    }
    #[doc = "Bit 1 - Set this pin"]
    #[inline(always)]
    pub fn ps1(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 1)
    }
    #[doc = "Bit 2 - Set this pin"]
    #[inline(always)]
    pub fn ps2(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 2)
    }
    #[doc = "Bit 3 - Set this pin"]
    #[inline(always)]
    pub fn ps3(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 3)
    }
    #[doc = "Bit 4 - Set this pin"]
    #[inline(always)]
    pub fn ps4(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 4)
    }
    #[doc = "Bit 5 - Set this pin"]
    #[inline(always)]
    pub fn ps5(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 5)
    }
    #[doc = "Bit 6 - Set this pin"]
    #[inline(always)]
    pub fn ps6(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 6)
    }
    #[doc = "Bit 7 - Set this pin"]
    #[inline(always)]
    pub fn ps7(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 7)
    }
    #[doc = "Bit 8 - Set this pin"]
    #[inline(always)]
    pub fn ps8(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 8)
    }
    #[doc = "Bit 9 - Set this pin"]
    #[inline(always)]
    pub fn ps9(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 9)
    }
    #[doc = "Bit 10 - Set this pin"]
    #[inline(always)]
    pub fn ps10(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 10)
    }
    #[doc = "Bit 11 - Set this pin"]
    #[inline(always)]
    pub fn ps11(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 11)
    }
    #[doc = "Bit 12 - Set this pin"]
    #[inline(always)]
    pub fn ps12(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 12)
    }
    #[doc = "Bit 13 - Set this pin"]
    #[inline(always)]
    pub fn ps13(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 13)
    }
    #[doc = "Bit 14 - Set this pin"]
    #[inline(always)]
    pub fn ps14(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 14)
    }
    #[doc = "Bit 15 - Set this pin"]
    #[inline(always)]
    pub fn ps15(&mut self) -> PS_W<'_, OMR_SPEC> {
        PS_W::new(self, 15)
    }
    #[doc = "Reset this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PR0` field.</div>"]
    #[inline(always)]
    pub fn pr(&mut self, n: u8) -> PR_W<'_, OMR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        PR_W::new(self, n + 16)
    }
    #[doc = "Bit 16 - Reset this pin"]
    #[inline(always)]
    pub fn pr0(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 16)
    }
    #[doc = "Bit 17 - Reset this pin"]
    #[inline(always)]
    pub fn pr1(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 17)
    }
    #[doc = "Bit 18 - Reset this pin"]
    #[inline(always)]
    pub fn pr2(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 18)
    }
    #[doc = "Bit 19 - Reset this pin"]
    #[inline(always)]
    pub fn pr3(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 19)
    }
    #[doc = "Bit 20 - Reset this pin"]
    #[inline(always)]
    pub fn pr4(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 20)
    }
    #[doc = "Bit 21 - Reset this pin"]
    #[inline(always)]
    pub fn pr5(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 21)
    }
    #[doc = "Bit 22 - Reset this pin"]
    #[inline(always)]
    pub fn pr6(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 22)
    }
    #[doc = "Bit 23 - Reset this pin"]
    #[inline(always)]
    pub fn pr7(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 23)
    }
    #[doc = "Bit 24 - Reset this pin"]
    #[inline(always)]
    pub fn pr8(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 24)
    }
    #[doc = "Bit 25 - Reset this pin"]
    #[inline(always)]
    pub fn pr9(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 25)
    }
    #[doc = "Bit 26 - Reset this pin"]
    #[inline(always)]
    pub fn pr10(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 26)
    }
    #[doc = "Bit 27 - Reset this pin"]
    #[inline(always)]
    pub fn pr11(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 27)
    }
    #[doc = "Bit 28 - Reset this pin"]
    #[inline(always)]
    pub fn pr12(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 28)
    }
    #[doc = "Bit 29 - Reset this pin"]
    #[inline(always)]
    pub fn pr13(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 29)
    }
    #[doc = "Bit 30 - Reset this pin"]
    #[inline(always)]
    pub fn pr14(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 30)
    }
    #[doc = "Bit 31 - Reset this pin"]
    #[inline(always)]
    pub fn pr15(&mut self) -> PR_W<'_, OMR_SPEC> {
        PR_W::new(self, 31)
    }
}
#[doc = "Port 14 Output Modification Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`omr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OMR_SPEC;
impl crate::RegisterSpec for OMR_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`omr::W`](W) writer structure"]
impl crate::Writable for OMR_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OMR to value 0"]
impl crate::Resettable for OMR_SPEC {}
