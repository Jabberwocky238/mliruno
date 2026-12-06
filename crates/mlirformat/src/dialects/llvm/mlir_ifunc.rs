use super::*;

#[mlir::op(
    "llvm.mlir.ifunc",
    format = "custom<LLVMLinkage>($linkage) ($visibility_^)? ($unnamed_addr^)? $sym_name `:` $i_func_type `,` $resolver_type $resolver attr-dict",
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
    #[attr(int = "i64", default = "0")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64", default = "0")]
    pub visibility_: Option<Visibility>,
}
