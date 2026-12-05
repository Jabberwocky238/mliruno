#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from bufferization_ops.rs ----

#[mlir::op(
    "bufferization.materialize_in_destination",
    custom,
    results(result),
    effects(custom),
    ods(
        "restrict" = C::Unit,
        "writable" = C::Unit
    ),
    kinds(operands = [
        K::Tensor,
        K::Any
    ]),
    types(
        "source" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {source, dest} have same element type" = Same(
        What::Elem,
        &[
            "source",
            "dest"
        ]
    ))
)]
pub struct MaterializeInDestination<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    pub restrict: bool,
    pub writable: bool,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for MaterializeInDestination<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MaterializeInDestination::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {} in", p.value_text(parts.source))?;
        if self.restrict {
            p.write_str(" restrict")?;
        }
        if self.writable {
            p.write_str(" writable")?;
        }
        write!(p, " {}", p.value_text(parts.dest))?;
        p.attr_dict("", &p.attributes(op), &[])?;
        write!(p, " : ({}, {}) -> ", parts.source_ty, parts.dest_ty)?;
        match parts.result.as_slice() {
            [one] if !matches!(one, Type::Function(_)) => write!(p, "{one}")?,
            many => write!(p, "({})", Sep(many, ", "))?,
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for MaterializeInDestination<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let source = p.value()?;
        p.expect_lit("in")?;
        let restrict = p.eat_kw("restrict");
        let writable = p.eat_kw("writable");
        let dest = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ft = p.fn_ty()?;
        let [source_ty, dest_ty]: [Type<'_>; 2] = ft.inputs.try_into().or_else(|_| p.err("materialize_in_destination 要两个操作数类型"))?;
        let (__source, __dest, __restrict, __writable, __source_ty, __dest_ty, __result, __attrs, __loc,) = (source, dest, restrict, writable, source_ty, dest_ty, ft.results, attrs, p.opt_loc()?,);
        let op = MaterializeInDestination { restrict: __restrict, writable: __writable, ..Default::default() };
        let state = MaterializeInDestination::state(MaterializeInDestinationParts { source: __source, dest: __dest, source_ty: __source_ty, dest_ty: __dest_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for MaterializeInDestination<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}

impl<'a> crate::MemoryEffectOpInterface<'a> for MaterializeInDestination<'a> {
    /// `MaterializeInDestinationOp::getEffects` (BufferizationOps.cpp): a write of its destination where it is a memref
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        let dest = MaterializeInDestination::dest(ssa, op);
        match ssa.value_type(dest) {
            Type::Shaped(s) if s.kind == crate::ShapedKind::MemRef => alloc::vec![E::on(EffectKind::Write, Some(dest))],
            _ => alloc::vec::Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept materialize_in_destination_accept_0 {
            input: r#"func.func @materialize_in_destination(%t: tensor<?xf32>, %sz: index) -> tensor<?xf32> {
  %buffer = tensor.empty(%sz) : tensor<?xf32>
  %r = bufferization.materialize_in_destination %buffer in %buffer : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
  return %r : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @materialize_in_destination(%arg0: tensor<?xf32>, %arg1: index) -> tensor<?xf32> {
    %0 = tensor.empty(%arg1) : tensor<?xf32>
    %1 = bufferization.materialize_in_destination %0 in %0 : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    return %1 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>, index) -> tensor<?xf32>, sym_name = "materialize_in_destination"}> ({
  ^bb0(%arg0: tensor<?xf32>, %arg1: index):
    %0 = "tensor.empty"(%arg1) : (index) -> tensor<?xf32>
    %1 = "bufferization.materialize_in_destination"(%0, %0) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept materialize_in_destination_accept_1 {
            input: r#"func.func @materialize_in_destination_buffer(%m: memref<5xf32>, %f: f32) {
  %0 = tensor.empty() : tensor<5xf32>
  %filled = linalg.fill ins(%f : f32) outs(%0 : tensor<5xf32>) -> tensor<5xf32>
  bufferization.materialize_in_destination %filled in restrict writable %m : (tensor<5xf32>, memref<5xf32>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @materialize_in_destination_buffer(%arg0: memref<5xf32>, %arg1: f32) {
    %0 = tensor.empty() : tensor<5xf32>
    %1 = linalg.fill ins(%arg1 : f32) outs(%0 : tensor<5xf32>) -> tensor<5xf32>
    bufferization.materialize_in_destination %1 in restrict writable %arg0 : (tensor<5xf32>, memref<5xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5xf32>, f32) -> (), sym_name = "materialize_in_destination_buffer"}> ({
  ^bb0(%arg0: memref<5xf32>, %arg1: f32):
    %0 = "tensor.empty"() : () -> tensor<5xf32>
    %1 = "linalg.fill"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, tensor<5xf32>) -> tensor<5xf32>
    "bufferization.materialize_in_destination"(%1, %arg0) <{restrict, writable}> : (tensor<5xf32>, memref<5xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept materialize_in_destination_accept_2 {
            input: r#"func.func @materialize_in_destination(%arg0: tensor<128xf32, 1>) -> tensor<128xf32, 2> {
  %0 = bufferization.alloc_tensor () {memory_space = 2 : i64} : tensor<128xf32, 2>
  %1 = bufferization.materialize_in_destination %arg0 in %0 : (tensor<128xf32, 1>, tensor<128xf32, 2>) -> tensor<128xf32, 2>
  return %1 : tensor<128xf32, 2>
}
"#,
            custom: r#"module {
  func.func @materialize_in_destination(%arg0: tensor<128xf32, 1 : i64>) -> tensor<128xf32, 2 : i64> {
    %0 = bufferization.alloc_tensor() {memory_space = 2 : i64} : tensor<128xf32, 2 : i64>
    %1 = bufferization.materialize_in_destination %arg0 in %0 : (tensor<128xf32, 1 : i64>, tensor<128xf32, 2 : i64>) -> tensor<128xf32, 2 : i64>
    return %1 : tensor<128xf32, 2 : i64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<128xf32, 1 : i64>) -> tensor<128xf32, 2 : i64>, sym_name = "materialize_in_destination"}> ({
  ^bb0(%arg0: tensor<128xf32, 1 : i64>):
    %0 = "bufferization.alloc_tensor"() <{memory_space = 2 : i64, operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<128xf32, 2 : i64>
    %1 = "bufferization.materialize_in_destination"(%arg0, %0) : (tensor<128xf32, 1 : i64>, tensor<128xf32, 2 : i64>) -> tensor<128xf32, 2 : i64>
    "func.return"(%1) : (tensor<128xf32, 2 : i64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
