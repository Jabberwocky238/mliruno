//! `x86.test_ri`：`test`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags};
use super::super::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use super::super::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `test`
#[mlir::op(
    "x86.test_ri",
    generic_only,
    mcfmt = "66 A9 iw o16 | 66 F7 /0 iw o16 (MI) | A9 id o32 | F7 /0 id o32 (MI) | REX.W A9 id | REX.W F7 /0 id (MI) | A8 ib | F6 /0 ib (MI)",
    asmfmt = "test r16, imm16 | test r16, imm16 | test r32, imm32 | test r32, imm32 | test r64, imm64 | test r64, imm64 | test r8, imm8 | test r8, imm8",
    op_en = "FI"
)]
#[derive(PartialEq)]
pub struct TestRi {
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

impl<'a> SdmInsn<'a> for TestRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1], imm: self.imm, enc: self.enc, width: self.width, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.test_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.test_ri")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
