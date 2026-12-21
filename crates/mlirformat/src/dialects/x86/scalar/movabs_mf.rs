//! `x86.movabs_mf`：`movabs`（内存、写死的操作数；8 / 16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `movabs`
#[mlir::op(
    "x86.movabs_mf",
    generic_only,
    mcfmt = "w8: A2 io | w16: 66 A3 io o16 | w32: A3 io o32 | w64: REX.W A3 io",
    asmfmt = "movabs m8, <al> | movabs m16, <ax> | movabs m32, <eax> | movabs m64, <rax>",
    op_en = "AF",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovabsMf {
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
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W8 => Some((&[Role::Mem, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(8), 0)], defs: &[], kwb: false })),
        OpWidth::W16 => Some((&[Role::Mem, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(16), 0)], defs: &[], kwb: false })),
        OpWidth::W32 => Some((&[Role::Mem, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(32), 0)], defs: &[], kwb: false })),
        OpWidth::W64 => Some((&[Role::Mem, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(64), 0)], defs: &[], kwb: false })),
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for MovabsMf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.movabs_mf：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![], vec![self.rax]),
            OpWidth::W16 => (vec![], vec![self.rax]),
            OpWidth::W32 => (vec![], vec![self.rax]),
            OpWidth::W64 => (vec![], vec![self.rax]),
        };
        let v = Vals { defs, uses, mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.movabs_mf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.movabs_mf：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.movabs_mf")?;
        let mut u = v.uses.iter().copied();
        Ok(match w {
            OpWidth::W8 => Self { rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, ..Self::default() },
            OpWidth::W16 => Self { rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, ..Self::default() },
            OpWidth::W32 => Self { rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, ..Self::default() },
            OpWidth::W64 => Self { rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width: w, ..Self::default() },
        })
    }
}
