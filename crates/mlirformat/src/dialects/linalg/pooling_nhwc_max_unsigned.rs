#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.pooling_nhwc_max_unsigned`（OpDSL）。"]
#[mlir::op(
    "linalg.pooling_nhwc_max_unsigned",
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
pub struct PoolingNhwcMaxUnsigned<'a> {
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

impl<'a> crate::Print<'a> for PoolingNhwcMaxUnsigned<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = PoolingNhwcMaxUnsigned::parts(p.ssa(), op);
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

impl<'a> Parse<'a> for PoolingNhwcMaxUnsigned<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        n.memoize(<Self as mlircontext::Op>::SPEC.name);
        let all = n.attrs.clone();
        let strides = n.take("strides");
        let dilations = n.take("dilations");
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Binary("max_unsigned", &Scalar::Arg(2),
                                &Scalar::Cast(Cast::Unsigned, Ty::Arg(2),
                                        &Scalar::Arg(0)))]) else {
                return p.err("linalg.pooling_nhwc_max_unsigned: the region builder cannot build a body for these types");
            };
        let (__inputs, __outputs, __strides, __dilations, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, strides, dilations, region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = PoolingNhwcMaxUnsigned { strides: __strides, dilations: __dilations, ..Default::default() };
        let state = PoolingNhwcMaxUnsigned::state(PoolingNhwcMaxUnsignedParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for PoolingNhwcMaxUnsigned<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for PoolingNhwcMaxUnsigned<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> PoolingNhwcMaxUnsigned<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::memoized(ssa, op, "linalg.pooling_nhwc_max_unsigned").unwrap_or_default())
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for PoolingNhwcMaxUnsigned<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for PoolingNhwcMaxUnsigned<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pooling_nhwc_max_unsigned_accept_0 {
            input: r#"func.func @generalize_pooling_nhwc_max_unsigned_i32(%input : tensor<1x4x16x1xi32>, %shape: tensor<2x2xi32>, %output: tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32> {
  %0 = linalg.pooling_nhwc_max_unsigned {dilations = dense<[1, 2]> : tensor<2xi64>, strides = dense<[2, 4]> : tensor<2xi64>}
    ins(%input, %shape : tensor<1x4x16x1xi32>, tensor<2x2xi32>) outs(%output : tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
  return %0: tensor<1x2x4x1xi32>
}
"#,
            custom: r#"module {
  func.func @generalize_pooling_nhwc_max_unsigned_i32(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32> {
    %0 = linalg.pooling_nhwc_max_unsigned {dilations = dense<[1, 2]> : tensor<2xi64>, strides = dense<[2, 4]> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x16x1xi32>, tensor<2x2xi32>) outs(%arg2 : tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    return %0 : tensor<1x2x4x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1, %arg2) <{dilations = dense<[1, 2]> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 4]> : tensor<2xi64>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_unsigned_accept_1 {
            input: r#"func.func @pooling_nhwc_max_unsigned_i32(%input: tensor<1x4x4x1xi32>) -> tensor<1x2x2x1xi32> {
  %fake = tensor.empty() : tensor<3x3xi32>
  %init = tensor.empty() : tensor<1x2x2x1xi32>
  %cst = arith.constant 0 : i32
  %fill = linalg.fill ins(%cst : i32) outs(%init : tensor<1x2x2x1xi32>) -> tensor<1x2x2x1xi32>
  %res = linalg.pooling_nhwc_max_unsigned {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
    ins(%input, %fake: tensor<1x4x4x1xi32>, tensor<3x3xi32>)
    outs(%fill: tensor<1x2x2x1xi32>) -> tensor<1x2x2x1xi32>
  return %res : tensor<1x2x2x1xi32>
}
"#,
            custom: r#"module {
  func.func @pooling_nhwc_max_unsigned_i32(%arg0: tensor<1x4x4x1xi32>) -> tensor<1x2x2x1xi32> {
    %0 = tensor.empty() : tensor<3x3xi32>
    %1 = tensor.empty() : tensor<1x2x2x1xi32>
    %c0_i32 = arith.constant 0 : i32
    %2 = linalg.fill ins(%c0_i32 : i32) outs(%1 : tensor<1x2x2x1xi32>) -> tensor<1x2x2x1xi32>
    %3 = linalg.pooling_nhwc_max_unsigned {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %0 : tensor<1x4x4x1xi32>, tensor<3x3xi32>) outs(%2 : tensor<1x2x2x1xi32>) -> tensor<1x2x2x1xi32>
    return %3 : tensor<1x2x2x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x1xi32>) -> tensor<1x2x2x1xi32>, sym_name = "pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x4x1xi32>):
    %0 = "tensor.empty"() : () -> tensor<3x3xi32>
    %1 = "tensor.empty"() : () -> tensor<1x2x2x1xi32>
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "linalg.fill"(%2, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: i32, %arg5: i32):
      "linalg.yield"(%arg4) : (i32) -> ()
    }) : (i32, tensor<1x2x2x1xi32>) -> tensor<1x2x2x1xi32>
    %4 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %0, %3) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg1: i32, %arg2: i32, %arg3: i32):
      %5 = "arith.maxui"(%arg3, %arg1) : (i32, i32) -> i32
      "linalg.yield"(%5) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x4x1xi32>, tensor<3x3xi32>, tensor<1x2x2x1xi32>) -> tensor<1x2x2x1xi32>
    "func.return"(%4) : (tensor<1x2x2x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_unsigned_cover_0 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 4]> : tensor<2xi64>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @generalize_pooling_nhwc_max_unsigned_i32(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32> {
    %0 = linalg.pooling_nhwc_max_unsigned {strides = dense<[2, 4]> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x16x1xi32>, tensor<2x2xi32>) outs(%arg2 : tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    return %0 : tensor<1x2x4x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 4]> : tensor<2xi64>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_unsigned_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1, %arg2) <{dilations = dense<[1, 2]> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @generalize_pooling_nhwc_max_unsigned_i32(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32> {
    %0 = linalg.pooling_nhwc_max_unsigned {dilations = dense<[1, 2]> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<1x4x16x1xi32>, tensor<2x2xi32>) outs(%arg2 : tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    return %0 : tensor<1x2x4x1xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1, %arg2) <{dilations = dense<[1, 2]> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify pooling_nhwc_max_unsigned_cover_2 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg2) <{dilations = dense<[1, 2]> : tensor<2xi64>, operandSegmentSizes = array<i32: 0, 1>, strides = dense<[2, 4]> : tensor<2xi64>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
        reject_verify pooling_nhwc_max_unsigned_cover_3 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x16x1xi32>, tensor<2x2xi32>, tensor<1x2x4x1xi32>) -> tensor<1x2x4x1xi32>, sym_name = "generalize_pooling_nhwc_max_unsigned_i32"}> ({
  ^bb0(%arg0: tensor<1x4x16x1xi32>, %arg1: tensor<2x2xi32>, %arg2: tensor<1x2x4x1xi32>):
    %0 = "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1) <{dilations = dense<[1, 2]> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 0>, strides = dense<[2, 4]> : tensor<2xi64>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %1 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%1) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x4x16x1xi32>, tensor<2x2xi32>) -> tensor<1x2x4x1xi32>
    "func.return"(%0) : (tensor<1x2x4x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
        accept pooling_nhwc_max_unsigned_memref_hand_cover_0 {
            input: r#"func.func @f(%i0: memref<1x4x16x1xi32>, %i1: memref<2x2xi32>, %o0: memref<1x2x4x1xi32>) {
  linalg.pooling_nhwc_max_unsigned {dilations = dense<[1, 2]> : tensor<2xi64>, strides = dense<[2, 4]> : tensor<2xi64>} ins(%i0, %i1 : memref<1x4x16x1xi32>, memref<2x2xi32>) outs(%o0 : memref<1x2x4x1xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<1x4x16x1xi32>, %arg1: memref<2x2xi32>, %arg2: memref<1x2x4x1xi32>) {
    linalg.pooling_nhwc_max_unsigned {dilations = dense<[1, 2]> : tensor<2xi64>, strides = dense<[2, 4]> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x16x1xi32>, memref<2x2xi32>) outs(%arg2 : memref<1x2x4x1xi32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 * 2 + d4, d2 * 4 + d5 * 2, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x16x1xi32>, memref<2x2xi32>, memref<1x2x4x1xi32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<1x4x16x1xi32>, %arg1: memref<2x2xi32>, %arg2: memref<1x2x4x1xi32>):
    "linalg.pooling_nhwc_max_unsigned"(%arg0, %arg1, %arg2) <{dilations = dense<[1, 2]> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<[2, 4]> : tensor<2xi64>}> ({
    ^bb0(%arg3: i32, %arg4: i32, %arg5: i32):
      %0 = "arith.maxui"(%arg5, %arg3) : (i32, i32) -> i32
      "linalg.yield"(%0) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x16x1xi32>, memref<2x2xi32>, memref<1x2x4x1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

