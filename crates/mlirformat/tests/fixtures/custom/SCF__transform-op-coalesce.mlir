module {
  func.func @coalesce_outer(%arg0: memref<64x64xf32, 1>, %arg1: memref<64x64xf32, 1>, %arg2: memref<64x64xf32, 1>) {
    affine.for %arg3 = 0 to 64 {
      affine.for %arg4 = 0 to 64 {
        %0 = affine.load %arg0[%arg3, %arg4] : memref<64x64xf32, 1>
        %1 = affine.load %arg1[%arg3, %arg4] : memref<64x64xf32, 1>
        %2 = arith.addf %0, %1 : f32
        affine.store %2, %arg2[%arg3, %arg4] : memref<64x64xf32, 1>
      }
    } {coalesce}
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["affine.for"]} attributes {coalesce} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.cast %0 : !transform.any_op to !transform.op<"affine.for">
      %2 = transform.loop.coalesce %1 : (!transform.op<"affine.for">) -> !transform.op<"affine.for">
      transform.yield 
    }
  }
}

// -----
module {
  func.func @coalesce_and_unroll(%arg0: memref<64x64xf32, 1>, %arg1: memref<64x64xf32, 1>, %arg2: memref<64x64xf32, 1>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c64 = arith.constant 64 : index
    scf.for %arg3 = %c0 to %c64 step %c1 {
      scf.for %arg4 = %c0 to %c64 step %c1 {
        %0 = memref.load %arg0[%arg3, %arg4] : memref<64x64xf32, 1>
        %1 = memref.load %arg1[%arg3, %arg4] : memref<64x64xf32, 1>
        %2 = arith.addf %0, %1 : f32
        memref.store %2, %arg2[%arg3, %arg4] : memref<64x64xf32, 1>
      }
    } {coalesce}
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["scf.for"]} attributes {coalesce} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.cast %0 : !transform.any_op to !transform.op<"scf.for">
      %2 = transform.loop.coalesce %1 : (!transform.op<"scf.for">) -> !transform.op<"scf.for">
      transform.loop.unroll %2 {factor = 3 : i64} : !transform.op<"scf.for">
      transform.yield 
    }
  }
}

