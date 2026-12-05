#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.pack`: linalg.pack operation
///
/// The "pack" operation converts a source tensor of rank `n` into a result
/// tensor of rank `n + k` with a tiled and packed layout (maybe with padding)
/// and optionally transposes the tiled source tensor dimensions.
///
/// `inner_tiles` (mandatory) specifies `k` tile sizes. These tile sizes
/// correspond to the least significant ("inner") result tensor dimension sizes,
/// in the same order. Tile sizes can be static or dynamic.
///
/// `inner_dims_pos` (mandatory) specifies `k` source tensor dimensions that are
/// being tiled, where `0 <= k <= n`.
///  - `inner_dims_pos[i]` specifies the source tensor dimension tiled by
/// `inner_tiles[i]` where `0 <= i < k`. All the values in `inner_dims_pos` are
/// within [0, n).
///  - The tiled dimensions (of size `inner_tiles`) are added to the end of the
///  result tensor in the order in which they appear, i.e.
///  `shape(result)[rank(source) + i] = inner_tiles[i]` for `0 <= i < k`.
///  - The following relationship for the tiled dimensions holds:
///  `shape(result)[inner_dims_pos[i]] = shape(source)[inner_dims_pos[i]] / inner_tiles[i]`,
///  where (⌈/⌉ indicates CeilDiv).
///
///
/// Example: If `inner_tiles = [16, 32]`, the result tensor has a shape of
/// `...x16x32`. If `inner_dims_pos = [0, 1]`, the 0th source dimension is tiled
/// by 16 and the 1st source dimension is tiled by 32. Other source dimensions
/// (if any) are not tiled. If `inner_dims_pos = [1, 0]`, the 1st dimension is
/// tiled by 16 and the 0th dimension is tiled by 32.
///
/// Example:
/// ```mlir
/// // NC to NCnc
/// %0 = linalg.pack %source inner_dims_pos = [0, 1] inner_tiles = [8, 32]
///     into %dest : tensor<128x256xf32> -> tensor<16x8 x 8x32 xf32>
/// //                                             \  /   \  /
/// //                                 Outer Dims: 16x8   Inner Dims: 8x32
///
/// // CHW to CHWhw
/// %0 = linalg.pack %source inner_dims_pos = [2, 1] inner_tiles = [4, 2]
///     into %dest : tensor<3x20x24xf32> -> tensor<3x10x6 x 4x2 xf32>
/// //                                              \  /    \ /
/// //                                 Outer Dims: 3x10x6  Inner Dims: 4x2
///
/// // HCW to HCWhw
/// %0 = linalg.pack %source inner_dims_pos = [2, 0] inner_tiles = [4, 2]
///     into %dest : tensor<18x3x32xf32> -> tensor<9x3x8 x 4x2 xf32>
/// //                                              \  /   \ /
/// //                                 Outer Dims: 9x3x8  Inner Dims: 4x2
/// ```
///
/// `outer_dims_perm` (optional) specifies a permutation for the outer
/// dimensions. If specified, it must have `n` elements.
///
/// Example:
/// ```mlir
/// // CK to KCck
/// %0 = linalg.pack %source outer_dims_perm = [1, 0] inner_dims_pos = [0, 1]
///     inner_tiles = [8, 32] into %dest
///     : tensor<128x256xf32> -> tensor<8x16 x 8x32 xf32>
/// //                                  \  /
/// //            compare with "NC to NCnc": outer dims are transposed
/// ```
///
/// `padding_value` specifies a padding value at the boundary on non-perfectly
/// divisible dimensions. Padding is optional:
/// - If absent, it is assumed that for all inner tiles,
///   `shape(source)[inner_dims_pos[i]] % inner_tiles[i] == 0`, i.e. all inner
///   tiles divide perfectly the corresponding outer dimension in the result
///   tensor. It is UB if the tile does not perfectly divide the dimension.
/// - If present, it will pad along high dimensions (high-padding) to make the
///   tile complete. Note that it is not allowed to have artificial padding that
///   is not strictly required by linalg.pack (i.e., padding past what is needed
///   to complete the last tile along each packed dimension). It is UB if extra
///   padding is requested.
/// It is not possible to verify the requirements statically with dynamic
/// shapes, so they are treated as UB.
///
/// Example:
/// ```mlir
/// %0 = linalg.pack %arg0 padding_value(%pad : f32) outer_dims_perm = [2, 1, 0]
///     inner_dims_pos = [1] inner_tiles = [2] into %arg1
///     : tensor<200x127x256xf32> -> tensor<256x64x200x2xf32>
/// //                 \
/// //                padded and tiled dim
/// //
/// // Source dimension 1 is tiled. 64 does not divide 127 evenly, so 1 padded
/// // element is added at the end.
/// //
/// // Note: Only tiled dimensions can be padded.
/// ```
///
/// Invalid example that has artificial padding:
/// ```mlir
/// %0 = linalg.pack %src padding_value(%cst : f32) inner_dims_pos = [0]
///     inner_tiles = [8] into %dest
///     : tensor<9xf32> -> tensor<3x8xf32>
/// //                             \
/// //            expect tensor<2x8xf32> because CeilDiv(9, 8) = 2
/// ```
#[mlir::op(
    "linalg.pack",
    asm_name = "pack",
    format = "$source (`padding_value` `(` $padding_value^ `:` type($padding_value) `)`)? (`outer_dims_perm` `=` $outer_dims_perm^)? `inner_dims_pos` `=` $inner_dims_pos `inner_tiles` `=` custom<DynamicIndexList>($inner_tiles, $static_inner_tiles) `into` $dest attr-dict `:` type($source) `->` type($dest)",
    results(result),
    traits(
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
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
        "padding_value" = Tp::Not(&Tp::Token),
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
pub struct PackOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(padding_value_ty)]
    pub padding_value: Vec<ValueId>,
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
    pub padding_value_ty: Vec<Type<'a>>,
    #[dtype(is = index)]
    pub inner_tiles_ty: Type<'a>,
    #[dtype(tensor = dest_ty)]
    pub result: Vec<Type<'a>>,
}


impl<'a> crate::DestinationStyleOpInterface<'a> for PackOp<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for PackOp<'a> {
    /// `PackOp::getSpeculatability` (LinalgOps.cpp): of pure tensor semantics, padded or of constant tiles and static tiled dims
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if !crate::interfaces::pure_tensor_semantics(ssa, op) {
            return crate::Speculatability::NotSpeculatable;
        }
        if !PackOp::padding_value(ssa, op).is_empty() || crate::interfaces::tiles_constant(ssa, &self.static_inner_tiles, PackOp::inner_tiles(ssa, op), ssa.value_type(PackOp::dest(ssa, op))) { crate::Speculatability::Speculatable } else { crate::Speculatability::NotSpeculatable }
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for PackOp<'a> {
    /// `getPackUnPackEffectsImpl` (LinalgOps.cpp): none of pure tensor semantics; else a memref source read, a memref dest read and written
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        crate::interfaces::pack_effects(ssa, op, PackOp::source(ssa, op), PackOp::dest(ssa, op))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pack_accept_0 {
            input: r#"func.func @test_pack_memref(%arg0: memref<128x256xf32>, %arg1: memref<16x8x8x32xf32>) {
  linalg.pack %arg0 inner_dims_pos = [0, 1] inner_tiles = [8, 32] into %arg1 : memref<128x256xf32> -> memref<16x8x8x32xf32>
  return
}
"#,
            custom: r#"module {
  func.func @test_pack_memref(%arg0: memref<128x256xf32>, %arg1: memref<16x8x8x32xf32>) {
    linalg.pack %arg0 inner_dims_pos = [0, 1] inner_tiles = [8, 32] into %arg1 : memref<128x256xf32> -> memref<16x8x8x32xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x256xf32>, memref<16x8x8x32xf32>) -> (), sym_name = "test_pack_memref"}> ({
  ^bb0(%arg0: memref<128x256xf32>, %arg1: memref<16x8x8x32xf32>):
    "linalg.pack"(%arg0, %arg1) <{inner_dims_pos = array<i64: 0, 1>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_inner_tiles = array<i64: 8, 32>}> : (memref<128x256xf32>, memref<16x8x8x32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pack_accept_1 {
            input: r#"func.func @pack_memref(%source: memref<128x256xf32>, %dest: memref<8x16x8x32xf32>) {
  linalg.pack %source outer_dims_perm = [1, 0] inner_dims_pos = [0, 1] inner_tiles = [8, 32]
      into %dest : memref<128x256xf32> -> memref<8x16x8x32xf32>
  return
}
"#,
            custom: r#"module {
  func.func @pack_memref(%arg0: memref<128x256xf32>, %arg1: memref<8x16x8x32xf32>) {
    linalg.pack %arg0 outer_dims_perm = [1, 0] inner_dims_pos = [0, 1] inner_tiles = [8, 32] into %arg1 : memref<128x256xf32> -> memref<8x16x8x32xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x256xf32>, memref<8x16x8x32xf32>) -> (), sym_name = "pack_memref"}> ({
  ^bb0(%arg0: memref<128x256xf32>, %arg1: memref<8x16x8x32xf32>):
    "linalg.pack"(%arg0, %arg1) <{inner_dims_pos = array<i64: 0, 1>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, outer_dims_perm = array<i64: 1, 0>, static_inner_tiles = array<i64: 8, 32>}> : (memref<128x256xf32>, memref<8x16x8x32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pack_accept_2 {
            input: r#"func.func @single_dim_packing(%arg0: tensor<256xf32>) -> tensor<8x32xf32> {
  %empty = tensor.empty() : tensor<8x32xf32>
  %0 = linalg.pack %arg0 inner_dims_pos = [0] inner_tiles = [32] into %empty : tensor<256xf32> -> tensor<8x32xf32>
  return %0 : tensor<8x32xf32>
}
"#,
            custom: r#"module {
  func.func @single_dim_packing(%arg0: tensor<256xf32>) -> tensor<8x32xf32> {
    %0 = tensor.empty() : tensor<8x32xf32>
    %pack = linalg.pack %arg0 inner_dims_pos = [0] inner_tiles = [32] into %0 : tensor<256xf32> -> tensor<8x32xf32>
    return %pack : tensor<8x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<256xf32>) -> tensor<8x32xf32>, sym_name = "single_dim_packing"}> ({
  ^bb0(%arg0: tensor<256xf32>):
    %0 = "tensor.empty"() : () -> tensor<8x32xf32>
    %1 = "linalg.pack"(%arg0, %0) <{inner_dims_pos = array<i64: 0>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_inner_tiles = array<i64: 32>}> : (tensor<256xf32>, tensor<8x32xf32>) -> tensor<8x32xf32>
    "func.return"(%1) : (tensor<8x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pack_cover_0 {
            input: r#"func.func @NC_to_NCnc_pad(%arg0: memref<13x15xf32>, %arg1: memref<2x8x8x2xf32>, %arg2: f32) {
  linalg.pack %arg0 padding_value(%arg2 : f32) inner_dims_pos = [0, 1] inner_tiles = [8, 2]
    into %arg1 : memref<13x15xf32> -> memref<2x8x8x2xf32>
  return
}
"#,
            custom: r#"module {
  func.func @NC_to_NCnc_pad(%arg0: memref<13x15xf32>, %arg1: memref<2x8x8x2xf32>, %arg2: f32) {
    linalg.pack %arg0 padding_value(%arg2 : f32) inner_dims_pos = [0, 1] inner_tiles = [8, 2] into %arg1 : memref<13x15xf32> -> memref<2x8x8x2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<13x15xf32>, memref<2x8x8x2xf32>, f32) -> (), sym_name = "NC_to_NCnc_pad"}> ({
  ^bb0(%arg0: memref<13x15xf32>, %arg1: memref<2x8x8x2xf32>, %arg2: f32):
    "linalg.pack"(%arg0, %arg1, %arg2) <{inner_dims_pos = array<i64: 0, 1>, operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_inner_tiles = array<i64: 8, 2>}> : (memref<13x15xf32>, memref<2x8x8x2xf32>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pack_cover_1 {
            input: r#"func.func @pad_and_pack_fully_dynamic(%source: tensor<?x?xf32>, %dest: tensor<?x?x?x?xf32>, %pad: f32, %tile_n : index, %tile_m : index) -> tensor<?x?x?x?xf32> {
  %0 = linalg.pack %source padding_value(%pad : f32) inner_dims_pos = [0, 1] inner_tiles = [%tile_n, %tile_m] into %dest : tensor<?x?xf32> -> tensor<?x?x?x?xf32>
  return %0 : tensor<?x?x?x?xf32>
}
"#,
            custom: r#"module {
  func.func @pad_and_pack_fully_dynamic(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?x?x?xf32>, %arg2: f32, %arg3: index, %arg4: index) -> tensor<?x?x?x?xf32> {
    %pack = linalg.pack %arg0 padding_value(%arg2 : f32) inner_dims_pos = [0, 1] inner_tiles = [%arg3, %arg4] into %arg1 : tensor<?x?xf32> -> tensor<?x?x?x?xf32>
    return %pack : tensor<?x?x?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?x?x?xf32>, f32, index, index) -> tensor<?x?x?x?xf32>, sym_name = "pad_and_pack_fully_dynamic"}> ({
  ^bb0(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?x?x?xf32>, %arg2: f32, %arg3: index, %arg4: index):
    %0 = "linalg.pack"(%arg0, %arg1, %arg2, %arg3, %arg4) <{inner_dims_pos = array<i64: 0, 1>, operandSegmentSizes = array<i32: 1, 1, 1, 2>, static_inner_tiles = array<i64: -9223372036854775808, -9223372036854775808>}> : (tensor<?x?xf32>, tensor<?x?x?x?xf32>, f32, index, index) -> tensor<?x?x?x?xf32>
    "func.return"(%0) : (tensor<?x?x?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
