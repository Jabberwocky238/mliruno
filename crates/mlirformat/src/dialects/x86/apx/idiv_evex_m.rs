//! `x86.idiv_evex_m`：`idiv`（内存；8 / 16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::{Ty, ValueId};

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `idiv`
#[mlir::op(
    "x86.idiv_evex_m",
    generic_only,
    mcfmt = "w8: EVEX.128.MAP4.W0 F6 /7 | w16: EVEX.128.66.MAP4.W0 F7 /7 | w32: EVEX.128.MAP4.W0 F7 /7 | w64: EVEX.128.MAP4.W1 F7 /7",
    asmfmt = "{evex} idiv m8 | {evex} idiv m16 | {evex} idiv m32 | {evex} idiv m64",
    op_en = "M",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IdivEvexM {
    /// 隐式读的 `rax`（按宽度取低位）
    pub rax: ValueId,
    /// 隐式读的 `rdx`（按宽度取低位；只在部分宽度）
    pub rdx: Option<ValueId>,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 内存宽度（字节；0：由寄存器定）
    #[attr]
    pub msize: u16,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（8 / 16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 隐式写的 `rdx`（只在部分宽度；类型是那个宽度的 `Gpr`）
    #[dtype]
    pub rdx_out: Option<Ty>,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W8 => Some((&[Role::Mem], Flags { read: false, write: true, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0)], kwb: false })),
        OpWidth::W16 => Some((&[Role::Mem], Flags { read: false, write: true, uses: &[(Opnd::R(16), 0), (Opnd::R(16), 2)], defs: &[(Opnd::R(16), 0), (Opnd::R(16), 2)], kwb: false })),
        OpWidth::W32 => Some((&[Role::Mem], Flags { read: false, write: true, uses: &[(Opnd::R(32), 0), (Opnd::R(32), 2)], defs: &[(Opnd::R(32), 0), (Opnd::R(32), 2)], kwb: false })),
        OpWidth::W64 => Some((&[Role::Mem], Flags { read: false, write: true, uses: &[(Opnd::R(64), 0), (Opnd::R(64), 2)], defs: &[(Opnd::R(64), 0), (Opnd::R(64), 2)], kwb: false })),
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for IdivEvexM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.idiv_evex_m：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![self.rax_out.to_type(), self.eflags.to_type()], vec![self.rax]),
            OpWidth::W16 => (vec![self.rax_out.to_type(), self.rdx_out.map_or_else(|| Gpr::default().to_type(), |x| ssa.interners().legacy_type(x).clone()), self.eflags.to_type()], vec![self.rax, self.rdx.unwrap_or_default()]),
            OpWidth::W32 => (vec![self.rax_out.to_type(), self.rdx_out.map_or_else(|| Gpr::default().to_type(), |x| ssa.interners().legacy_type(x).clone()), self.eflags.to_type()], vec![self.rax, self.rdx.unwrap_or_default()]),
            OpWidth::W64 => (vec![self.rax_out.to_type(), self.rdx_out.map_or_else(|| Gpr::default().to_type(), |x| ssa.interners().legacy_type(x).clone()), self.eflags.to_type()], vec![self.rax, self.rdx.unwrap_or_default()]),
        };
        let v = Vals { defs, uses, mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.idiv_evex_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.idiv_evex_m：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.idiv_evex_m")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W8 => Self { rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W16 => Self { rax: u.next().unwrap_or_default(), rdx: u.next(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdx_out: t.next().map(|x| ssa.interners().legacy_ty(x)), eflags: Eflags, ..Self::default() },
            OpWidth::W32 => Self { rax: u.next().unwrap_or_default(), rdx: u.next(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdx_out: t.next().map(|x| ssa.interners().legacy_ty(x)), eflags: Eflags, ..Self::default() },
            OpWidth::W64 => Self { rax: u.next().unwrap_or_default(), rdx: u.next(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdx_out: t.next().map(|x| ssa.interners().legacy_ty(x)), eflags: Eflags, ..Self::default() },
        })
    }
}
