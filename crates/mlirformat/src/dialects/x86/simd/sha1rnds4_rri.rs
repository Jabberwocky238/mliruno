//! `x86.sha1rnds4_rri`：`sha1rnds4`（寄存器、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sha1rnds4`
#[mlir::op(
    "x86.sha1rnds4_rri",
    generic_only,
    mcfmt = "0F 3A CC /r ib",
    asmfmt = "sha1rnds4 xmm1, xmm2, imm8",
    op_en = "RMI"
)]
#[derive(PartialEq)]
pub struct Sha1rnds4Rri {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Sha1rnds4Rri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.sha1rnds4_rri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.sha1rnds4_rri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), imm: v.imm, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
