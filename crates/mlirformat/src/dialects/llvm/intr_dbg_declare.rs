use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.intr.dbg.declare",
    format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $addr `:` qualified(type($addr)) attr-dict"
)]
pub struct DbgDeclareOp {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(name = "varInfo", dialect = "llvm.di_local_variable")]
    pub var_info: Attribute<'static>,
    #[attr(name = "locationExpr", dialect = "llvm.di_expression", default = "<>")]
    pub location_expr: Option<Attribute<'static>>,
    pub addr_ty: Type<'static>,
}
