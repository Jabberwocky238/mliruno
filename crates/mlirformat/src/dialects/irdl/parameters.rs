#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.parameters`: Define the constraints on parameters of a type/attribute definition
///
/// `irdl.parameters` defines the constraints on parameters of a type or
/// attribute definition. Each parameter is named after an identifier.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///   irdl.type @complex {
///     %0 = irdl.is i32
///     %1 = irdl.is i64
///     %2 = irdl.any_of(%0, %1)
///     irdl.parameters(elem: %2)
///   }
/// }
/// ```
///
/// The above program defines a type `complex` inside the dialect `cmath`. The
/// type has a single parameter `elem` that should be either `i32` or `i64`.
#[mlir::op(
    "irdl.parameters",
    verifier,
    format = "`` custom<NamedValueList>($args, $names) attr-dict",
    traits(HasParent = [
        AttributeOp,
        TypeOp
    ]),
    types("args" = Tp::Dialect("irdl.attribute"))
)]
pub struct ParametersOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ParametersOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let n = ssa.operands(op).len();
            let k = super::Rules::count(crate::Op::prop(self, "names").as_ref());
            if k != n {
                return Err(alloc::format!("the number of parameters and their names must be the same, but got {n} and {k} respectively"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept parameters_accept_0 {
            input: r#"module {
  irdl.dialect @dialect {
    irdl.type @type {
      %0 = irdl.c_pred "::llvm::isa<::mlir::IntegerAttr>($_self)"
      irdl.parameters(foo: %0)
    }
  }
}
"#,
            custom: r#"module {
  irdl.dialect @dialect {
    irdl.type @type {
      %0 = irdl.c_pred "::llvm::isa<::mlir::IntegerAttr>($_self)" 
      irdl.parameters(foo: %0)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "dialect"}> ({
    "irdl.type"() <{sym_name = "type"}> ({
      %0 = "irdl.c_pred"() <{pred = "::llvm::isa<::mlir::IntegerAttr>($_self)"}> : () -> !irdl.attribute
      "irdl.parameters"(%0) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parameters_accept_1 {
            input: r#"module {
  irdl.dialect @testd {
    irdl.type @singleton

    irdl.type @parametrized {
      %0 = irdl.any
      %1 = irdl.is i32
      %2 = irdl.is i64
      %3 = irdl.any_of(%1, %2)
      irdl.parameters(foo: %0, bar: %3)
    }

    irdl.operation @any {
      %0 = irdl.any
      irdl.results(foo: %0)
    }
  }
}
"#,
            custom: r#"module {
  irdl.dialect @testd {
    irdl.type @singleton 
    irdl.type @parametrized {
      %0 = irdl.any
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      %3 = irdl.any_of(%1, %2) 
      irdl.parameters(foo: %0, bar: %3)
    }
    irdl.operation @any {
      %0 = irdl.any
      irdl.results(foo: %0)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testd"}> ({
    "irdl.type"() <{sym_name = "singleton"}> ({
    ^bb0:
    }) : () -> ()
    "irdl.type"() <{sym_name = "parametrized"}> ({
      %1 = "irdl.any"() : () -> !irdl.attribute
      %2 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %3 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %4 = "irdl.any_of"(%2, %3) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%1, %4) <{names = ["foo", "bar"]}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "any"}> ({
      %0 = "irdl.any"() : () -> !irdl.attribute
      "irdl.results"(%0) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parameters_accept_2 {
            input: r#"irdl.dialect @testd {
  irdl.type @self_referencing {
    %0 = irdl.any
    %1 = irdl.parametric @testd::@self_referencing<%0>
    %2 = irdl.is i32
    %3 = irdl.any_of(%1, %2)
    irdl.parameters(foo: %3)
  }


  irdl.type @type1 {
    %0 = irdl.any
    %1 = irdl.parametric @testd::@type2<%0>
    %2 = irdl.is i32
    %3 = irdl.any_of(%1, %2)
    irdl.parameters(foo: %3)
  }

  irdl.type @type2 {
      %0 = irdl.any
      %1 = irdl.parametric @testd::@type1<%0>
      %2 = irdl.is i32
      %3 = irdl.any_of(%1, %2)
      irdl.parameters(foo: %3)
  }
}
"#,
            custom: r#"module {
  irdl.dialect @testd {
    irdl.type @self_referencing {
      %0 = irdl.any
      %1 = irdl.parametric @testd::@self_referencing<%0> 
      %2 = irdl.is i32 
      %3 = irdl.any_of(%1, %2) 
      irdl.parameters(foo: %3)
    }
    irdl.type @type1 {
      %0 = irdl.any
      %1 = irdl.parametric @testd::@type2<%0> 
      %2 = irdl.is i32 
      %3 = irdl.any_of(%1, %2) 
      irdl.parameters(foo: %3)
    }
    irdl.type @type2 {
      %0 = irdl.any
      %1 = irdl.parametric @testd::@type1<%0> 
      %2 = irdl.is i32 
      %3 = irdl.any_of(%1, %2) 
      irdl.parameters(foo: %3)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testd"}> ({
    "irdl.type"() <{sym_name = "self_referencing"}> ({
      %8 = "irdl.any"() : () -> !irdl.attribute
      %9 = "irdl.parametric"(%8) <{base_type = @testd::@self_referencing}> : (!irdl.attribute) -> !irdl.attribute
      %10 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %11 = "irdl.any_of"(%9, %10) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%11) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.type"() <{sym_name = "type1"}> ({
      %4 = "irdl.any"() : () -> !irdl.attribute
      %5 = "irdl.parametric"(%4) <{base_type = @testd::@type2}> : (!irdl.attribute) -> !irdl.attribute
      %6 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %7 = "irdl.any_of"(%5, %6) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%7) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.type"() <{sym_name = "type2"}> ({
      %0 = "irdl.any"() : () -> !irdl.attribute
      %1 = "irdl.parametric"(%0) <{base_type = @testd::@type1}> : (!irdl.attribute) -> !irdl.attribute
      %2 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %3 = "irdl.any_of"(%1, %2) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%3) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify parameters_cover_0 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "dialect"}> ({
    "irdl.type"() <{sym_name = "type"}> ({
      %0 = "irdl.c_pred"() <{pred = "::llvm::isa<::mlir::IntegerAttr>($_self)"}> : () -> !irdl.attribute
      "irdl.parameters"() <{names = ["foo"]}> : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'irdl.parameters' op the number of parameters and their names must be the same, but got 0 and 1 respectively"#,
        }
    }
}
