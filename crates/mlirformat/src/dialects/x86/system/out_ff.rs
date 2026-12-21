//! `x86.out_ff`：`out`（写死的操作数、写死的操作数；8 / 16 / 32 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `out`
#[mlir::op(
    "x86.out_ff",
    generic_only,
    mcfmt = "w8: EE | w16: 66 EF o16 | w32: EF o32",
    asmfmt = "out <dx>, <al> | out <dx>, <ax> | out <dx>, <eax>",
    op_en = "FF"
)]
#[derive(PartialEq)]
pub struct OutFf {
    /// 隐式读的 `rdx`（按宽度取低位）
    pub rdx: ValueId,
    /// 隐式读的 `rax`（按宽度取低位）
    pub rax: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（8 / 16 / 32 位）
    #[attr]
    pub width: OpWidth,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W8 => Some((&[Role::Fixed, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(16), 2), (Opnd::R(8), 0)], defs: &[], kwb: false })),
        OpWidth::W16 => Some((&[Role::Fixed, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(16), 2), (Opnd::R(16), 0)], defs: &[], kwb: false })),
        OpWidth::W32 => Some((&[Role::Fixed, Role::Fixed], Flags { read: false, write: false, uses: &[(Opnd::R(16), 2), (Opnd::R(32), 0)], defs: &[], kwb: false })),
        _ => None,
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W8, OpWidth::W16, OpWidth::W32];

impl<'a> SdmInsn<'a> for OutFf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.out_ff：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W8 => (vec![], vec![self.rdx, self.rax]),
            OpWidth::W16 => (vec![], vec![self.rdx, self.rax]),
            OpWidth::W32 => (vec![], vec![self.rdx, self.rax]),
            _ => (vec![], vec![]),
        };
        let v = Vals { defs, uses, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.out_ff")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.out_ff：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.out_ff")?;
        let mut u = v.uses.iter().copied();
        Ok(match w {
            OpWidth::W8 => Self { rdx: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, ..Self::default() },
            OpWidth::W16 => Self { rdx: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, ..Self::default() },
            OpWidth::W32 => Self { rdx: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, ..Self::default() },
            _ => Self::default(),
        })
    }
}
