//! 浮点舍入模式 [`Rm`]（F / D 扩展的 `rm` 字段，SPEC 6.9）。不是 op。
//!
//! 每个 op 有自己的缺省舍入模式 `D`（多数为 `dyn`，精确转换如 `fcvt.d.w` 为 `rne`），等于缺省时汇编与 IR 都不写。

use alloc::format;
use alloc::string::String;

use mlircontext::Attribute;

use crate::{AsmCursor, AsmValue, Cursor, McBits, ParseError, PrintError, PropValue};
use mlircontext::Slot;

/// 汇编名，下标即编码（5、6 保留）
const NAMES: [&str; 8] = ["rne", "rtz", "rdn", "rup", "rmm", "", "", "dyn"];

/// 舍入模式：0 rne，1 rtz，2 rdn，3 rup，4 rmm，7 dyn；`D` 为该 op 的缺省值
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rm<const D: u8>(pub u8);

impl<const D: u8> Rm<D> {
    /// 动态舍入：取 `frm` 寄存器
    pub const DYN: Self = Self(7);

    pub const fn is_dyn(self) -> bool {
        self.0 == 7
    }

    /// 不是保留编码
    const fn valid(v: u8) -> bool {
        v <= 4 || v == 7
    }

    fn checked(v: i128) -> Option<Self> {
        u8::try_from(v).ok().filter(|v| Self::valid(*v)).map(Self)
    }
}

impl<const D: u8> Default for Rm<D> {
    fn default() -> Self {
        Self(D)
    }
}

/// `dyn` 时隐式读 `frm`（op 宏 `#[dtype(reg = Frm, when = rm)]`）
impl<const D: u8> crate::ImpliesReg for Rm<D> {
    fn implies_reg(&self) -> bool {
        self.is_dyn()
    }
}

impl<const D: u8> AsmValue for Rm<D> {
    fn asm_print(&self) -> Result<String, PrintError> {
        if Self::valid(self.0) { Ok(String::from(NAMES[usize::from(self.0)])) } else { Err(PrintError::new(format!("舍入模式 {} 无效", self.0))) }
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let w = p.word()?;
        match NAMES.iter().position(|n| !n.is_empty() && *n == w) {
            Some(i) => Ok(Self(i as u8)),
            None => p.err(format!("舍入模式 `{w}` 无效")),
        }
    }
}

impl<const D: u8> McBits for Rm<D> {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(i64::from(self.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::checked(i128::from(v))
    }
}

/// IR 里写编码（`[rm = 1]`）
impl<const D: u8> PropValue for Rm<D> {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(Self(D)),
            Some(_) => <u8 as PropValue>::from_attr(itn, a, spec).ok().and_then(|v| Self::checked(i128::from(v))).ok_or(()),
        }
    }

    fn to_attr(&self, _: &mlircontext::Interners, _: &Slot) -> Option<Attribute<'static>> {
        Some(Attribute::bare_int(i64::from(self.0)))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <u8 as PropValue>::parse(p, spec)?;
        Self::checked(i128::from(v)).map_or_else(|| p.err(format!("舍入模式 {v} 无效")), Ok)
    }

    fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
        format!("{}", self.0)
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        self.0 != D
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self(D)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <u8 as PropValue>::ahead(p, spec)
    }
}
