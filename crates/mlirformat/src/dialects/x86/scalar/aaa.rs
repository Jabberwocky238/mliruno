//! `x86.aaa`：`aaa`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `aaa`
#[mlir::op(
    "x86.aaa",
    generic_only,
    mcfmt = "37 N.E.",
    asmfmt = "aaa ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Aaa {
    /// 隐式读的 `al`
    pub al: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[(Opnd::R(8), 0)], defs: &[(Opnd::R(16), 0)], kwb: false };

impl<'a> SdmInsn<'a> for Aaa {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ax_out.to_type(), self.eflags.to_type()], uses: vec![self.al, self.flags], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.aaa")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.aaa")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { al: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
