use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "func.call_indirect",
    custom,
    results(results),
    types(
        "callee" = Tp::Function,
        "callee_operands" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct CallIndirect<'a> {
    #[slot(callee_ty)]
    pub callee: ValueId,
    #[slot(arg_types, name = "calleeOperands")]
    pub callee_operands: Vec<ValueId>,
    pub callee_ty: Type<'a>,
    pub arg_types: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for CallIndirect<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = CallIndirect::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.callee)?;
        p.write_char('(')?;
        p.values(&parts.callee_operands, ", ")?;
        p.write_char(')')?;
        p.attr_dict("", &p.attributes(op), &[])?;
        write!(p, " : {}", parts.callee_ty)?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for CallIndirect<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let callee = p.value()?;
        p.expect("(")?;
        let callee_operands = p.list(")", Parser::value)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        let (arg_types, results) = (ty.inputs.clone(), ty.results.clone());
        let (__callee, __callee_operands, __callee_ty, __arg_types, __results, __attrs, __loc,) = (callee, callee_operands, Type::Function(alloc::boxed::Box::new(ty)), arg_types, results, attrs, p.opt_loc()?,);
        let op = CallIndirect { ..Default::default() };
        let state = CallIndirect::state(CallIndirectParts { callee: __callee, callee_operands: __callee_operands, callee_ty: __callee_ty, arg_types: __arg_types, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept call_indirect_accept_0 {
            input: r#"module {
  func.func @test_indirect_in_serial(%callee: () -> ()) {
    acc.serial {
      func.call_indirect %callee() : () -> ()
      acc.yield
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @test_indirect_in_serial(%arg0: () -> ()) {
    acc.serial {
      func.call_indirect %arg0() : () -> ()
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (() -> ()) -> (), sym_name = "test_indirect_in_serial"}> ({
  ^bb0(%arg0: () -> ()):
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call_indirect"(%arg0) : (() -> ()) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_indirect_accept_1 {
            input: r#"func.func @func_call_indirect(%m: memref<?xf32>, %f: (memref<?xf32>) -> (memref<?xf32>)) {
  %0 = func.call_indirect %f(%m) : (memref<?xf32>) -> (memref<?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @func_call_indirect(%arg0: memref<?xf32>, %arg1: (memref<?xf32>) -> memref<?xf32>) {
    %0 = call_indirect %arg1(%arg0) : (memref<?xf32>) -> memref<?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, (memref<?xf32>) -> memref<?xf32>) -> (), sym_name = "func_call_indirect"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: (memref<?xf32>) -> memref<?xf32>):
    %0 = "func.call_indirect"(%arg1, %arg0) : ((memref<?xf32>) -> memref<?xf32>, memref<?xf32>) -> memref<?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_indirect_accept_2 {
            input: r#"module {
  acc.routine @explicit_routine func(@routine_caller) seq
  func.func @routine_caller(%callee: () -> ()) attributes {acc.routine_info = #acc.routine_info<[@explicit_routine]>} {
    func.call_indirect %callee() : () -> ()
    return
  }
}
"#,
            custom: r#"module {
  acc.routine @explicit_routine func(@routine_caller) seq 
  func.func @routine_caller(%arg0: () -> ()) attributes {acc.routine_info = #acc.routine_info<[@explicit_routine]>} {
    call_indirect %arg0() : () -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @routine_caller, seq = [#acc.device_type<none>], sym_name = "explicit_routine"}> : () -> ()
  "func.func"() <{function_type = (() -> ()) -> (), sym_name = "routine_caller"}> ({
  ^bb0(%arg0: () -> ()):
    "func.call_indirect"(%arg0) : (() -> ()) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@explicit_routine]>} : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for CallIndirect<'a> {}

impl<'a> crate::CallOpInterface<'a> for CallIndirect<'a> {
    /// Its `callee_operands` (the callee its first operand group)
    fn get_arg_operands_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}
