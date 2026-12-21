//! `x86.vpextrw_rri`：`vpextrw`（寄存器、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpextrw`
#[mlir::op(
    "x86.vpextrw_rri",
    generic_only,
    mcfmt = "VEX.128.66.0F.WIG C5 /r ib | EVEX.128.66.0F.W0 C5 /r ib | VEX.128.66.0F3A.WIG 15 /r ib (MRI) | EVEX.128.66.0F3A.W0 15 /r ib (MRI)",
    asmfmt = "vpextrw r32, xmm2, imm8 | vpextrw r32, xmm2, imm8 | vpextrw r32, xmm2, imm8 | vpextrw r32, xmm2, imm8",
    op_en = "RMI"
)]
#[derive(PartialEq)]
pub struct VpextrwRri {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpextrwRri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpextrw_rri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpextrw_rri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
