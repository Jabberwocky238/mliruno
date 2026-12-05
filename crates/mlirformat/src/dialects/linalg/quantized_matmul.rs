#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.quantized_matmul`（OpDSL）。"]
#[mlir::op(
    "linalg.quantized_matmul",
    verifier,
    custom,
    results(result_tensors),
    types(
        "inputs" = Tp::Not(&Tp::Token),
        "outputs" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result_tensors" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct QuantizedMatmul<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for QuantizedMatmul<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = QuantizedMatmul::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        Named::print(p, &[], &p.attributes(op), (&parts.inputs, &parts.inputs_ty),
                (&parts.outputs, &parts.outputs_ty), &parts.result_tensors,
                &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for QuantizedMatmul<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        n.memoize(<Self as mlircontext::Op>::SPEC.name);
        let all = n.attrs.clone();
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Binary("add", &Scalar::Arg(4),
                                &Scalar::Binary("mul",
                                        &Scalar::Binary("sub",
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4), &Scalar::Arg(0)),
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4), &Scalar::Arg(2))),
                                        &Scalar::Binary("sub",
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4), &Scalar::Arg(1)),
                                                &Scalar::Cast(Cast::Signed, Ty::Arg(4),
                                                        &Scalar::Arg(3)))))]) else {
                return p.err("linalg.quantized_matmul: the region builder cannot build a body for these types");
            };
        let (__inputs, __outputs, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = QuantizedMatmul { ..Default::default() };
        let state = QuantizedMatmul::state(QuantizedMatmulParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for QuantizedMatmul<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for QuantizedMatmul<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> QuantizedMatmul<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::memoized(ssa, op, "linalg.quantized_matmul").unwrap_or_default())
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for QuantizedMatmul<'a> {
    fn get_indexing_maps<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Attribute<'a> {
        self.indexing(ssa, op).attr()
    }

    fn get_indexing_maps_array<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<mlircontext::AffineMap> {
        self.indexing(ssa, op).maps()
    }

    fn get_matching_indexing_map<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, op_operand: crate::Operand) -> mlircontext::AffineMap {
        self.indexing(ssa, op).matching(op_operand)
    }

    fn get_loops_to_shapes_map<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> mlircontext::AffineMap {
        self.indexing(ssa, op).loops_to_shapes()
    }

    fn get_shapes_to_loops_map<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> mlircontext::AffineMap {
        self.indexing(ssa, op).shapes_to_loops()
    }

    fn get_static_operand_shape<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, op_operand: crate::Operand) -> alloc::vec::Vec<i64> {
        self.indexing(ssa, op).static_operand_shape(op_operand)
    }

    fn get_static_loop_ranges<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<i64> {
        self.indexing(ssa, op).static_loop_ranges()
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for QuantizedMatmul<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept quantized_matmul_upstream {
            input: r#"#SparseVector = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#DCSR = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
func.func @quantized_matmul(%input1: tensor<5x3xi8>,
                       %input2: tensor<3x6xi8, #DCSR>,
                       %output: tensor<5x6xi64>) -> tensor<5x6xi64> {
  %c0 = arith.constant 0 : i32
  %c2 = arith.constant 2 : i32
  %0 = linalg.quantized_matmul
    ins(%input1, %input2, %c2, %c0 : tensor<5x3xi8>, tensor<3x6xi8, #DCSR>, i32, i32)
    outs(%output : tensor<5x6xi64>) -> tensor<5x6xi64>
  return %0: tensor<5x6xi64>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @quantized_matmul(%arg0: tensor<5x3xi8>, %arg1: tensor<3x6xi8, #sparse>, %arg2: tensor<5x6xi64>) -> tensor<5x6xi64> {
    %c0_i32 = arith.constant 0 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = linalg.quantized_matmul ins(%arg0, %arg1, %c2_i32, %c0_i32 : tensor<5x3xi8>, tensor<3x6xi8, #sparse>, i32, i32) outs(%arg2 : tensor<5x6xi64>) -> tensor<5x6xi64>
    return %0 : tensor<5x6xi64>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> ()>
#map3 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, tensor<5x6xi64>) -> tensor<5x6xi64>, sym_name = "quantized_matmul"}> ({
  ^bb0(%arg0: tensor<5x3xi8>, %arg1: tensor<3x6xi8, #sparse>, %arg2: tensor<5x6xi64>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "linalg.quantized_matmul"(%arg0, %arg1, %1, %0, %arg2) <{operandSegmentSizes = array<i32: 4, 1>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i32, %arg6: i32, %arg7: i64):
      %3 = "arith.extsi"(%arg3) : (i8) -> i64
      %4 = "arith.extsi"(%arg5) : (i32) -> i64
      %5 = "arith.subi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %6 = "arith.extsi"(%arg4) : (i8) -> i64
      %7 = "arith.extsi"(%arg6) : (i32) -> i64
      %8 = "arith.subi"(%6, %7) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %9 = "arith.muli"(%5, %8) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %10 = "arith.addi"(%arg7, %9) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "linalg.yield"(%10) : (i64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, i32, i32, tensor<5x6xi64>) -> tensor<5x6xi64>
    "func.return"(%2) : (tensor<5x6xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify quantized_matmul_cover_0 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> ()>
#map3 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, tensor<5x6xi64>) -> tensor<5x6xi64>, sym_name = "quantized_matmul"}> ({
  ^bb0(%arg0: tensor<5x3xi8>, %arg1: tensor<3x6xi8, #sparse>, %arg2: tensor<5x6xi64>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "linalg.quantized_matmul"(%arg2) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i32, %arg6: i32, %arg7: i64):
      %3 = "arith.extsi"(%arg3) : (i8) -> i64
      %4 = "arith.extsi"(%arg5) : (i32) -> i64
      %5 = "arith.subi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %6 = "arith.extsi"(%arg4) : (i8) -> i64
      %7 = "arith.extsi"(%arg6) : (i32) -> i64
      %8 = "arith.subi"(%6, %7) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %9 = "arith.muli"(%5, %8) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %10 = "arith.addi"(%arg7, %9) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "linalg.yield"(%10) : (i64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<5x6xi64>) -> tensor<5x6xi64>
    "func.return"(%2) : (tensor<5x6xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.quantized_matmul' op expected the number of indexing_map (5) to be equal to the number of input/output operands (1)"#,
        }
        reject_verify quantized_matmul_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> ()>
#map3 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, tensor<5x6xi64>) -> tensor<5x6xi64>, sym_name = "quantized_matmul"}> ({
  ^bb0(%arg0: tensor<5x3xi8>, %arg1: tensor<3x6xi8, #sparse>, %arg2: tensor<5x6xi64>):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "linalg.quantized_matmul"(%arg0, %arg1, %1, %0) <{operandSegmentSizes = array<i32: 4, 0>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i32, %arg6: i32, %arg7: i64):
      %3 = "arith.extsi"(%arg3) : (i8) -> i64
      %4 = "arith.extsi"(%arg5) : (i32) -> i64
      %5 = "arith.subi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %6 = "arith.extsi"(%arg4) : (i8) -> i64
      %7 = "arith.extsi"(%arg6) : (i32) -> i64
      %8 = "arith.subi"(%6, %7) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %9 = "arith.muli"(%5, %8) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %10 = "arith.addi"(%arg7, %9) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "linalg.yield"(%10) : (i64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<5x3xi8>, tensor<3x6xi8, #sparse>, i32, i32) -> tensor<5x6xi64>
    "func.return"(%2) : (tensor<5x6xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.yield' op expected number of yield values (1) to match the number of inits / outs operands of the enclosing LinalgOp (0)"#,
        }
        accept quantized_matmul_memref_hand_cover_0 {
            input: r#"func.func @f(%i0: memref<5x3xi8>, %i1: memref<3x6xi8>, %i2: i32, %i3: i32, %o0: memref<5x6xi64>) {
  linalg.quantized_matmul ins(%i0, %i1, %i2, %i3 : memref<5x3xi8>, memref<3x6xi8>, i32, i32) outs(%o0 : memref<5x6xi64>)
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<5x3xi8>, %arg1: memref<3x6xi8>, %arg2: i32, %arg3: i32, %arg4: memref<5x6xi64>) {
    linalg.quantized_matmul ins(%arg0, %arg1, %arg2, %arg3 : memref<5x3xi8>, memref<3x6xi8>, i32, i32) outs(%arg4 : memref<5x6xi64>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> ()>
#map3 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<5x3xi8>, memref<3x6xi8>, i32, i32, memref<5x6xi64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<5x3xi8>, %arg1: memref<3x6xi8>, %arg2: i32, %arg3: i32, %arg4: memref<5x6xi64>):
    "linalg.quantized_matmul"(%arg0, %arg1, %arg2, %arg3, %arg4) <{operandSegmentSizes = array<i32: 4, 1>}> ({
    ^bb0(%arg5: i8, %arg6: i8, %arg7: i32, %arg8: i32, %arg9: i64):
      %0 = "arith.extsi"(%arg5) : (i8) -> i64
      %1 = "arith.extsi"(%arg7) : (i32) -> i64
      %2 = "arith.subi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %3 = "arith.extsi"(%arg6) : (i8) -> i64
      %4 = "arith.extsi"(%arg8) : (i32) -> i64
      %5 = "arith.subi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %6 = "arith.muli"(%2, %5) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %7 = "arith.addi"(%arg9, %6) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      "linalg.yield"(%7) : (i64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (memref<5x3xi8>, memref<3x6xi8>, i32, i32, memref<5x6xi64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

