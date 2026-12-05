#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.depthwise_conv_1d_nwc_wc`（OpDSL）。"]
#[mlir::op(
    "linalg.depthwise_conv_1d_nwc_wc",
    verifier,
    custom,
    results(result_tensors),
    ods(
        "strides" = C::Elements {
            elem: Elem::Int(64),
            shape: Some(&[1])
        },
        "dilations" = C::Elements {
            elem: Elem::Int(64),
            shape: Some(&[1])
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
pub struct DepthwiseConv1dNwcWc<'a> {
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

impl<'a> crate::Print<'a> for DepthwiseConv1dNwcWc<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = DepthwiseConv1dNwcWc::parts(p.ssa(), op);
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

impl<'a> Parse<'a> for DepthwiseConv1dNwcWc<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        n.memoize(<Self as mlircontext::Op>::SPEC.name);
        let all = n.attrs.clone();
        let strides = n.take("strides");
        let dilations = n.take("dilations");
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Binary("add", &Scalar::Arg(2),
                                &Scalar::Binary("mul",
                                        &Scalar::Cast(Cast::Signed, Ty::Arg(2), &Scalar::Arg(0)),
                                        &Scalar::Cast(Cast::Signed, Ty::Arg(2),
                                                &Scalar::Arg(1))))]) else {
                return p.err("linalg.depthwise_conv_1d_nwc_wc: the region builder cannot build a body for these types");
            };
        let (__inputs, __outputs, __strides, __dilations, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, strides, dilations, region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = DepthwiseConv1dNwcWc { strides: __strides, dilations: __dilations, ..Default::default() };
        let state = DepthwiseConv1dNwcWc::state(DepthwiseConv1dNwcWcParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for DepthwiseConv1dNwcWc<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for DepthwiseConv1dNwcWc<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> DepthwiseConv1dNwcWc<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::memoized(ssa, op, "linalg.depthwise_conv_1d_nwc_wc").unwrap_or_default())
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for DepthwiseConv1dNwcWc<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for DepthwiseConv1dNwcWc<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept depthwise_conv_1d_nwc_wc_accept_0 {
            input: r#"func.func @depthwise_conv_1d_nwc_wc(%input: tensor<1x12x8xf32>, %filter: tensor<3x8xf32>) -> tensor<1x10x8xf32> {
  %zero = arith.constant 0.000000e+00 : f32
  %init = tensor.empty() : tensor<1x10x8xf32>
  %fill = linalg.fill ins(%zero : f32) outs(%init : tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
  %0 = linalg.depthwise_conv_1d_nwc_wc {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %filter : tensor<1x12x8xf32>, tensor<3x8xf32>)
    outs(%fill : tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
  return %0 : tensor<1x10x8xf32>
}
"#,
            custom: r#"module {
  func.func @depthwise_conv_1d_nwc_wc(%arg0: tensor<1x12x8xf32>, %arg1: tensor<3x8xf32>) -> tensor<1x10x8xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = tensor.empty() : tensor<1x10x8xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    %2 = linalg.depthwise_conv_1d_nwc_wc {dilations = dense<1> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %arg1 : tensor<1x12x8xf32>, tensor<3x8xf32>) outs(%1 : tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    return %2 : tensor<1x10x8xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x12x8xf32>, tensor<3x8xf32>) -> tensor<1x10x8xf32>, sym_name = "depthwise_conv_1d_nwc_wc"}> ({
  ^bb0(%arg0: tensor<1x12x8xf32>, %arg1: tensor<3x8xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<1x10x8xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    %3 = "linalg.depthwise_conv_1d_nwc_wc"(%arg0, %arg1, %2) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x12x8xf32>, tensor<3x8xf32>, tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    "func.return"(%3) : (tensor<1x10x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept depthwise_conv_1d_nwc_wc_accept_1 {
            input: r#"func.func @depthwise_conv1d_nwc_wc_3x5x4xf32_memref_dilation_2(
      %input: memref<3x5x?xf32>,
      %filter: memref<2x?xf32>,
      %output: memref<3x2x?xf32>) {
  linalg.depthwise_conv_1d_nwc_wc
    {dilations = dense<2> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>}
    ins(%input, %filter : memref<3x5x?xf32>, memref<2x?xf32>)
    outs(%output : memref<3x2x?xf32>)
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.depthwise_conv_1d_nwc_wc", "linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.structured.vectorize %0 vector_sizes [3, 2, [4], 2] : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @depthwise_conv1d_nwc_wc_3x5x4xf32_memref_dilation_2(%arg0: memref<3x5x?xf32>, %arg1: memref<2x?xf32>, %arg2: memref<3x2x?xf32>) {
    linalg.depthwise_conv_1d_nwc_wc {dilations = dense<2> : tensor<1xi64>, strides = dense<1> : tensor<1xi64>} ins(%arg0, %arg1 : memref<3x5x?xf32>, memref<2x?xf32>) outs(%arg2 : memref<3x2x?xf32>)
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.depthwise_conv_1d_nwc_wc", "linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.structured.vectorize %0 vector_sizes [3, 2, [4], 2] : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3 * 2, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<3x5x?xf32>, memref<2x?xf32>, memref<3x2x?xf32>) -> (), sym_name = "depthwise_conv1d_nwc_wc_3x5x4xf32_memref_dilation_2"}> ({
  ^bb0(%arg1: memref<3x5x?xf32>, %arg2: memref<2x?xf32>, %arg3: memref<3x2x?xf32>):
    "linalg.depthwise_conv_1d_nwc_wc"(%arg1, %arg2, %arg3) <{dilations = dense<2> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %1 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg6, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (memref<3x5x?xf32>, memref<2x?xf32>, memref<3x2x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.depthwise_conv_1d_nwc_wc", "linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
      "transform.structured.vectorize"(%0) <{scalable_sizes = array<i1: false, false, true, false>, static_vector_sizes = array<i64: 3, 2, 4, 2>}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept depthwise_conv_1d_nwc_wc_accept_2 {
            input: r#"func.func @depthwise_conv1d_nwc_wc_1x8x3xi8_tensor_scalable(
      %input: tensor<1x8x?xi8>,
      %filter: tensor<1x?xi8>,
      %output: tensor<1x8x?xi8>) -> (tensor<1x8x?xi8>) {
  %res = linalg.depthwise_conv_1d_nwc_wc
    {dilations = dense<1> : vector<1xi64>,
    strides = dense<1> : vector<1xi64>}
    ins(%input, %filter : tensor<1x8x?xi8>, tensor<1x?xi8>)
    outs(%output : tensor<1x8x?xi8>) -> tensor<1x8x?xi8>
  return %res : tensor<1x8x?xi8>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.depthwise_conv_1d_nwc_wc", "linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.structured.vectorize %0 vector_sizes [1, 8, [4], 1] : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @depthwise_conv1d_nwc_wc_1x8x3xi8_tensor_scalable(%arg0: tensor<1x8x?xi8>, %arg1: tensor<1x?xi8>, %arg2: tensor<1x8x?xi8>) -> tensor<1x8x?xi8> {
    %0 = linalg.depthwise_conv_1d_nwc_wc {dilations = dense<1> : vector<1xi64>, strides = dense<1> : vector<1xi64>} ins(%arg0, %arg1 : tensor<1x8x?xi8>, tensor<1x?xi8>) outs(%arg2 : tensor<1x8x?xi8>) -> tensor<1x8x?xi8>
    return %0 : tensor<1x8x?xi8>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.depthwise_conv_1d_nwc_wc", "linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.structured.vectorize %0 vector_sizes [1, 8, [4], 1] : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x8x?xi8>, tensor<1x?xi8>, tensor<1x8x?xi8>) -> tensor<1x8x?xi8>, sym_name = "depthwise_conv1d_nwc_wc_1x8x3xi8_tensor_scalable"}> ({
  ^bb0(%arg1: tensor<1x8x?xi8>, %arg2: tensor<1x?xi8>, %arg3: tensor<1x8x?xi8>):
    %1 = "linalg.depthwise_conv_1d_nwc_wc"(%arg1, %arg2, %arg3) <{dilations = dense<1> : vector<1xi64>, operandSegmentSizes = array<i32: 2, 1>, strides = dense<1> : vector<1xi64>}> ({
    ^bb0(%arg4: i8, %arg5: i8, %arg6: i8):
      %2 = "arith.muli"(%arg4, %arg5) <{overflowFlags = #arith.overflow<none>}> : (i8, i8) -> i8
      %3 = "arith.addi"(%arg6, %2) <{overflowFlags = #arith.overflow<none>}> : (i8, i8) -> i8
      "linalg.yield"(%3) : (i8) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x8x?xi8>, tensor<1x?xi8>, tensor<1x8x?xi8>) -> tensor<1x8x?xi8>
    "func.return"(%1) : (tensor<1x8x?xi8>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.depthwise_conv_1d_nwc_wc", "linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
      "transform.structured.vectorize"(%0) <{scalable_sizes = array<i1: false, false, true, false>, static_vector_sizes = array<i64: 1, 8, 4, 1>}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept depthwise_conv_1d_nwc_wc_cover_0 {
            input: r#"func.func private @printMemrefI32(%ptr : tensor<*xi32>)
func.func @conv() {
  // Define input/output tensors
  %input_init = tensor.empty() : tensor<1x8x6xi32>
  %output_init = tensor.empty() : tensor<1x7x6xi32>

  %five = arith.constant 5 : i32
  %zero = arith.constant 0 : i32
  %input = linalg.fill ins(%five : i32) outs(%input_init : tensor<1x8x6xi32>) -> tensor<1x8x6xi32>
  %output = linalg.fill ins(%zero : i32) outs(%output_init : tensor<1x7x6xi32>) -> tensor<1x7x6xi32>

  // Define the filter tensor
  %filter = arith.constant dense<[
    [ 1,  2, 3, 4, 5, 6],
    [ 11, 12, 13, 14, 15, 16]
  ]> : tensor<2x6xi32>

  // static sizes -> dynamic sizes
  %input_dyn = tensor.cast %input_init : tensor<1x8x6xi32> to tensor<1x8x?xi32>
  %output_dyn = tensor.cast %output : tensor<1x7x6xi32> to tensor<1x7x?xi32>
  %filter_dyn = tensor.cast %filter : tensor<2x6xi32> to tensor<2x?xi32>

  // Run the convolution
  %res = linalg.depthwise_conv_1d_nwc_wc
    ins(%input_dyn, %filter_dyn : tensor<1x8x?xi32>, tensor<2x?xi32>)
    outs(%output_dyn : tensor<1x7x?xi32>) -> tensor<1x7x?xi32>

  // Print the results
  vector.print str "SVE: START OF TEST OUTPUT\n"

  %xf = tensor.cast %res : tensor<1x7x?xi32> to tensor<*xi32>
  call @printMemrefI32(%xf) : (tensor<*xi32>) -> ()

  vector.print str "SVE: END OF TEST OUTPUT\n"

  return
}
"#,
            custom: r#"module {
  func.func private @printMemrefI32(tensor<*xi32>)
  func.func @conv() {
    %0 = tensor.empty() : tensor<1x8x6xi32>
    %1 = tensor.empty() : tensor<1x7x6xi32>
    %c5_i32 = arith.constant 5 : i32
    %c0_i32 = arith.constant 0 : i32
    %2 = linalg.fill ins(%c5_i32 : i32) outs(%0 : tensor<1x8x6xi32>) -> tensor<1x8x6xi32>
    %3 = linalg.fill ins(%c0_i32 : i32) outs(%1 : tensor<1x7x6xi32>) -> tensor<1x7x6xi32>
    %cst = arith.constant dense<[[1, 2, 3, 4, 5, 6], [11, 12, 13, 14, 15, 16]]> : tensor<2x6xi32>
    %cast = tensor.cast %0 : tensor<1x8x6xi32> to tensor<1x8x?xi32>
    %cast_0 = tensor.cast %3 : tensor<1x7x6xi32> to tensor<1x7x?xi32>
    %cast_1 = tensor.cast %cst : tensor<2x6xi32> to tensor<2x?xi32>
    %4 = linalg.depthwise_conv_1d_nwc_wc ins(%cast, %cast_1 : tensor<1x8x?xi32>, tensor<2x?xi32>) outs(%cast_0 : tensor<1x7x?xi32>) -> tensor<1x7x?xi32>
    vector.print str "SVE: START OF TEST OUTPUT\0A"
    %cast_2 = tensor.cast %4 : tensor<1x7x?xi32> to tensor<*xi32>
    call @printMemrefI32(%cast_2) : (tensor<*xi32>) -> ()
    vector.print str "SVE: END OF TEST OUTPUT\0A"
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xi32>) -> (), sym_name = "printMemrefI32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "conv"}> ({
    %0 = "tensor.empty"() : () -> tensor<1x8x6xi32>
    %1 = "tensor.empty"() : () -> tensor<1x7x6xi32>
    %2 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %4 = "linalg.fill"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: i32, %arg6: i32):
      "linalg.yield"(%arg5) : (i32) -> ()
    }) : (i32, tensor<1x8x6xi32>) -> tensor<1x8x6xi32>
    %5 = "linalg.fill"(%3, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg3: i32, %arg4: i32):
      "linalg.yield"(%arg3) : (i32) -> ()
    }) : (i32, tensor<1x7x6xi32>) -> tensor<1x7x6xi32>
    %6 = "arith.constant"() <{value = dense<[[1, 2, 3, 4, 5, 6], [11, 12, 13, 14, 15, 16]]> : tensor<2x6xi32>}> : () -> tensor<2x6xi32>
    %7 = "tensor.cast"(%0) : (tensor<1x8x6xi32>) -> tensor<1x8x?xi32>
    %8 = "tensor.cast"(%5) : (tensor<1x7x6xi32>) -> tensor<1x7x?xi32>
    %9 = "tensor.cast"(%6) : (tensor<2x6xi32>) -> tensor<2x?xi32>
    %10 = "linalg.depthwise_conv_1d_nwc_wc"(%7, %9, %8) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
      %12 = "arith.muli"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %13 = "arith.addi"(%arg2, %12) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%13) : (i32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x8x?xi32>, tensor<2x?xi32>, tensor<1x7x?xi32>) -> tensor<1x7x?xi32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "SVE: START OF TEST OUTPUT\0A"}> : () -> ()
    %11 = "tensor.cast"(%10) : (tensor<1x7x?xi32>) -> tensor<*xi32>
    "func.call"(%11) <{callee = @printMemrefI32}> : (tensor<*xi32>) -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "SVE: END OF TEST OUTPUT\0A"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify depthwise_conv_1d_nwc_wc_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x12x8xf32>, tensor<3x8xf32>) -> tensor<1x10x8xf32>, sym_name = "depthwise_conv_1d_nwc_wc"}> ({
  ^bb0(%arg0: tensor<1x12x8xf32>, %arg1: tensor<3x8xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<1x10x8xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    %3 = "linalg.depthwise_conv_1d_nwc_wc"(%2) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 0, 1>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    "func.return"(%3) : (tensor<1x10x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
        reject_verify depthwise_conv_1d_nwc_wc_cover_2 {
            input: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1 + d3, d2)>
#map1 = affine_map<(d0, d1, d2, d3) -> (d3, d2)>
#map2 = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x12x8xf32>, tensor<3x8xf32>) -> tensor<1x10x8xf32>, sym_name = "depthwise_conv_1d_nwc_wc"}> ({
  ^bb0(%arg0: tensor<1x12x8xf32>, %arg1: tensor<3x8xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "tensor.empty"() : () -> tensor<1x10x8xf32>
    %2 = "linalg.fill"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<1x10x8xf32>) -> tensor<1x10x8xf32>
    %3 = "linalg.depthwise_conv_1d_nwc_wc"(%arg0, %arg1) <{dilations = dense<1> : tensor<1xi64>, operandSegmentSizes = array<i32: 2, 0>, strides = dense<1> : tensor<1xi64>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1x12x8xf32>, tensor<3x8xf32>) -> tensor<1x10x8xf32>
    "func.return"(%3) : (tensor<1x10x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 2 inputs and 1 output"#,
        }
    }
}

