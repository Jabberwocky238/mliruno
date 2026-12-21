//! `x86.movabs_fm`：`movabs`（写死的操作数、内存；8 / 16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `movabs`
#[mlir::op(
    "x86.movabs_fm",
    generic_only,
    mcfmt = "w8: A0 io | w16: 66 A1 io o16 | w32: A1 io o32 | w64: REX.W A1 io",
    asmfmt = "movabs <al>, m8 | movabs <ax>, m16 | movabs <eax>, m32 | movabs <rax>, m64",
    op_en = "FA",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovabsFm {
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
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W8 => Some((&[Role::Fixed, Role::Mem], Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(8), 0)], kwb: false })),
        OpWidth::W16 => Some((&[Role::Fixed, Role::Mem], Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(16), 0)], kwb: false })),
        OpWidth::W32 => Some((&[Role::Fixed, Role::Mem], Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(32), 0)], kwb: false })),
        OpWidth::W64 => Some((&[Role::Fixed, Role::Mem], Flags { read: false, write: false, uses: &[], defs: &[(Opnd::R(64), 0)], kwb: false })),
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for MovabsFm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.movabs_fm：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![self.rax_out.to_type()], vec![]),
            OpWidth::W16 => (vec![self.rax_out.to_type()], vec![]),
            OpWidth::W32 => (vec![self.rax_out.to_type()], vec![]),
            OpWidth::W64 => (vec![self.rax_out.to_type()], vec![]),
        };
        let v = Vals { defs, uses, mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.movabs_fm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.movabs_fm：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.movabs_fm")?;
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W8 => Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W16 => Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W32 => Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W64 => Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
        })
    }
}
