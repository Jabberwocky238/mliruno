#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.tune.alternatives`: Represents a choice among its regions, i.e. sub-schedules
///
/// This op represents a choice over which of its regions is to be used.
///
/// When `selected_region` is provided, the semantics are that this op is to be
/// substituted for by the selected region, meaning the region's results become
/// the results of this op. Without a provided `selected_region`, the semantics
/// are that this non-deterministic choice is yet to be resolved -- which in
/// terms of the op's interpreted semantics is a failure.
///
/// The `selected_region` argument is either an `IntegerAttr` or a param holding
/// an `IntegerAttr`, which should provide a valid zero-based index with respect
/// to the number of alternatives, i.e. regions.
#[mlir::op("transform.tune.alternatives", format = "`<` $name `>` (`selected_region` `=` custom<AlternativesOpSelectedRegion>( $selected_region_attr, $selected_region_param)^)? attr-dict-with-keyword (`:` type($selected_region_param)^)? (`->` type($results)^)? $alternatives", results(results))]
pub struct TuneAlternativesOp<'a> {
    #[slot(selected_region_param_ty)]
    pub selected_region_param: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub selected_region_attr: Option<Attribute<'a>>,
    pub alternatives: Vec<RegionId>,
    pub selected_region_param_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
