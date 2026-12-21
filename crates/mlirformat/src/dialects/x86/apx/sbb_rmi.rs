//! `x86.sbb_rmi`：`sbb`（寄存器、内存、立即数；8 / 16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sbb`
#[mlir::op(
    "x86.sbb_rmi",
    generic_only,
    mcfmt = "w8: EVEX.128.MAP4.W0.ND 80 /3 ib | w16: EVEX.128.66.MAP4.W0.ND 83 /3 ib | w16: EVEX.128.66.MAP4.W0.ND 81 /3 iw | w32: EVEX.128.MAP4.W0.ND 83 /3 ib | w32: EVEX.128.MAP4.W0.ND 81 /3 id | w64: EVEX.128.MAP4.W1.ND 81 /3 id | w64: EVEX.128.MAP4.W1.ND 83 /3 ib",
    asmfmt = "sbb r8, m8, imm8 | sbb r16, m16, imm16 | sbb r16, m16, imm16 | sbb r32, m32, imm32 | sbb r32, m32, imm32 | sbb r64, m64, imm64 | sbb r64, m64, imm64",
    op_en = "VMI",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbRmi {
    /// 第 1 个操作数（读；只在部分写的宽度读旧值）
    pub src1: Option<ValueId>,
    /// 读的条件标志
    pub flags: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（8 / 16 / 32 / 64 位）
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
        OpWidth::W8 => Some((&[Role::Tied, Role::Mem, Role::Imm], Flags { read: true, write: true, uses: &[], defs: &[], kwb: false })),
        OpWidth::W16 => Some((&[Role::Tied, Role::Mem, Role::Imm], Flags { read: true, write: true, uses: &[], defs: &[], kwb: false })),
        OpWidth::W32 => Some((&[Role::Def, Role::Mem, Role::Imm], Flags { read: true, write: true, uses: &[], defs: &[], kwb: false })),
        OpWidth::W64 => Some((&[Role::Def, Role::Mem, Role::Imm], Flags { read: true, write: true, uses: &[], defs: &[], kwb: false })),
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W16, OpWidth::W16, OpWidth::W32, OpWidth::W32, OpWidth::W64, OpWidth::W64];

impl<'a> SdmInsn<'a> for SbbRmi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.sbb_rmi：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src1.unwrap_or_default(), self.flags]),
            OpWidth::W16 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.src1.unwrap_or_default(), self.flags]),
            OpWidth::W32 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.flags]),
            OpWidth::W64 => (vec![self.dst.to_type(), self.eflags.to_type()], vec![self.flags]),
        };
        let v = Vals { defs, uses, mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.sbb_rmi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.sbb_rmi：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.sbb_rmi")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W8 => Self { src1: u.next(), flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W16 => Self { src1: u.next(), flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W32 => Self { flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
            OpWidth::W64 => Self { flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() },
        })
    }
}
