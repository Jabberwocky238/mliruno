use super::*;

#[mlir::op(
    "cf.assert",
    format = "$arg `,` $msg attr-dict",
    effects(custom),
    ods("msg" = C::Str),
    kinds(operands = [K::Integer]),
    types("arg" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct Assert<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub msg: String,
    #[dtype(i1)]
    pub arg_ty: Type<'a>,
}

impl<'a> crate::MemoryEffectOpInterface<'a> for Assert<'a> {
    /// `AssertOp::getEffects` (ControlFlowOps.cpp): a write (of no value in particular)
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = (&self, ssa, op);
        alloc::vec![E::on(EffectKind::Write, None)]
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept assert_accept_0 {
            input: r#"func.func @main() {
  %a = arith.constant 0 : i1
  cf.assert %a, "assertion foo"
  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %false = arith.constant false
    cf.assert %false, "assertion foo"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = false}> : () -> i1
    "cf.assert"(%0) <{msg = "assertion foo"}> : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept assert_accept_1 {
            input: r#"func.func @main() {
  %a = arith.constant 0 : i1
  %b = arith.constant 1 : i1
  cf.assert %a, "assertion foo"
  cf.assert %b, "assertion bar"
  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %false = arith.constant false
    %true = arith.constant true
    cf.assert %false, "assertion foo"
    cf.assert %true, "assertion bar"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = false}> : () -> i1
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "cf.assert"(%0) <{msg = "assertion foo"}> : (i1) -> ()
    "cf.assert"(%1) <{msg = "assertion bar"}> : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept assert_accept_2 {
            input: r#"func.func @func_with_assert(%arg0: index, %arg1: index) {
  %0 = arith.cmpi slt, %arg0, %arg1 : index
  cf.assert %0, "%arg0 must be less than %arg1"
  return
}
"#,
            custom: r#"module {
  func.func @func_with_assert(%arg0: index, %arg1: index) {
    %0 = arith.cmpi slt, %arg0, %arg1 : index
    cf.assert %0, "%arg0 must be less than %arg1"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "func_with_assert"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.cmpi"(%arg0, %arg1) <{predicate = 2 : i64}> : (index, index) -> i1
    "cf.assert"(%0) <{msg = "%arg0 must be less than %arg1"}> : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
