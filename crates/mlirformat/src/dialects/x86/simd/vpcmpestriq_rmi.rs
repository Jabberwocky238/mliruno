//! `x86.vpcmpestriq_rmi`：`vpcmpestriq`（寄存器、内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpcmpestriq`
#[mlir::op(
    "x86.vpcmpestriq_rmi",
    generic_only,
    mcfmt = "VEX.128.66.0F3A.W1 61 /r ib",
    asmfmt = "vpcmpestriq xmm1, m128, imm8",
    op_en = "RMI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmpestriqRmi {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 隐式读的 `rdx`
    pub rdx: ValueId,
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
    /// 隐式写的 `ecx`
    #[dtype]
    pub ecx_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 0), (Opnd::R(64), 2)], defs: &[(Opnd::R(32), 1)], kwb: false };

impl<'a> SdmInsn<'a> for VpcmpestriqRmi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ecx_out.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.rax, self.rdx], mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpcmpestriq_rmi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpcmpestriq_rmi")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), rdx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, ecx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
