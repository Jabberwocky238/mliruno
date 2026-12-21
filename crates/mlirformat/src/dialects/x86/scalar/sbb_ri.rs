//! `x86.sbb_ri`：`sbb`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sbb`
#[mlir::op(
    "x86.sbb_ri",
    generic_only,
    mcfmt = "66 1D iw o16 | 66 81 /3 iw o16 (MI) | F0 66 81 /3 iw o16 (MI) | 66 83 /3 ib o16 (MI) | F0 66 83 /3 ib o16 (MI) | 1D id o32 | 81 /3 id o32 (MI) | F0 81 /3 id o32 (MI) | 83 /3 ib o32 (MI) | F0 83 /3 ib o32 (MI) | REX.W 1D id | REX.W 81 /3 id (MI) | F0 REX.W 81 /3 id (MI) | REX.W 83 /3 ib (MI) | F0 REX.W 83 /3 ib (MI) | 1C ib | 80 /3 ib (MI) | F0 80 /3 ib (MI)",
    asmfmt = "sbb r16, imm16 | sbb r16, imm16 | lock sbb r16, imm16 | sbb r16, imm16 | lock sbb r16, imm16 | sbb r32, imm32 | sbb r32, imm32 | lock sbb r32, imm32 | sbb r32, imm32 | lock sbb r32, imm32 | sbb r64, imm64 | sbb r64, imm64 | lock sbb r64, imm64 | sbb r64, imm64 | lock sbb r64, imm64 | sbb r8, imm8 | sbb r8, imm8 | lock sbb r8, imm8",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct SbbRi {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Tied, Role::Imm];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for SbbRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.flags], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.sbb_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.sbb_ri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
