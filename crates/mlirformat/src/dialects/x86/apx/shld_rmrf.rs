//! `x86.shld_rmrf`：`shld`（寄存器、内存、寄存器、写死的操作数；16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `shld`
#[mlir::op(
    "x86.shld_rmrf",
    generic_only,
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND A5 /r | w32: EVEX.128.MAP4.W0.ND A5 /r | w64: EVEX.128.MAP4.W1.ND A5 /r",
    asmfmt = "shld r16, m16, r16, <cl> | shld r32, m32, r32, <cl> | shld r64, m64, r64, <cl>",
    op_en = "VMRF",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldRmrf {
    /// 第 1 个操作数（读；只在部分写的宽度读旧值）
    pub src1: Option<ValueId>,
    /// 第 3 个操作数（读）
    pub src3: ValueId,
    /// 隐式读的 `rcx`（按宽度取低位）
    pub rcx: ValueId,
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
    /// 操作宽度（16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W16 => Some((&[Role::Tied, Role::Mem, Role::Use, Role::Fixed], Flags { read: false, write: true, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false })),
        OpWidth::W32 => Some((&[Role::Def, Role::Mem, Role::Use, Role::Fixed], Flags { read: false, write: true, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false })),
        OpWidth::W64 => Some((&[Role::Def, Role::Mem, Role::Use, Role::Fixed], Flags { read: false, write: true, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false })),
        _ => None,
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for ShldRmrf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.shld_rmrf：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W16 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src1.unwrap_or_default(), self.src3, self.rcx]),
            OpWidth::W32 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src3, self.rcx]),
            OpWidth::W64 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src3, self.rcx]),
            _ => (vec![], vec![]),
        };
        let v = Vals { defs, uses, mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.shld_rmrf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.shld_rmrf：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.shld_rmrf")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W16 => Self { src1: u.next(), src3: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W32 => Self { src3: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W64 => Self { src3: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            _ => Self::default(),
        })
    }
}
