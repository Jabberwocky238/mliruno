//! `x86.ctestf_mi`：`ctestf`（内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `ctestf`
#[mlir::op(
    "x86.ctestf_mi",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.SC11 F7 /0 iw | EVEX.128.MAP4.W0.SC11 F7 /0 id | EVEX.128.MAP4.W1.SC11 F7 /0 id | EVEX.128.MAP4.W0.SC11 F6 /0 ib",
    asmfmt = "ctestf {dfv} m16, imm16 | ctestf {dfv} m32, imm32 | ctestf {dfv} m64, imm64 | ctestf {dfv} m8, imm8",
    op_en = "MI",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CtestfMi {
    /// 读的条件标志
    pub flags: ValueId,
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
    /// 立即数
    #[attr]
    pub imm: i64,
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

const ROLES: &[Role] = &[Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CtestfMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.flags], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, imm: self.imm, dfv: Some(self.dfv), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ctestf_mi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ctestf_mi")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, imm: v.imm, dfv: v.dfv.unwrap_or(0), enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
