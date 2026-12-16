//! `x86.xchg_fr32`：`xchg`（写死的操作数、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Gpr};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `xchg`
#[mlir::op(
    "x86.xchg_fr32",
    generic_only,
    mcfmt = "90+rd o32",
    asmfmt = "xchg <eax>, r32",
    op_en = "FO"
)]
#[derive(PartialEq)]
pub struct XchgFr32 {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 隐式写的 `eax`
    #[dtype]
    pub eax_out: Gpr,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Tied];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 0)], defs: &[(Opnd::R(32), 0)], kwb: false };

impl<'a> SdmInsn<'a> for XchgFr32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eax_out.to_type()], uses: vec![self.src1, self.eax], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.xchg_fr32")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.xchg_fr32")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
