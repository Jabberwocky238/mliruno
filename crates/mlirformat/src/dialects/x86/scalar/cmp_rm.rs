//! `x86.cmp_rm`：`cmp`（寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, OpWidth, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmp`
#[mlir::op(
    "x86.cmp_rm",
    generic_only,
    mcfmt = "w16: 66 3B /r o16 | w32: 3B /r o32 | w64: REX.W 3B /r | w8: 3A /r",
    asmfmt = "cmp r16, m16 | cmp r32, m32 | cmp r64, m64 | cmp r8, m8",
    op_en = "RM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpRm {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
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
    /// 操作宽度（比较 / 测试 / 写内存没有结果寄存器定宽度）：读的通用寄存器按这个宽度取；必须给，`None` 编码时报错（不按值的类型猜）
    #[attr]
    pub width: Option<OpWidth>,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CmpRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let Some(width) = self.width else { return Err(PrintError::new("x86.cmp_rm：没给操作宽度 width")) };
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, width: Some(width), group: width.bits(), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cmp_rm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        const ROW_WIDTH: &[OpWidth] = &[OpWidth::W16, OpWidth::W32, OpWidth::W64, OpWidth::W8];
        let width = ROW_WIDTH.get(d.row).copied();
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cmp_rm")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, width, eflags: Eflags, ..Self::default() })
    }
}
