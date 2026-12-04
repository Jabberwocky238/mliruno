#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `smt.declare_fun`: declare a symbolic value of a given sort
///
/// This operation declares a symbolic value just as the `declare-const` and
/// `declare-fun` statements in SMT-LIB 2.7. The result type determines the SMT
/// sort of the symbolic value. The returned value can then be used to refer to
/// the symbolic value instead of using the identifier like in SMT-LIB.
///
/// The optionally provided string will be used as a prefix for the newly
/// generated identifier (useful for easier readability when exporting to
/// SMT-LIB). Each `declare` will always provide a unique new symbolic value
/// even if the identifier strings are the same.
///
/// Note that there does not exist a separate operation equivalent to
/// SMT-LIBs `define-fun` since
/// ```text
/// (define-fun f (a Int) Int (-a))
/// ```
/// is only syntactic sugar for
/// ```text
/// %f = smt.declare_fun : !smt.func<(!smt.int) !smt.int>
/// %0 = smt.forall {
/// ^bb0(%arg0: !smt.int):
///   %1 = smt.apply_func %f(%arg0) : !smt.func<(!smt.int) !smt.int>
///   %2 = smt.int.neg %arg0
///   %3 = smt.eq %1, %2 : !smt.int
///   smt.yield %3 : !smt.bool
/// }
/// smt.assert %0
/// ```
///
/// Note that this operation cannot be marked as Pure since two operations (even
/// with the same identifier string) could then be CSEd, leading to incorrect
/// behavior.
#[mlir::op(
    "smt.declare_fun",
    asm_names = names,
    format = "($namePrefix^)? attr-dict `:` qualified(type($result))",
    results(result),
    effects(alloc(result = 0)),
    ods("namePrefix" = C::Str)
)]
pub struct DeclareFunOp<'a> {
    #[attr(name = "namePrefix")]
    pub name_prefix: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

/// MLIR's `smt::DeclareFunOp::getAsmResultNames`: its name prefix, a number without one
fn names<'a, O: crate::Registry<'a>>(op: &DeclareFunOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    let prefix = match crate::Op::prop(op, "namePrefix").as_ref() {
        Some(Attribute::Str { lit, .. }) => String::from(&**lit),
        _ => String::new(),
    };
    vec![Some(prefix)]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept declare_fun_accept_0 {
            input: r#"func.func @declare_const_cse(%in: i8) -> (!smt.bool, !smt.bool){
  %a = smt.declare_fun "a" : !smt.bool
  %b = smt.declare_fun "a" : !smt.bool
  %c = smt.declare_fun "a" : !smt.bool

  return %a, %b : !smt.bool, !smt.bool
}
"#,
            custom: r#"module {
  func.func @declare_const_cse(%arg0: i8) -> (!smt.bool, !smt.bool) {
    %a = smt.declare_fun "a" : !smt.bool
    %a_0 = smt.declare_fun "a" : !smt.bool
    %a_1 = smt.declare_fun "a" : !smt.bool
    return %a, %a_0 : !smt.bool, !smt.bool
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (!smt.bool, !smt.bool), sym_name = "declare_const_cse"}> ({
  ^bb0(%arg0: i8):
    %0 = "smt.declare_fun"() <{namePrefix = "a"}> : () -> !smt.bool
    %1 = "smt.declare_fun"() <{namePrefix = "a"}> : () -> !smt.bool
    %2 = "smt.declare_fun"() <{namePrefix = "a"}> : () -> !smt.bool
    "func.return"(%0, %1) : (!smt.bool, !smt.bool) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_fun_cover_0 {
            input: r#"smt.solver () : () -> () {
  smt.set_logic "HORN"
  %c = smt.declare_fun : !smt.int
  %c4 = smt.int.constant 4
  %eq = smt.eq %c, %c4 : !smt.int
  smt.assert %eq
  smt.check sat {} unknown {} unsat {}
}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    smt.set_logic "HORN"
    %0 = smt.declare_fun : !smt.int
    %c4 = smt.int.constant 4
    %1 = smt.eq %0, %c4 : !smt.int
    smt.assert %1
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    "smt.set_logic"() <{logic = "HORN"}> : () -> ()
    %0 = "smt.declare_fun"() : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 4 : ui4}> : () -> !smt.int
    %2 = "smt.eq"(%0, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%2) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
