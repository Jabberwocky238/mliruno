#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.region`: Define a region of an operation
///
/// The irdl.region construct defines a set of characteristics
/// that a region of an operation should satify. Each region is named after
/// an identifier.
///
/// These characteristics include constraints for the entry block arguments
/// of the region and the total number of blocks it contains.
/// The number of blocks must be a non-zero and non-negative integer,
/// and it is optional by default.
/// The set of constraints for the entry block arguments may be optional or
/// empty. If no parentheses are provided, the set is assumed to be optional,
/// and the arguments are not constrained in any way. If parentheses are
/// provided with no arguments, it means that the region must have
/// no entry block arguments
///
///
/// Example:
///
/// ```mlir
/// irdl.dialect @example {
///   irdl.operation @op_with_regions {
///       %r0 = irdl.region
///       %r1 = irdl.region()
///       %v0 = irdl.is i32
///       %v1 = irdl.is i64
///       %r2 = irdl.region(%v0, %v1)
///       %r3 = irdl.region with size 3
///
///       irdl.regions(foo: %r0, bar: %r1, baz: %r2, qux: %r3)
///   }
/// }
/// ```
///
/// The above snippet demonstrates an operation named `@op_with_regions`,
/// which is constrained to have four regions.
///
/// * Region `foo` doesn't have any constraints on the arguments
///   or the number of blocks.
/// * Region `bar` should have an empty set of arguments.
/// * Region `baz` should have two arguments of types `i32` and `i64`.
/// * Region `qux` should contain exactly three blocks.
#[mlir::op(
    "irdl.region",
    format = "``(`(` $entryBlockArgs $constrainedArguments^ `)`)? ``(` ` `with` `size` $numberOfBlocks^)? attr-dict",
    results(output),
    traits(HasParent = [OperationOp]),
    ods(
        "numberOfBlocks" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "constrainedArguments" = C::Unit
    ),
    types(
        "entryBlockArgs" = Tp::Dialect("irdl.attribute"),
        "output" = Tp::Dialect("irdl.region")
    )
)]
pub struct RegionOp<'a> {
    #[slot(entry_block_args_ty, name = "entryBlockArgs")]
    pub entry_block_args: Vec<ValueId>,
    #[attr(name = "numberOfBlocks", int = "i32")]
    pub number_of_blocks: Option<Attribute<'a>>,
    #[attr(name = "constrainedArguments")]
    pub constrained_arguments: bool,
    #[dtype(is = "!irdl.attribute")]
    pub entry_block_args_ty: Type<'a>,
    #[dtype(is = "!irdl.region")]
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept region_accept_0 {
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
        accept region_cover_0 {
            input: r#"irdl.dialect @example {
  irdl.operation @op_with_regions {
      %r0 = irdl.region
      %r1 = irdl.region()
      %v0 = irdl.is i32
      %v1 = irdl.is i64
      %r2 = irdl.region(%v0, %v1)
      %r3 = irdl.region with size 3

      irdl.regions(foo: %r0, bar: %r1, baz: %r2, qux: %r3)
  }
}
"#,
            custom: r#"module {
  irdl.dialect @example {
    irdl.operation @op_with_regions {
      %0 = irdl.region
      %1 = irdl.region()
      %2 = irdl.is i32 
      %3 = irdl.is i64 
      %4 = irdl.region(%2, %3)
      %5 = irdl.region with size 3
      irdl.regions(foo: %0, bar: %1, baz: %4, qux: %5)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "example"}> ({
    "irdl.operation"() <{sym_name = "op_with_regions"}> ({
      %0 = "irdl.region"() : () -> !irdl.region
      %1 = "irdl.region"() <{constrainedArguments}> : () -> !irdl.region
      %2 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %3 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %4 = "irdl.region"(%2, %3) <{constrainedArguments}> : (!irdl.attribute, !irdl.attribute) -> !irdl.region
      %5 = "irdl.region"() <{numberOfBlocks = 3 : i32}> : () -> !irdl.region
      "irdl.regions"(%0, %1, %4, %5) <{names = ["foo", "bar", "baz", "qux"]}> : (!irdl.region, !irdl.region, !irdl.region, !irdl.region) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
