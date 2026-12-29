use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.intr.dbg.value",
    format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $value `:` qualified(type($value)) attr-dict",
    traits(LLVM_Type(value))
)]
pub struct DbgValueOp {
    pub value: ValueId,
    #[name = "varInfo"]
    pub var_info: DILocalVariable,
    #[name = "locationExpr"]
    #[attr(default = "<>")]
    pub location_expr: DIExpression,
}
