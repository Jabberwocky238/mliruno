//! `x86.ccmple_rm`：`ccmple`（寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `ccmple`
#[mlir::op(
    "x86.ccmple_rm",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.SC14 3B /r | EVEX.128.MAP4.W0.SC14 3B /r | EVEX.128.MAP4.W1.SC14 3B /r | EVEX.128.MAP4.W0.SC14 3A /r",
    asmfmt = "ccmple {dfv} r16, m16 | ccmple {dfv} r32, m32 | ccmple {dfv} r64, m64 | ccmple {dfv} r8, m8",
    op_en = "RM",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CcmpleRm {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 条件不成立时写的标志 `{dfv=..}`：OF SF ZF CF 依次第 3..0 位
    #[attr]
    pub dfv: u8,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Mem];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CcmpleRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.flags], mem: Mem::of(self.base, self.index, &self.addr), dfv: Some(self.dfv), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ccmple_rm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ccmple_rm")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), dfv: v.dfv.unwrap_or(0), enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
