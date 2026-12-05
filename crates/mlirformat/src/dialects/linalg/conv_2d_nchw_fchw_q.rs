#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.conv_2d_nchw_fchw_q`（OpDSL）。"]
#[mlir::op(
    "linalg.conv_2d_nchw_fchw_q",
    verifier,
    custom,
    results(result_tensors),
    ods(
        "strides" = C::Elements {
            elem: Elem::Int(64),
            shape: Some(&[2])
        },
        "dilations" = C::Elements {
            elem: Elem::Int(64),
            shape: Some(&[2])
        }
    ),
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
pub struct Conv2dNchwFchwQ<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "strides")]
    pub strides: Option<Attribute<'a>>,
    #[attr(name = "dilations")]
    pub dilations: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for Conv2dNchwFchwQ<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Conv2dNchwFchwQ::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        Named::print(p,
                &[("strides", self.strides.as_ref()),
                            ("dilations", self.dilations.as_ref())], &p.attributes(op),
                (&parts.inputs, &parts.inputs_ty),
                (&parts.outputs, &parts.outputs_ty), &parts.result_tensors,
                &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Conv2dNchwFchwQ<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        n.memoize(<Self as mlircontext::Op>::SPEC.name);
        let all = n.attrs.clone();
        let strides = n.take("strides");
        let dilations = n.take("dilations");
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
                return p.err("linalg.conv_2d_nchw_fchw_q: the region builder cannot build a body for these types");
            };
        let (__inputs, __outputs, __strides, __dilations, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, strides, dilations, region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = Conv2dNchwFchwQ { strides: __strides, dilations: __dilations, ..Default::default() };
        let state = Conv2dNchwFchwQ::state(Conv2dNchwFchwQParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for Conv2dNchwFchwQ<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for Conv2dNchwFchwQ<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> Conv2dNchwFchwQ<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::memoized(ssa, op, "linalg.conv_2d_nchw_fchw_q").unwrap_or_default())
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for Conv2dNchwFchwQ<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for Conv2dNchwFchwQ<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept conv_2d_nchw_fchw_q_accept_0 {
            input: r#"func.func @conv2d_channel_first_q(%img: tensor<100x3x224x224xi32>, %filt: tensor<64x3x5x5xi32>, %a: i32, %b: i32) -> tensor<100x64x220x220xi32> {
  %init = arith.constant dense<0> : tensor<100x64x220x220xi32>
  %1 = linalg.conv_2d_nchw_fchw_q  {dilations = dense<1> : tensor<2xi64>,
      strides = dense<1> : tensor<2xi64>}
    ins(%img, %filt, %a, %b : tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32)
    outs(%init : tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
  return %1 : tensor<100x64x220x220xi32>
}
"#,
            custom: r#"module {
  func.func @conv2d_channel_first_q(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32) -> tensor<100x64x220x220xi32> {
    %cst = arith.constant dense<0> : tensor<100x64x220x220xi32>
    %0 = linalg.conv_2d_nchw_fchw_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg2, %arg3 : tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) outs(%cst : tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    return %0 : tensor<100x64x220x220xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %0) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32, tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept conv_2d_nchw_fchw_q_accept_1 {
            input: r#"func.func @conv2d_channel_first_q_promote(%img: tensor<100x3x224x224xi8>, %filt: tensor<64x3x5x5xi8>, %a: i8, %b: i8) -> tensor<100x64x220x220xi32> {
  %init = arith.constant dense<0> : tensor<100x64x220x220xi32>
  %1 = linalg.conv_2d_nchw_fchw_q  {dilations = dense<1> : tensor<2xi64>,
      strides = dense<1> : tensor<2xi64>}
    ins(%img, %filt, %a, %b : tensor<100x3x224x224xi8>, tensor<64x3x5x5xi8>, i8, i8)
    outs(%init : tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
  return %1 : tensor<100x64x220x220xi32>
}
"#,
            custom: r#"module {
  func.func @conv2d_channel_first_q_promote(%arg0: tensor<100x3x224x224xi8>, %arg1: tensor<64x3x5x5xi8>, %arg2: i8, %arg3: i8) -> tensor<100x64x220x220xi32> {
    %cst = arith.constant dense<0> : tensor<100x64x220x220xi32>
    %0 = linalg.conv_2d_nchw_fchw_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg2, %arg3 : tensor<100x3x224x224xi8>, tensor<64x3x5x5xi8>, i8, i8) outs(%cst : tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    return %0 : tensor<100x64x220x220xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi8>, tensor<64x3x5x5xi8>, i8, i8) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q_promote"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi8>, %arg1: tensor<64x3x5x5xi8>, %arg2: i8, %arg3: i8):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %0) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg4: i8, %arg5: i8, %arg6: i8, %arg7: i8, %arg8: i32):
      %2 = "arith.extsi"(%arg4) : (i8) -> i32
      %3 = "arith.extsi"(%arg6) : (i8) -> i32
      %4 = "arith.subi"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.extsi"(%arg5) : (i8) -> i32
      %6 = "arith.extsi"(%arg7) : (i8) -> i32
      %7 = "arith.subi"(%5, %6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %8 = "arith.muli"(%4, %7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %9 = "arith.addi"(%arg8, %8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%9) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi8>, tensor<64x3x5x5xi8>, i8, i8, tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept conv_2d_nchw_fchw_q_cover_0 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %0) <{operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32, tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @conv2d_channel_first_q(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32) -> tensor<100x64x220x220xi32> {
    %cst = arith.constant dense<0> : tensor<100x64x220x220xi32>
    %0 = linalg.conv_2d_nchw_fchw_q {strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg2, %arg3 : tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) outs(%cst : tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    return %0 : tensor<100x64x220x220xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %0) <{operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32, tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept conv_2d_nchw_fchw_q_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %0) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32, tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @conv2d_channel_first_q(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32) -> tensor<100x64x220x220xi32> {
    %cst = arith.constant dense<0> : tensor<100x64x220x220xi32>
    %0 = linalg.conv_2d_nchw_fchw_q {dilations = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg2, %arg3 : tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) outs(%cst : tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    return %0 : tensor<100x64x220x220xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %0) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32, tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify conv_2d_nchw_fchw_q_cover_2 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%0) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 0, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x64x220x220xi32>) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
        reject_verify conv_2d_nchw_fchw_q_cover_3 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>, sym_name = "conv2d_channel_first_q"}> ({
  ^bb0(%arg0: tensor<100x3x224x224xi32>, %arg1: tensor<64x3x5x5xi32>, %arg2: i32, %arg3: i32):
    %0 = "arith.constant"() <{value = dense<0> : tensor<100x64x220x220xi32>}> : () -> tensor<100x64x220x220xi32>
    %1 = "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 0>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
      %2 = "arith.subi"(%arg4, %arg6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.muli"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %5 = "arith.addi"(%arg8, %4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (tensor<100x3x224x224xi32>, tensor<64x3x5x5xi32>, i32, i32) -> tensor<100x64x220x220xi32>
    "func.return"(%1) : (tensor<100x64x220x220xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
        accept conv_2d_nchw_fchw_q_memref_hand_cover_0 {
            input: r#"func.func @f(%i0: memref<100x3x224x224xi32>, %i1: memref<64x3x5x5xi32>, %i2: i32, %i3: i32, %o0: memref<100x64x220x220xi32>) {
  linalg.conv_2d_nchw_fchw_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%i0, %i1, %i2, %i3 : memref<100x3x224x224xi32>, memref<64x3x5x5xi32>, i32, i32) outs(%o0 : memref<100x64x220x220xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<100x3x224x224xi32>, %arg1: memref<64x3x5x5xi32>, %arg2: i32, %arg3: i32, %arg4: memref<100x64x220x220xi32>) {
    linalg.conv_2d_nchw_fchw_q {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1, %arg2, %arg3 : memref<100x3x224x224xi32>, memref<64x3x5x5xi32>, i32, i32) outs(%arg4 : memref<100x64x220x220xi32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d4, d2 + d5, d3 + d6)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d1, d4, d5, d6)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> ()>
#map3 = affine_map<(d0, d1, d2, d3, d4, d5, d6) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<100x3x224x224xi32>, memref<64x3x5x5xi32>, i32, i32, memref<100x64x220x220xi32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<100x3x224x224xi32>, %arg1: memref<64x3x5x5xi32>, %arg2: i32, %arg3: i32, %arg4: memref<100x64x220x220xi32>):
    "linalg.conv_2d_nchw_fchw_q"(%arg0, %arg1, %arg2, %arg3, %arg4) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 4, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32):
      %0 = "arith.subi"(%arg5, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %1 = "arith.subi"(%arg6, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %2 = "arith.muli"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %3 = "arith.addi"(%arg9, %2) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%3) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2, #map2, #map3]} : (memref<100x3x224x224xi32>, memref<64x3x5x5xi32>, i32, i32, memref<100x64x220x220xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

