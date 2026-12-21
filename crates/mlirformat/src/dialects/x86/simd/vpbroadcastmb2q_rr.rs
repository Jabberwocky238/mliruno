//! `x86.vpbroadcastmb2q_rr`：`vpbroadcastmb2q`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpbroadcastmb2q`
#[mlir::op(
    "x86.vpbroadcastmb2q_rr",
    generic_only,
    mcfmt = "EVEX.128.F3.0F38.W1 2A /r | EVEX.256.F3.0F38.W1 2A /r | EVEX.512.F3.0F38.W1 2A /r",
    asmfmt = "vpbroadcastmb2q xmm1, k2 | vpbroadcastmb2q ymm1, k2 | vpbroadcastmb2q zmm1, k2",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct Vpbroadcastmb2qRr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vpbroadcastmb2qRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpbroadcastmb2q_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpbroadcastmb2q_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
