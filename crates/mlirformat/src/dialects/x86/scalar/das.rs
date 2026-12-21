//! `x86.das`：`das`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `das`
#[mlir::op(
    "x86.das",
    generic_only,
    mcfmt = "2F N.E.",
    asmfmt = "das ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Das {
    /// 隐式读的 `al`
    pub al: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 隐式写的 `al`
    #[dtype]
    pub al_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[(Opnd::R(8), 0)], defs: &[(Opnd::R(8), 0)], kwb: false };

impl<'a> SdmInsn<'a> for Das {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.al_out.to_type(), self.eflags.to_type()], uses: vec![self.al, self.flags], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.das")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.das")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { al: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), al_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
