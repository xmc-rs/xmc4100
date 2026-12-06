#[doc = "Register `PPS` reader"]
pub type R = crate::R<PPS_SPEC>;
#[doc = "Register `PPS` writer"]
pub type W = crate::W<PPS_SPEC>;
#[doc = "Power-save enable for this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PPS_A {
    #[doc = "0: Pin Power Save of Pn.x is disabled."]
    VALUE1 = 0,
    #[doc = "1: Pin Power Save of Pn.x is enabled."]
    VALUE2 = 1,
}
impl From<PPS_A> for bool {
    #[inline(always)]
    fn from(variant: PPS_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PPS(0-15)` reader - Power-save enable for this pin"]
pub type PPS_R = crate::BitReader<PPS_A>;
impl PPS_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PPS_A {
        match self.bits {
            false => PPS_A::VALUE1,
            true => PPS_A::VALUE2,
        }
    }
    #[doc = "Pin Power Save of Pn.x is disabled."]
    #[inline(always)]
    pub fn is_value1(&self) -> bool {
        *self == PPS_A::VALUE1
    }
    #[doc = "Pin Power Save of Pn.x is enabled."]
    #[inline(always)]
    pub fn is_value2(&self) -> bool {
        *self == PPS_A::VALUE2
    }
}
#[doc = "Field `PPS(0-15)` writer - Power-save enable for this pin"]
pub type PPS_W<'a, REG> = crate::BitWriter<'a, REG, PPS_A>;
impl<'a, REG> PPS_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Pin Power Save of Pn.x is disabled."]
    #[inline(always)]
    pub fn value1(self) -> &'a mut crate::W<REG> {
        self.variant(PPS_A::VALUE1)
    }
    #[doc = "Pin Power Save of Pn.x is enabled."]
    #[inline(always)]
    pub fn value2(self) -> &'a mut crate::W<REG> {
        self.variant(PPS_A::VALUE2)
    }
}
impl R {
    #[doc = "Power-save enable for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PPS0` field.</div>"]
    #[inline(always)]
    pub fn pps(&self, n: u8) -> PPS_R {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        PPS_R::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps_iter(&self) -> impl Iterator<Item = PPS_R> + '_ {
        (0..16).map(move |n| PPS_R::new(((self.bits >> n) & 1) != 0))
    }
    #[doc = "Bit 0 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps0(&self) -> PPS_R {
        PPS_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps1(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps2(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps3(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps4(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps5(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps6(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps7(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps8(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps9(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps10(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps11(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps12(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps13(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps14(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps15(&self) -> PPS_R {
        PPS_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Power-save enable for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PPS0` field.</div>"]
    #[inline(always)]
    pub fn pps(&mut self, n: u8) -> PPS_W<'_, PPS_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        PPS_W::new(self, n)
    }
    #[doc = "Bit 0 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps0(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 0)
    }
    #[doc = "Bit 1 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps1(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 1)
    }
    #[doc = "Bit 2 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps2(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 2)
    }
    #[doc = "Bit 3 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps3(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 3)
    }
    #[doc = "Bit 4 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps4(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 4)
    }
    #[doc = "Bit 5 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps5(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 5)
    }
    #[doc = "Bit 6 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps6(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 6)
    }
    #[doc = "Bit 7 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps7(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 7)
    }
    #[doc = "Bit 8 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps8(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 8)
    }
    #[doc = "Bit 9 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps9(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 9)
    }
    #[doc = "Bit 10 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps10(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 10)
    }
    #[doc = "Bit 11 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps11(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 11)
    }
    #[doc = "Bit 12 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps12(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 12)
    }
    #[doc = "Bit 13 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps13(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 13)
    }
    #[doc = "Bit 14 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps14(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 14)
    }
    #[doc = "Bit 15 - Power-save enable for this pin"]
    #[inline(always)]
    pub fn pps15(&mut self) -> PPS_W<'_, PPS_SPEC> {
        PPS_W::new(self, 15)
    }
}
#[doc = "Port 14 Pin Power Save Register\n\nYou can [`read`](crate::Reg::read) this register and get [`pps::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pps::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PPS_SPEC;
impl crate::RegisterSpec for PPS_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pps::R`](R) reader structure"]
impl crate::Readable for PPS_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pps::W`](W) writer structure"]
impl crate::Writable for PPS_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PPS to value 0"]
impl crate::Resettable for PPS_SPEC {}
