use mlircontext::ValueId;

use crate::dialects::aarch64::Gpr;
use crate::mlir;

/// `dynamic` 为真时隐式读 `flags`（同 riscv 浮点 op 的 `rm = dyn` 隐式读 `frm`）
#[mlir::op(
    "t.fsel",
    format = "$rn (`dyn` $dynamic^)? (`implicit` `(` $flags^ `)`)? attr-dict `:` type($rn) (`,` type($flags)^)? `->` type($rd)"
)]
pub struct Fsel {
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    pub dynamic: bool,
    #[dtype(reg = Nzcv, when = dynamic)]
    pub flags: Option<ValueId>,
    #[dtype]
    pub rd: Gpr,
}
