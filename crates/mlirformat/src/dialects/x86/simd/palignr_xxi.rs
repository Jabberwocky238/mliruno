//! `x86.palignr_xxi`：`palignr`（MMX 寄存器、MMX 寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Mmx;
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `palignr`
#[mlir::op(
    "x86.palignr_xxi",
    generic_only,
    mcfmt = "0F 3A 0F /r ib",
    asmfmt = "palignr mm1, mm2, imm8",
    op_en = "RMI"
)]
#[derive(PartialEq)]
pub struct PalignrXxi {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 结果寄存器
    #[dtype]
    pub dst: Mmx,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for PalignrXxi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.palignr_xxi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.palignr_xxi")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), imm: v.imm, dst: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
