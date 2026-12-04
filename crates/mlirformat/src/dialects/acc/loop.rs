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
#[mlir::op(
    "acc.loop",
    format = "(`combined` `(` custom<CombinedConstructsLoop>($combined)^ `)`)? oilist(`gang` `` custom<GangClause>($gangOperands, type($gangOperands), $gangOperandsArgType, $gangOperandsDeviceType, $gangOperandsSegments, $gang) | `worker` `` custom<DeviceTypeOperandsWithKeywordOnly>($workerNumOperands, type($workerNumOperands), $workerNumOperandsDeviceType, $worker) | `vector` `` custom<DeviceTypeOperandsWithKeywordOnly>($vectorOperands, type($vectorOperands), $vectorOperandsDeviceType, $vector) | `private` `(` $privateOperands `:` type($privateOperands) `)` | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `tile` `(` custom<DeviceTypeOperandsWithSegment>($tileOperands, type($tileOperands), $tileOperandsDeviceType, $tileOperandsSegments) `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)` | `cache` `(` $cacheOperands `:` type($cacheOperands) `)`) custom<LoopControl>($region, $lowerbound, type($lowerbound), $upperbound, type($upperbound), $step, type($step)) (`(` type($results)^ `)`)? attr-dict-with-keyword",
    results(results),
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        HasRecursiveMemoryEffects
    ),
    effects(write(
        op,
        resource = "ConstructResource"
    )),
    ods(
        "inclusiveUpperbound" = C::DenseArray {
            elem: Elem::Int(1),
            order: None,
            min: None
        },
        "gangOperandsSegments" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "tileOperandsSegments" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "combined" = C::DialectCases(
            "acc.combined_constructs",
            Pick::OneOf(&[
                "kernels_loop",
                "parallel_loop",
                "serial_loop"
            ])
        ),
        "unstructured" = C::Unit
    ),
    types(
        "lowerbound" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "upperbound" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "step" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "gangOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "workerNumOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "vectorOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "tileOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "reductionOperands" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    ),
    verifier
)]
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

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for LoopOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first())
                && let Some(b) = ir.blocks(*r).first()
                && let Some(y) = ir.last_op(*b)
                && ir.name(y) == "acc.yield"
                && ir.operands(y).len() != v.ssa().results(op).len()
            {
                return Err(alloc::format!(
                    "along control flow edge from Operation acc.yield to Operation acc.loop: region branch point has {} operands, but region successor needs {} inputs",
                    ir.operands(y).len(),
                    v.ssa().results(op).len()
                ));
            }
            Ok(())
        })
    }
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
        accept loop_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, worker = [#acc.device_type<none>]}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop worker {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured, worker = [#acc.device_type<none>]}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_8 {
            input: r#"acc.private.recipe @privatization_memref_i64 : memref<i64> init {
^bb0(%arg0: memref<i64>):
  %0 = memref.alloca() : memref<i64>
  acc.yield %0 : memref<i64>
} destroy {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  acc.terminator
}
func.func @private_i64(%arg0 : memref<i64>) {
  %c16 = arith.constant 16 : index
  %c1 = arith.constant 1 : index
  %priv = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
  acc.loop private(%priv : memref<i64>) control(%siv : index) = (%c1 : index) to (%c16 : index) step (%c1 : index) {
    %iv_i64 = arith.index_cast %siv : index to i64
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}
func.func @par_private_i64(%arg0 : memref<i64>) {
  %c16 = arith.constant 16 : index
  %c1 = arith.constant 1 : index
  %priv = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
  acc.parallel private(%priv : memref<i64>) {
    acc.loop control(%siv : index) = (%c1 : index) to (%c16 : index) step (%c1 : index) {
      %iv_i64 = arith.index_cast %siv : index to i64
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_i64 : memref<i64> init {
  ^bb0(%arg0: memref<i64>):
    %alloca = memref.alloca() : memref<i64>
    acc.yield %alloca : memref<i64>
  } destroy {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    acc.terminator
  }
  func.func @private_i64(%arg0: memref<i64>) {
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    %0 = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
    acc.loop private(%0 : memref<i64>) control(%arg1 : index) = (%c1 : index) to (%c16 : index)  step (%c1 : index) {
      %1 = arith.index_cast %arg1 : index to i64
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
  func.func @par_private_i64(%arg0: memref<i64>) {
    %c16 = arith.constant 16 : index
    %c1 = arith.constant 1 : index
    %0 = acc.private varPtr(%arg0 : memref<i64>) recipe(@privatization_memref_i64) -> memref<i64> {implicit = true, name = ""}
    acc.parallel private(%0 : memref<i64>) {
      acc.loop control(%arg1 : index) = (%c1 : index) to (%c16 : index)  step (%c1 : index) {
        %1 = arith.index_cast %arg1 : index to i64
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg6: memref<i64>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "acc.yield"(%8) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg4: memref<i64>, %arg5: memref<i64>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "private_i64"}> ({
  ^bb0(%arg2: memref<i64>):
    %4 = "arith.constant"() <{value = 16 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1 : index}> : () -> index
    %6 = "acc.private"(%arg2) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.loop"(%5, %4, %5, %6) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
    ^bb0(%arg3: index):
      %7 = "arith.index_cast"(%arg3) : (index) -> i64
      "acc.yield"() : () -> ()
    }) : (index, index, index, memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "par_private_i64"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "arith.constant"() <{value = 16 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.parallel"(%2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%1, %0, %1) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index):
        %3 = "arith.index_cast"(%arg1) : (index) -> i64
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_9 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i32 : memref<i32> reduction_operator <add> init {
^bb0(%arg0: memref<i32>):
  %c0_i32 = arith.constant 0 : i32
  %alloc = memref.alloca() : memref<i32>
  acc.yield %alloc : memref<i32>
} combiner {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  %1 = memref.load %arg1[] : memref<i32>
  %2 = arith.addi %0, %1 : i32
  acc.yield %arg0 : memref<i32>
}
func.func @test_reduction_implicit_copy() {
  %c1_i32 = arith.constant 1 : i32
  %c100_i32 = arith.constant 100 : i32
  %c0_i32 = arith.constant 0 : i32
  %r = memref.alloca() : memref<i32>
  acc.parallel {
    %red_var = acc.reduction varPtr(%r : memref<i32>) recipe(@reduction_add_memref_i32) -> memref<i32> {name = "r"}
    acc.loop reduction(%red_var : memref<i32>) control(%iv : i32) = (%c1_i32 : i32) to (%c100_i32 : i32) step (%c1_i32 : i32) {
      %load = memref.load %red_var[] : memref<i32>
      %add = arith.addi %load, %c1_i32 : i32
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i32 : memref<i32> reduction_operator <add> init {
  ^bb0(%arg0: memref<i32>):
    %c0_i32 = arith.constant 0 : i32
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } combiner {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    %1 = memref.load %arg1[] : memref<i32>
    %2 = arith.addi %0, %1 : i32
    acc.yield %arg0 : memref<i32>
  }
  func.func @test_reduction_implicit_copy() {
    %c1_i32 = arith.constant 1 : i32
    %c100_i32 = arith.constant 100 : i32
    %c0_i32 = arith.constant 0 : i32
    %alloca = memref.alloca() : memref<i32>
    acc.parallel {
      %0 = acc.reduction varPtr(%alloca : memref<i32>) recipe(@reduction_add_memref_i32) -> memref<i32> {name = "r"}
      acc.loop reduction(%0 : memref<i32>) control(%arg0 : i32) = (%c1_i32 : i32) to (%c100_i32 : i32)  step (%c1_i32 : i32) {
        %1 = memref.load %0[] : memref<i32>
        %2 = arith.addi %1, %c1_i32 : i32
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg3: memref<i32>):
    %10 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %11 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%11) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg1: memref<i32>, %arg2: memref<i32>):
    %7 = "memref.load"(%arg1) : (memref<i32>) -> i32
    %8 = "memref.load"(%arg2) : (memref<i32>) -> i32
    %9 = "arith.addi"(%7, %8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "acc.yield"(%arg1) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_reduction_implicit_copy"}> ({
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %4 = "acc.reduction"(%3) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "r", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
      "acc.loop"(%0, %1, %0, %4) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      ^bb0(%arg0: i32):
        %5 = "memref.load"(%4) : (memref<i32>) -> i32
        %6 = "arith.addi"(%5, %0) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "acc.yield"() : () -> ()
      }) : (i32, i32, i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_10 {
            input: r#"acc.firstprivate.recipe @privatization_memref_10xf32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} copy {
^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
  acc.terminator
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32> 
  acc.terminator
}

func.func @f(%b: memref<10xf32>, %n: i64) {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index
  %fp = acc.firstprivate varPtr(%b : memref<10xf32>) recipe(@privatization_memref_10xf32) -> memref<10xf32>
  acc.loop gang({num=%n : i64}) vector(%n : i64) firstprivate(%fp : memref<10xf32>) control(%iv : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
    acc.yield
  } attributes {independent = [#acc.device_type<none>]}
  return
}
"#,
            custom: r#"module {
  acc.firstprivate.recipe @privatization_memref_10xf32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } copy {
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  func.func @f(%arg0: memref<10xf32>, %arg1: i64) {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    %0 = acc.firstprivate varPtr(%arg0 : memref<10xf32>) recipe(@privatization_memref_10xf32) -> memref<10xf32>
    acc.loop gang({num=%arg1 : i64}) vector(%arg1 : i64) firstprivate(%0 : memref<10xf32>) control(%arg2 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.firstprivate.recipe"() <{sym_name = "privatization_memref_10xf32", type = memref<10xf32>}> ({
  ^bb0(%arg6: memref<10xf32>):
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%4) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg4: memref<10xf32>, %arg5: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg3: memref<10xf32>):
    "memref.dealloc"(%arg3) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: i64):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "acc.firstprivate"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10xf32, structured = true, varType = f32}> : (memref<10xf32>) -> memref<10xf32>
    "acc.loop"(%0, %1, %2, %arg1, %arg1, %3) <{gang = [], gangOperandsArgType = [#acc.gang_arg_type<Num>], gangOperandsDeviceType = [#acc.device_type<none>], gangOperandsSegments = array<i32: 1>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 0, 0, 0, 1, 0>, vectorOperandsDeviceType = [#acc.device_type<none>]}> ({
    ^bb0(%arg2: index):
      "acc.yield"() : () -> ()
    }) : (index, index, index, i64, i64, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for LoopOp<'a> {}
