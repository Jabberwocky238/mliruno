//! 限定编号的寄存器 [`RegIn`]：压缩指令（C 扩展）的寄存器位只编得出一部分寄存器。不是 op。

use alloc::string::String;

use mlircontext::{Interners, Ty};

use super::reg::{Fpr, Gpr};
use crate::Reg;

/// 只能是 `OK` 里（第 n 位即编号 n）的 `R` 类寄存器，编码时减去 `BASE`。IR 类型同 `R`，未分配的虚拟寄存器照收
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegIn<R, const OK: u32, const BASE: u32 = 0>(R);

/// 不是 x0
pub type GprNz = RegIn<Gpr, { !1 }>;
/// 不是 x0、sp（`c.lui` 的 rd）
pub type GprNzSp = RegIn<Gpr, { !0b101 }>;
/// x8–x15，3 位编号
pub type GprC = RegIn<Gpr, 0xFF00, 8>;
/// f8–f15，3 位编号
pub type FprC = RegIn<Fpr, 0xFF00, 8>;
/// 固定是 sp
pub type Sp = RegIn<Gpr, 0b100>;

impl<R: Reg, const OK: u32, const BASE: u32> RegIn<R, OK, BASE> {
    fn new(r: R) -> Option<Self> {
        r.num().is_none_or(|n| OK >> n & 1 != 0).then_some(Self(r))
    }
}

/// 不查编号：编码时才报错
impl<R, const OK: u32, const BASE: u32> From<R> for RegIn<R, OK, BASE> {
    fn from(r: R) -> Self {
        Self(r)
    }
}

/// 只有一个可选时就是它，否则未分配
impl<R: Reg, const OK: u32, const BASE: u32> Default for RegIn<R, OK, BASE> {
    fn default() -> Self {
        Self(if OK.is_power_of_two() { R::default().with_num(OK.trailing_zeros()).unwrap_or_default() } else { R::default() })
    }
}

impl<R: Reg, const OK: u32, const BASE: u32> Reg for RegIn<R, OK, BASE> {
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()> {
        Self::new(R::from_type(itn, t)?).ok_or(())
    }

    fn ty(self, itn: &Interners) -> Ty {
        self.0.ty(itn)
    }

    fn asm_name(&self) -> Option<String> {
        self.0.asm_name()
    }

    fn from_asm(s: &str) -> Option<Self> {
        Self::new(R::from_asm(s)?)
    }

    fn num(&self) -> Option<u32> {
        Self::new(self.0)?.0.num().map(|n| n - BASE)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        Self::new(self.0.with_num(n + BASE)?)
    }

    fn unit(&self) -> u32 {
        self.0.unit()
    }

    fn def_unit(&self) -> Option<u32> {
        self.0.def_unit()
    }
}
