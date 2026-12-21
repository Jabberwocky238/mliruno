//! `x86.extrq_rii`：`extrq`（寄存器、立即数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `extrq`
#[mlir::op(
    "x86.extrq_rii",
    generic_only,
    mcfmt = "66 0F 78 /0 ib ib",
    asmfmt = "extrq xmm1, imm8, imm8",
    op_en = "MIJ"
)]
#[derive(PartialEq)]
pub struct ExtrqRii {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 第二个立即数
    #[attr]
    pub imm2: i64,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Tied, Role::Imm, Role::Imm2];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for ExtrqRii {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], imm: self.imm, imm2: self.imm2, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.extrq_rii")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.extrq_rii")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, imm2: v.imm2, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
