//! `x86.sldt_r`：`sldt`（寄存器；16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sldt`
#[mlir::op(
    "x86.sldt_r",
    generic_only,
    mcfmt = "w16: 66 0F 00 /0 o16 | w32: 0F 00 /0 o32 | w64: REX.W 0F 00 /0",
    asmfmt = "sldt r16 | sldt r32 | sldt r64",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct SldtR {
    /// 第 1 个操作数（读；只在部分写的宽度读旧值）
    pub src1: Option<ValueId>,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W16 => Some((&[Role::Tied], Flags { read: false, write: false, uses: &[], defs: &[], kwb: false })),
        OpWidth::W32 => Some((&[Role::Def], Flags { read: false, write: false, uses: &[], defs: &[], kwb: false })),
        OpWidth::W64 => Some((&[Role::Def], Flags { read: false, write: false, uses: &[], defs: &[], kwb: false })),
        _ => None,
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for SldtR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.sldt_r：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W16 => (vec![self.dst.to_type()], vec![self.src1.unwrap_or_default()]),
            OpWidth::W32 => (vec![self.dst.to_type()], vec![]),
            OpWidth::W64 => (vec![self.dst.to_type()], vec![]),
            _ => (vec![], vec![]),
        };
        let v = Vals { defs, uses, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.sldt_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.sldt_r：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.sldt_r")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W16 => Self { src1: u.next(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W32 => Self { enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W64 => Self { enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            _ => Self::default(),
        })
    }
}
