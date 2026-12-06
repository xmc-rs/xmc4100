#[doc = "Register `IOCR%s` reader"]
pub type R = crate::R<IOCR_SPEC>;
#[doc = "Register `IOCR%s` writer"]
pub type W = crate::W<IOCR_SPEC>;
#[doc = "Port control for this pin\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PC0_A {
    #[doc = "0: Input, no internal pull device"]
    INPUT_TRISTATE = 0,
    #[doc = "1: Input, internal pull-down"]
    INPUT_PULL_DOWN = 1,
    #[doc = "2: Input, internal pull-up"]
    INPUT_PULL_UP = 2,
    #[doc = "3: Input, no pull, Pn_OUTx samples the pin"]
    INPUT_SAMPLING = 3,
    #[doc = "4: Inverted input, no internal pull device"]
    INPUT_INVERTED_TRISTATE = 4,
    #[doc = "5: Inverted input, internal pull-down"]
    INPUT_INVERTED_PULL_DOWN = 5,
    #[doc = "6: Inverted input, internal pull-up"]
    INPUT_INVERTED_PULL_UP = 6,
    #[doc = "7: Inverted input, no pull, Pn_OUTx samples the pin"]
    INPUT_INVERTED_SAMPLING = 7,
    #[doc = "16: Push-pull general-purpose output"]
    OUTPUT_PUSH_PULL = 16,
    #[doc = "17: Push-pull alternate output function 1"]
    OUTPUT_PUSH_PULL_ALT1 = 17,
    #[doc = "18: Push-pull alternate output function 2"]
    OUTPUT_PUSH_PULL_ALT2 = 18,
    #[doc = "19: Push-pull alternate output function 3"]
    OUTPUT_PUSH_PULL_ALT3 = 19,
    #[doc = "20: Push-pull alternate output function 4"]
    OUTPUT_PUSH_PULL_ALT4 = 20,
    #[doc = "24: Open-drain general-purpose output"]
    OUTPUT_OPEN_DRAIN = 24,
    #[doc = "25: Open-drain alternate output function 1"]
    OUTPUT_OPEN_DRAIN_ALT1 = 25,
    #[doc = "26: Open-drain alternate output function 2"]
    OUTPUT_OPEN_DRAIN_ALT2 = 26,
    #[doc = "27: Open-drain alternate output function 3"]
    OUTPUT_OPEN_DRAIN_ALT3 = 27,
    #[doc = "28: Open-drain alternate output function 4"]
    OUTPUT_OPEN_DRAIN_ALT4 = 28,
}
impl From<PC0_A> for u8 {
    #[inline(always)]
    fn from(variant: PC0_A) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PC0_A {
    type Ux = u8;
}
impl crate::IsEnum for PC0_A {}
#[doc = "Field `PC(0-3)` reader - Port control for this pin"]
pub type PC_R = crate::FieldReader<PC0_A>;
impl PC_R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PC0_A> {
        match self.bits {
            0 => Some(PC0_A::INPUT_TRISTATE),
            1 => Some(PC0_A::INPUT_PULL_DOWN),
            2 => Some(PC0_A::INPUT_PULL_UP),
            3 => Some(PC0_A::INPUT_SAMPLING),
            4 => Some(PC0_A::INPUT_INVERTED_TRISTATE),
            5 => Some(PC0_A::INPUT_INVERTED_PULL_DOWN),
            6 => Some(PC0_A::INPUT_INVERTED_PULL_UP),
            7 => Some(PC0_A::INPUT_INVERTED_SAMPLING),
            16 => Some(PC0_A::OUTPUT_PUSH_PULL),
            17 => Some(PC0_A::OUTPUT_PUSH_PULL_ALT1),
            18 => Some(PC0_A::OUTPUT_PUSH_PULL_ALT2),
            19 => Some(PC0_A::OUTPUT_PUSH_PULL_ALT3),
            20 => Some(PC0_A::OUTPUT_PUSH_PULL_ALT4),
            24 => Some(PC0_A::OUTPUT_OPEN_DRAIN),
            25 => Some(PC0_A::OUTPUT_OPEN_DRAIN_ALT1),
            26 => Some(PC0_A::OUTPUT_OPEN_DRAIN_ALT2),
            27 => Some(PC0_A::OUTPUT_OPEN_DRAIN_ALT3),
            28 => Some(PC0_A::OUTPUT_OPEN_DRAIN_ALT4),
            _ => None,
        }
    }
    #[doc = "Input, no internal pull device"]
    #[inline(always)]
    pub fn is_input_tristate(&self) -> bool {
        *self == PC0_A::INPUT_TRISTATE
    }
    #[doc = "Input, internal pull-down"]
    #[inline(always)]
    pub fn is_input_pull_down(&self) -> bool {
        *self == PC0_A::INPUT_PULL_DOWN
    }
    #[doc = "Input, internal pull-up"]
    #[inline(always)]
    pub fn is_input_pull_up(&self) -> bool {
        *self == PC0_A::INPUT_PULL_UP
    }
    #[doc = "Input, no pull, Pn_OUTx samples the pin"]
    #[inline(always)]
    pub fn is_input_sampling(&self) -> bool {
        *self == PC0_A::INPUT_SAMPLING
    }
    #[doc = "Inverted input, no internal pull device"]
    #[inline(always)]
    pub fn is_input_inverted_tristate(&self) -> bool {
        *self == PC0_A::INPUT_INVERTED_TRISTATE
    }
    #[doc = "Inverted input, internal pull-down"]
    #[inline(always)]
    pub fn is_input_inverted_pull_down(&self) -> bool {
        *self == PC0_A::INPUT_INVERTED_PULL_DOWN
    }
    #[doc = "Inverted input, internal pull-up"]
    #[inline(always)]
    pub fn is_input_inverted_pull_up(&self) -> bool {
        *self == PC0_A::INPUT_INVERTED_PULL_UP
    }
    #[doc = "Inverted input, no pull, Pn_OUTx samples the pin"]
    #[inline(always)]
    pub fn is_input_inverted_sampling(&self) -> bool {
        *self == PC0_A::INPUT_INVERTED_SAMPLING
    }
    #[doc = "Push-pull general-purpose output"]
    #[inline(always)]
    pub fn is_output_push_pull(&self) -> bool {
        *self == PC0_A::OUTPUT_PUSH_PULL
    }
    #[doc = "Push-pull alternate output function 1"]
    #[inline(always)]
    pub fn is_output_push_pull_alt1(&self) -> bool {
        *self == PC0_A::OUTPUT_PUSH_PULL_ALT1
    }
    #[doc = "Push-pull alternate output function 2"]
    #[inline(always)]
    pub fn is_output_push_pull_alt2(&self) -> bool {
        *self == PC0_A::OUTPUT_PUSH_PULL_ALT2
    }
    #[doc = "Push-pull alternate output function 3"]
    #[inline(always)]
    pub fn is_output_push_pull_alt3(&self) -> bool {
        *self == PC0_A::OUTPUT_PUSH_PULL_ALT3
    }
    #[doc = "Push-pull alternate output function 4"]
    #[inline(always)]
    pub fn is_output_push_pull_alt4(&self) -> bool {
        *self == PC0_A::OUTPUT_PUSH_PULL_ALT4
    }
    #[doc = "Open-drain general-purpose output"]
    #[inline(always)]
    pub fn is_output_open_drain(&self) -> bool {
        *self == PC0_A::OUTPUT_OPEN_DRAIN
    }
    #[doc = "Open-drain alternate output function 1"]
    #[inline(always)]
    pub fn is_output_open_drain_alt1(&self) -> bool {
        *self == PC0_A::OUTPUT_OPEN_DRAIN_ALT1
    }
    #[doc = "Open-drain alternate output function 2"]
    #[inline(always)]
    pub fn is_output_open_drain_alt2(&self) -> bool {
        *self == PC0_A::OUTPUT_OPEN_DRAIN_ALT2
    }
    #[doc = "Open-drain alternate output function 3"]
    #[inline(always)]
    pub fn is_output_open_drain_alt3(&self) -> bool {
        *self == PC0_A::OUTPUT_OPEN_DRAIN_ALT3
    }
    #[doc = "Open-drain alternate output function 4"]
    #[inline(always)]
    pub fn is_output_open_drain_alt4(&self) -> bool {
        *self == PC0_A::OUTPUT_OPEN_DRAIN_ALT4
    }
}
#[doc = "Field `PC(0-3)` writer - Port control for this pin"]
pub type PC_W<'a, REG> = crate::FieldWriter<'a, REG, 5, PC0_A>;
impl<'a, REG> PC_W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Input, no internal pull device"]
    #[inline(always)]
    pub fn input_tristate(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_TRISTATE)
    }
    #[doc = "Input, internal pull-down"]
    #[inline(always)]
    pub fn input_pull_down(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_PULL_DOWN)
    }
    #[doc = "Input, internal pull-up"]
    #[inline(always)]
    pub fn input_pull_up(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_PULL_UP)
    }
    #[doc = "Input, no pull, Pn_OUTx samples the pin"]
    #[inline(always)]
    pub fn input_sampling(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_SAMPLING)
    }
    #[doc = "Inverted input, no internal pull device"]
    #[inline(always)]
    pub fn input_inverted_tristate(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_INVERTED_TRISTATE)
    }
    #[doc = "Inverted input, internal pull-down"]
    #[inline(always)]
    pub fn input_inverted_pull_down(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_INVERTED_PULL_DOWN)
    }
    #[doc = "Inverted input, internal pull-up"]
    #[inline(always)]
    pub fn input_inverted_pull_up(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_INVERTED_PULL_UP)
    }
    #[doc = "Inverted input, no pull, Pn_OUTx samples the pin"]
    #[inline(always)]
    pub fn input_inverted_sampling(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::INPUT_INVERTED_SAMPLING)
    }
    #[doc = "Push-pull general-purpose output"]
    #[inline(always)]
    pub fn output_push_pull(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_PUSH_PULL)
    }
    #[doc = "Push-pull alternate output function 1"]
    #[inline(always)]
    pub fn output_push_pull_alt1(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_PUSH_PULL_ALT1)
    }
    #[doc = "Push-pull alternate output function 2"]
    #[inline(always)]
    pub fn output_push_pull_alt2(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_PUSH_PULL_ALT2)
    }
    #[doc = "Push-pull alternate output function 3"]
    #[inline(always)]
    pub fn output_push_pull_alt3(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_PUSH_PULL_ALT3)
    }
    #[doc = "Push-pull alternate output function 4"]
    #[inline(always)]
    pub fn output_push_pull_alt4(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_PUSH_PULL_ALT4)
    }
    #[doc = "Open-drain general-purpose output"]
    #[inline(always)]
    pub fn output_open_drain(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_OPEN_DRAIN)
    }
    #[doc = "Open-drain alternate output function 1"]
    #[inline(always)]
    pub fn output_open_drain_alt1(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_OPEN_DRAIN_ALT1)
    }
    #[doc = "Open-drain alternate output function 2"]
    #[inline(always)]
    pub fn output_open_drain_alt2(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_OPEN_DRAIN_ALT2)
    }
    #[doc = "Open-drain alternate output function 3"]
    #[inline(always)]
    pub fn output_open_drain_alt3(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_OPEN_DRAIN_ALT3)
    }
    #[doc = "Open-drain alternate output function 4"]
    #[inline(always)]
    pub fn output_open_drain_alt4(self) -> &'a mut crate::W<REG> {
        self.variant(PC0_A::OUTPUT_OPEN_DRAIN_ALT4)
    }
}
impl R {
    #[doc = "Port control for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PC0` field.</div>"]
    #[inline(always)]
    pub fn pc(&self, n: u8) -> PC_R {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        PC_R::new(((self.bits >> (n * 8 + 3)) & 0x1f) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Port control for this pin"]
    #[inline(always)]
    pub fn pc_iter(&self) -> impl Iterator<Item = PC_R> + '_ {
        (0..4).map(move |n| PC_R::new(((self.bits >> (n * 8 + 3)) & 0x1f) as u8))
    }
    #[doc = "Bits 3:7 - Port control for this pin"]
    #[inline(always)]
    pub fn pc0(&self) -> PC_R {
        PC_R::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 11:15 - Port control for this pin"]
    #[inline(always)]
    pub fn pc1(&self) -> PC_R {
        PC_R::new(((self.bits >> 11) & 0x1f) as u8)
    }
    #[doc = "Bits 19:23 - Port control for this pin"]
    #[inline(always)]
    pub fn pc2(&self) -> PC_R {
        PC_R::new(((self.bits >> 19) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - Port control for this pin"]
    #[inline(always)]
    pub fn pc3(&self) -> PC_R {
        PC_R::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Port control for this pin"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `PC0` field.</div>"]
    #[inline(always)]
    pub fn pc(&mut self, n: u8) -> PC_W<'_, IOCR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        PC_W::new(self, n * 8 + 3)
    }
    #[doc = "Bits 3:7 - Port control for this pin"]
    #[inline(always)]
    pub fn pc0(&mut self) -> PC_W<'_, IOCR_SPEC> {
        PC_W::new(self, 3)
    }
    #[doc = "Bits 11:15 - Port control for this pin"]
    #[inline(always)]
    pub fn pc1(&mut self) -> PC_W<'_, IOCR_SPEC> {
        PC_W::new(self, 11)
    }
    #[doc = "Bits 19:23 - Port control for this pin"]
    #[inline(always)]
    pub fn pc2(&mut self) -> PC_W<'_, IOCR_SPEC> {
        PC_W::new(self, 19)
    }
    #[doc = "Bits 27:31 - Port control for this pin"]
    #[inline(always)]
    pub fn pc3(&mut self) -> PC_W<'_, IOCR_SPEC> {
        PC_W::new(self, 27)
    }
}
#[doc = "Input/output control\n\nYou can [`read`](crate::Reg::read) this register and get [`iocr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iocr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IOCR_SPEC;
impl crate::RegisterSpec for IOCR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iocr::R`](R) reader structure"]
impl crate::Readable for IOCR_SPEC {}
#[doc = "`write(|w| ..)` method takes [`iocr::W`](W) writer structure"]
impl crate::Writable for IOCR_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IOCR%s to value 0"]
impl crate::Resettable for IOCR_SPEC {}
