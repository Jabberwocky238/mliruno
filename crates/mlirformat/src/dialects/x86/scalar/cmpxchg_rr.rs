//! `x86.cmpxchg_rr`：`cmpxchg`（寄存器、寄存器；8 / 16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmpxchg`
#[mlir::op(
    "x86.cmpxchg_rr",
    generic_only,
    mcfmt = "w8: 0F B0 /r | w8: F0 0F B0 /r | w16: 66 0F B1 /r o16 | w16: F0 66 0F B1 /r o16 | w32: 0F B1 /r o32 | w32: F0 0F B1 /r o32 | w64: REX.W 0F B1 /r | w64: F0 REX.W 0F B1 /r",
    asmfmt = "cmpxchg r8, r8 | lock cmpxchg r8, r8 | cmpxchg r16, r16 | lock cmpxchg r16, r16 | cmpxchg r32, r32 | lock cmpxchg r32, r32 | cmpxchg r64, r64 | lock cmpxchg r64, r64",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct CmpxchgRr {
    /// 第 1 个操作数（读；只在部分写的宽度读旧值）
    pub src1: Option<ValueId>,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `rax`（按宽度取低位）
    pub rax: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（8 / 16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W8 => Some((&[Role::Tied, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(8), 0)], defs: &[(Opnd::R(8), 0)], kwb: false })),
        OpWidth::W16 => Some((&[Role::Tied, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0)], kwb: false })),
        OpWidth::W32 => Some((&[Role::Def, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(32), 0)], defs: &[(Opnd::R(32), 0)], kwb: false })),
        OpWidth::W64 => Some((&[Role::Def, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(64), 0)], defs: &[(Opnd::R(64), 0)], kwb: false })),
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W8, OpWidth::W16, OpWidth::W16, OpWidth::W32, OpWidth::W32, OpWidth::W64, OpWidth::W64];

impl<'a> SdmInsn<'a> for CmpxchgRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.cmpxchg_rr：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![self.dst.to_type(), self.rax_out.to_type(), self.eflags.to_type()], vec![self.src1.unwrap_or_default(), self.src2, self.rax]),
            OpWidth::W16 => (vec![self.dst.to_type(), self.rax_out.to_type(), self.eflags.to_type()], vec![self.src1.unwrap_or_default(), self.src2, self.rax]),
            OpWidth::W32 => (vec![self.dst.to_type(), self.rax_out.to_type(), self.eflags.to_type()], vec![self.src2, self.rax]),
            OpWidth::W64 => (vec![self.dst.to_type(), self.rax_out.to_type(), self.eflags.to_type()], vec![self.src2, self.rax]),
        };
        let v = Vals { defs, uses, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.cmpxchg_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.cmpxchg_rr：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.cmpxchg_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W8 => Self { src1: u.next(), src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W16 => Self { src1: u.next(), src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W32 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W64 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
        })
    }
}
