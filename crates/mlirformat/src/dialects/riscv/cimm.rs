//! 压缩指令（C 扩展）的立即数 [`CImm`]。不是 op。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Slot};

use crate::{AsmCursor, AsmValue, Cursor, McBits, ParseError, PrintError, PropValue};

/// `LO..=HI` 里 `STEP` 的倍数；`NZ`：不能为 0（为 0 的编码是保留或提示）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CImm<const LO: i64, const HI: i64, const STEP: i64 = 1, const NZ: bool = false>(pub i64);

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> CImm<LO, HI, STEP, NZ> {
    fn new(v: i64) -> Option<Self> {
        ((LO..=HI).contains(&v) && v % STEP == 0 && !(NZ && v == 0)).then_some(Self(v))
    }

    fn bad(v: i64) -> String {
        format!("{v} 不是 {LO}..={HI} 里 {STEP} 的{}倍数", if NZ { "非零" } else { "" })
    }
}

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> AsmValue for CImm<LO, HI, STEP, NZ> {
    fn asm_print(&self) -> Result<String, PrintError> {
        self.0.asm_print()
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let v = <i64 as AsmValue>::asm_parse(p)?;
        Self::new(v).map_or_else(|| p.err(Self::bad(v)), Ok)
    }
}

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> McBits for CImm<LO, HI, STEP, NZ> {
    const SIGNED: bool = LO < 0;

    fn to_bits(&self) -> Option<i64> {
        Self::new(self.0).map(|v| v.0)
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::new(v)
    }
}

impl<const LO: i64, const HI: i64, const STEP: i64, const NZ: bool> PropValue for CImm<LO, HI, STEP, NZ> {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        Self::new(<i64 as PropValue>::from_attr(itn, a, spec)?).ok_or(())
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.0.to_attr(itn, spec)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <i64 as PropValue>::parse(p, spec)?;
        Self::new(v).map_or_else(|| p.err(Self::bad(v)), Ok)
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.0.print(itn, spec)
    }

    fn present(&self, itn: &mlircontext::Interners, spec: &Slot) -> bool {
        self.0.present(itn, spec)
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self(0)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <i64 as PropValue>::ahead(p, spec)
    }
}
