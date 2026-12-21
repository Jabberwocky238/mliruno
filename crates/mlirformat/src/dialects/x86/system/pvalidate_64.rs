//! `x86.pvalidate`：`pvalidate`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `pvalidate`
#[mlir::op(
    "x86.pvalidate",
    generic_only,
    mcfmt = "F2 0F 01 FF",
    asmfmt = "pvalidate ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Pvalidate64 {
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 隐式读的 `rcx`
    pub rcx: ValueId,
    /// 隐式读的 `rdx`
    pub rdx: ValueId,
    /// 隐式写的 `eax`
    #[dtype]
    pub eax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 0), (Opnd::R(64), 1), (Opnd::R(64), 2)], defs: &[(Opnd::R(32), 0)], kwb: false };

impl<'a> SdmInsn<'a> for Pvalidate64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eax_out.to_type(), self.eflags.to_type()], uses: vec![self.rax, self.rcx, self.rdx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.pvalidate")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.pvalidate")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rax: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), rdx: u.next().unwrap_or_default(), eax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
