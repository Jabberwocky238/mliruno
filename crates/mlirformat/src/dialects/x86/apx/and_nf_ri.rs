//! `x86.and_nf_ri`：`and`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `and`
#[mlir::op(
    "x86.and_nf_ri",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.NF 83 /4 ib | EVEX.128.66.MAP4.W0.NF 81 /4 iw | EVEX.128.MAP4.W0.NF 83 /4 ib | EVEX.128.MAP4.W0.NF 81 /4 id | EVEX.128.MAP4.W1.NF 81 /4 id | EVEX.128.MAP4.W1.NF 83 /4 ib | EVEX.128.MAP4.W0.NF 80 /4 ib",
    asmfmt = "{nf} and r16, imm16 | {nf} and r16, imm16 | {nf} and r32, imm32 | {nf} and r32, imm32 | {nf} and r64, imm64 | {nf} and r64, imm64 | {nf} and r8, imm8",
    op_en = "MI"
)]
#[derive(PartialEq)]
pub struct AndNfRi {
    /// 第 1 个操作数（读）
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

const ROLES: &[Role] = &[Role::Tied, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for AndNfRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.and_nf_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.and_nf_ri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
