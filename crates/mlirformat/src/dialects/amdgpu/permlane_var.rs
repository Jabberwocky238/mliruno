#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.permlane_var`: AMDGPU variable-selector permlane op (GFX12+)
///
/// High-level wrapper on `rocdl.permlane16.var` and `rocdl.permlanex16.var`
/// for per-lane variable-selector permutations within a wave32 subgroup.
///
/// Supports arbitrary int/float/vector types, which will be repacked to i32
/// and one or more ROCDL intrinsic calls during lowering.
///
/// - `cross = false`: intra-row permutation (each lane in a 16-lane row reads
///   from a lane in the same row, selected by `$selector`). Maps to
///   `rocdl.permlane16.var`.
/// - `cross = true`: cross-row permutation (each lane reads from the opposite
///   16-lane row, selected by `$selector`). Maps to `rocdl.permlanex16.var`.
///
/// `$selector` is an i32 VGPR providing the per-lane source-lane index.
///
/// Example:
/// ```mlir
/// %0 = amdgpu.permlane_var %src, %sel { cross = false } : f16
/// %1 = amdgpu.permlane_var %src, %sel { cross = true } : f32
/// ```
///
/// Note: Lowering is only supported on GFX12+.
#[mlir::op("amdgpu.permlane_var", format = "$src `,` $selector attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("cross" = C::Bool, "fetch_inactive" = C::Bool, "bound_ctrl" = C::Bool), kinds(operands = [K::Any, K::Integer]))]
pub struct PermlaneVarOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[slot(selector_ty)]
    pub selector: ValueId,
    #[attr(default = "false")]
    pub cross: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub fetch_inactive: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub selector_ty: Type<'a>,
    pub result: Type<'a>,
}
