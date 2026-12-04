//! arith's fast-math flags (`#arith.fastmath<..>`), as the folds and patterns of several dialects
//! read and write them

use alloc::vec::Vec;

use mlircontext::Attribute;

/// A set of fast-math flags
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fmf(u8);

// the lowerings that read the other flags (math and complex to libm / llvm) are not ported yet
#[allow(dead_code)]
impl Fmf {
    const NAMES: [&'static str; 7] = ["reassoc", "nnan", "ninf", "nsz", "arcp", "contract", "afn"];
    pub(crate) const NONE: Fmf = Fmf(0);
    const NNAN: u8 = 0b10;
    const NNAN_NINF: u8 = 0b110;
    const AFN: u8 = 0b100_0000;
    const CONTRACT: u8 = 0b10_0000;

    pub(crate) fn nnan(self) -> bool {
        self.0 & Self::NNAN != 0
    }

    pub(crate) fn without_nan_inf(self) -> Self {
        Self(self.0 & !Self::NNAN_NINF)
    }

    pub(crate) fn finite(self) -> bool {
        self.0 & Self::NNAN_NINF == Self::NNAN_NINF
    }

    pub(crate) fn attr<'a>(self) -> Attribute<'a> {
        let body = match self.0 {
            0 => alloc::string::String::from("<none>"),
            0x7f => alloc::string::String::from("<fast>"),
            b => alloc::format!("<{}>", Self::NAMES.iter().enumerate().filter(|(i, _)| b & (1 << i) != 0).map(|(_, n)| *n).collect::<Vec<_>>().join(",")),
        };
        Attribute::dialect("arith.fastmath", &body)
    }

    pub(crate) fn contract(self) -> bool {
        self.0 & Self::CONTRACT != 0
    }

    pub(crate) fn afn(self) -> bool {
        self.0 & Self::AFN != 0
    }
}

impl From<Option<&Attribute<'_>>> for Fmf {
    fn from(a: Option<&Attribute<'_>>) -> Self {
        let Some(Attribute::Extended { ext, .. }) = a else { return Self::NONE };
        let mut bits = 0u8;
        for f in ext.inner().unwrap_or("none").split(',').map(str::trim) {
            if f == "fast" {
                bits = 0x7f;
            } else if let Some(i) = Self::NAMES.iter().position(|n| *n == f) {
                bits |= 1 << i;
            }
        }
        Self(bits)
    }
}
