#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    out: OUT,
    omr: OMR,
    _reserved2: [u8; 0x08],
    iocr: [IOCR; 3],
    _reserved3: [u8; 0x08],
    in_: IN,
    _reserved4: [u8; 0x18],
    pdr: [PDR; 2],
    _reserved5: [u8; 0x18],
    pdisc: PDISC,
    _reserved6: [u8; 0x0c],
    pps: PPS,
    hwsel: HWSEL,
}
impl RegisterBlock {
    #[doc = "0x00 - Port 0 Output Register"]
    #[inline(always)]
    pub const fn out(&self) -> &OUT {
        &self.out
    }
    #[doc = "0x04 - Port 0 Output Modification Register"]
    #[inline(always)]
    pub const fn omr(&self) -> &OMR {
        &self.omr
    }
    #[doc = "0x10..0x1c - Input/output control"]
    #[inline(always)]
    pub const fn iocr(&self, n: usize) -> &IOCR {
        &self.iocr[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x1c - Input/output control"]
    #[inline(always)]
    pub fn iocr_iter(&self) -> impl Iterator<Item = &IOCR> {
        self.iocr.iter()
    }
    #[doc = "0x24 - Port 0 Input Register"]
    #[inline(always)]
    pub const fn in_(&self) -> &IN {
        &self.in_
    }
    #[doc = "0x40..0x48 - Pad driver mode"]
    #[inline(always)]
    pub const fn pdr(&self, n: usize) -> &PDR {
        &self.pdr[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x48 - Pad driver mode"]
    #[inline(always)]
    pub fn pdr_iter(&self) -> impl Iterator<Item = &PDR> {
        self.pdr.iter()
    }
    #[doc = "0x60 - Port 0 Pin Function Decision Control Register"]
    #[inline(always)]
    pub const fn pdisc(&self) -> &PDISC {
        &self.pdisc
    }
    #[doc = "0x70 - Port 0 Pin Power Save Register"]
    #[inline(always)]
    pub const fn pps(&self) -> &PPS {
        &self.pps
    }
    #[doc = "0x74 - Port 0 Pin Hardware Select Register"]
    #[inline(always)]
    pub const fn hwsel(&self) -> &HWSEL {
        &self.hwsel
    }
}
#[doc = "OUT (rw) register accessor: Port 0 Output Register\n\nYou can [`read`](crate::Reg::read) this register and get [`out::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out`] module"]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "Port 0 Output Register"]
pub mod out;
#[doc = "OMR (w) register accessor: Port 0 Output Modification Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`omr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@omr`] module"]
pub type OMR = crate::Reg<omr::OMR_SPEC>;
#[doc = "Port 0 Output Modification Register"]
pub mod omr;
#[doc = "IOCR (rw) register accessor: Input/output control\n\nYou can [`read`](crate::Reg::read) this register and get [`iocr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iocr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@iocr`] module"]
pub type IOCR = crate::Reg<iocr::IOCR_SPEC>;
#[doc = "Input/output control"]
pub mod iocr;
#[doc = "IN (r) register accessor: Port 0 Input Register\n\nYou can [`read`](crate::Reg::read) this register and get [`in_::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_`] module"]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "Port 0 Input Register"]
pub mod in_;
#[doc = "PDR (rw) register accessor: Pad driver mode\n\nYou can [`read`](crate::Reg::read) this register and get [`pdr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pdr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdr`] module"]
pub type PDR = crate::Reg<pdr::PDR_SPEC>;
#[doc = "Pad driver mode"]
pub mod pdr;
#[doc = "PDISC (r) register accessor: Port 0 Pin Function Decision Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`pdisc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pdisc`] module"]
pub type PDISC = crate::Reg<pdisc::PDISC_SPEC>;
#[doc = "Port 0 Pin Function Decision Control Register"]
pub mod pdisc;
#[doc = "PPS (rw) register accessor: Port 0 Pin Power Save Register\n\nYou can [`read`](crate::Reg::read) this register and get [`pps::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pps::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pps`] module"]
pub type PPS = crate::Reg<pps::PPS_SPEC>;
#[doc = "Port 0 Pin Power Save Register"]
pub mod pps;
#[doc = "HWSEL (rw) register accessor: Port 0 Pin Hardware Select Register\n\nYou can [`read`](crate::Reg::read) this register and get [`hwsel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hwsel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hwsel`] module"]
pub type HWSEL = crate::Reg<hwsel::HWSEL_SPEC>;
#[doc = "Port 0 Pin Hardware Select Register"]
pub mod hwsel;
