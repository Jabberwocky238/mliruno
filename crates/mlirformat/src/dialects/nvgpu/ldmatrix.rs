#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgpu.ldmatrix` op represents loading a matrix fragment from
/// memory to registers. The source and result type must be compatible
/// with lowering to the `nvvm.ldmatrix` instruction. This op represents
/// the distributed version of a `vector.transfer_read` as an intermediate
/// step between lowering from `vector.transfer_read` to `nvvm.ldmatrix`.
///
/// This operation is meant to follow the semantic of described here:
/// https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#warp-level-matrix-instructions-ldmatrix
///
/// Example:
/// ```mlir
/// %0 = nvgpu.ldmatrix %sm[%c0, %c0] {numTiles = 4 : i32, transpose = false} :
///   memref<?x?xf16, 3> -> vector<4x2xf16>
/// ```
#[mlir::op(
    "nvgpu.ldmatrix",
    format = "$srcMemref`[` $indices `]` attr-dict `:` type($srcMemref) `->` type($res)",
    results(res),
    effects(
        read(op),
        read(operand = 0)
    ),
    ods(
        "transpose" = C::Bool,
        "numTiles" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(results = [K::Vector]),
    types(
        "srcMemref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "res" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct LdMatrixOp<'a> {
    #[slot(src_memref_ty, name = "srcMemref")]
    pub src_memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub transpose: Attribute<'a>,
    #[attr(name = "numTiles", int = "i32")]
    pub num_tiles: Attribute<'a>,
    pub src_memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ldmatrix_accept_0 {
            input: r#"func.func @ldmatrix_expand(%arg0: memref<4096xf16, 3>, %arg1: index, %arg2: index, %arg3: index) -> vector<4x2xf16> {
  %exp = memref.expand_shape %arg0 [[0, 1, 2]] output_shape [4, 32, 32] : memref<4096xf16, 3> into memref<4x32x32xf16, 3>
  %3 = nvgpu.ldmatrix %exp[%arg1, %arg2, %arg3] {numTiles = 4 : i32, transpose = false} : memref<4x32x32xf16, 3> -> vector<4x2xf16>
  return %3 : vector<4x2xf16>
}
"#,
            custom: r#"module {
  func.func @ldmatrix_expand(%arg0: memref<4096xf16, 3>, %arg1: index, %arg2: index, %arg3: index) -> vector<4x2xf16> {
    %expand_shape = memref.expand_shape %arg0 [[0, 1, 2]] output_shape [4, 32, 32] : memref<4096xf16, 3> into memref<4x32x32xf16, 3>
    %0 = nvgpu.ldmatrix %expand_shape[%arg1, %arg2, %arg3] {numTiles = 4 : i32, transpose = false} : memref<4x32x32xf16, 3> -> vector<4x2xf16>
    return %0 : vector<4x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4096xf16, 3>, index, index, index) -> vector<4x2xf16>, sym_name = "ldmatrix_expand"}> ({
  ^bb0(%arg0: memref<4096xf16, 3>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 4, 32, 32>}> : (memref<4096xf16, 3>) -> memref<4x32x32xf16, 3>
    %1 = "nvgpu.ldmatrix"(%0, %arg1, %arg2, %arg3) <{numTiles = 4 : i32, transpose = false}> : (memref<4x32x32xf16, 3>, index, index, index) -> vector<4x2xf16>
    "func.return"(%1) : (vector<4x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ldmatrix_accept_1 {
            input: r#"#map = affine_map<()[s0] -> (-s0 + 4)>
#map1 = affine_map<()[s0] -> (-s0 + 32)>

func.func @test_ldmatrix(%arg0: memref<4x32x32xf16, 3>, %arg1: index, %arg2: index, %arg3: index) -> vector<4x2xf16> {
  %c0 = arith.constant 0 : index
  %0 = affine.apply #map()[%arg1]
  %1 = affine.apply #map1()[%arg2]
  %2 = affine.apply #map1()[%arg3]
  %subview = memref.subview %arg0[%arg1, %arg2, %arg3] [%0, %1, %2] [1, 1, 1] : memref<4x32x32xf16, 3> to memref<?x?x?xf16, strided<[1024, 32, 1], offset: ?>, 3>
  %3 = nvgpu.ldmatrix %subview[%c0, %c0, %c0] {numTiles = 4 : i32, transpose = false} : memref<?x?x?xf16, strided<[1024, 32, 1], offset: ?>, 3> -> vector<4x2xf16>
  return %3 : vector<4x2xf16>
}
"#,
            custom: r#"#map = affine_map<()[s0] -> (-s0 + 4)>
#map1 = affine_map<()[s0] -> (-s0 + 32)>
module {
  func.func @test_ldmatrix(%arg0: memref<4x32x32xf16, 3>, %arg1: index, %arg2: index, %arg3: index) -> vector<4x2xf16> {
    %c0 = arith.constant 0 : index
    %0 = affine.apply #map()[%arg1]
    %1 = affine.apply #map1()[%arg2]
    %2 = affine.apply #map1()[%arg3]
    %subview = memref.subview %arg0[%arg1, %arg2, %arg3] [%0, %1, %2] [1, 1, 1] : memref<4x32x32xf16, 3> to memref<?x?x?xf16, strided<[1024, 32, 1], offset: ?>, 3>
    %3 = nvgpu.ldmatrix %subview[%c0, %c0, %c0] {numTiles = 4 : i32, transpose = false} : memref<?x?x?xf16, strided<[1024, 32, 1], offset: ?>, 3> -> vector<4x2xf16>
    return %3 : vector<4x2xf16>
  }
}

"#,
            generic: r#"#map = affine_map<()[s0] -> (-s0 + 4)>
#map1 = affine_map<()[s0] -> (-s0 + 32)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<4x32x32xf16, 3>, index, index, index) -> vector<4x2xf16>, sym_name = "test_ldmatrix"}> ({
  ^bb0(%arg0: memref<4x32x32xf16, 3>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "affine.apply"(%arg1) <{map = #map}> : (index) -> index
    %2 = "affine.apply"(%arg2) <{map = #map1}> : (index) -> index
    %3 = "affine.apply"(%arg3) <{map = #map1}> : (index) -> index
    %4 = "memref.subview"(%arg0, %arg1, %arg2, %arg3, %1, %2, %3) <{operandSegmentSizes = array<i32: 1, 3, 3, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_strides = array<i64: 1, 1, 1>}> : (memref<4x32x32xf16, 3>, index, index, index, index, index, index) -> memref<?x?x?xf16, strided<[1024, 32, 1], offset: ?>, 3>
    %5 = "nvgpu.ldmatrix"(%4, %0, %0, %0) <{numTiles = 4 : i32, transpose = false}> : (memref<?x?x?xf16, strided<[1024, 32, 1], offset: ?>, 3>, index, index, index) -> vector<4x2xf16>
    "func.return"(%5) : (vector<4x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ldmatrix_accept_2 {
            input: r#"func.func @abort_if_subview(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> vector<1x2xf16> {
  %shm = memref.alloc() : memref<128x32xf16, 3>
  %shmView = memref.subview %shm[0, 0][64, 32][1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x32xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shmView[%fragRow, %fragCol] {numTiles = 1 : i32, transpose = false}
      : memref<64x32xf16, 3> -> vector<1x2xf16>

  return %mat: vector<1x2xf16>
}
"#,
            custom: r#"module {
  func.func @abort_if_subview(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> vector<1x2xf16> {
    %alloc = memref.alloc() : memref<128x32xf16, 3>
    %subview = memref.subview %alloc[0, 0] [64, 32] [1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x32xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %subview[%arg5, %arg6] {numTiles = 1 : i32, transpose = false} : memref<64x32xf16, 3> -> vector<1x2xf16>
    return %2 : vector<1x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> vector<1x2xf16>, sym_name = "abort_if_subview"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x32xf16, 3>
    %1 = "memref.subview"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 64, 32>, static_strides = array<i64: 1, 1>}> : (memref<128x32xf16, 3>) -> memref<64x32xf16, 3>
    %2 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x32xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %4 = "nvgpu.ldmatrix"(%1, %arg5, %arg6) <{numTiles = 1 : i32, transpose = false}> : (memref<64x32xf16, 3>, index, index) -> vector<1x2xf16>
    "func.return"(%4) : (vector<1x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ldmatrix_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4096xf16, 3>, index, index, index) -> vector<4x2xf16>, sym_name = "ldmatrix_expand"}> ({
  ^bb0(%arg0: memref<4096xf16, 3>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 4, 32, 32>}> : (memref<4096xf16, 3>) -> memref<4x32x32xf16, 3>
    %1 = "nvgpu.ldmatrix"(%0) <{numTiles = 4 : i32, transpose = false}> : (memref<4x32x32xf16, 3>) -> vector<4x2xf16>
    "func.return"(%1) : (vector<4x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @ldmatrix_expand(%arg0: memref<4096xf16, 3>, %arg1: index, %arg2: index, %arg3: index) -> vector<4x2xf16> {
    %expand_shape = memref.expand_shape %arg0 [[0, 1, 2]] output_shape [4, 32, 32] : memref<4096xf16, 3> into memref<4x32x32xf16, 3>
    %0 = nvgpu.ldmatrix %expand_shape[] {numTiles = 4 : i32, transpose = false} : memref<4x32x32xf16, 3> -> vector<4x2xf16>
    return %0 : vector<4x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4096xf16, 3>, index, index, index) -> vector<4x2xf16>, sym_name = "ldmatrix_expand"}> ({
  ^bb0(%arg0: memref<4096xf16, 3>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1, 2]], static_output_shape = array<i64: 4, 32, 32>}> : (memref<4096xf16, 3>) -> memref<4x32x32xf16, 3>
    %1 = "nvgpu.ldmatrix"(%0) <{numTiles = 4 : i32, transpose = false}> : (memref<4x32x32xf16, 3>) -> vector<4x2xf16>
    "func.return"(%1) : (vector<4x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
