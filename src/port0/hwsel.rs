#[doc = "Register `HWSEL` reader"]
pub type R = crate::R<HWSEL_SPEC>;
#[doc = "Register `HWSEL` writer"]
pub type W = crate::W<HWSEL_SPEC>;
#[doc = "Hardware select for this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum HW0_A {
    #[doc = "0: Software control only"]
    SOFTWARE_ONLY = 0,
    #[doc = "1: HW0 control path can override the software configuration"]
    HW0 = 1,
    #[doc = "2: HW1 control path can override the software configuration"]
    HW1 = 2,
}
impl From<HW0_A> for u8 {
    #[inline(always)]
    fn from(variant: HW0_A) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for HW0_A {
    type Ux = u8;
}
impl crate::IsEnum for HW0_A {}
#[doc = "Field `HW(0-15)` reader - Hardware select for this pin"]
pub type HW_R = crate::FieldReader<HW0_A>;
impl HW_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<HW0_A> {
        match self.bits {
            0 => Some(HW0_A::SOFTWARE_ONLY),
            1 => Some(HW0_A::HW0),
            2 => Some(HW0_A::HW1),
            _ => None,
        }
    }
    #[doc = "Software control only"]
    #[inline(always)]
    pub fn is_software_only(&self) -> bool {
        *self == HW0_A::SOFTWARE_ONLY
    }
    #[doc = "HW0 control path can override the software configuration"]
    #[inline(always)]
    pub fn is_hw0(&self) -> bool {
        *self == HW0_A::HW0
    }
    #[doc = "HW1 control path can override the software configuration"]
    #[inline(always)]
    pub fn is_hw1(&self) -> bool {
        *self == HW0_A::HW1
    }
}
#[doc = "Field `HW(0-15)` writer - Hardware select for this pin"]
pub type HW_W<'a, REG> = crate::FieldWriter<'a, REG, 2, HW0_A>;
impl<'a, REG> HW_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Software control only"]
    #[inline(always)]
    pub fn software_only(self) -> &'a mut crate::W<REG> {
        self.variant(HW0_A::SOFTWARE_ONLY)
    }
    #[doc = "HW0 control path can override the software configuration"]
    #[inline(always)]
    pub fn hw0(self) -> &'a mut crate::W<REG> {
        self.variant(HW0_A::HW0)
    }
    #[doc = "HW1 control path can override the software configuration"]
    #[inline(always)]
    pub fn hw1(self) -> &'a mut crate::W<REG> {
        self.variant(HW0_A::HW1)
    }
}
impl R {
    #[doc = "Hardware select for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `HW0` field.</div>"]
    #[inline(always)]
    pub fn hw(&self, n: u8) -> HW_R {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        HW_R::new(((self.bits >> (n * 2)) & 3) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Hardware select for this pin"]
    #[inline(always)]
    pub fn hw_iter(&self) -> impl Iterator<Item = HW_R> + '_ {
        (0..16).map(move |n| HW_R::new(((self.bits >> (n * 2)) & 3) as u8))
    }
    #[doc = "Bits 0:1 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw0(&self) -> HW_R {
        HW_R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw1(&self) -> HW_R {
        HW_R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw2(&self) -> HW_R {
        HW_R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw3(&self) -> HW_R {
        HW_R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw4(&self) -> HW_R {
        HW_R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw5(&self) -> HW_R {
        HW_R::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw6(&self) -> HW_R {
        HW_R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw7(&self) -> HW_R {
        HW_R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw8(&self) -> HW_R {
        HW_R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw9(&self) -> HW_R {
        HW_R::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw10(&self) -> HW_R {
        HW_R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw11(&self) -> HW_R {
        HW_R::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw12(&self) -> HW_R {
        HW_R::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw13(&self) -> HW_R {
        HW_R::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw14(&self) -> HW_R {
        HW_R::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw15(&self) -> HW_R {
        HW_R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Hardware select for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `HW0` field.</div>"]
    #[inline(always)]
    pub fn hw(&mut self, n: u8) -> HW_W<'_, HWSEL_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 16][n as usize];
        HW_W::new(self, n * 2)
    }
    #[doc = "Bits 0:1 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw0(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 0)
    }
    #[doc = "Bits 2:3 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw1(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 2)
    }
    #[doc = "Bits 4:5 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw2(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 4)
    }
    #[doc = "Bits 6:7 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw3(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 6)
    }
    #[doc = "Bits 8:9 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw4(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 8)
    }
    #[doc = "Bits 10:11 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw5(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 10)
    }
    #[doc = "Bits 12:13 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw6(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 12)
    }
    #[doc = "Bits 14:15 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw7(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 14)
    }
    #[doc = "Bits 16:17 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw8(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 16)
    }
    #[doc = "Bits 18:19 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw9(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 18)
    }
    #[doc = "Bits 20:21 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw10(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 20)
    }
    #[doc = "Bits 22:23 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw11(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 22)
    }
    #[doc = "Bits 24:25 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw12(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 24)
    }
    #[doc = "Bits 26:27 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw13(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 26)
    }
    #[doc = "Bits 28:29 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw14(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 28)
    }
    #[doc = "Bits 30:31 - Hardware select for this pin"]
    #[inline(always)]
    pub fn hw15(&mut self) -> HW_W<'_, HWSEL_SPEC> {
        HW_W::new(self, 30)
    }
}
#[doc = "Port 0 Pin Hardware Select Register\n\nYou can [`read`](crate::Reg::read) this register and get [`hwsel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hwsel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HWSEL_SPEC;
impl crate::RegisterSpec for HWSEL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hwsel::R`](R) reader structure"]
impl crate::Readable for HWSEL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`hwsel::W`](W) writer structure"]
impl crate::Writable for HWSEL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets HWSEL to value 0x0001_4000"]
impl crate::Resettable for HWSEL_SPEC {
    const RESET_VALUE: u32 = 0x0001_4000;
}
