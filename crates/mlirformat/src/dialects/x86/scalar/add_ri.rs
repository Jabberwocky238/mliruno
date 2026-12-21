//! `x86.add_ri`：`add`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `add`
#[mlir::op(
    "x86.add_ri",
    generic_only,
    mcfmt = "66 05 iw o16 | 66 81 /0 iw o16 (MI) | F0 66 81 /0 iw o16 (MI) | 66 83 /0 ib o16 (MI) | F0 66 83 /0 ib o16 (MI) | 05 id o32 | 81 /0 id o32 (MI) | F0 81 /0 id o32 (MI) | 83 /0 ib o32 (MI) | F0 83 /0 ib o32 (MI) | REX.W 05 id | REX.W 81 /0 id (MI) | F0 REX.W 81 /0 id (MI) | REX.W 83 /0 ib (MI) | F0 REX.W 83 /0 ib (MI) | 04 ib | 80 /0 ib (MI) | F0 80 /0 ib (MI)",
    asmfmt = "add r16, imm16 | add r16, imm16 | lock add r16, imm16 | add r16, imm16 | lock add r16, imm16 | add r32, imm32 | add r32, imm32 | lock add r32, imm32 | add r32, imm32 | lock add r32, imm32 | add r64, imm64 | add r64, imm64 | lock add r64, imm64 | add r64, imm64 | lock add r64, imm64 | add r8, imm8 | add r8, imm8 | lock add r8, imm8",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct AddRi {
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

impl<'a> SdmInsn<'a> for AddRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.add_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.add_ri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
