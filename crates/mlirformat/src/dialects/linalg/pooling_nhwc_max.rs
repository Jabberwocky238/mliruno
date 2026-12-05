#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.pooling_nhwc_max`（OpDSL）。"]
#[mlir::op(
    "linalg.pooling_nhwc_max",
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
pub struct PoolingNhwcMax<'a> {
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

impl<'a> crate::Print<'a> for PoolingNhwcMax<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = PoolingNhwcMax::parts(p.ssa(), op);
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

impl<'a> Parse<'a> for PoolingNhwcMax<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        n.memoize(<Self as mlircontext::Op>::SPEC.name);
        let all = n.attrs.clone();
        let strides = n.take("strides");
        let dilations = n.take("dilations");
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Binary("max_signed", &Scalar::Arg(2),
                                &Scalar::Cast(Cast::Signed, Ty::Arg(2),
                                        &Scalar::Arg(0)))]) else {
                return p.err("linalg.pooling_nhwc_max: the region builder cannot build a body for these types");
            };
        let (__inputs, __outputs, __strides, __dilations, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, strides, dilations, region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = PoolingNhwcMax { strides: __strides, dilations: __dilations, ..Default::default() };
        let state = PoolingNhwcMax::state(PoolingNhwcMaxParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for PoolingNhwcMax<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for PoolingNhwcMax<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> PoolingNhwcMax<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::memoized(ssa, op, "linalg.pooling_nhwc_max").unwrap_or_default())
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for PoolingNhwcMax<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for PoolingNhwcMax<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pooling_nhwc_max_accept_0 {
            input: r#"func.func @pooling_nhwc_i8_max(%input: memref<1x4x4x1xi8>, %fake: memref<3x3xi8>, %output: memref<1x2x2x1xi8>) {
  linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
    ins(%input, %fake: memref<1x4x4x1xi8>, memref<3x3xi8>)
    outs(%output: memref<1x2x2x1xi8>)
  return
}
"#,
            custom: r#"module {
  func.func @pooling_nhwc_i8_max(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>) {
    linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x4x1xi8>, memref<3x3xi8>) outs(%arg2 : memref<1x2x2x1xi8>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_accept_1 {
            input: r#"func.func @pooling_nhwc_max(%input: memref<1x4x4x1xf32>, %fake: memref<3x3xf32>, %output: memref<1x2x2x1xf32>) {
  linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
    ins(%input, %fake: memref<1x4x4x1xf32>, memref<3x3xf32>)
    outs(%output: memref<1x2x2x1xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @pooling_nhwc_max(%arg0: memref<1x4x4x1xf32>, %arg1: memref<3x3xf32>, %arg2: memref<1x2x2x1xf32>) {
    linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x4x1xf32>, memref<3x3xf32>) outs(%arg2 : memref<1x2x2x1xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xf32>, memref<3x3xf32>, memref<1x2x2x1xf32>) -> (), sym_name = "pooling_nhwc_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xf32>, %arg1: memref<3x3xf32>, %arg2: memref<1x2x2x1xf32>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.maximumf"(%arg5, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xf32>, memref<3x3xf32>, memref<1x2x2x1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_accept_2 {
            input: r#"func.func @pooling_nhwc_i16_max(%input: memref<1x4x4x1xi16>, %fake: memref<3x3xi16>, %output: memref<1x2x2x1xi16>) {
  linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
    ins(%input, %fake: memref<1x4x4x1xi16>, memref<3x3xi16>)
    outs(%output: memref<1x2x2x1xi16>)
  return
}
"#,
            custom: r#"module {
  func.func @pooling_nhwc_i16_max(%arg0: memref<1x4x4x1xi16>, %arg1: memref<3x3xi16>, %arg2: memref<1x2x2x1xi16>) {
    linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x4x1xi16>, memref<3x3xi16>) outs(%arg2 : memref<1x2x2x1xi16>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi16>, memref<3x3xi16>, memref<1x2x2x1xi16>) -> (), sym_name = "pooling_nhwc_i16_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi16>, %arg1: memref<3x3xi16>, %arg2: memref<1x2x2x1xi16>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i16, %arg4: i16, %arg5: i16):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i16, i16) -> i16
      "linalg.yield"(%0) : (i16) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi16>, memref<3x3xi16>, memref<1x2x2x1xi16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_cover_0 {
            input: r#"func.func @pooling_nhwc_max_i1(%input: tensor<?x?x?x?xi1>, %filter: tensor<?x?xi1>, %output: tensor<?x?x?x?xi1>) -> tensor<?x?x?x?xi1> {
  %0 = linalg.pooling_nhwc_max
         {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>}
         ins (%input, %filter: tensor<?x?x?x?xi1>, tensor<?x?xi1>)
         outs (%output: tensor<?x?x?x?xi1>) -> tensor<?x?x?x?xi1>
  return %0 : tensor<?x?x?x?xi1>
}
"#,
            custom: r#"module {
  func.func @pooling_nhwc_max_i1(%arg0: tensor<?x?x?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?x?x?xi1>) -> tensor<?x?x?x?xi1> {
    %0 = linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>, strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : tensor<?x?x?x?xi1>, tensor<?x?xi1>) outs(%arg2 : tensor<?x?x?x?xi1>) -> tensor<?x?x?x?xi1>
    return %0 : tensor<?x?x?x?xi1>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?x?x?xi1>, tensor<?x?xi1>, tensor<?x?x?x?xi1>) -> tensor<?x?x?x?xi1>, sym_name = "pooling_nhwc_max_i1"}> ({
  ^bb0(%arg0: tensor<?x?x?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?x?x?xi1>):
    %0 = "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i1, %arg4: i1, %arg5: i1):
      %1 = "arith.maxsi"(%arg5, %arg3) : (i1, i1) -> i1
      "linalg.yield"(%1) : (i1) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<?x?x?x?xi1>, tensor<?x?xi1>, tensor<?x?x?x?xi1>) -> tensor<?x?x?x?xi1>
    "func.return"(%0) : (tensor<?x?x?x?xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @pooling_nhwc_i8_max(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>) {
    linalg.pooling_nhwc_max {strides = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x4x1xi8>, memref<3x3xi8>) outs(%arg2 : memref<1x2x2x1xi8>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pooling_nhwc_max_cover_2 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @pooling_nhwc_i8_max(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>) {
    linalg.pooling_nhwc_max {dilations = dense<1> : tensor<2xi64>} ins(%arg0, %arg1 : memref<1x4x4x1xi8>, memref<3x3xi8>) outs(%arg2 : memref<1x2x2x1xi8>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1, %arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify pooling_nhwc_max_cover_3 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg2) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 0, 1>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x2x2x1xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
        reject_verify pooling_nhwc_max_cover_4 {
            input: r#"#map = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1 + d4, d2 + d5, d3)>
#map1 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d4, d5)>
#map2 = affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<1x4x4x1xi8>, memref<3x3xi8>, memref<1x2x2x1xi8>) -> (), sym_name = "pooling_nhwc_i8_max"}> ({
  ^bb0(%arg0: memref<1x4x4x1xi8>, %arg1: memref<3x3xi8>, %arg2: memref<1x2x2x1xi8>):
    "linalg.pooling_nhwc_max"(%arg0, %arg1) <{dilations = dense<1> : tensor<2xi64>, operandSegmentSizes = array<i32: 2, 0>, strides = dense<1> : tensor<2xi64>}> ({
    ^bb0(%arg3: i8, %arg4: i8, %arg5: i8):
      %0 = "arith.maxsi"(%arg5, %arg3) : (i8, i8) -> i8
      "linalg.yield"(%0) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<1x4x4x1xi8>, memref<3x3xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
    }
}

