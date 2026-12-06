use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.call",
    results(result),
    traits(AttrSizedOperandSegments)
)]
pub struct CallOp {
    #[slot(callee_operands_ty)]
    pub callee_operands: Vec<ValueId>,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attribute<'static>>,
    pub callee: Option<Attribute<'static>>,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[attr(name = "CConv", dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'static>>,
    #[attr(name = "TailCallKind", dialect = "llvm.tailcallkind", default = "<none>")]
    pub tail_call_kind: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attribute<'static>>,
    pub convergent: bool,
    pub no_unwind: bool,
    pub will_return: bool,
    pub noreturn: bool,
    pub returns_twice: bool,
    pub hot: bool,
    pub cold: bool,
    pub noduplicate: bool,
    pub no_caller_saved_registers: bool,
    pub nocallback: bool,
    pub modular_format: Option<Attribute<'static>>,
    pub nobuiltins: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub allocsize: Option<Attribute<'static>>,
    pub optsize: bool,
    pub minsize: bool,
    pub builtin: bool,
    pub nobuiltin: bool,
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attribute<'static>>,
    pub trap_func_name: Option<Attribute<'static>>,
    pub default_func_attrs: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub no_inline: bool,
    pub always_inline: bool,
    pub inline_hint: bool,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub callee_operands_ty: Vec<Type<'static>>,
    pub op_bundle_operands_ty: Vec<Type<'static>>,
    pub result: Vec<Type<'static>>,
}
