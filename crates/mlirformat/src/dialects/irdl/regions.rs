#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.regions`: Define the regions of an operation
///
/// `irdl.regions` defines the regions of an operation by accepting
/// values produced by `irdl.region` operation as arguments. Each
/// region has an identifier as name.
///
/// Example:
///
/// ```mlir
/// irdl.dialect @example {
///   irdl.operation @op_with_regions {
///     %r1 = irdl.region with size 3
///     %0 = irdl.any
///     %r2 = irdl.region(%0)
///     irdl.regions(foo: %r1, bar: %r2)
///   }
/// }
/// ```
///
/// In the snippet above the operation is constrained to have two regions.
/// The first region (`foo`) should contain three blocks.
/// The second region (`bar`) should have one region with one argument.
#[mlir::op(
    "irdl.regions",
    verifier,
    format = "`` custom<NamedValueList>($args, $names) attr-dict",
    traits(HasParent = [OperationOp]),
    types("args" = Tp::Dialect("irdl.region"))
)]
pub struct RegionsOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[dtype(is = "!irdl.region")]
    pub args_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for RegionsOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let n = ssa.operands(op).len();
            let k = super::Rules::count(crate::Op::prop(self, "names").as_ref());
            if k != n {
                return Err(alloc::format!("the number of regions and their names must be the same, but got {n} and {k} respectively"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept regions_accept_0 {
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
        reject_verify regions_cover_0 {
            input: r#""builtin.module"() ({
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
      "irdl.regions"() <{names = ["cond", "then", "else"]}> : () -> ()
      %4 = "irdl.any"() : () -> !irdl.attribute
      "irdl.operands"(%4) <{names = ["input"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'irdl.regions' op the number of regions and their names must be the same, but got 0 and 3 respectively"#,
        }
    }
}
