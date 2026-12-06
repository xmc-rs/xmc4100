#[doc = "Register `PDR%s` reader"]
pub type R = crate::R<PDR_SPEC>;
#[doc = "Register `PDR%s` writer"]
pub type W = crate::W<PDR_SPEC>;
#[doc = "Pad driver mode for this pin\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PD0_A {
    #[doc = "0: Strong driver, sharp edge"]
    STRONG_SHARP_EDGE = 0,
    #[doc = "1: Strong driver, medium edge"]
    STRONG_MEDIUM_EDGE = 1,
    #[doc = "2: Strong driver, soft edge"]
    STRONG_SOFT_EDGE = 2,
    #[doc = "3: Strong driver, slow edge"]
    STRONG_SLOW_EDGE = 3,
    #[doc = "4: Medium driver"]
    MEDIUM = 4,
    #[doc = "7: Weak driver"]
    WEAK = 7,
}
impl From<PD0_A> for u8 {
    #[inline(always)]
    fn from(variant: PD0_A) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PD0_A {
    type Ux = u8;
}
impl crate::IsEnum for PD0_A {}
#[doc = "Field `PD(0-7)` reader - Pad driver mode for this pin"]
pub type PD_R = crate::FieldReader<PD0_A>;
impl PD_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PD0_A> {
        match self.bits {
            0 => Some(PD0_A::STRONG_SHARP_EDGE),
            1 => Some(PD0_A::STRONG_MEDIUM_EDGE),
            2 => Some(PD0_A::STRONG_SOFT_EDGE),
            3 => Some(PD0_A::STRONG_SLOW_EDGE),
            4 => Some(PD0_A::MEDIUM),
            7 => Some(PD0_A::WEAK),
            _ => None,
        }
    }
    #[doc = "Strong driver, sharp edge"]
    #[inline(always)]
    pub fn is_strong_sharp_edge(&self) -> bool {
        *self == PD0_A::STRONG_SHARP_EDGE
    }
    #[doc = "Strong driver, medium edge"]
    #[inline(always)]
    pub fn is_strong_medium_edge(&self) -> bool {
        *self == PD0_A::STRONG_MEDIUM_EDGE
    }
    #[doc = "Strong driver, soft edge"]
    #[inline(always)]
    pub fn is_strong_soft_edge(&self) -> bool {
        *self == PD0_A::STRONG_SOFT_EDGE
    }
    #[doc = "Strong driver, slow edge"]
    #[inline(always)]
    pub fn is_strong_slow_edge(&self) -> bool {
        *self == PD0_A::STRONG_SLOW_EDGE
    }
    #[doc = "Medium driver"]
    #[inline(always)]
    pub fn is_medium(&self) -> bool {
        *self == PD0_A::MEDIUM
    }
    #[doc = "Weak driver"]
    #[inline(always)]
    pub fn is_weak(&self) -> bool {
        *self == PD0_A::WEAK
    }
}
#[doc = "Field `PD(0-7)` writer - Pad driver mode for this pin"]
pub type PD_W<'a, REG> = crate::FieldWriter<'a, REG, 3, PD0_A>;
impl<'a, REG> PD_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Strong driver, sharp edge"]
    #[inline(always)]
    pub fn strong_sharp_edge(self) -> &'a mut crate::W<REG> {
        self.variant(PD0_A::STRONG_SHARP_EDGE)
    }
    #[doc = "Strong driver, medium edge"]
    #[inline(always)]
    pub fn strong_medium_edge(self) -> &'a mut crate::W<REG> {
        self.variant(PD0_A::STRONG_MEDIUM_EDGE)
    }
    #[doc = "Strong driver, soft edge"]
    #[inline(always)]
    pub fn strong_soft_edge(self) -> &'a mut crate::W<REG> {
        self.variant(PD0_A::STRONG_SOFT_EDGE)
    }
    #[doc = "Strong driver, slow edge"]
    #[inline(always)]
    pub fn strong_slow_edge(self) -> &'a mut crate::W<REG> {
        self.variant(PD0_A::STRONG_SLOW_EDGE)
    }
    #[doc = "Medium driver"]
    #[inline(always)]
    pub fn medium(self) -> &'a mut crate::W<REG> {
        self.variant(PD0_A::MEDIUM)
    }
    #[doc = "Weak driver"]
    #[inline(always)]
    pub fn weak(self) -> &'a mut crate::W<REG> {
        self.variant(PD0_A::WEAK)
    }
}
impl R {
    #[doc = "Pad driver mode for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PD0` field.</div>"]
    #[inline(always)]
    pub fn pd(&self, n: u8) -> PD_R {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        PD_R::new(((self.bits >> (n * 4)) & 7) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd_iter(&self) -> impl Iterator<Item = PD_R> + '_ {
        (0..8).map(move |n| PD_R::new(((self.bits >> (n * 4)) & 7) as u8))
    }
    #[doc = "Bits 0:2 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd0(&self) -> PD_R {
        PD_R::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd1(&self) -> PD_R {
        PD_R::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 8:10 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd2(&self) -> PD_R {
        PD_R::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:14 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd3(&self) -> PD_R {
        PD_R::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 16:18 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd4(&self) -> PD_R {
        PD_R::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 20:22 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd5(&self) -> PD_R {
        PD_R::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 24:26 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd6(&self) -> PD_R {
        PD_R::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd7(&self) -> PD_R {
        PD_R::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Pad driver mode for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PD0` field.</div>"]
    #[inline(always)]
    pub fn pd(&mut self, n: u8) -> PD_W<'_, PDR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        PD_W::new(self, n * 4)
    }
    #[doc = "Bits 0:2 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd0(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 0)
    }
    #[doc = "Bits 4:6 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd1(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 4)
    }
    #[doc = "Bits 8:10 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd2(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 8)
    }
    #[doc = "Bits 12:14 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd3(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 12)
    }
    #[doc = "Bits 16:18 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd4(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 16)
    }
    #[doc = "Bits 20:22 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd5(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 20)
    }
    #[doc = "Bits 24:26 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd6(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 24)
    }
    #[doc = "Bits 28:30 - Pad driver mode for this pin"]
    #[inline(always)]
    pub fn pd7(&mut self) -> PD_W<'_, PDR_SPEC> {
        PD_W::new(self, 28)
    }
}
#[doc = "Pad driver mode\n\nYou can [`read`](crate::Reg::read) this register and get [`pdr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PDR_SPEC;
impl crate::RegisterSpec for PDR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pdr::R`](R) reader structure"]
impl crate::Readable for PDR_SPEC {}
#[doc = "`write(|w| ..)` method takes [`pdr::W`](W) writer structure"]
impl crate::Writable for PDR_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PDR%s to value 0x2222_2222"]
impl crate::Resettable for PDR_SPEC {
    const RESET_VALUE: u32 = 0x2222_2222;
}
