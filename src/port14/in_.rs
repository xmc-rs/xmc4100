#[doc = "Register `IN` reader"]
pub type R = crate::R<IN_SPEC>;
#[doc = "Input level of this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum P_A {
    #[doc = "0: The input level of Pn.x is 0."]
    VALUE1 = 0,
    #[doc = "1: The input level of Pn.x is 1."]
    VALUE2 = 1,
}
impl From<P_A> for bool {
    #[inline(always)]
    fn from(variant: P_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `P(0-15)` reader - Input level of this pin"]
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
    #[doc = "The input level of Pn.x is 0."]
    #[inline(always)]
    pub fn is_value1(&self) -> bool {
        *self == P_A::VALUE1
    }
    #[doc = "The input level of Pn.x is 1."]
    #[inline(always)]
    pub fn is_value2(&self) -> bool {
        *self == P_A::VALUE2
    }
}
impl R {
    #[doc = "Input level of this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `P0` field.</div>"]
    #[inline(always)]
    pub fn p(&self, n: u8) -> P_R {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        P_R::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Input level of this pin"]
    #[inline(always)]
    pub fn p_iter(&self) -> impl Iterator<Item = P_R> + '_ {
        (0..16).map(move |n| P_R::new(((self.bits >> n) & 1) != 0))
    }
    #[doc = "Bit 0 - Input level of this pin"]
    #[inline(always)]
    pub fn p0(&self) -> P_R {
        P_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Input level of this pin"]
    #[inline(always)]
    pub fn p1(&self) -> P_R {
        P_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Input level of this pin"]
    #[inline(always)]
    pub fn p2(&self) -> P_R {
        P_R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Input level of this pin"]
    #[inline(always)]
    pub fn p3(&self) -> P_R {
        P_R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Input level of this pin"]
    #[inline(always)]
    pub fn p4(&self) -> P_R {
        P_R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Input level of this pin"]
    #[inline(always)]
    pub fn p5(&self) -> P_R {
        P_R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Input level of this pin"]
    #[inline(always)]
    pub fn p6(&self) -> P_R {
        P_R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Input level of this pin"]
    #[inline(always)]
    pub fn p7(&self) -> P_R {
        P_R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Input level of this pin"]
    #[inline(always)]
    pub fn p8(&self) -> P_R {
        P_R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Input level of this pin"]
    #[inline(always)]
    pub fn p9(&self) -> P_R {
        P_R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Input level of this pin"]
    #[inline(always)]
    pub fn p10(&self) -> P_R {
        P_R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Input level of this pin"]
    #[inline(always)]
    pub fn p11(&self) -> P_R {
        P_R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Input level of this pin"]
    #[inline(always)]
    pub fn p12(&self) -> P_R {
        P_R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Input level of this pin"]
    #[inline(always)]
    pub fn p13(&self) -> P_R {
        P_R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Input level of this pin"]
    #[inline(always)]
    pub fn p14(&self) -> P_R {
        P_R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Input level of this pin"]
    #[inline(always)]
    pub fn p15(&self) -> P_R {
        P_R::new(((self.bits >> 15) & 1) != 0)
    }
}
#[doc = "Port 14 Input Register\n\nYou can [`read`](crate::Reg::read) this register and get [`in_::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IN_SPEC;
impl crate::RegisterSpec for IN_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_::R`](R) reader structure"]
impl crate::Readable for IN_SPEC {}
#[doc = "`reset()` method sets IN to value 0"]
impl crate::Resettable for IN_SPEC {}
