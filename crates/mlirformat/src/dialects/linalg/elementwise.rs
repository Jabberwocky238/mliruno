#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "linalg.elementwise",
    verifier,
    custom,
    results(result_tensors),
    traits(
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        LinalgOp,
        SingleBlock,
        SingleBlockImplicitTerminator = Yield
    ),
    effects(custom),
    ods("kind" = C::DialectCases(
        "linalg.elementwise_kind",
        Pick::OneOf(&[
            "exp",
            "log",
            "abs",
            "ceil",
            "floor",
            "negf",
            "reciprocal",
            "round",
            "sqrt",
            "rsqrt",
            "square",
            "tanh",
            "erf",
            "sin",
            "cos",
            "tan",
            "acos",
            "acosh",
            "asin",
            "asinh",
            "atan",
            "atanh",
            "log10",
            "log1p",
            "log2",
            "add",
            "sub",
            "mul",
            "div",
            "div_unsigned",
            "max_signed",
            "min_signed",
            "max_unsigned",
            "min_unsigned",
            "powf",
            "select"
        ])
    )),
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
pub struct Elementwise<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub kind: Attribute<'a>,
    pub indexing_maps: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Elementwise<'_> {
    pub(super) fn arity(kind: &Attribute<'_>) -> Option<(String, usize)> {
        let Attribute::Extended { ext, .. } = kind else { return None };
        let Extended { name, body: Some(b), .. } = &**ext else { return None };
        let k = b.strip_prefix('<')?.strip_suffix('>')?.trim();
        let n = match k {
            "exp" | "log" | "abs" | "ceil" | "floor" | "negf" | "reciprocal" | "round" | "sqrt" | "rsqrt" | "square" | "tanh" | "erf" | "sin" | "cos" | "tan" | "acos"
            | "acosh" | "asin" | "asinh" | "atan" | "atanh" | "log10" | "log1p" | "log2" => 1,
            "add" | "sub" | "mul" | "div" | "div_unsigned" | "max_signed" | "min_signed" | "max_unsigned" | "min_unsigned" | "powf" => 2,
            "select" => 3,
            _ => return None,
        };
        (name == "linalg.elementwise_kind").then(|| (String::from(k), n))
    }

    #[inline]
    pub(super) fn defaults(arity: usize, rank: usize) -> Vec<String> {
        let dims = (0..rank).map(|d| alloc::format!("d{d}")).collect::<Vec<_>>().join(", ");
        alloc::vec![alloc::format!("({dims}) -> ({dims})"); arity + 1]
    }
}

impl<'a> crate::Print<'a> for Elementwise<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Elementwise::parts(p.ssa(), op);
        let (Some((_, arity)), Some(maps), Some(rank)) = (Self::arity(&self.kind), &self.indexing_maps, parts.outputs_ty.last().and_then(|t| t.shape().map(|s| s.len()))) else {
            return p.generic(op);
        };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " kind={}", self.kind)?;
        let defaults = Self::defaults(arity, rank);
        if !Contraction::is_default(p, maps, &defaults.iter().map(String::as_str).collect::<Vec<_>>()) {
            write!(p, " indexing_maps = {maps}")?;
        }
        Named::print(p, &[], &p.attributes(op), (&parts.inputs, &parts.inputs_ty), (&parts.outputs, &parts.outputs_ty), &parts.result_tensors, &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Elementwise<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        if !p.eat_kw("kind") {
            return p.err("linalg.elementwise: expected `kind`");
        }
        p.expect("=")?;
        let kind = p.attr()?;
        let Some((k, arity)) = Self::arity(&kind) else { return p.err("expected ElementwiseKind attribute") };
        let given = if p.eat_kw("indexing_maps") {
            p.expect("=")?;
            Some(p.attr()?)
        } else {
            None
        };
        let n = Named::parse(p)?;
        let rank = n.outputs_ty.last().and_then(|t| t.shape().map(|s| s.len())).unwrap_or(0);
        let defaults = Self::defaults(arity, rank);
        let Some(indexing_maps) = given.or_else(|| Contraction::defaults(&defaults.iter().map(String::as_str).collect::<Vec<_>>())) else {
            return p.err("linalg.elementwise: indexing maps");
        };
        let (a0, a1, a2) = (Scalar::Arg(0), Scalar::Arg(1), Scalar::Arg(2));
        let body = match arity {
            1 => Scalar::Unary(&k, &a0),
            2 => Scalar::Binary(&k, &a0, &a1),
            _ => Scalar::Ternary(&k, &a0, &a1, &a2),
        };
        let Some(region) = n.region(p, &[], &[], core::slice::from_ref(&body)) else {
            return p.err("linalg.elementwise: the region builder cannot build a body for these types");
        };
        let (__inputs, __outputs, __kind, __indexing_maps, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, kind, Some(indexing_maps), region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = Elementwise { kind: __kind, indexing_maps: __indexing_maps, ..Default::default() };
        let state = Elementwise::state(ElementwiseParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for Elementwise<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, true)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for Elementwise<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> Elementwise<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::explicit_or(ssa, op, || super::_indexing::rank_polymorphic(ssa, op)))
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for Elementwise<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for Elementwise<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for Elementwise<'a> {
    /// `getGenericEffectsImpl` (LinalgOps.cpp): its memref inputs read; its memref inits written, read where its payload uses them
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        crate::interfaces::structured_effects(ssa, op, &crate::DestinationStyleOpInterface::get_dps_inits_mutable(self, ssa, op).into_iter().map(|(_, i)| i).collect::<alloc::vec::Vec<_>>(), false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept elementwise_accept_0 {
            input: r#"func.func @no_named_op(%A: tensor<?x?xf32>, %Out: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.elementwise kind=#linalg.elementwise_kind<sin>
    ins(%A : tensor<?x?xf32>) outs(%Out : tensor<?x?xf32>) -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}
"#,
            custom: r#"module {
  func.func @no_named_op(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.elementwise kind=#linalg.elementwise_kind<sin> ins(%arg0 : tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "no_named_op"}> ({
  ^bb0(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>):
    %0 = "linalg.elementwise"(%arg0, %arg1) <{indexing_maps = [#map, #map], kind = #linalg.elementwise_kind<sin>, operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "math.sin"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept elementwise_accept_1 {
            input: r#"func.func @binary_div_on_memrefs(%A : memref<16x8xf32>, %B: memref<16x8xf32>, %C: memref<16x8xf32>) {
  linalg.elementwise
      kind=#linalg.elementwise_kind<div>
      ins(%A, %B: memref<16x8xf32>, memref<16x8xf32>)
      outs(%C: memref<16x8xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @binary_div_on_memrefs(%arg0: memref<16x8xf32>, %arg1: memref<16x8xf32>, %arg2: memref<16x8xf32>) {
    linalg.elementwise kind=#linalg.elementwise_kind<div> ins(%arg0, %arg1 : memref<16x8xf32>, memref<16x8xf32>) outs(%arg2 : memref<16x8xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<16x8xf32>, memref<16x8xf32>, memref<16x8xf32>) -> (), sym_name = "binary_div_on_memrefs"}> ({
  ^bb0(%arg0: memref<16x8xf32>, %arg1: memref<16x8xf32>, %arg2: memref<16x8xf32>):
    "linalg.elementwise"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map], kind = #linalg.elementwise_kind<div>, operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.divf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<16x8xf32>, memref<16x8xf32>, memref<16x8xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept elementwise_accept_2 {
            input: r#"func.func @unary_exp(%A : tensor<8x16x32xf32>, %B: tensor<8x16x32xf32>) ->  tensor<8x16x32xf32> {
  %r = linalg.elementwise
      kind=#linalg.elementwise_kind<exp>
      ins(%A : tensor<8x16x32xf32>)
      outs(%B: tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
  return %r : tensor<8x16x32xf32>
}
"#,
            custom: r#"module {
  func.func @unary_exp(%arg0: tensor<8x16x32xf32>, %arg1: tensor<8x16x32xf32>) -> tensor<8x16x32xf32> {
    %0 = linalg.elementwise kind=#linalg.elementwise_kind<exp> ins(%arg0 : tensor<8x16x32xf32>) outs(%arg1 : tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
    return %0 : tensor<8x16x32xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1, d2)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x16x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>, sym_name = "unary_exp"}> ({
  ^bb0(%arg0: tensor<8x16x32xf32>, %arg1: tensor<8x16x32xf32>):
    %0 = "linalg.elementwise"(%arg0, %arg1) <{indexing_maps = [#map, #map], kind = #linalg.elementwise_kind<exp>, operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "math.exp"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<8x16x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
    "func.return"(%0) : (tensor<8x16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify elementwise_cover_0 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "no_named_op"}> ({
  ^bb0(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>):
    %0 = "linalg.elementwise"(%arg0, %arg1) <{kind = #linalg.elementwise_kind<sin>, operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "math.sin"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.elementwise' op expected the number of indexing_map (0) to be equal to the number of input/output operands (2)"#,
        }
        reject_verify elementwise_cover_1 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "no_named_op"}> ({
  ^bb0(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>):
    %0 = "linalg.elementwise"(%arg1) <{indexing_maps = [#map, #map], kind = #linalg.elementwise_kind<sin>, operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "math.sin"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.elementwise' op expected the number of indexing_map (2) to be equal to the number of input/output operands (1)"#,
        }
        reject_verify elementwise_cover_2 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "no_named_op"}> ({
  ^bb0(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>):
    %0 = "linalg.elementwise"(%arg0) <{indexing_maps = [#map, #map], kind = #linalg.elementwise_kind<sin>, operandSegmentSizes = array<i32: 1, 0>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "math.sin"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.yield' op expected number of yield values (1) to match the number of inits / outs operands of the enclosing LinalgOp (0)"#,
        }
    }
}

