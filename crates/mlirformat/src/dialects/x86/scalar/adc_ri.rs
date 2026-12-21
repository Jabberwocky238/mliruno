//! `x86.adc_ri`：`adc`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `adc`
#[mlir::op(
    "x86.adc_ri",
    generic_only,
    mcfmt = "66 15 iw o16 | 66 81 /2 iw o16 (MI) | F0 66 81 /2 iw o16 (MI) | 66 83 /2 ib o16 (MI) | F0 66 83 /2 ib o16 (MI) | 15 id o32 | 81 /2 id o32 (MI) | F0 81 /2 id o32 (MI) | 83 /2 ib o32 (MI) | F0 83 /2 ib o32 (MI) | REX.W 15 id | REX.W 81 /2 id (MI) | F0 REX.W 81 /2 id (MI) | REX.W 83 /2 ib (MI) | F0 REX.W 83 /2 ib (MI) | 14 ib | 80 /2 ib (MI) | F0 80 /2 ib (MI)",
    asmfmt = "adc r16, imm16 | adc r16, imm16 | lock adc r16, imm16 | adc r16, imm16 | lock adc r16, imm16 | adc r32, imm32 | adc r32, imm32 | lock adc r32, imm32 | adc r32, imm32 | lock adc r32, imm32 | adc r64, imm64 | adc r64, imm64 | lock adc r64, imm64 | adc r64, imm64 | lock adc r64, imm64 | adc r8, imm8 | adc r8, imm8 | lock adc r8, imm8",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct AdcRi {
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

impl<'a> SdmInsn<'a> for AdcRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.flags], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.adc_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.adc_ri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
