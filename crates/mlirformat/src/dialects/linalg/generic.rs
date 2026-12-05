#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed};

// ---- from linalg_ops.rs ----

#[mlir::op(
    "linalg.generic",
    verifier,
    asm_arg_names = arg_names,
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
    ods(
        "doc" = C::Str,
        "library_call" = C::Str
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
pub struct Generic<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Attribute<'a>,
    pub iterator_types: Attribute<'a>,
    pub doc: Option<Attribute<'a>>,
    pub library_call: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl<'a> Generic<'a> {
    pub(super) fn iterator_names(types: &Attribute<'_>) -> Option<Vec<String>> {
        let Attribute::Array(xs) = types else { return None };
        xs.iter()
            .map(|x| match x {
                Attribute::Extended { ext, .. } if let Extended { name, body: Some(b), .. } = &**ext && name == "linalg.iterator_type" => {
                    b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).map(String::from)
                }
                _ => None,
            })
            .collect()
    }

    pub(super) fn iterator_types(names: &Attribute<'a>) -> Option<Attribute<'a>> {
        let Attribute::Array(xs) = names else { return None };
        let types = xs.iter().map(|x| match x {
            Attribute::Str { lit, ty: None } => Some(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("linalg.iterator_type"), body: Some(Str::Owned(alloc::format!("<{lit}>"))), params: Vec::new() }), ty: None }),
            _ => None,
        });
        types.collect::<Option<_>>().map(Attribute::Array)
    }

    pub(super) fn operands<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Vec<ValueId>, Vec<Type<'a>>)> {
        p.expect("(")?;
        let mut values = alloc::vec![p.value()?];
        while p.eat(",") {
            values.push(p.value()?);
        }
        p.expect(":")?;
        let types = p.list(")", |p| p.ty())?;
        Ok((values, types))
    }
}

impl<'a> crate::Print<'a> for Generic<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Generic::parts(p.ssa(), op);
        let Some(names) = Self::iterator_names(&self.iterator_types) else { return p.generic(op) };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_str(" {")?;
        if let Some(d) = &self.doc {
            write!(p, "doc = {d}, ")?;
        }
        write!(p, "indexing_maps = {}, iterator_types = [", self.indexing_maps)?;
        for (i, n) in names.iter().enumerate() {
            write!(p, "{}\"{n}\"", if i > 0 { ", " } else { "" })?;
        }
        p.write_char(']')?;
        if let Some(l) = &self.library_call {
            write!(p, ", library_call = {l}")?;
        }
        p.write_char('}')?;
        if !parts.inputs.is_empty() {
            operands(p, "ins", &parts.inputs, &parts.inputs_ty)?;
        }
        if !parts.outputs.is_empty() {
            operands(p, "outs", &parts.outputs, &parts.outputs_ty)?;
        }
        p.attr_dict("attrs =  ", &p.attributes(op), &[])?;
        if !p.region_empty(parts.region) {
            p.write_char(' ')?;
            p.region(parts.region, true)?;
        }
        match &parts.result_tensors[..] {
            [] => {}
            [t] => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Generic<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (mut indexing_maps, mut iterator_types, mut doc, mut library_call, mut attrs) = (None, None, None, None, Vec::new());
        for a in p.dict_or_alias()? {
            match (&*a.name, a.value) {
                ("indexing_maps", Some(v)) => indexing_maps = Some(v),
                ("iterator_types", Some(v)) => iterator_types = Generic::iterator_types(&v),
                ("doc", Some(v)) => doc = Some(v),
                ("library_call", Some(v)) => library_call = Some(v),
                (name, value) => attrs.push(NamedAttr { name: Str::Owned(String::from(name)), value }),
            }
        }
        let (Some(indexing_maps), Some(iterator_types)) = (indexing_maps, iterator_types) else {
            return p.err("linalg.generic: indexing_maps and iterator_types (strings)");
        };
        attrs.extend(p.opt_dict()?);
        let (inputs, inputs_ty) = if p.eat_kw("ins") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        let (outputs, outputs_ty) = if p.eat_kw("outs") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        if p.eat_kw("attrs") {
            p.expect("=")?;
            attrs.extend(p.opt_dict()?);
        }
        let region = p.region()?;
        let result_tensors = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let (__inputs, __outputs, __indexing_maps, __iterator_types, __doc, __library_call, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (inputs, outputs, indexing_maps, iterator_types, doc, library_call, region, inputs_ty, outputs_ty, result_tensors, attrs, p.opt_loc()?,);
        let op = Generic { indexing_maps: __indexing_maps, iterator_types: __iterator_types, doc: __doc, library_call: __library_call, ..Default::default() };
        let state = Generic::state(GenericParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

/// MLIR's `GenericOp::getAsmBlockArgumentNames`: `%in` for the arguments of the inputs, `%out` for
/// those of the outputs
fn arg_names<'a, O: crate::Registry<'a>>(op: &Generic<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId, region: usize, args: usize) -> AsmNamed {
    let ins = Generic::inputs(ssa, id).len();
    (0..args).map(|i| Some(String::from(if i < ins { "in" } else { "out" }))).collect()
}

impl<'a> crate::VerifyOp<'a> for Generic<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for Generic<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> Generic<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::explicit_or(ssa, op, Vec::new))
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for Generic<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for Generic<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for Generic<'a> {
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
        accept generic_accept_0 {
            input: r#"#map = affine_map<(d0) -> (d0)>
func.func @neither_permutation_nor_broadcast(%init : tensor<8xi32>) -> tensor<8xi32> {
  %res = linalg.generic {
    indexing_maps = [#map], iterator_types = ["parallel"]
  } outs(%init: tensor<8xi32>) {
  ^bb0(%out: i32):
    linalg.yield %out: i32
  } -> tensor<8xi32>
  return %res : tensor<8xi32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @neither_permutation_nor_broadcast(%arg0: tensor<8xi32>) -> tensor<8xi32> {
    %0 = linalg.generic {indexing_maps = [#map], iterator_types = ["parallel"]} outs(%arg0 : tensor<8xi32>) {
    ^bb0(%out: i32):
      linalg.yield %out : i32
    } -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xi32>) -> tensor<8xi32>, sym_name = "neither_permutation_nor_broadcast"}> ({
  ^bb0(%arg0: tensor<8xi32>):
    %0 = "linalg.generic"(%arg0) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: i32):
      "linalg.yield"(%arg1) : (i32) -> ()
    }) : (tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%0) : (tensor<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept generic_accept_1 {
            input: r#"#map = affine_map<(d0) -> (d0)>
func.func @identity_buffer(%arg0 : memref<?xf32>, %arg1: memref<?xf32>) {
  linalg.generic {
    indexing_maps = [#map, #map],
    iterator_types = ["parallel"]
  } ins(%arg0 : memref<?xf32>)
    outs(%arg1 : memref<?xf32>) {
  ^bb0(%arg2 : f32, %arg3 : f32):
    linalg.yield %arg2 : f32
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @identity_buffer(%arg0: memref<?xf32>, %arg1: memref<?xf32>) {
    linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : memref<?xf32>) outs(%arg1 : memref<?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, memref<?xf32>) -> (), sym_name = "identity_buffer"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    "linalg.generic"(%arg0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (memref<?xf32>, memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept generic_accept_2 {
            input: r#"func.func @do_not_copy_when_overwritten(%t: tensor<5xf32>, %f: f32)
  -> (tensor<5xf32>, tensor<5xf32>)
{
  %r = linalg.generic {
    indexing_maps = [affine_map<(d0) -> (d0)>],
    iterator_types = ["parallel"]}
    outs(%t : tensor<5xf32>) {
      ^bb0(%arg0 : f32) :
        linalg.yield %f : f32
    } -> tensor<5xf32>
  return %t, %r : tensor<5xf32>, tensor<5xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @do_not_copy_when_overwritten(%arg0: tensor<5xf32>, %arg1: f32) -> (tensor<5xf32>, tensor<5xf32>) {
    %0 = linalg.generic {indexing_maps = [#map], iterator_types = ["parallel"]} outs(%arg0 : tensor<5xf32>) {
    ^bb0(%out: f32):
      linalg.yield %arg1 : f32
    } -> tensor<5xf32>
    return %arg0, %0 : tensor<5xf32>, tensor<5xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5xf32>, f32) -> (tensor<5xf32>, tensor<5xf32>), sym_name = "do_not_copy_when_overwritten"}> ({
  ^bb0(%arg0: tensor<5xf32>, %arg1: f32):
    %0 = "linalg.generic"(%arg0) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg2: f32):
      "linalg.yield"(%arg1) : (f32) -> ()
    }) : (tensor<5xf32>) -> tensor<5xf32>
    "func.return"(%arg0, %0) : (tensor<5xf32>, tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept generic_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xi32>) -> tensor<8xi32>, sym_name = "neither_permutation_nor_broadcast"}> ({
  ^bb0(%arg0: tensor<8xi32>):
    %0 = "linalg.generic"(%arg0) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>, doc = "x"}> ({
    ^bb0(%arg1: i32):
      "linalg.yield"(%arg1) : (i32) -> ()
    }) : (tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%0) : (tensor<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @neither_permutation_nor_broadcast(%arg0: tensor<8xi32>) -> tensor<8xi32> {
    %0 = linalg.generic {doc = "x", indexing_maps = [#map], iterator_types = ["parallel"]} outs(%arg0 : tensor<8xi32>) {
    ^bb0(%out: i32):
      linalg.yield %out : i32
    } -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xi32>) -> tensor<8xi32>, sym_name = "neither_permutation_nor_broadcast"}> ({
  ^bb0(%arg0: tensor<8xi32>):
    %0 = "linalg.generic"(%arg0) <{doc = "x", indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: i32):
      "linalg.yield"(%arg1) : (i32) -> ()
    }) : (tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%0) : (tensor<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept generic_cover_1 {
            input: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xi32>) -> tensor<8xi32>, sym_name = "neither_permutation_nor_broadcast"}> ({
  ^bb0(%arg0: tensor<8xi32>):
    %0 = "linalg.generic"(%arg0) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>, library_call = "x"}> ({
    ^bb0(%arg1: i32):
      "linalg.yield"(%arg1) : (i32) -> ()
    }) : (tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%0) : (tensor<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @neither_permutation_nor_broadcast(%arg0: tensor<8xi32>) -> tensor<8xi32> {
    %0 = linalg.generic {indexing_maps = [#map], iterator_types = ["parallel"], library_call = "x"} outs(%arg0 : tensor<8xi32>) {
    ^bb0(%out: i32):
      linalg.yield %out : i32
    } -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xi32>) -> tensor<8xi32>, sym_name = "neither_permutation_nor_broadcast"}> ({
  ^bb0(%arg0: tensor<8xi32>):
    %0 = "linalg.generic"(%arg0) <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], library_call = "x", operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: i32):
      "linalg.yield"(%arg1) : (i32) -> ()
    }) : (tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%0) : (tensor<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify generic_cover_2 {
            input: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xi32>) -> tensor<8xi32>, sym_name = "neither_permutation_nor_broadcast"}> ({
  ^bb0(%arg0: tensor<8xi32>):
    %0 = "linalg.generic"() <{indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 0>}> ({
    ^bb0(%arg1: i32):
      "linalg.yield"(%arg1) : (i32) -> ()
    }) : () -> tensor<8xi32>
    "func.return"(%0) : (tensor<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.yield' op expected number of yield values (1) to match the number of inits / outs operands of the enclosing LinalgOp (0)"#,
        }
    }
}
