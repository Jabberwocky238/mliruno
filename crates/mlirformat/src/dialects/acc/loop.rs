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
#[mlir::op("acc.loop", format = "( `combined` `(` custom<CombinedConstructsLoop>($combined)^ `)` )? oilist( `gang` `` custom<GangClause>($gangOperands, type($gangOperands), $gangOperandsArgType, $gangOperandsDeviceType, $gangOperandsSegments, $gang) | `worker` `` custom<DeviceTypeOperandsWithKeywordOnly>( $workerNumOperands, type($workerNumOperands), $workerNumOperandsDeviceType, $worker) | `vector` `` custom<DeviceTypeOperandsWithKeywordOnly>($vectorOperands, type($vectorOperands), $vectorOperandsDeviceType, $vector) | `private` `(` $privateOperands `:` type($privateOperands) `)` | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `tile` `(` custom<DeviceTypeOperandsWithSegment>($tileOperands, type($tileOperands), $tileOperandsDeviceType, $tileOperandsSegments) `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)` | `cache` `(` $cacheOperands `:` type($cacheOperands) `)` ) custom<LoopControl>($region, $lowerbound, type($lowerbound), $upperbound, type($upperbound), $step, type($step)) ( `(` type($results)^ `)` )? attr-dict-with-keyword", results(results), traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource")), ods("inclusiveUpperbound" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }, "gangOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "tileOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "combined" = C::DialectCases("acc.combined_constructs", Pick::OneOf(&["kernels_loop", "parallel_loop", "serial_loop"])), "unstructured" = C::Unit), types("lowerbound" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "upperbound" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "step" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "gangOperands" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "workerNumOperands" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "vectorOperands" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "tileOperands" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "reductionOperands" = Tp::Not(&Tp::Token), "results" = Tp::Not(&Tp::Token)))]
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
        accept loop_cover_0 {
            input: r#"func.func @acc_loop_container() {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index
  acc.loop {
    scf.for %arg4 = %c0 to %c10 step %c1 {
      scf.for %arg5 = %c0 to %c10 step %c1 {
        scf.yield
      }
      scf.yield
    }
    acc.yield
  } attributes { collapse = [2], collapseDeviceType = [#acc.device_type<none>], independent = [#acc.device_type<none>]}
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
        scf.for %arg1 = %c0 to %c10 step %c1 {
        }
      }
      acc.yield
    } attributes {collapse = [2], collapseDeviceType = [#acc.device_type<none>], independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_loop_container"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.loop"() <{collapse = [2], collapseDeviceType = [#acc.device_type<none>], independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "scf.for"(%0, %1, %2) ({
      ^bb0(%arg0: index):
        "scf.for"(%0, %1, %2) ({
        ^bb0(%arg1: index):
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_1 {
            input: r#"func.func @single_loop_remark(%arg0: memref<100xf32>) {
  %c0 = arith.constant 0 : index
  %c100 = arith.constant 100 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  acc.loop tile({%c4 : index}) control(%i : index) = (%c0 : index) to (%c100 : index) step (%c1 : index) {
    %val = arith.index_castui %i : index to i32
    %fval = arith.sitofp %val : i32 to f32
    memref.store %fval, %arg0[%i] : memref<100xf32>
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}
"#,
            custom: r#"module {
  func.func @single_loop_remark(%arg0: memref<100xf32>) {
    %c0 = arith.constant 0 : index
    %c100 = arith.constant 100 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    acc.loop tile({%c4 : index}) control(%arg1 : index) = (%c0 : index) to (%c100 : index)  step (%c1 : index) {
      %0 = arith.index_castui %arg1 : index to i32
      %1 = arith.sitofp %0 : i32 to f32
      memref.store %1, %arg0[%arg1] : memref<100xf32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "single_loop_remark"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 100 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 4 : index}> : () -> index
    "acc.loop"(%0, %1, %2, %3) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0>, tileOperandsDeviceType = [#acc.device_type<none>], tileOperandsSegments = array<i32: 1>}> ({
    ^bb0(%arg1: index):
      %4 = "arith.index_castui"(%arg1) : (index) -> i32
      %5 = "arith.sitofp"(%4) : (i32) -> f32
      "memref.store"(%5, %arg0, %arg1) : (f32, memref<100xf32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_2 {
            input: r#"acc.routine @acc_routine_loop func(@orphan_loop) seq
func.func @orphan_loop(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop]>} {
  %c0 = arith.constant 0 : i32
  %c10 = arith.constant 10 : i32
  %c1 = arith.constant 1 : i32
  acc.loop control(%iv : i32) = (%c0 : i32) to (%c10 : i32) step (%c1 : i32) {
    memref.store %iv, %arg0[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
  return
}

// Nested orphan acc.loop should be converted to nested scf.for
"#,
            custom: r#"module {
  acc.routine @acc_routine_loop func(@orphan_loop) seq 
  func.func @orphan_loop(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop]>} {
    %c0_i32 = arith.constant 0 : i32
    %c10_i32 = arith.constant 10 : i32
    %c1_i32 = arith.constant 1 : i32
    acc.loop control(%arg1 : i32) = (%c0_i32 : i32) to (%c10_i32 : i32)  step (%c1_i32 : i32) {
      memref.store %arg1, %arg0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @orphan_loop, seq = [#acc.device_type<none>], sym_name = "acc_routine_loop"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.loop"(%0, %1, %2) <{inclusiveUpperbound = array<i1: true>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
    ^bb0(%arg1: i32):
      "memref.store"(%arg1, %arg0) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_loop]>} : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_3 {
            input: r#"acc.routine @routine_vector_with_loop func(@device_routine_vector_with_loop) vector
func.func @device_routine_vector_with_loop(%buf: memref<8xi32>) attributes {acc.specialized_routine = #acc.specialized_routine<@routine_vector_with_loop, <vector>, "host_routine_vector_with_loop">} {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c8 = arith.constant 8 : index
  %c0_i32 = arith.constant 0 : i32

  acc.loop control(%i : index) = (%c0 : index) to (%c8 : index) step (%c1 : index) {
    memref.store %c0_i32, %buf[%i] : memref<8xi32>
    acc.yield
  } attributes {independent = [#acc.device_type<none>], vector = [#acc.device_type<none>]}
  return
}
"#,
            custom: r#"module {
  acc.routine @routine_vector_with_loop func(@device_routine_vector_with_loop) vector 
  func.func @device_routine_vector_with_loop(%arg0: memref<8xi32>) attributes {acc.specialized_routine = #acc.specialized_routine<@routine_vector_with_loop, <vector>, "host_routine_vector_with_loop">} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0_i32 = arith.constant 0 : i32
    acc.loop vector control(%arg1 : index) = (%c0 : index) to (%c8 : index)  step (%c1 : index) {
      memref.store %c0_i32, %arg0[%arg1] : memref<8xi32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @device_routine_vector_with_loop, sym_name = "routine_vector_with_loop", vector = [#acc.device_type<none>]}> : () -> ()
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "device_routine_vector_with_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, vector = [#acc.device_type<none>]}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) {acc.specialized_routine = #acc.specialized_routine<@routine_vector_with_loop, <vector>, "host_routine_vector_with_loop">} : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_4 {
            input: r#"func.func @parallel_loop_auto_gang(%buf: memref<1xi32>) {
  %c0 = arith.constant 0 : index
  %c1_i32 = arith.constant 1 : i32
  %c10_i32 = arith.constant 10 : i32
  %c100_i32 = arith.constant 100 : i32

  %dev = acc.copyin varPtr(%buf : memref<1xi32>) -> memref<1xi32>
  acc.parallel num_gangs({%c10_i32 : i32}) dataOperands(%dev : memref<1xi32>) {
    acc.loop gang control(%arg0 : i32) = (%c1_i32 : i32) to (%c100_i32 : i32) step (%c1_i32 : i32) {
      memref.store %arg0, %dev[%c0] : memref<1xi32>
      acc.yield
    } attributes {auto_ = [#acc.device_type<none>]}
    acc.yield
  }
  acc.copyout accPtr(%dev : memref<1xi32>) to varPtr(%buf : memref<1xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @parallel_loop_auto_gang(%arg0: memref<1xi32>) {
    %c0 = arith.constant 0 : index
    %c1_i32 = arith.constant 1 : i32
    %c10_i32 = arith.constant 10 : i32
    %c100_i32 = arith.constant 100 : i32
    %0 = acc.copyin varPtr(%arg0 : memref<1xi32>) -> memref<1xi32>
    acc.parallel dataOperands(%0 : memref<1xi32>) num_gangs({%c10_i32 : i32}) {
      acc.loop gang control(%arg1 : i32) = (%c1_i32 : i32) to (%c100_i32 : i32)  step (%c1_i32 : i32) {
        memref.store %arg1, %0[%c0] : memref<1xi32>
        acc.yield
      } attributes {auto_ = [#acc.device_type<none>]}
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<1xi32>) to varPtr(%arg0 : memref<1xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_loop_auto_gang"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %4 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%2, %4) <{numGangsDeviceType = [#acc.device_type<none>], numGangsSegments = array<i32: 1>, operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      "acc.loop"(%1, %3, %1) <{auto_ = [#acc.device_type<none>], gang = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: i32):
        "memref.store"(%arg1, %4, %0) : (i32, memref<1xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_5 {
            input: r#"func.func @acc_combined() {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index

  acc.parallel combined(loop) {
    acc.loop combined(parallel) control(%arg3 : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.terminator
  }

  acc.kernels combined(loop) {
    acc.loop combined(kernels) control(%arg3 : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      acc.yield
    } attributes {auto_ = [#acc.device_type<none>]}
    acc.terminator
  }

  acc.serial combined(loop) {
    acc.loop combined(serial) control(%arg3 : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      acc.yield
    } attributes {seq = [#acc.device_type<none>]}
    acc.terminator
  }

  return
}
"#,
            custom: r#"module {
  func.func @acc_combined() {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    acc.parallel combined(loop) {
      acc.loop combined(parallel) control(%arg0 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.kernels combined(loop) {
      acc.loop combined(kernels) control(%arg0 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {auto_ = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.serial combined(loop) {
      acc.loop combined(serial) control(%arg0 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_combined"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.parallel"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %1, %2) <{combined = #acc.combined_constructs<parallel_loop>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg2: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.kernels"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %1, %2) <{auto_ = [#acc.device_type<none>], combined = #acc.combined_constructs<kernels_loop>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.serial"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %1, %2) <{combined = #acc.combined_constructs<serial_loop>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg0: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_6 {
            input: r#"func.func @worker_num_with_multi_dim_tile(%arg0: memref<100x50xf32>) {
  %c0 = arith.constant 0 : index
  %c100 = arith.constant 100 : index
  %c50 = arith.constant 50 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %c8 = arith.constant 8 : index
  %cw = arith.constant 4 : i32
  acc.loop worker(%cw : i32) vector tile({%c4 : index, %c8 : index}) control(%i : index, %j : index) = (%c0, %c0 : index, index) to (%c100, %c50 : index, index) step (%c1, %c1 : index, index) {
    %sum = arith.addi %i, %j : index
    %val = arith.index_castui %sum : index to i32
    %fval = arith.sitofp %val : i32 to f32
    memref.store %fval, %arg0[%i, %j] : memref<100x50xf32>
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}

// Test unknown tile size (*) represented as -1
// Should use default tile size (32)

// Tile loop with default tile size
"#,
            custom: r#"module {
  func.func @worker_num_with_multi_dim_tile(%arg0: memref<100x50xf32>) {
    %c0 = arith.constant 0 : index
    %c100 = arith.constant 100 : index
    %c50 = arith.constant 50 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    %c4_i32 = arith.constant 4 : i32
    acc.loop worker(%c4_i32 : i32) vector tile({%c4 : index, %c8 : index}) control(%arg1 : index, %arg2 : index) = (%c0, %c0 : index, index) to (%c100, %c50 : index, index)  step (%c1, %c1 : index, index) {
      %0 = arith.addi %arg1, %arg2 : index
      %1 = arith.index_castui %0 : index to i32
      %2 = arith.sitofp %1 : i32 to f32
      memref.store %2, %arg0[%arg1, %arg2] : memref<100x50xf32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<100x50xf32>) -> (), sym_name = "worker_num_with_multi_dim_tile"}> ({
  ^bb0(%arg0: memref<100x50xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 100 : index}> : () -> index
    %2 = "arith.constant"() <{value = 50 : index}> : () -> index
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "arith.constant"() <{value = 4 : index}> : () -> index
    %5 = "arith.constant"() <{value = 8 : index}> : () -> index
    %6 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    "acc.loop"(%0, %0, %1, %2, %3, %3, %6, %4, %5) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 2, 2, 2, 0, 1, 0, 2, 0, 0, 0, 0>, tileOperandsDeviceType = [#acc.device_type<none>], tileOperandsSegments = array<i32: 2>, vector = [#acc.device_type<none>], workerNumOperandsDeviceType = [#acc.device_type<none>]}> ({
    ^bb0(%arg1: index, %arg2: index):
      %7 = "arith.addi"(%arg1, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %8 = "arith.index_castui"(%7) : (index) -> i32
      %9 = "arith.sitofp"(%8) : (i32) -> f32
      "memref.store"(%9, %arg0, %arg1, %arg2) : (f32, memref<100x50xf32>, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, index, index, index, i32, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, gangOperandsSegments = array<i32: 0>}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop gang() {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{gangOperandsSegments = array<i32: 0>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, gangOperandsArgType = []}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop gang() {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{gangOperandsArgType = [], independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_9 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, gangOperandsDeviceType = []}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop gang() {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{gangOperandsDeviceType = [], independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_10 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, vectorOperandsDeviceType = []}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop vector() {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, vectorOperandsDeviceType = []}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_11 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, worker = []}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop worker() {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, worker = []}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_12 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @orphan_loop(%arg0: memref<8xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c0_i32 = arith.constant 0 : i32
    acc.loop cache(%arg0 : memref<8xi32>) control(%arg1 : index) = (%c0 : index) to (%c8 : index)  step (%c1 : index) {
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
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify loop_cover_13 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000104ab5d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x0000000104ab33f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000104ab6850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x0000000107c43574 llvm::LogicalResult checkPrivateOperands<mlir::acc::FirstprivateOp, mlir::acc::FirstprivateRecipeOp>(mlir::Operation*, mlir::ValueRange const&, llvm::StringRef) + 104
5  mlir-opt                 0x0000000107c4caa0 mlir::acc::LoopOp::verify() + 4696
6  mlir-opt                 0x0000000107dafc24 mlir::RegisteredOperationName::Model<mlir::acc::LoopOp>::verifyInvariants(mlir::Operation*) + 100
7  mlir-opt                 0x000000010960b9c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
8  mlir-opt                 0x000000010960bbb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x000000010960bbb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
10 mlir-opt                 0x000000010960ae80 mlir::verify(mlir::Operation*, bool) + 68
11 mlir-opt                 0x000000010951e518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
12 mlir-opt                 0x00000001094f2ef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
13 mlir-opt                 0x0000000104b142e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
14 mlir-opt                 0x0000000104b1375c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
15 mlir-opt                 0x0000000104b13538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x0000000109618d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x0000000104b0cae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x0000000104b0cfc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x0000000104b0d234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x00000001047c1970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify loop_cover_14 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.loop' op operand #3 must be variadic of integer or index, but got 'memref<8xi32>'"#,
        }
        reject_verify loop_cover_15 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x000000010056dd74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x000000010056b3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x000000010056e850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x00000001036fb124 llvm::LogicalResult checkPrivateOperands<mlir::acc::PrivateOp, mlir::acc::PrivateRecipeOp>(mlir::Operation*, mlir::ValueRange const&, llvm::StringRef) + 104
5  mlir-opt                 0x0000000103704a00 mlir::acc::LoopOp::verify() + 4536
6  mlir-opt                 0x0000000103867c24 mlir::RegisteredOperationName::Model<mlir::acc::LoopOp>::verifyInvariants(mlir::Operation*) + 100
7  mlir-opt                 0x00000001050c39c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
8  mlir-opt                 0x00000001050c3bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x00000001050c3bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
10 mlir-opt                 0x00000001050c2e80 mlir::verify(mlir::Operation*, bool) + 68
11 mlir-opt                 0x0000000104fd6518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
12 mlir-opt                 0x0000000104faaef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
13 mlir-opt                 0x00000001005cc2e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
14 mlir-opt                 0x00000001005cb75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
15 mlir-opt                 0x00000001005cb538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x00000001050d0d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x00000001005c4ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x00000001005c4fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x00000001005c5234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x0000000100279970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify loop_cover_16 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000102461d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x000000010245f3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000102462850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x00000001055ef9c4 llvm::LogicalResult checkPrivateOperands<mlir::acc::ReductionOp, mlir::acc::ReductionRecipeOp>(mlir::Operation*, mlir::ValueRange const&, llvm::StringRef) + 104
5  mlir-opt                 0x00000001055f8ae0 mlir::acc::LoopOp::verify() + 4760
6  mlir-opt                 0x000000010575bc24 mlir::RegisteredOperationName::Model<mlir::acc::LoopOp>::verifyInvariants(mlir::Operation*) + 100
7  mlir-opt                 0x0000000106fb79c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
8  mlir-opt                 0x0000000106fb7bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x0000000106fb7bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
10 mlir-opt                 0x0000000106fb6e80 mlir::verify(mlir::Operation*, bool) + 68
11 mlir-opt                 0x0000000106eca518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
12 mlir-opt                 0x0000000106e9eef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
13 mlir-opt                 0x00000001024c02e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
14 mlir-opt                 0x00000001024bf75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
15 mlir-opt                 0x00000001024bf538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x0000000106fc4d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x00000001024b8ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x00000001024b8fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x00000001024b9234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x000000010216d970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify loop_cover_17 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg0: memref<8xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "acc.loop"(%0, %2, %1, %arg0) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: index):
      "memref.store"(%3, %arg0, %arg1) : (i32, memref<8xi32>, index) -> ()
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.loop' op operand #3 must be variadic of integer or index, but got 'memref<8xi32>'"#,
        }
        reject_verify loop_cover_18 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    %rx = "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured}> ({
      "acc.yield"() : () -> ()
    }) : () -> (i32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.loop' op along control flow edge from Operation acc.yield to Operation acc.loop: region branch point has 0 operands, but region successor needs 1 inputs"#,
        }
    }
}
