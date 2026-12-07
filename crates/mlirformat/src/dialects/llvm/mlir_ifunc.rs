use super::*;

#[mlir::op(
    "llvm.mlir.ifunc",
    generic_only,
    traits(IsIsolatedFromAbove)
)]
pub struct IFuncOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub i_func_type: Attribute<'static>,
    pub resolver: Attribute<'static>,
    pub resolver_type: Attribute<'static>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'static>,
    pub dso_local: bool,
    #[attr(int = "i32", default = "0")]
    pub address_space: Option<Attribute<'static>>,
    #[attr(default = "0")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
}
