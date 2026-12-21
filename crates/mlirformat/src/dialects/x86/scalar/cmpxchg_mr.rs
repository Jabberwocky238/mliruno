//! `x86.cmpxchg_mr`：`cmpxchg`（内存、寄存器；8 / 16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmpxchg`
#[mlir::op(
    "x86.cmpxchg_mr",
    generic_only,
    mcfmt = "w8: 0F B0 /r | w8: F0 0F B0 /r | w16: 66 0F B1 /r o16 | w16: F0 66 0F B1 /r o16 | w32: 0F B1 /r o32 | w32: F0 0F B1 /r o32 | w64: REX.W 0F B1 /r | w64: F0 REX.W 0F B1 /r",
    asmfmt = "cmpxchg m8, r8 | lock cmpxchg m8, r8 | cmpxchg m16, r16 | lock cmpxchg m16, r16 | cmpxchg m32, r32 | lock cmpxchg m32, r32 | cmpxchg m64, r64 | lock cmpxchg m64, r64",
    op_en = "MR",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpxchgMr {
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `rax`（按宽度取低位）
    pub rax: ValueId,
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
    /// 操作宽度（8 / 16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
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
        OpWidth::W8 => Some((&[Role::Mem, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(8), 0)], defs: &[(Opnd::R(8), 0)], kwb: false })),
        OpWidth::W16 => Some((&[Role::Mem, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0)], kwb: false })),
        OpWidth::W32 => Some((&[Role::Mem, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(32), 0)], defs: &[(Opnd::R(32), 0)], kwb: false })),
        OpWidth::W64 => Some((&[Role::Mem, Role::Use], Flags { read: false, write: true, uses: &[(Opnd::R(64), 0)], defs: &[(Opnd::R(64), 0)], kwb: false })),
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W8, OpWidth::W16, OpWidth::W16, OpWidth::W32, OpWidth::W32, OpWidth::W64, OpWidth::W64];

impl<'a> SdmInsn<'a> for CmpxchgMr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.cmpxchg_mr：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![self.rax_out.to_type(), self.eflags.to_type()], vec![self.src2, self.rax]),
            OpWidth::W16 => (vec![self.rax_out.to_type(), self.eflags.to_type()], vec![self.src2, self.rax]),
            OpWidth::W32 => (vec![self.rax_out.to_type(), self.eflags.to_type()], vec![self.src2, self.rax]),
            OpWidth::W64 => (vec![self.rax_out.to_type(), self.eflags.to_type()], vec![self.src2, self.rax]),
        };
        let v = Vals { defs, uses, mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.cmpxchg_mr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.cmpxchg_mr：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.cmpxchg_mr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W8 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W16 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W32 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W64 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
        })
    }
}
