#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.operands`: Define the operands of an operation
///
/// `irdl.operands` define the operands of the `irdl.operation` parent operation
/// definition. Each operand is named after an identifier.
///
/// In the following example, `irdl.operands` defines the operands of the
/// `mul` operation:
///
/// ```mlir
/// irdl.dialect @cmath {
///
///   irdl.type @complex { /* ... */ }
///
///   irdl.operation @mul {
///     %0 = irdl.any
///     %1 = irdl.parametric @cmath::@complex<%0>
///     irdl.results(res: %1)
///     irdl.operands(lhs: %1, rhs: %1)
///   }
/// }
/// ```
///
/// The `mul` operation will expect two operands of type `cmath.complex`, that
/// have the same type, and return a result of the same type.
///
/// The operands can also be marked as variadic or optional:
/// ```mlir
/// irdl.operands(foo: %0, bar: single %1, baz: optional %2, qux: variadic %3)
/// ```
///
/// Here, foo and bar are required single operands, baz is an optional operand,
/// and qux is a variadic operand.
///
/// When more than one operand is marked as optional or variadic, the operation
/// will expect a 'operandSegmentSizes' attribute that defines the number of
/// operands in each segment.
#[mlir::op(
    "irdl.operands",
    verifier,
    format = "`` custom<NamedValueListWithVariadicity>($args, $names, $variadicity) attr-dict",
    traits(HasParent = [OperationOp]),
    types("args" = Tp::Dialect("irdl.attribute"))
)]
pub struct OperandsOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[attr(dialect = "irdl.variadicity_array")]
    pub variadicity: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for OperandsOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let n = ssa.operands(op).len();
            let k = super::Rules::count(crate::Op::prop(self, "variadicity").as_ref());
            if k != n {
                return Err(alloc::format!("the number of operands and their variadicities must be the same, but got {n} and {k} respectively"));
            }
            let k = super::Rules::count(crate::Op::prop(self, "names").as_ref());
            if k != n {
                return Err(alloc::format!("the number of operands and their names must be the same, but got {n} and {k} respectively"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept operands_accept_0 {
            input: r#"module {
  irdl.dialect @cmath {

    irdl.type @complex {
      %0 = irdl.is f32
      %1 = irdl.is f64
      %2 = irdl.any_of(%0, %1)
      irdl.parameters(elem: %2)
    }

    irdl.operation @norm {
      %0 = irdl.any
      %1 = irdl.parametric @cmath::@complex<%0>
      irdl.operands(complex: %1)
      irdl.results(norm: %0)
    }

    irdl.operation @mul {
      %0 = irdl.is f32
      %1 = irdl.is f64
      %2 = irdl.any_of(%0, %1)
      %3 = irdl.parametric @cmath::@complex<%2>
      irdl.operands(lhs: %3, rhs: %3)
      irdl.results(res: %3)
    }

  }
}
"#,
            custom: r#"module {
  irdl.dialect @cmath {
    irdl.type @complex {
      %0 = irdl.is f32 
      %1 = irdl.is f64 
      %2 = irdl.any_of(%0, %1) 
      irdl.parameters(elem: %2)
    }
    irdl.operation @norm {
      %0 = irdl.any
      %1 = irdl.parametric @cmath::@complex<%0> 
      irdl.operands(complex: %1)
      irdl.results(norm: %0)
    }
    irdl.operation @mul {
      %0 = irdl.is f32 
      %1 = irdl.is f64 
      %2 = irdl.any_of(%0, %1) 
      %3 = irdl.parametric @cmath::@complex<%2> 
      irdl.operands(lhs: %3, rhs: %3)
      irdl.results(res: %3)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    "irdl.type"() <{sym_name = "complex"}> ({
      %6 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %7 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
      %8 = "irdl.any_of"(%6, %7) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%8) <{names = ["elem"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "norm"}> ({
      %4 = "irdl.any"() : () -> !irdl.attribute
      %5 = "irdl.parametric"(%4) <{base_type = @cmath::@complex}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.operands"(%5) <{names = ["complex"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
      "irdl.results"(%4) <{names = ["norm"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "mul"}> ({
      %0 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %1 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
      %2 = "irdl.any_of"(%0, %1) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %3 = "irdl.parametric"(%2) <{base_type = @cmath::@complex}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.operands"(%3, %3) <{names = ["lhs", "rhs"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
      "irdl.results"(%3) <{names = ["res"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept operands_accept_1 {
            input: r#"irdl.dialect @test_irdl_to_cpp {

    irdl.type @foo

    irdl.operation @bar {
        %0 = irdl.any
        irdl.results(res: %0)
    }

    irdl.operation @beef {
        %0 = irdl.any
        irdl.operands(lhs: %0, rhs: %0)
        irdl.results(res: %0)
    }

    irdl.operation @hash {
        %0 = irdl.any
        irdl.operands(lhs: %0, rhs: %0)
        irdl.results(res: %0)
    }






    irdl.operation @conditional {
        %r0 = irdl.region      // Unconstrained region
        %r1 = irdl.region()    // Region with no entry block arguments

        %v0 = irdl.any
        %r2 = irdl.region(%v0) // Region with one i1 entry block argument
        irdl.regions(cond: %r2, then: %r0, else: %r1)

        %0 = irdl.any
        irdl.operands(input: %0)
    }
}
"#,
            custom: r#"module {
  irdl.dialect @test_irdl_to_cpp {
    irdl.type @foo 
    irdl.operation @bar {
      %0 = irdl.any
      irdl.results(res: %0)
    }
    irdl.operation @beef {
      %0 = irdl.any
      irdl.operands(lhs: %0, rhs: %0)
      irdl.results(res: %0)
    }
    irdl.operation @hash {
      %0 = irdl.any
      irdl.operands(lhs: %0, rhs: %0)
      irdl.results(res: %0)
    }
    irdl.operation @conditional {
      %0 = irdl.region
      %1 = irdl.region()
      %2 = irdl.any
      %3 = irdl.region(%2)
      irdl.regions(cond: %3, then: %0, else: %1)
      %4 = irdl.any
      irdl.operands(input: %4)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "test_irdl_to_cpp"}> ({
    "irdl.type"() <{sym_name = "foo"}> ({
    ^bb0:
    }) : () -> ()
    "irdl.operation"() <{sym_name = "bar"}> ({
      %7 = "irdl.any"() : () -> !irdl.attribute
      "irdl.results"(%7) <{names = ["res"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "beef"}> ({
      %6 = "irdl.any"() : () -> !irdl.attribute
      "irdl.operands"(%6, %6) <{names = ["lhs", "rhs"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
      "irdl.results"(%6) <{names = ["res"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "hash"}> ({
      %5 = "irdl.any"() : () -> !irdl.attribute
      "irdl.operands"(%5, %5) <{names = ["lhs", "rhs"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
      "irdl.results"(%5) <{names = ["res"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "conditional"}> ({
      %0 = "irdl.region"() : () -> !irdl.region
      %1 = "irdl.region"() <{constrainedArguments}> : () -> !irdl.region
      %2 = "irdl.any"() : () -> !irdl.attribute
      %3 = "irdl.region"(%2) <{constrainedArguments}> : (!irdl.attribute) -> !irdl.region
      "irdl.regions"(%3, %0, %1) <{names = ["cond", "then", "else"]}> : (!irdl.region, !irdl.region, !irdl.region) -> ()
      %4 = "irdl.any"() : () -> !irdl.attribute
      "irdl.operands"(%4) <{names = ["input"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept operands_accept_2 {
            input: r#"irdl.dialect @testvar {

  irdl.operation @single_operand {
    %0 = irdl.is i32
    irdl.operands(foo: single %0)
  }

  irdl.operation @var_operand {
    %0 = irdl.is i16
    %1 = irdl.is i32
    %2 = irdl.is i64
    irdl.operands(foo: %0, bar: variadic %1, baz: %2)
  }

  irdl.operation @opt_operand {
    %0 = irdl.is i16
    %1 = irdl.is i32
    %2 = irdl.is i64
    irdl.operands(foo: %0, bar: optional %1, baz: %2)
  }

  irdl.operation @var_and_opt_operand {
    %0 = irdl.is i16
    %1 = irdl.is i32
    %2 = irdl.is i64
    irdl.operands(foo: variadic %0, bar: optional %1, baz: %2)
  }


  irdl.operation @single_result {
    %0 = irdl.is i32
    irdl.results(foo: single %0)
  }

  irdl.operation @var_result {
    %0 = irdl.is i16
    %1 = irdl.is i32
    %2 = irdl.is i64
    irdl.results(foo: %0, bar: variadic %1, baz: %2)
  }

  irdl.operation @opt_result {
    %0 = irdl.is i16
    %1 = irdl.is i32
    %2 = irdl.is i64
    irdl.results(foo: %0, bar: optional %1, baz: %2)
  }

  irdl.operation @var_and_opt_result {
    %0 = irdl.is i16
    %1 = irdl.is i32
    %2 = irdl.is i64
    irdl.results(foo: variadic %0, bar: optional %1, baz: %2)
  }
}
"#,
            custom: r#"module {
  irdl.dialect @testvar {
    irdl.operation @single_operand {
      %0 = irdl.is i32 
      irdl.operands(foo: %0)
    }
    irdl.operation @var_operand {
      %0 = irdl.is i16 
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      irdl.operands(foo: %0, bar: variadic %1, baz: %2)
    }
    irdl.operation @opt_operand {
      %0 = irdl.is i16 
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      irdl.operands(foo: %0, bar: optional %1, baz: %2)
    }
    irdl.operation @var_and_opt_operand {
      %0 = irdl.is i16 
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      irdl.operands(foo: variadic %0, bar: optional %1, baz: %2)
    }
    irdl.operation @single_result {
      %0 = irdl.is i32 
      irdl.results(foo: %0)
    }
    irdl.operation @var_result {
      %0 = irdl.is i16 
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      irdl.results(foo: %0, bar: variadic %1, baz: %2)
    }
    irdl.operation @opt_result {
      %0 = irdl.is i16 
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      irdl.results(foo: %0, bar: optional %1, baz: %2)
    }
    irdl.operation @var_and_opt_result {
      %0 = irdl.is i16 
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      irdl.results(foo: variadic %0, bar: optional %1, baz: %2)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testvar"}> ({
    "irdl.operation"() <{sym_name = "single_operand"}> ({
      %19 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      "irdl.operands"(%19) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "var_operand"}> ({
      %16 = "irdl.is"() <{expected = i16}> : () -> !irdl.attribute
      %17 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %18 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.operands"(%16, %17, %18) <{names = ["foo", "bar", "baz"], variadicity = #irdl<variadicity_array[single, variadic, single]>}> : (!irdl.attribute, !irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "opt_operand"}> ({
      %13 = "irdl.is"() <{expected = i16}> : () -> !irdl.attribute
      %14 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %15 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.operands"(%13, %14, %15) <{names = ["foo", "bar", "baz"], variadicity = #irdl<variadicity_array[single, optional, single]>}> : (!irdl.attribute, !irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "var_and_opt_operand"}> ({
      %10 = "irdl.is"() <{expected = i16}> : () -> !irdl.attribute
      %11 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %12 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.operands"(%10, %11, %12) <{names = ["foo", "bar", "baz"], variadicity = #irdl<variadicity_array[variadic, optional, single]>}> : (!irdl.attribute, !irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "single_result"}> ({
      %9 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      "irdl.results"(%9) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "var_result"}> ({
      %6 = "irdl.is"() <{expected = i16}> : () -> !irdl.attribute
      %7 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %8 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.results"(%6, %7, %8) <{names = ["foo", "bar", "baz"], variadicity = #irdl<variadicity_array[single, variadic, single]>}> : (!irdl.attribute, !irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "opt_result"}> ({
      %3 = "irdl.is"() <{expected = i16}> : () -> !irdl.attribute
      %4 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %5 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.results"(%3, %4, %5) <{names = ["foo", "bar", "baz"], variadicity = #irdl<variadicity_array[single, optional, single]>}> : (!irdl.attribute, !irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "var_and_opt_result"}> ({
      %0 = "irdl.is"() <{expected = i16}> : () -> !irdl.attribute
      %1 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %2 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.results"(%0, %1, %2) <{names = ["foo", "bar", "baz"], variadicity = #irdl<variadicity_array[variadic, optional, single]>}> : (!irdl.attribute, !irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify operands_cover_0 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    "irdl.type"() <{sym_name = "complex"}> ({
      %6 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %7 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
      %8 = "irdl.any_of"(%6, %7) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%8) <{names = ["elem"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "norm"}> ({
      %4 = "irdl.any"() : () -> !irdl.attribute
      %5 = "irdl.parametric"(%4) <{base_type = @cmath::@complex}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.operands"() <{names = ["complex"], variadicity = #irdl<variadicity_array[single]>}> : () -> ()
      "irdl.results"(%4) <{names = ["norm"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "mul"}> ({
      %0 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %1 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
      %2 = "irdl.any_of"(%0, %1) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %3 = "irdl.parametric"(%2) <{base_type = @cmath::@complex}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.operands"(%3, %3) <{names = ["lhs", "rhs"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
      "irdl.results"(%3) <{names = ["res"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'irdl.operands' op the number of operands and their variadicities must be the same, but got 0 and 1 respectively"#,
        }
    }
}
