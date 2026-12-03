#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::{mlir, Attribute, BlockId, RegionId, Str, Type, ValueId, __Vec as Vec};

#[mlir::op("scf.condition", format = "`(` $condition `)` attr-dict ($args^ `:` type($args))?")]
pub struct ConditionOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
}

#[mlir::op("scf.execute_region", results(result))]
pub struct ExecuteRegionOp<'a> {
    pub no_inline: bool,
    pub region: RegionId,
    pub result: Vec<Type<'a>>,
}

#[mlir::op("scf.for", results(results))]
pub struct ForOp<'a> {
    #[slot(lower_bound_ty, name = "lowerBound")]
    pub lower_bound: ValueId,
    #[slot(lower_bound_ty, name = "upperBound")]
    pub upper_bound: ValueId,
    #[slot(lower_bound_ty)]
    pub step: ValueId,
    #[slot(init_args_ty, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "unsignedCmp")]
    pub unsigned_cmp: bool,
    pub region: RegionId,
    pub lower_bound_ty: Type<'a>,
    pub init_args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("scf.forall", results(results))]
pub struct ForallOp<'a> {
    #[slot(dynamic_lower_bound_ty, name = "dynamicLowerBound")]
    pub dynamic_lower_bound: Vec<ValueId>,
    #[slot(dynamic_upper_bound_ty, name = "dynamicUpperBound")]
    pub dynamic_upper_bound: Vec<ValueId>,
    #[slot(dynamic_step_ty, name = "dynamicStep")]
    pub dynamic_step: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "staticLowerBound", dense = "i64")]
    pub static_lower_bound: Attribute<'a>,
    #[attr(name = "staticUpperBound", dense = "i64")]
    pub static_upper_bound: Attribute<'a>,
    #[attr(name = "staticStep", dense = "i64")]
    pub static_step: Attribute<'a>,
    pub mapping: Option<Attribute<'a>>,
    pub region: RegionId,
    #[dtype(is = index)]
    pub dynamic_lower_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_upper_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_step_ty: Type<'a>,
    pub outputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("scf.if", results(results))]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("scf.forall.in_parallel")]
pub struct InParallelOp<'a> {
    pub region: RegionId,
}

#[mlir::op("scf.index_switch", results(results))]
pub struct IndexSwitchOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: Attribute<'a>,
    #[region(name = "defaultRegion")]
    pub default_region: RegionId,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("scf.parallel", results(results))]
pub struct ParallelOp<'a> {
    #[slot(lower_bound_ty, name = "lowerBound")]
    pub lower_bound: Vec<ValueId>,
    #[slot(upper_bound_ty, name = "upperBound")]
    pub upper_bound: Vec<ValueId>,
    #[slot(step_ty)]
    pub step: Vec<ValueId>,
    #[slot(init_vals_ty, name = "initVals")]
    pub init_vals: Vec<ValueId>,
    pub region: RegionId,
    #[dtype(is = index)]
    pub lower_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub upper_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub step_ty: Type<'a>,
    pub init_vals_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("scf.reduce", format = "(`(` $operands^ `:` type($operands) `)`)? $reductions attr-dict")]
pub struct ReduceOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub reductions: Vec<RegionId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[mlir::op("scf.reduce.return", format = "$result attr-dict `:` type($result)")]
pub struct ReduceReturnOp<'a> {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'a>,
}

#[mlir::op("scf.while", results(results))]
pub struct WhileOp<'a> {
    #[slot(inits_ty)]
    pub inits: Vec<ValueId>,
    pub before: RegionId,
    pub after: RegionId,
    pub inits_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op("scf.yield", format = "attr-dict ($results^ `:` type($results))?")]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}

#[mlir::dialect(
    "scf",
    ops = [ConditionOp, ExecuteRegionOp, ForOp, ForallOp, IfOp, InParallelOp, IndexSwitchOp, ParallelOp, ReduceOp, ReduceReturnOp, WhileOp, YieldOp],
    dependents = ["arith"]
)]
pub struct ScfDialect;
