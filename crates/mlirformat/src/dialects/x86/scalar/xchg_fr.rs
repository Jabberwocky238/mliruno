//! `x86.xchg_fr`：`xchg`（写死的操作数、寄存器；16 / 32 / 64 位）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::format;
use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `xchg`
#[mlir::op(
    "x86.xchg_fr",
    generic_only,
    mcfmt = "w16: 66 90+rd o16 | w32: 90+rd o32 | w64: REX.W 90+rd",
    asmfmt = "xchg <ax>, r16 | xchg <eax>, r32 | xchg <rax>, r64",
    op_en = "FO"
)]
#[derive(PartialEq)]
pub struct XchgFr {
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `rax`（按宽度取低位）
    pub rax: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 操作宽度（16 / 32 / 64 位）
    #[attr]
    pub width: OpWidth,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
}

/// 各宽度的角色与隐式读写
fn spec(w: OpWidth) -> Option<(&'static [Role], Flags)> {
    match w {
        OpWidth::W16 => Some((&[Role::Fixed, Role::Tied], Flags { read: false, write: false, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0)], kwb: false })),
        OpWidth::W32 => Some((&[Role::Fixed, Role::Tied], Flags { read: false, write: false, uses: &[(Opnd::R(32), 0)], defs: &[(Opnd::R(32), 0)], kwb: false })),
        OpWidth::W64 => Some((&[Role::Fixed, Role::Tied], Flags { read: false, write: false, uses: &[(Opnd::R(64), 0)], defs: &[(Opnd::R(64), 0)], kwb: false })),
        _ => None,
    }
}

/// 各行（`mcfmt` 的次序）的宽度
const ROW_WIDTH: &[OpWidth] = &[OpWidth::W16, OpWidth::W32, OpWidth::W64];

impl<'a> SdmInsn<'a> for XchgFr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some((roles, flags)) = spec(self.width) else { return Err(PrintError::new(format!("x86.xchg_fr：没有 {} 位的形式", self.width.bits()))) };
        let (defs, uses) = match self.width {
            OpWidth::W16 => (vec![self.dst.to_type(), self.rax_out.to_type()], vec![self.src2, self.rax]),
            OpWidth::W32 => (vec![self.dst.to_type(), self.rax_out.to_type()], vec![self.src2, self.rax]),
            OpWidth::W64 => (vec![self.dst.to_type(), self.rax_out.to_type()], vec![self.src2, self.rax]),
            _ => (vec![], vec![]),
        };
        let v = Vals { defs, uses, enc: self.enc, group: self.width.bits(), ..Vals::default() };
        args(roles, flags, &v, ssa, "x86.xchg_fr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let w = ROW_WIDTH.get(d.row).copied().unwrap_or_default();
        let Some((roles, flags)) = spec(w) else { return Err(ParseError::new(0, format!("x86.xchg_fr：没有 {} 位的形式", w.bits()))) };
        let v = bind(&p.sdm_rows(), roles, flags, d, ssa, p, "x86.xchg_fr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(match w {
            OpWidth::W16 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W32 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            OpWidth::W64 => Self { src2: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), enc: v.enc, width: w, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() },
            _ => Self::default(),
        })
    }
}
