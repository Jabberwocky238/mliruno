//! `x86.cmp_ri`：`cmp`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags};
use super::super::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use super::super::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmp`
#[mlir::op(
    "x86.cmp_ri",
    generic_only,
    mcfmt = "66 3D iw o16 | 66 81 /7 iw o16 (MI) | 66 83 /7 ib o16 (MI) | 3D id o32 | 81 /7 id o32 (MI) | 83 /7 ib o32 (MI) | REX.W 3D id | REX.W 81 /7 id (MI) | REX.W 83 /7 ib (MI) | 3C ib | 80 /7 ib (MI)",
    asmfmt = "cmp r16, imm16 | cmp r16, imm16 | cmp r16, imm16 | cmp r32, imm32 | cmp r32, imm32 | cmp r32, imm32 | cmp r64, imm64 | cmp r64, imm64 | cmp r64, imm64 | cmp r8, imm8 | cmp r8, imm8",
    op_en = "FI"
)]
#[derive(PartialEq)]
pub struct CmpRi {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度：读的通用寄存器按这个宽度取（`None`：按操作数值的类型；比较 / 测试没有结果寄存器定宽度）
    #[attr]
    pub width: Option<OpWidth>,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CmpRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1], imm: self.imm, enc: self.enc, width: self.width, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cmp_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cmp_ri")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
