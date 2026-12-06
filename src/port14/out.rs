#[doc = "Register `OUT` reader"]
pub type R = crate::R<OUT_SPEC>;
#[doc = "Register `OUT` writer"]
pub type W = crate::W<OUT_SPEC>;
#[doc = "Output level of this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum P_A {
    #[doc = "0: The output level of Pn.x is 0."]
    VALUE1 = 0,
    #[doc = "1: The output level of Pn.x is 1."]
    VALUE2 = 1,
}
impl From<P_A> for bool {
    #[inline(always)]
    fn from(variant: P_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `P(0-15)` reader - Output level of this pin"]
pub type P_R = crate::BitReader<P_A>;
impl P_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> P_A {
        match self.bits {
            false => P_A::VALUE1,
            true => P_A::VALUE2,
        }
    }
    #[doc = "The output level of Pn.x is 0."]
    #[inline(always)]
    pub fn is_value1(&self) -> bool {
        *self == P_A::VALUE1
    }
    #[doc = "The output level of Pn.x is 1."]
    #[inline(always)]
    pub fn is_value2(&self) -> bool {
        *self == P_A::VALUE2
    }
}
#[doc = "Field `P(0-15)` writer - Output level of this pin"]
pub type P_W<'a, REG> = crate::BitWriter<'a, REG, P_A>;
impl<'a, REG> P_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "The output level of Pn.x is 0."]
    #[inline(always)]
    pub fn value1(self) -> &'a mut crate::W<REG> {
        self.variant(P_A::VALUE1)
    }
    #[doc = "The output level of Pn.x is 1."]
    #[inline(always)]
    pub fn value2(self) -> &'a mut crate::W<REG> {
        self.variant(P_A::VALUE2)
    }
}
impl R {
    #[doc = "Output level of this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `P0` field.</div>"]
    #[inline(always)]
    pub fn p(&self, n: u8) -> P_R {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        P_R::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Output level of this pin"]
    #[inline(always)]
    pub fn p_iter(&self) -> impl Iterator<Item = P_R> + '_ {
        (0..16).map(move |n| P_R::new(((self.bits >> n) & 1) != 0))
    }
    #[doc = "Bit 0 - Output level of this pin"]
    #[inline(always)]
    pub fn p0(&self) -> P_R {
        P_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Output level of this pin"]
    #[inline(always)]
    pub fn p1(&self) -> P_R {
        P_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Output level of this pin"]
    #[inline(always)]
    pub fn p2(&self) -> P_R {
        P_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Output level of this pin"]
    #[inline(always)]
    pub fn p3(&self) -> P_R {
        P_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Output level of this pin"]
    #[inline(always)]
    pub fn p4(&self) -> P_R {
        P_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Output level of this pin"]
    #[inline(always)]
    pub fn p5(&self) -> P_R {
        P_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Output level of this pin"]
    #[inline(always)]
    pub fn p6(&self) -> P_R {
        P_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Output level of this pin"]
    #[inline(always)]
    pub fn p7(&self) -> P_R {
        P_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Output level of this pin"]
    #[inline(always)]
    pub fn p8(&self) -> P_R {
        P_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Output level of this pin"]
    #[inline(always)]
    pub fn p9(&self) -> P_R {
        P_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Output level of this pin"]
    #[inline(always)]
    pub fn p10(&self) -> P_R {
        P_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Output level of this pin"]
    #[inline(always)]
    pub fn p11(&self) -> P_R {
        P_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Output level of this pin"]
    #[inline(always)]
    pub fn p12(&self) -> P_R {
        P_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Output level of this pin"]
    #[inline(always)]
    pub fn p13(&self) -> P_R {
        P_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Output level of this pin"]
    #[inline(always)]
    pub fn p14(&self) -> P_R {
        P_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Output level of this pin"]
    #[inline(always)]
    pub fn p15(&self) -> P_R {
        P_R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Output level of this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `P0` field.</div>"]
    #[inline(always)]
    pub fn p(&mut self, n: u8) -> P_W<'_, OUT_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        P_W::new(self, n)
    }
    #[doc = "Bit 0 - Output level of this pin"]
    #[inline(always)]
    pub fn p0(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 0)
    }
    #[doc = "Bit 1 - Output level of this pin"]
    #[inline(always)]
    pub fn p1(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 1)
    }
    #[doc = "Bit 2 - Output level of this pin"]
    #[inline(always)]
    pub fn p2(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 2)
    }
    #[doc = "Bit 3 - Output level of this pin"]
    #[inline(always)]
    pub fn p3(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 3)
    }
    #[doc = "Bit 4 - Output level of this pin"]
    #[inline(always)]
    pub fn p4(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 4)
    }
    #[doc = "Bit 5 - Output level of this pin"]
    #[inline(always)]
    pub fn p5(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 5)
    }
    #[doc = "Bit 6 - Output level of this pin"]
    #[inline(always)]
    pub fn p6(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 6)
    }
    #[doc = "Bit 7 - Output level of this pin"]
    #[inline(always)]
    pub fn p7(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 7)
    }
    #[doc = "Bit 8 - Output level of this pin"]
    #[inline(always)]
    pub fn p8(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 8)
    }
    #[doc = "Bit 9 - Output level of this pin"]
    #[inline(always)]
    pub fn p9(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 9)
    }
    #[doc = "Bit 10 - Output level of this pin"]
    #[inline(always)]
    pub fn p10(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 10)
    }
    #[doc = "Bit 11 - Output level of this pin"]
    #[inline(always)]
    pub fn p11(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 11)
    }
    #[doc = "Bit 12 - Output level of this pin"]
    #[inline(always)]
    pub fn p12(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 12)
    }
    #[doc = "Bit 13 - Output level of this pin"]
    #[inline(always)]
    pub fn p13(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 13)
    }
    #[doc = "Bit 14 - Output level of this pin"]
    #[inline(always)]
    pub fn p14(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 14)
    }
    #[doc = "Bit 15 - Output level of this pin"]
    #[inline(always)]
    pub fn p15(&mut self) -> P_W<'_, OUT_SPEC> {
        P_W::new(self, 15)
    }
}
#[doc = "Port 14 Output Register\n\nYou can [`read`](crate::Reg::read) this register and get [`out::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OUT_SPEC;
impl crate::RegisterSpec for OUT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out::R`](R) reader structure"]
impl crate::Readable for OUT_SPEC {}
#[doc = "`write(|w| ..)` method takes [`out::W`](W) writer structure"]
impl crate::Writable for OUT_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OUT to value 0"]
impl crate::Resettable for OUT_SPEC {}
