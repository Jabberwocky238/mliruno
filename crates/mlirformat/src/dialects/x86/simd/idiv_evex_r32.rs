//! `x86.idiv_evex_r32`：`idiv`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags, Gpr};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `idiv`
#[mlir::op(
    "x86.idiv_evex_r32",
    generic_only,
    mcfmt = "EVEX.128.MAP4.W0 F7 /7",
    asmfmt = "{evex} idiv r32",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct IdivEvexR32 {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `edx`
    pub edx: ValueId,
    /// 隐式写的 `eax`
    #[dtype]
    pub eax_out: Gpr,
    /// 隐式写的 `edx`
    #[dtype]
    pub edx_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(32), 0), (Opnd::R(32), 2)], defs: &[(Opnd::R(32), 0), (Opnd::R(32), 2)], kwb: false };

impl<'a> SdmInsn<'a> for IdivEvexR32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eax_out.to_type(), self.edx_out.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.eax, self.edx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.idiv_evex_r32")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.idiv_evex_r32")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), edx: u.next().unwrap_or_default(), eax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), edx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
