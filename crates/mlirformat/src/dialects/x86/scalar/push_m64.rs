//! `x86.push_m64`：`push`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Gpr};
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `push`
#[mlir::op(
    "x86.push_m64",
    generic_only,
    mcfmt = "FF /6 o32",
    asmfmt = "push m64",
    op_en = "M",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PushM64 {
    /// 隐式读的 `rsp`
    pub rsp: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 隐式写的 `rsp`
    #[dtype]
    pub rsp_out: Gpr,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 4)], defs: &[(Opnd::R(64), 4)], kwb: false };

impl<'a> SdmInsn<'a> for PushM64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rsp_out.to_type()], uses: vec![self.rsp], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.push_m64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.push_m64")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rsp: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), rsp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
