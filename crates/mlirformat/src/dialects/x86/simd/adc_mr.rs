//! `x86.adc_mr`：`adc`（内存、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags};
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use super::super::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `adc`
#[mlir::op(
    "x86.adc_mr",
    generic_only,
    mcfmt = "66 11 /r o16 | F0 66 11 /r o16 | 11 /r o32 | F0 11 /r o32 | REX.W 11 /r | F0 REX.W 11 /r | 10 /r | F0 10 /r",
    asmfmt = "adc m16, r16 | lock adc m16, r16 | adc m32, r32 | lock adc m32, r32 | adc m64, r64 | lock adc m64, r64 | adc m8, r8 | lock adc m8, r8",
    op_en = "MR",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcMr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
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

const ROLES: &[Role] = &[Role::Mem, Role::Use];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for AdcMr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.flags], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, width: self.width, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.adc_mr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.adc_mr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
