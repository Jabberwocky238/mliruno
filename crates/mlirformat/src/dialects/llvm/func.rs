use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.func", generic_only,
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove)
)]
pub struct LLVMFuncOp {
    pub sym_name: Attribute<'static>,
    pub sym_visibility: Option<Attribute<'static>>,
    pub function_type: Attribute<'static>,
    #[attr(dialect = "llvm.linkage", default = "<external>")]
    pub linkage: Option<Attribute<'static>>,
    pub dso_local: bool,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'static>>,
    pub comdat: Option<Attribute<'static>>,
    pub convergent: bool,
    pub personality: Option<Attribute<'static>>,
    #[name = "garbageCollector"]
    #[attr]
    pub garbage_collector: Option<Attribute<'static>>,
    pub passthrough: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.function_entry_count")]
    pub function_entry_count: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.memory_effects")]
    pub memory_effects: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "0")]
    pub visibility_: Option<Visibility>,
    pub arm_streaming: bool,
    pub arm_locally_streaming: bool,
    pub arm_streaming_compatible: bool,
    pub arm_new_za: bool,
    pub arm_in_za: bool,
    pub arm_out_za: bool,
    pub arm_inout_za: bool,
    pub arm_preserves_za: bool,
    pub section: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.vscale_range")]
    pub vscale_range: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.framePointerKind")]
    pub frame_pointer: Option<Attribute<'static>>,
    pub target_cpu: Option<Attribute<'static>>,
    pub tune_cpu: Option<Attribute<'static>>,
    pub reciprocal_estimates: Option<Attribute<'static>>,
    pub prefer_vector_width: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.target_features")]
    pub target_features: Option<Attribute<'static>>,
    pub no_signed_zeros_fp_math: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.denormal_fpenv")]
    pub denormal_fpenv: Option<Attribute<'static>>,
    pub fp_contract: Option<Attribute<'static>>,
    pub instrument_function_entry: Option<Attribute<'static>>,
    pub instrument_function_exit: Option<Attribute<'static>>,
    pub no_inline: bool,
    pub always_inline: bool,
    pub inline_hint: bool,
    pub no_unwind: bool,
    pub will_return: bool,
    pub noreturn: bool,
    pub optimize_none: bool,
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
    pub save_reg_params: bool,
    pub zero_call_used_regs: Option<Attribute<'static>>,
    pub default_func_attrs: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.vec_type_hint")]
    pub vec_type_hint: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub work_group_size_hint: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub reqd_work_group_size: Option<Attribute<'static>>,
    #[attr(int = "i32")]
    pub intel_reqd_sub_group_size: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.uwtableKind")]
    pub uwtable_kind: Option<Attribute<'static>>,
    pub use_sample_profile: Option<Attribute<'static>>,
    pub body: RegionId,
}
