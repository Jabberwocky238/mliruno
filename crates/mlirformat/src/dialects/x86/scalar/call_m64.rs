//! `x86.call_m64`：`call`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use alloc::vec::Vec;

use mlircontext::{Ty, ValueId};

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `call`
#[mlir::op(
    "x86.call_m64",
    generic_only,
    mcfmt = "FF /2 | 3E FF /2",
    asmfmt = "call m64 | notrack call m64",
    op_en = "M",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CallM64 {
    /// 隐式读的 `rsp`
    pub rsp: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 4)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CallM64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.rsp], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.call_m64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.call_m64")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { rsp: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, ..Self::default() })
    }
}
