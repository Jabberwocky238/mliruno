//! `x86.or_ri`：`or`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `or`
#[mlir::op(
    "x86.or_ri",
    generic_only,
    mcfmt = "66 0D iw o16 | 66 81 /1 iw o16 (MI) | F0 66 81 /1 iw o16 (MI) | 66 83 /1 ib o16 (MI) | F0 66 83 /1 ib o16 (MI) | 0D id o32 | 81 /1 id o32 (MI) | F0 81 /1 id o32 (MI) | 83 /1 ib o32 (MI) | F0 83 /1 ib o32 (MI) | REX.W 0D id | REX.W 81 /1 id (MI) | F0 REX.W 81 /1 id (MI) | REX.W 83 /1 ib (MI) | F0 REX.W 83 /1 ib (MI) | 0C ib | 80 /1 ib (MI) | F0 80 /1 ib (MI)",
    asmfmt = "or r16, imm16 | or r16, imm16 | lock or r16, imm16 | or r16, imm16 | lock or r16, imm16 | or r32, imm32 | or r32, imm32 | lock or r32, imm32 | or r32, imm32 | lock or r32, imm32 | or r64, imm64 | or r64, imm64 | lock or r64, imm64 | or r64, imm64 | lock or r64, imm64 | or r8, imm8 | or r8, imm8 | lock or r8, imm8",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct OrRi {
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
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Tied, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for OrRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.or_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.or_ri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
