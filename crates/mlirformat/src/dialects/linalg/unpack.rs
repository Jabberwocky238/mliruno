#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.unpack`: linalg.unpack operation
///
/// The "unpack" operation converts a source tensor of rank `n` with a tiled and
/// packed layout to a result tensor of rank `n - k`.
///
/// `inner_tiles` (mandatory) specifies `k` tile sizes. These tile sizes
/// correspond to the least significant ("inner") source tensor dimension sizes.
/// The behavior of this op is undefined if:
/// - `inner_tiles` do not exactly match with the corresponding source tensor
///   dimension sizes.
/// - Or, `inner_tiles[i]` does not divide the size of dimension
///   `inner_dims_pos[i]` (assuming that `outer_dims_perm` is not specified)
///   evenly.
///
/// `inner_dims_pos` (mandatory) specifies `k` result tensor (i.e. unpacked
/// tensor) dimensions that were tiled with the `inner_tiles` to create the
/// packed source tensor. The source tensor (i.e. packed tensor) dimensions can
/// be unpacked given `inner_dims_pos` as follows.
/// - For `0 <= i < k` the following relationship holds:
/// `shape(result)[inner_dims_pos[i]] <= shape(source)[n-k+i] * shape(source)[inner_dims_pos[i]]`.
/// - For `0 <= j < n-k` and `j` not in `inner_dims_pos` the following relationship holds:
/// `shape(result)[j] = shape(source)[j]`.
///
/// `outer_dims_perm` (optional) specifies a permutation for the outer
/// dimensions. If specified, it must have `n - k` elements. If specified, this
/// permutation is applied before combining any dimensions.
///
/// Note, the unpack operation may drop any padding introduced by the pack
/// operation and hence the following holds
/// `NumElementsOf(source) >= NumElementsOf(result)`.
///
/// Examples:
///
/// ```mlir
/// // NCnc to NC:
/// %0 = linalg.unpack %source inner_dims_pos = [0, 1] inner_tiles = [8, 32]
///     into %dest : tensor<16x8 x 8x32 xf32> -> tensor<128x256xf32>
/// //                      \  /   \  /
/// //          Outer Dims: 16x8  Inner Dims: 8x32
///
/// // CK to KCck:
/// %0 = linalg.unpack %source outer_dims_perm = [1, 0] inner_dims_pos = [0, 1]
///     inner_tiles = [8, 32]
///     into %dest : tensor<8x16 x 8x32 xf32> -> tensor<128x256xf32>
/// //                      \  /   \  /
/// //          Outer Dims: 8x16  Inner Dims: 8x32
///
/// // CHW to CHWhw:
/// %0 = linalg.unpack %source inner_dims_pos = [2, 1] inner_tiles = [4, 2]
///     into %dest : tensor<3x10x6 x 4x2 xf32> -> tensor<3x20x24xf32>
/// //                       \  /    \ /
/// //          Outer Dims: 3x10x6  Inner Dims: 4x2
///
/// // HCW to HCWhw
/// %0 = linalg.unpack %source inner_dims_pos = [2, 0] inner_tiles = [4, 2]
///     into %dest : tensor<9x3x8 x 4x2 xf32> -> tensor<18x3x32xf32>
/// //                       \  /   \ /
/// //          Outer Dims: 9x3x8   Inner Dims: 4x2
/// ```
#[mlir::op(
    "linalg.unpack",
    asm_name = "unpack",
    custom,
    format = "$source (`outer_dims_perm` `=` $outer_dims_perm^)? `inner_dims_pos` `=` $inner_dims_pos `inner_tiles` `=` custom<DynamicIndexList>($inner_tiles, $static_inner_tiles) `into` $dest attr-dict `:` type($source) `->` type($dest)",
    results(result),
    traits(ConditionallySpeculatable),
    effects(custom),
    ods(
        "outer_dims_perm" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "inner_dims_pos" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "static_inner_tiles" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "source" = Tp::And(&[
            Tp::Or(&[
                Tp::Tensor,
                Tp::MemRef
            ]),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::Or(&[
                Tp::Tensor,
                Tp::MemRef
            ]),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "inner_tiles" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("result type matches type of dest" = With(
        "dest",
        "result",
        Xf::Same
    ))
)]
pub struct UnPackOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(inner_tiles_ty)]
    pub inner_tiles: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub outer_dims_perm: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub inner_dims_pos: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_inner_tiles: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    #[dtype(is = index)]
    pub inner_tiles_ty: Type<'a>,
    #[dtype(tensor = dest_ty)]
    pub result: Vec<Type<'a>>,
}

// MLIR reads `linalg.pack` and `linalg.unpack` with one parser, which sets `operandSegmentSizes`
// (`1, 1, <padding>, <tiles>`) on `linalg.unpack` too, a discardable attribute its generic form
// shows: read by its format, then that attribute set (the custom form's `attr-dict` leaves group
// sizes out, as MLIR's printer does)
impl<'a> crate::Parse<'a> for UnPackOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (op, mut state) = crate::parse::by_format::<Self, O>(p)?;
        let tiles = state.operands.get(2).map_or(0, Vec::len);
        let sizes = [1, 1, 0, tiles].iter().map(|n| crate::Str::Owned(alloc::format!("{n}"))).collect();
        state.attrs.push(crate::NamedAttr::of("operandSegmentSizes", Attribute::DenseArray { ty: Type::int(32), values: sizes }));
        Ok((op, state))
    }
}

impl<'a> crate::Print<'a> for UnPackOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        crate::print::by_format(self, op, p)
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for UnPackOp<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for UnPackOp<'a> {
    /// `UnPackOp::getSpeculatability` (LinalgOps.cpp): of pure tensor semantics and of constant tiles and static tiled dims
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if crate::interfaces::pure_tensor_semantics(ssa, op) && crate::interfaces::tiles_constant(ssa, &self.static_inner_tiles, UnPackOp::inner_tiles(ssa, op), ssa.value_type(UnPackOp::source(ssa, op))) { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for UnPackOp<'a> {
    /// `getPackUnPackEffectsImpl` (LinalgOps.cpp): none of pure tensor semantics; else a memref source read, a memref dest read and written
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        crate::interfaces::pack_effects(ssa, op, UnPackOp::source(ssa, op), UnPackOp::dest(ssa, op))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unpack_accept_0 {
            input: r#"func.func @test_unpack_memref(%arg0: memref<16x8x8x32xf32>, %arg1: memref<128x256xf32>) {
  linalg.unpack %arg0 inner_dims_pos = [0, 1] inner_tiles = [8, 32] into %arg1 : memref<16x8x8x32xf32> -> memref<128x256xf32>
  return
}
"#,
            custom: r#"module {
  func.func @test_unpack_memref(%arg0: memref<16x8x8x32xf32>, %arg1: memref<128x256xf32>) {
    linalg.unpack %arg0 inner_dims_pos = [0, 1] inner_tiles = [8, 32] into %arg1 : memref<16x8x8x32xf32> -> memref<128x256xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x8x8x32xf32>, memref<128x256xf32>) -> (), sym_name = "test_unpack_memref"}> ({
  ^bb0(%arg0: memref<16x8x8x32xf32>, %arg1: memref<128x256xf32>):
    "linalg.unpack"(%arg0, %arg1) <{inner_dims_pos = array<i64: 0, 1>, static_inner_tiles = array<i64: 8, 32>}> {operandSegmentSizes = array<i32: 1, 1, 0, 0>} : (memref<16x8x8x32xf32>, memref<128x256xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unpack_accept_1 {
            input: r#"func.func @unpack_memref(%source: memref<16x8x8x32xf32>, %dest: memref<128x256xf32>) {
  linalg.unpack %source inner_dims_pos = [0, 1] inner_tiles = [8, 32]
      into %dest : memref<16x8x8x32xf32> -> memref<128x256xf32>
  return
}
"#,
            custom: r#"module {
  func.func @unpack_memref(%arg0: memref<16x8x8x32xf32>, %arg1: memref<128x256xf32>) {
    linalg.unpack %arg0 inner_dims_pos = [0, 1] inner_tiles = [8, 32] into %arg1 : memref<16x8x8x32xf32> -> memref<128x256xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x8x8x32xf32>, memref<128x256xf32>) -> (), sym_name = "unpack_memref"}> ({
  ^bb0(%arg0: memref<16x8x8x32xf32>, %arg1: memref<128x256xf32>):
    "linalg.unpack"(%arg0, %arg1) <{inner_dims_pos = array<i64: 0, 1>, static_inner_tiles = array<i64: 8, 32>}> {operandSegmentSizes = array<i32: 1, 1, 0, 0>} : (memref<16x8x8x32xf32>, memref<128x256xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unpack_accept_2 {
            input: r#"func.func @unpack_partially_dynamic(%source: tensor<?x?x8x2xf32>, %dest: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.unpack %source inner_dims_pos = [0, 1] inner_tiles = [8, 2] into %dest : tensor<?x?x8x2xf32> -> tensor<?x?xf32>
  return %0: tensor<?x?xf32>
}
"#,
            custom: r#"module {
  func.func @unpack_partially_dynamic(%arg0: tensor<?x?x8x2xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %unpack = linalg.unpack %arg0 inner_dims_pos = [0, 1] inner_tiles = [8, 2] into %arg1 : tensor<?x?x8x2xf32> -> tensor<?x?xf32>
    return %unpack : tensor<?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x8x2xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "unpack_partially_dynamic"}> ({
  ^bb0(%arg0: tensor<?x?x8x2xf32>, %arg1: tensor<?x?xf32>):
    %0 = "linalg.unpack"(%arg0, %arg1) <{inner_dims_pos = array<i64: 0, 1>, static_inner_tiles = array<i64: 8, 2>}> {operandSegmentSizes = array<i32: 1, 1, 0, 0>} : (tensor<?x?x8x2xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unpack_cover_0 {
            input: r#"func.func @KCRSsr_to_KCRS_dynamic_with_dynamic_inner_tiles(%arg0: memref<?x?x?x?xf32>, %arg1: memref<?x?x?x?x8x?xf32>, %block : index) {
  linalg.unpack %arg1 inner_dims_pos = [3, 2] inner_tiles = [8, %block] into %arg0
    : memref<?x?x?x?x8x?xf32> -> memref<?x?x?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @KCRSsr_to_KCRS_dynamic_with_dynamic_inner_tiles(%arg0: memref<?x?x?x?xf32>, %arg1: memref<?x?x?x?x8x?xf32>, %arg2: index) {
    linalg.unpack %arg1 inner_dims_pos = [3, 2] inner_tiles = [8, %arg2] into %arg0 : memref<?x?x?x?x8x?xf32> -> memref<?x?x?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?x?xf32>, memref<?x?x?x?x8x?xf32>, index) -> (), sym_name = "KCRSsr_to_KCRS_dynamic_with_dynamic_inner_tiles"}> ({
  ^bb0(%arg0: memref<?x?x?x?xf32>, %arg1: memref<?x?x?x?x8x?xf32>, %arg2: index):
    "linalg.unpack"(%arg1, %arg0, %arg2) <{inner_dims_pos = array<i64: 3, 2>, static_inner_tiles = array<i64: 8, -9223372036854775808>}> {operandSegmentSizes = array<i32: 1, 1, 0, 1>} : (memref<?x?x?x?x8x?xf32>, memref<?x?x?x?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
