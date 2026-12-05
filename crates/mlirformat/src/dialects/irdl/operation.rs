#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.operation`: Define a new operation
///
/// `irdl.operation` defines a new operation belonging to the `irdl.dialect`
/// parent.
///
/// Operations can define constraints on their operands and results with the
/// `irdl.results` and `irdl.operands` operations. If these operations are not
/// present in the region, the results or operands are expected to be empty.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @cmath {
///
///   irdl.type @complex { /* ... */ }
///
///   irdl.operation @norm {
///     %0 = irdl.any
///     %1 = irdl.parametric @cmath::@complex<%0>
///     irdl.results(%0)
///     irdl.operands(%1)
///   }
/// }
/// ```
///
/// The above program defines an operation `norm` inside the dialect `cmath`.
/// The operation expects a single operand of base type `cmath.complex`, and
/// returns a single result of the element type of the operand.
#[mlir::op(
    "irdl.operation",
    format = "$sym_name attr-dict-with-keyword custom<SingleBlockRegion>($body)",
    traits(
        AtMostOneChildOf = [
            OperandsOp,
            ResultsOp,
            AttributesOp,
            RegionsOp
        ],
        HasParent = [DialectOp],
        IsIsolatedFromAbove,
        NoRegionArguments,
        NoTerminator
    ),
    ods("sym_name" = C::Str)
)]
pub struct OperationOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept operation_accept_0 {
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
        accept operation_accept_1 {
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
        accept operation_accept_2 {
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
    }
}

impl<'a> crate::SymbolOpInterface<'a> for OperationOp<'a> {}
