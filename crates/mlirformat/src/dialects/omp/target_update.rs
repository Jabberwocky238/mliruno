#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.target_update`: target update construct
///
/// The target update directive makes the corresponding list items in the device
/// data environment consistent with their original list items, according to the
/// specified motion clauses. The target update construct is a stand-alone
/// directive.
///
/// The optional `if_expr` parameter specifies a boolean result of a conditional
/// check. If this value is 1 or is not provided then the target region runs on
/// a device, if it is 0 then the target region is executed on the host device.
///
/// We use `MapInfoOp` to model the motion clauses and their modifiers. Even
/// though the spec differentiates between map-types & map-type-modifiers vs.
/// motion-clauses & motion-modifiers, the motion clauses and their modifiers
/// are a subset of map types and their modifiers. The subset relation is
/// handled in during verification to make sure the restrictions for target
/// update are respected.
///
/// The `depend_kinds` and `depend_vars` arguments are variadic lists of values
/// that specify the dependencies of this particular task in relation to other
/// tasks.
///
/// The `depend_iterated_kinds` and `depend_iterated` arguments are variadic
/// lists of iterator-produced handles (from `omp.iterator`) that specify
/// dependencies expanded at runtime via an iterator modifier.
///
/// The optional `device` parameter specifies the device number for the target
/// region.
///
/// The optional `map_vars` maps data from the current task's data environment
/// to the device data environment.
///
/// The optional `map_iterated` holds iterator-produced handles (from
/// `omp.iterator`) whose bodies create `omp.map.info` ops, specifying
/// map entries expanded at runtime via an iterator modifier.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
#[mlir::op("omp.target_update", format = "oilist( `depend` `(` custom<DependVarList>($depend_vars, type($depend_vars), $depend_kinds, $depend_iterated, type($depend_iterated), $depend_iterated_kinds) `)` | `device` `(` $device `:` type($device) `)` | `if` `(` $if_expr `)` | `map_entries` `(` $map_vars `:` type($map_vars) `)` | `map_iterated` `(` $map_iterated `:` type($map_iterated) `)` | `nowait` $nowait ) attr-dict", traits(AttrSizedOperandSegments), ods("nowait" = C::Unit))]
pub struct TargetUpdateOp<'a> {
    #[slot(depend_vars_ty)]
    pub depend_vars: Vec<ValueId>,
    #[slot(depend_iterated_ty)]
    pub depend_iterated: Vec<ValueId>,
    #[slot(device_ty)]
    pub device: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(map_vars_ty)]
    pub map_vars: Vec<ValueId>,
    #[slot(map_iterated_ty)]
    pub map_iterated: Vec<ValueId>,
    pub depend_kinds: Option<Attribute<'a>>,
    pub depend_iterated_kinds: Option<Attribute<'a>>,
    pub nowait: bool,
    pub depend_vars_ty: Vec<Type<'a>>,
    pub depend_iterated_ty: Vec<Type<'a>>,
    pub device_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub map_vars_ty: Vec<Type<'a>>,
    pub map_iterated_ty: Vec<Type<'a>>,
}
