#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.contract`: vector contraction operation
///
/// Computes the sum of products of vector elements along contracting
/// dimension pairs from 2 vectors of rank M and N respectively, adds this
/// intermediate result to the accumulator argument of rank K, and returns a
/// vector result of rank K (where K = num_lhs_free_dims + num_rhs_free_dims +
/// num_batch_dims (see dimension type descriptions below)). For K = 0 (no
/// free or batch dimensions), the accumulator and output are a scalar.
///
/// If operands and the result have types of different bitwidths, operands are
/// promoted to have the same bitwidth as the result before performing the
/// contraction. For integer types, only signless integer types are supported,
/// and the promotion happens via sign extension.
///
/// An iterator type attribute list must be specified, where each element of
/// the list represents an iterator with one of the following types:
///
/// *   "reduction": reduction dimensions are present in the lhs and rhs
///     arguments but not in the output (and accumulator
///     argument). These are the dimensions along which the vector
///     contraction op computes the sum of products, and
///     contracting dimension pair dimension sizes must match
///     between lhs/rhs.
///
/// *   "parallel": Batch dimensions are iterator type "parallel", and
///     are non-contracting dimensions present in the lhs, rhs and
///     output. The lhs/rhs co-iterate along the batch dimensions,
///     which should be expressed in their indexing maps.
///
/// ```text
/// Free dimensions are iterator type "parallel", and are
/// non-contraction, non-batch dimensions accessed by either the
/// lhs or rhs (but not both). The lhs and rhs free dimensions
/// are unrelated to each other and do not co-iterate, which
/// should be expressed in their indexing maps.
/// ```
///
/// An indexing map attribute list must be specified with an entry for lhs, rhs
/// and acc arguments. An indexing map attribute specifies a mapping from each
/// iterator in the iterator type list, to each dimension of an N-D vector.
///
/// An optional kind attribute may be used to specify the combining function
/// between the intermediate result and accumulator argument of rank K. This
/// attribute can take the values `add`/`mul`/`minsi`/`minui`/`maxsi`/`maxui`
/// /`and`/`or`/`xor` for integers, and `add`/`mul`/`minnumf`/`maxnumf`
/// /`minimumf`/`maximumf` for floats. The default is `add`.
///
/// Example:
///
/// ```mlir
/// // Simple DOT product (K = 0).
/// #contraction_accesses = [
///  affine_map<(i) -> (i)>,
///  affine_map<(i) -> (i)>,
///  affine_map<(i) -> ()>
/// ]
/// #contraction_trait = {
///   indexing_maps = #contraction_accesses,
///   iterator_types = ["reduction"]
/// }
/// %3 = vector.contract #contraction_trait %0, %1, %2
///   : vector<10xf32>, vector<10xf32> into f32
///
/// // 2D vector contraction with one contracting dimension (matmul, K = 2).
/// #contraction_accesses = [
///   affine_map<(i, j, k) -> (i, k)>,
///   affine_map<(i, j, k) -> (k, j)>,
///   affine_map<(i, j, k) -> (i, j)>
/// ]
/// #contraction_trait = {
///   indexing_maps = #contraction_accesses,
///   iterator_types = ["parallel", "parallel", "reduction"]
/// }
///
/// %3 = vector.contract #contraction_trait %0, %1, %2
///   : vector<4x3xf32>, vector<3x7xf32> into vector<4x7xf32>
///
/// // 4D to 3D vector contraction with two contracting dimensions and
/// // one batch dimension (K = 3).
/// #contraction_accesses = [
///   affine_map<(b0, f0, f1, c0, c1) -> (c0, b0, c1, f0)>,
///   affine_map<(b0, f0, f1, c0, c1) -> (b0, c1, c0, f1)>,
///   affine_map<(b0, f0, f1, c0, c1) -> (b0, f0, f1)>
/// ]
/// #contraction_trait = {
///   indexing_maps = #contraction_accesses,
///   iterator_types = ["parallel", "parallel", "parallel",
///                     "reduction", "reduction"]
/// }
///
/// %4 = vector.contract #contraction_trait %0, %1, %2
///     : vector<7x8x16x15xf32>, vector<8x16x7x5xf32> into vector<8x15x5xf32>
///
/// // Vector contraction with mixed typed. lhs/rhs have different element
/// // types than accumulator/result.
/// %5 = vector.contract #contraction_trait %0, %1, %2
///   : vector<10xf16>, vector<10xf16> into f32
///
/// // Contract with max (K = 0).
/// #contraction_accesses = [
///  affine_map<(i) -> (i)>,
///  affine_map<(i) -> (i)>,
///  affine_map<(i) -> ()>
/// ]
/// #contraction_trait = {
///   indexing_maps = #contraction_accesses,
///   iterator_types = ["reduction"],
///   kind = #vector.kind<maxnumf>
/// }
/// %6 = vector.contract #contraction_trait %0, %1, %2
///   : vector<10xf32>, vector<10xf32> into f32
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "vector.contract",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "kind" = C::DialectCases(
            "vector.kind",
            Pick::OneOf(&[
                "add",
                "mul",
                "minui",
                "minsi",
                "minnumf",
                "maxui",
                "maxsi",
                "maxnumf",
                "and",
                "or",
                "xor",
                "maximumf",
                "minimumf"
            ])
        ),
        "fastmath" = C::Dialect("arith.fastmath")
    ),
    kinds(operands = [
        K::Vector,
        K::Vector,
        K::Any
    ]),
    types(
        "lhs" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "rhs" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Int(
                Some(0),
                None
            )))
        ]),
        "acc" = Tp::Not(&Tp::Token)
    )
)]
pub struct ContractionOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(acc_ty)]
    pub acc: ValueId,
    pub indexing_maps: Attribute<'a>,
    pub iterator_types: Attribute<'a>,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attribute<'a>>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub acc_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept contract_accept_0 {
            input: r#"func.func @cast_away_contraction_leading_one_dims_to_dot_product(%arg0: vector<64xf32>, %arg1: vector<1x64xf32>, %arg2: vector<1xf32>) -> vector<1xf32> {
  %0 = vector.contract {indexing_maps = [affine_map<(d0, d1) -> (d0)>, affine_map<(d0, d1) -> (d1, d0)>, affine_map<(d0, d1) -> (d1)>], iterator_types = ["reduction", "parallel"], kind = #vector.kind<add>} %arg0, %arg1, %arg2 : vector<64xf32>, vector<1x64xf32> into vector<1xf32>
  return %0 : vector<1xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d1, d0)>
#map2 = affine_map<(d0, d1) -> (d1)>
module {
  func.func @cast_away_contraction_leading_one_dims_to_dot_product(%arg0: vector<64xf32>, %arg1: vector<1x64xf32>, %arg2: vector<1xf32>) -> vector<1xf32> {
    %0 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["reduction", "parallel"], kind = #vector.kind<add>} %arg0, %arg1, %arg2 : vector<64xf32>, vector<1x64xf32> into vector<1xf32>
    return %0 : vector<1xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d1, d0)>
#map2 = affine_map<(d0, d1) -> (d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<64xf32>, vector<1x64xf32>, vector<1xf32>) -> vector<1xf32>, sym_name = "cast_away_contraction_leading_one_dims_to_dot_product"}> ({
  ^bb0(%arg0: vector<64xf32>, %arg1: vector<1x64xf32>, %arg2: vector<1xf32>):
    %0 = "vector.contract"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map, #map1, #map2], iterator_types = [#vector.iterator_type<reduction>, #vector.iterator_type<parallel>], kind = #vector.kind<add>}> : (vector<64xf32>, vector<1x64xf32>, vector<1xf32>) -> vector<1xf32>
    "func.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept contract_accept_1 {
            input: r#"func.func @vector_arm_neon_implicit_extsi(%lhs: vector<2x8xi8>, %rhs: vector<2x8xi8>, %acc : vector<2x2xi32>) -> vector<2x2xi32> {
  %res = vector.contract {indexing_maps = [affine_map<(d0, d1, d2) -> (d0, d2)>, affine_map<(d0, d1, d2) -> (d1, d2)>, affine_map<(d0, d1, d2) -> (d0, d1)>], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %lhs, %rhs, %acc : vector<2x8xi8>, vector<2x8xi8> into vector<2x2xi32>
  return %res : vector<2x2xi32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
module {
  func.func @vector_arm_neon_implicit_extsi(%arg0: vector<2x8xi8>, %arg1: vector<2x8xi8>, %arg2: vector<2x2xi32>) -> vector<2x2xi32> {
    %0 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %arg0, %arg1, %arg2 : vector<2x8xi8>, vector<2x8xi8> into vector<2x2xi32>
    return %0 : vector<2x2xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<2x8xi8>, vector<2x8xi8>, vector<2x2xi32>) -> vector<2x2xi32>, sym_name = "vector_arm_neon_implicit_extsi"}> ({
  ^bb0(%arg0: vector<2x8xi8>, %arg1: vector<2x8xi8>, %arg2: vector<2x2xi32>):
    %0 = "vector.contract"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map, #map1, #map2], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<2x8xi8>, vector<2x8xi8>, vector<2x2xi32>) -> vector<2x2xi32>
    "func.return"(%0) : (vector<2x2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept contract_accept_2 {
            input: r#"#map = affine_map<(m, k, vnni) -> (m, k, vnni)>
#map1 = affine_map<(m, k, vnni) -> (k, m, vnni)>
#map2 = affine_map<(m, k, vnni) -> ()>
func.func @negative_non_vector_acc(%A: vector<4x8x2xf16>, %B: vector<8x4x2xf16>,
    %C: f32) -> f32 {
  %0 = vector.contract
    {kind = #vector.kind<add>,
    indexing_maps = [#map, #map1, #map2],
    iterator_types = ["reduction", "reduction", "reduction"]}
    %A, %B, %C : vector<4x8x2xf16>, vector<8x4x2xf16> into f32
  return %0 : f32
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d0, d2)>
#map2 = affine_map<(d0, d1, d2) -> ()>
module {
  func.func @negative_non_vector_acc(%arg0: vector<4x8x2xf16>, %arg1: vector<8x4x2xf16>, %arg2: f32) -> f32 {
    %0 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["reduction", "reduction", "reduction"], kind = #vector.kind<add>} %arg0, %arg1, %arg2 : vector<4x8x2xf16>, vector<8x4x2xf16> into f32
    return %0 : f32
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d0, d2)>
#map2 = affine_map<(d0, d1, d2) -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x8x2xf16>, vector<8x4x2xf16>, f32) -> f32, sym_name = "negative_non_vector_acc"}> ({
  ^bb0(%arg0: vector<4x8x2xf16>, %arg1: vector<8x4x2xf16>, %arg2: f32):
    %0 = "vector.contract"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map, #map1, #map2], iterator_types = [#vector.iterator_type<reduction>, #vector.iterator_type<reduction>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<4x8x2xf16>, vector<8x4x2xf16>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
