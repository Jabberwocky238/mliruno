use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.intr.dbg.declare",
    format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $addr `:` qualified(type($addr)) attr-dict",
    traits(LLVM_AnyPointer(addr))
)]
pub struct DbgDeclareOp {
    pub addr: ValueId,
    #[name = "varInfo"]
    #[attr(dialect = "llvm.di_local_variable")]
    pub var_info: Attribute<'static>,
    #[name = "locationExpr"]
    #[attr(dialect = "llvm.di_expression", default = "<>")]
    pub location_expr: Option<Attribute<'static>>,
}
