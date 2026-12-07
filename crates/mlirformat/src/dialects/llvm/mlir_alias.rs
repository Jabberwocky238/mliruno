use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.mlir.alias",
    generic_only,
    traits(IsIsolatedFromAbove, SingleBlock)
)]
pub struct AliasOp {
    pub alias_type: Attribute<'static>,
    pub sym_name: Attribute<'static>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'static>,
    pub dso_local: bool,
    pub thread_local_: bool,
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(default = "0")]
    pub visibility_: Option<Visibility>,
    pub initializer: RegionId,
}
