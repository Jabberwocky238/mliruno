#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.loop`: loop construct
///
/// The `acc.loop` operation represents the OpenACC loop construct and when
/// bounds are included, the associated source language loop iterators. The
/// lower and upper bounds specify a half-open range: the range includes the
/// lower bound but does not include the upper bound. If the `inclusive`
/// attribute is set then the upper bound is included.
///
/// In cases where the OpenACC loop directive needs to capture multiple
/// source language loops, such as in the case of `collapse` or `tile`,
/// the multiple induction arguments are used to capture each case. Having
/// such a representation makes sure no intermediate transformation such
/// as Loop Invariant Code Motion breaks the property requested by the
/// clause on the loop constructs.
///
/// Each `acc.loop` holds private and reduction operands which are the
/// ssa values from the corresponding `acc.private` or `acc.reduction`
/// operations. Additionally, firstprivate operands are supported to
/// represent cases where privatization is needed with initialization
/// from an original value. While the OpenACC specification does not
/// explicitly support firstprivate on loop constructs, this extension
/// enables representing privatization scenarios that arise from an
/// optimization and codegen pipeline operating on acc dialect.
///
/// The operation supports capturing information that it comes combined
/// constructs (e.g., `parallel loop`, `kernels loop`, `serial loop`)
/// through the `combined` attribute despite requiring the `acc.loop`
/// to be decomposed from the compute operation representing compute
/// construct.
///
/// Example:
///
/// ```mlir
/// acc.loop gang() vector() (%arg3 : index, %arg4 : index, %arg5 : index) =
///     (%c0, %c0, %c0 : index, index, index) to
///     (%c10, %c10, %c10 : index, index, index) step
///     (%c1, %c1, %c1 : index, index, index) {
///   // Loop body
///   acc.yield
/// } attributes { collapse = [3] }
/// ```
///
/// `collapse`, `gang`, `worker`, `vector`, `seq`, `independent`, `auto`,
/// `cache`, and `tile` operands are supported with `device_type`
/// information. These clauses should only be accessed through the provided
/// device-type-aware getter methods. When modifying these operands, the
/// corresponding `device_type` attributes must be updated to maintain
/// consistency between operands and their target device types.
///
/// The `unstructured` attribute indicates that the loops inside the OpenACC
/// construct contain early exits and cannot be lowered to structured MLIR
/// operations. When this flag is set, the acc.loop should have no induction
/// variables and the loop must be implemented via explicit control flow
/// inside its body.
#[mlir::op("acc.loop", format = "( `combined` `(` custom<CombinedConstructsLoop>($combined)^ `)` )? oilist( `gang` `` custom<GangClause>($gangOperands, type($gangOperands), $gangOperandsArgType, $gangOperandsDeviceType, $gangOperandsSegments, $gang) | `worker` `` custom<DeviceTypeOperandsWithKeywordOnly>( $workerNumOperands, type($workerNumOperands), $workerNumOperandsDeviceType, $worker) | `vector` `` custom<DeviceTypeOperandsWithKeywordOnly>($vectorOperands, type($vectorOperands), $vectorOperandsDeviceType, $vector) | `private` `(` $privateOperands `:` type($privateOperands) `)` | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `tile` `(` custom<DeviceTypeOperandsWithSegment>($tileOperands, type($tileOperands), $tileOperandsDeviceType, $tileOperandsSegments) `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)` | `cache` `(` $cacheOperands `:` type($cacheOperands) `)` ) custom<LoopControl>($region, $lowerbound, type($lowerbound), $upperbound, type($upperbound), $step, type($step)) ( `(` type($results)^ `)` )? attr-dict-with-keyword", results(results), traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource")), ods("inclusiveUpperbound" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }, "gangOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "tileOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "combined" = C::DialectCases("acc.combined_constructs", Pick::OneOf(&["kernels_loop", "parallel_loop", "serial_loop"])), "unstructured" = C::Unit))]
pub struct LoopOp<'a> {
    #[slot(lowerbound_ty)]
    pub lowerbound: Vec<ValueId>,
    #[slot(upperbound_ty)]
    pub upperbound: Vec<ValueId>,
    #[slot(step_ty)]
    pub step: Vec<ValueId>,
    #[slot(gang_operands_ty, name = "gangOperands")]
    pub gang_operands: Vec<ValueId>,
    #[slot(worker_num_operands_ty, name = "workerNumOperands")]
    pub worker_num_operands: Vec<ValueId>,
    #[slot(vector_operands_ty, name = "vectorOperands")]
    pub vector_operands: Vec<ValueId>,
    #[slot(tile_operands_ty, name = "tileOperands")]
    pub tile_operands: Vec<ValueId>,
    #[slot(cache_operands_ty, name = "cacheOperands")]
    pub cache_operands: Vec<ValueId>,
    #[slot(private_operands_ty, name = "privateOperands")]
    pub private_operands: Vec<ValueId>,
    #[slot(firstprivate_operands_ty, name = "firstprivateOperands")]
    pub firstprivate_operands: Vec<ValueId>,
    #[slot(reduction_operands_ty, name = "reductionOperands")]
    pub reduction_operands: Vec<ValueId>,
    #[attr(name = "inclusiveUpperbound", dense = "i1")]
    pub inclusive_upperbound: Option<Attribute<'a>>,
    pub collapse: Option<Attribute<'a>>,
    #[attr(name = "collapseDeviceType")]
    pub collapse_device_type: Option<Attribute<'a>>,
    #[attr(name = "gangOperandsArgType")]
    pub gang_operands_arg_type: Option<Attribute<'a>>,
    #[attr(name = "gangOperandsSegments", dense = "i32")]
    pub gang_operands_segments: Option<Attribute<'a>>,
    #[attr(name = "gangOperandsDeviceType")]
    pub gang_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "workerNumOperandsDeviceType")]
    pub worker_num_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "vectorOperandsDeviceType")]
    pub vector_operands_device_type: Option<Attribute<'a>>,
    pub seq: Option<Attribute<'a>>,
    pub independent: Option<Attribute<'a>>,
    pub auto_: Option<Attribute<'a>>,
    pub gang: Option<Attribute<'a>>,
    pub worker: Option<Attribute<'a>>,
    pub vector: Option<Attribute<'a>>,
    #[attr(name = "tileOperandsSegments", dense = "i32")]
    pub tile_operands_segments: Option<Attribute<'a>>,
    #[attr(name = "tileOperandsDeviceType")]
    pub tile_operands_device_type: Option<Attribute<'a>>,
    #[attr(dialect = "acc.combined_constructs")]
    pub combined: Option<Attribute<'a>>,
    pub unstructured: bool,
    pub region: RegionId,
    pub lowerbound_ty: Vec<Type<'a>>,
    pub upperbound_ty: Vec<Type<'a>>,
    pub step_ty: Vec<Type<'a>>,
    pub gang_operands_ty: Vec<Type<'a>>,
    pub worker_num_operands_ty: Vec<Type<'a>>,
    pub vector_operands_ty: Vec<Type<'a>>,
    pub tile_operands_ty: Vec<Type<'a>>,
    pub cache_operands_ty: Vec<Type<'a>>,
    pub private_operands_ty: Vec<Type<'a>>,
    pub firstprivate_operands_ty: Vec<Type<'a>>,
    pub reduction_operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_accept_0 {
            input: r#"func.func @acc_unstructured_loop() {
  acc.loop {
    acc.yield
  } attributes {independent = [#acc.device_type<none>], unstructured}
  return
}
"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_accept_1 {
            input: r#"func.func @acc_loop_container() {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index
  acc.loop {
    scf.for %arg4 = %c0 to %c10 step %c1 {
      scf.yield
    }
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}
"#,
            custom: r#"module {
  func.func @acc_loop_container() {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    acc.loop {
      scf.for %arg0 = %c0 to %c10 step %c1 {
      }
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_loop_container"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "scf.for"(%0, %1, %2) ({
      ^bb0(%arg0: index):
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_accept_2 {
            input: r#"func.func @orphan_loop(%buf: memref<8xi32>) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c8 = arith.constant 8 : index
  %c0_i32 = arith.constant 0 : i32

  acc.loop control(%i : index) = (%c0 : index) to (%c8 : index) step (%c1 : index) {
    memref.store %c0_i32, %buf[%i] : memref<8xi32>
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}
"#,
            custom: r#"module {
  func.func @orphan_loop(%arg0: memref<8xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0_i32 = arith.constant 0 : i32
    acc.loop control(%arg1 : index) = (%c0 : index) to (%c8 : index)  step (%c1 : index) {
      memref.store %c0_i32, %arg0[%arg1] : memref<8xi32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
