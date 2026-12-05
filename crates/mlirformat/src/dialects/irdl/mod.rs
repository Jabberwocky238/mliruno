//! The `irdl` dialect, as upstream's `IRDLOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod all_of;
pub use all_of::*;
mod any;
pub use any::*;
mod any_of;
pub use any_of::*;
mod attribute;
pub use attribute::*;
mod attributes;
pub use attributes::*;
mod base;
pub use base::*;
mod c_pred;
pub use c_pred::*;
mod dialect;
pub use dialect::*;
mod is;
pub use is::*;
mod operands;
pub use operands::*;
mod operation;
pub use operation::*;
mod parameters;
pub use parameters::*;
mod parametric;
pub use parametric::*;
mod region;
pub use region::*;
mod regions;
pub use regions::*;
mod results;
pub use results::*;
mod _verify;
pub(crate) use _verify::Irdl as Rules;
mod r#type;
pub use r#type::*;

/// The `irdl` dialect.
#[mlir::dialect(
    "irdl",
    ops = [
        AllOfOp<'a>,
        AnyOfOp<'a>,
        AnyOp<'a>,
        AttributeOp<'a>,
        AttributesOp<'a>,
        BaseOp<'a>,
        CPredOp<'a>,
        DialectOp<'a>,
        IsOp<'a>,
        OperandsOp<'a>,
        OperationOp<'a>,
        ParametersOp<'a>,
        ParametricOp<'a>,
        RegionOp<'a>,
        RegionsOp<'a>,
        ResultsOp<'a>,
        TypeOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            AttributeOp,
            DialectOp,
            OperationOp,
            TypeOp
        )
    ]
)]
pub enum IrdlDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept irdl_combined_0 {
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
        accept irdl_combined_1 {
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
        accept irdl_combined_2 {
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
        accept irdl_dialect_cover_0 {
            input: r##"irdl.dialect @testd {
  irdl.type @parametric {
    %0 = irdl.any
    irdl.parameters(foo: %0)
  }

  irdl.attribute @parametric_attr {
    %0 = irdl.any
    irdl.parameters(foo: %0)
  }

  irdl.type @attr_in_type_out {
    %0 = irdl.any
    irdl.parameters(foo: %0)
  }

  irdl.operation @eq {
    %0 = irdl.is i32
    irdl.results(foo: %0)
  }

  irdl.operation @anyof {
    %0 = irdl.is i32
    %1 = irdl.is i64
    %2 = irdl.any_of(%0, %1)
    irdl.results(foo: %2)
  }

  irdl.operation @all_of {
    %0 = irdl.is i32
    %1 = irdl.is i64
    %2 = irdl.any_of(%0, %1)
    %3 = irdl.all_of(%2, %1)
    irdl.results(foo: %3)
  }

  irdl.operation @any {
    %0 = irdl.any
    irdl.results(foo: %0)
  }

  irdl.operation @dyn_type_base {
    %0 = irdl.base @testd::@parametric
    irdl.results(foo: %0)
  }

  irdl.operation @dyn_attr_base {
    %0 = irdl.base @testd::@parametric_attr
    irdl.attributes {"attr1" = %0}
  }

  irdl.operation @named_type_base {
    %0 = irdl.base "!builtin.integer"
    irdl.results(foo: %0)
  }

  irdl.operation @named_attr_base {
    %0 = irdl.base "#builtin.integer"
    irdl.attributes {"attr1" = %0}
  }

  irdl.operation @dynparams {
    %0 = irdl.is i32
    %1 = irdl.is i64
    %2 = irdl.any_of(%0, %1)
    %3 = irdl.parametric @testd::@parametric<%2>
    irdl.results(foo: %3)
  }

  irdl.operation @constraint_vars {
    %0 = irdl.is i32
    %1 = irdl.is i64
    %2 = irdl.any_of(%0, %1)
    irdl.results(foo: %2, bar: %2)
  }

  irdl.operation @attrs {
    %0 = irdl.is i32
    %1 = irdl.is i64

    irdl.attributes {
      "attr1" = %0,
      "attr2" = %1
    }
  }
  irdl.operation @regions {
    %r0 = irdl.region
    %v0 = irdl.is i32
    %v1 = irdl.is i64
    %r1 = irdl.region(%v0, %v1)
    %r2 = irdl.region with size 3
    %r3 = irdl.region()

    irdl.regions(foo: %r0, bar: %r1, baz: %r2, qux: %r3)
  }

  irdl.operation @region_and_operand {
    %v0 = irdl.any
    %r0 = irdl.region(%v0)

    irdl.operands(foo: %v0)
    irdl.regions(bar: %r0)
  }
}
"##,
            custom: r##"module {
  irdl.dialect @testd {
    irdl.type @parametric {
      %0 = irdl.any
      irdl.parameters(foo: %0)
    }
    irdl.attribute @parametric_attr {
      %0 = irdl.any
      irdl.parameters(foo: %0)
    }
    irdl.type @attr_in_type_out {
      %0 = irdl.any
      irdl.parameters(foo: %0)
    }
    irdl.operation @eq {
      %0 = irdl.is i32 
      irdl.results(foo: %0)
    }
    irdl.operation @anyof {
      %0 = irdl.is i32 
      %1 = irdl.is i64 
      %2 = irdl.any_of(%0, %1) 
      irdl.results(foo: %2)
    }
    irdl.operation @all_of {
      %0 = irdl.is i32 
      %1 = irdl.is i64 
      %2 = irdl.any_of(%0, %1) 
      %3 = irdl.all_of(%2, %1) 
      irdl.results(foo: %3)
    }
    irdl.operation @any {
      %0 = irdl.any
      irdl.results(foo: %0)
    }
    irdl.operation @dyn_type_base {
      %0 = irdl.base @testd::@parametric 
      irdl.results(foo: %0)
    }
    irdl.operation @dyn_attr_base {
      %0 = irdl.base @testd::@parametric_attr 
      irdl.attributes {"attr1" = %0}
    }
    irdl.operation @named_type_base {
      %0 = irdl.base "!builtin.integer" 
      irdl.results(foo: %0)
    }
    irdl.operation @named_attr_base {
      %0 = irdl.base "#builtin.integer" 
      irdl.attributes {"attr1" = %0}
    }
    irdl.operation @dynparams {
      %0 = irdl.is i32 
      %1 = irdl.is i64 
      %2 = irdl.any_of(%0, %1) 
      %3 = irdl.parametric @testd::@parametric<%2> 
      irdl.results(foo: %3)
    }
    irdl.operation @constraint_vars {
      %0 = irdl.is i32 
      %1 = irdl.is i64 
      %2 = irdl.any_of(%0, %1) 
      irdl.results(foo: %2, bar: %2)
    }
    irdl.operation @attrs {
      %0 = irdl.is i32 
      %1 = irdl.is i64 
      irdl.attributes {"attr1" = %0, "attr2" = %1}
    }
    irdl.operation @regions {
      %0 = irdl.region
      %1 = irdl.is i32 
      %2 = irdl.is i64 
      %3 = irdl.region(%1, %2)
      %4 = irdl.region with size 3
      %5 = irdl.region()
      irdl.regions(foo: %0, bar: %3, baz: %4, qux: %5)
    }
    irdl.operation @region_and_operand {
      %0 = irdl.any
      %1 = irdl.region(%0)
      irdl.operands(foo: %0)
      irdl.regions(bar: %1)
    }
  }
}

"##,
            generic: r##""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testd"}> ({
    "irdl.type"() <{sym_name = "parametric"}> ({
      %32 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%32) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.attribute"() <{sym_name = "parametric_attr"}> ({
      %31 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%31) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.type"() <{sym_name = "attr_in_type_out"}> ({
      %30 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%30) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "eq"}> ({
      %29 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      "irdl.results"(%29) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "anyof"}> ({
      %26 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %27 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %28 = "irdl.any_of"(%26, %27) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%28) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "all_of"}> ({
      %22 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %23 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %24 = "irdl.any_of"(%22, %23) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %25 = "irdl.all_of"(%24, %23) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%25) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "any"}> ({
      %21 = "irdl.any"() : () -> !irdl.attribute
      "irdl.results"(%21) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dyn_type_base"}> ({
      %20 = "irdl.base"() <{base_ref = @testd::@parametric}> : () -> !irdl.attribute
      "irdl.results"(%20) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dyn_attr_base"}> ({
      %19 = "irdl.base"() <{base_ref = @testd::@parametric_attr}> : () -> !irdl.attribute
      "irdl.attributes"(%19) <{attributeValueNames = ["attr1"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "named_type_base"}> ({
      %18 = "irdl.base"() <{base_name = "!builtin.integer"}> : () -> !irdl.attribute
      "irdl.results"(%18) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "named_attr_base"}> ({
      %17 = "irdl.base"() <{base_name = "#builtin.integer"}> : () -> !irdl.attribute
      "irdl.attributes"(%17) <{attributeValueNames = ["attr1"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dynparams"}> ({
      %13 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %14 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %15 = "irdl.any_of"(%13, %14) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %16 = "irdl.parametric"(%15) <{base_type = @testd::@parametric}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.results"(%16) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "constraint_vars"}> ({
      %10 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %11 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %12 = "irdl.any_of"(%10, %11) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%12, %12) <{names = ["foo", "bar"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "attrs"}> ({
      %8 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %9 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.attributes"(%8, %9) <{attributeValueNames = ["attr1", "attr2"]}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "regions"}> ({
      %2 = "irdl.region"() : () -> !irdl.region
      %3 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %4 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %5 = "irdl.region"(%3, %4) <{constrainedArguments}> : (!irdl.attribute, !irdl.attribute) -> !irdl.region
      %6 = "irdl.region"() <{numberOfBlocks = 3 : i32}> : () -> !irdl.region
      %7 = "irdl.region"() <{constrainedArguments}> : () -> !irdl.region
      "irdl.regions"(%2, %5, %6, %7) <{names = ["foo", "bar", "baz", "qux"]}> : (!irdl.region, !irdl.region, !irdl.region, !irdl.region) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "region_and_operand"}> ({
      %0 = "irdl.any"() : () -> !irdl.attribute
      %1 = "irdl.region"(%0) <{constrainedArguments}> : (!irdl.attribute) -> !irdl.region
      "irdl.operands"(%0) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
      "irdl.regions"(%1) <{names = ["bar"]}> : (!irdl.region) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
        }
        accept irdl_dialect_cover_1 {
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
        reject_verify irdl_rule_cover_0 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    %8 = "irdl.any_of"(%6, %7) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
    "irdl.type"() <{sym_name = "complex"}> ({
      %6 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %7 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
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
            error: r#"'irdl.any_of' op expects parent op to be one of 'irdl.type, irdl.attribute, irdl.operation'"#,
        }
        reject_verify irdl_rule_cover_1 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    "irdl.type"() <{sym_name = "complex"}> ({
      %6 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %7 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
      %8 = "irdl.any_of"(%6, %7) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%8) <{names = ["elem"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    %4 = "irdl.any"() : () -> !irdl.attribute
    "irdl.operation"() <{sym_name = "norm"}> ({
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
            error: r#"'irdl.any' op expects parent op to be one of 'irdl.type, irdl.attribute, irdl.operation'"#,
        }
        reject_verify irdl_rule_cover_2 {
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
    %0 = "irdl.region"() : () -> !irdl.region
    "irdl.operation"() <{sym_name = "conditional"}> ({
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
            error: r#"'irdl.region' op expects parent op 'irdl.operation'"#,
        }
        reject_verify irdl_rule_cover_3 {
            input: r##""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testd"}> ({
    "irdl.type"() <{sym_name = "parametric"}> ({
      %32 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%32) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.attribute"() <{sym_name = "parametric_attr"}> ({
      %31 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%31) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.type"() <{sym_name = "attr_in_type_out"}> ({
      %30 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%30) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "eq"}> ({
      %29 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      "irdl.results"(%29) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "anyof"}> ({
      %26 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %27 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %28 = "irdl.any_of"(%26, %27) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%28) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    %25 = "irdl.all_of"(%24, %23) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
    "irdl.operation"() <{sym_name = "all_of"}> ({
      %22 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %23 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %24 = "irdl.any_of"(%22, %23) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%25) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "any"}> ({
      %21 = "irdl.any"() : () -> !irdl.attribute
      "irdl.results"(%21) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dyn_type_base"}> ({
      %20 = "irdl.base"() <{base_ref = @testd::@parametric}> : () -> !irdl.attribute
      "irdl.results"(%20) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dyn_attr_base"}> ({
      %19 = "irdl.base"() <{base_ref = @testd::@parametric_attr}> : () -> !irdl.attribute
      "irdl.attributes"(%19) <{attributeValueNames = ["attr1"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "named_type_base"}> ({
      %18 = "irdl.base"() <{base_name = "!builtin.integer"}> : () -> !irdl.attribute
      "irdl.results"(%18) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "named_attr_base"}> ({
      %17 = "irdl.base"() <{base_name = "#builtin.integer"}> : () -> !irdl.attribute
      "irdl.attributes"(%17) <{attributeValueNames = ["attr1"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dynparams"}> ({
      %13 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %14 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %15 = "irdl.any_of"(%13, %14) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %16 = "irdl.parametric"(%15) <{base_type = @testd::@parametric}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.results"(%16) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "constraint_vars"}> ({
      %10 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %11 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %12 = "irdl.any_of"(%10, %11) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%12, %12) <{names = ["foo", "bar"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "attrs"}> ({
      %8 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %9 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.attributes"(%8, %9) <{attributeValueNames = ["attr1", "attr2"]}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "regions"}> ({
      %2 = "irdl.region"() : () -> !irdl.region
      %3 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %4 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %5 = "irdl.region"(%3, %4) <{constrainedArguments}> : (!irdl.attribute, !irdl.attribute) -> !irdl.region
      %6 = "irdl.region"() <{numberOfBlocks = 3 : i32}> : () -> !irdl.region
      %7 = "irdl.region"() <{constrainedArguments}> : () -> !irdl.region
      "irdl.regions"(%2, %5, %6, %7) <{names = ["foo", "bar", "baz", "qux"]}> : (!irdl.region, !irdl.region, !irdl.region, !irdl.region) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "region_and_operand"}> ({
      %0 = "irdl.any"() : () -> !irdl.attribute
      %1 = "irdl.region"(%0) <{constrainedArguments}> : (!irdl.attribute) -> !irdl.region
      "irdl.operands"(%0) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
      "irdl.regions"(%1) <{names = ["bar"]}> : (!irdl.region) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
            error: r#"'irdl.all_of' op expects parent op to be one of 'irdl.type, irdl.attribute, irdl.operation'"#,
        }
        reject_verify irdl_rule_cover_4 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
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
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify irdl_rule_cover_5 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "irdl.type"() <{sym_name = "complex"}> ({
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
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
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify irdl_rule_cover_6 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "cmath"}> ({
    "irdl.type"() <{sym_name = "complex"}> ({
      %6 = "irdl.is"() <{expected = f32}> : () -> !irdl.attribute
      %7 = "irdl.is"() <{expected = f64}> : () -> !irdl.attribute
      %8 = "irdl.any_of"(%6, %7) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.parameters"(%8) <{names = ["elem"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "irdl.operation"() <{sym_name = "norm"}> ({
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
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
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify irdl_rule_cover_7 {
            input: r##""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testd"}> ({
    "irdl.type"() <{sym_name = "parametric"}> ({
      %32 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%32) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "irdl.attribute"() <{sym_name = "parametric_attr"}> ({
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %31 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%31) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.type"() <{sym_name = "attr_in_type_out"}> ({
      %30 = "irdl.any"() : () -> !irdl.attribute
      "irdl.parameters"(%30) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "eq"}> ({
      %29 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      "irdl.results"(%29) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "anyof"}> ({
      %26 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %27 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %28 = "irdl.any_of"(%26, %27) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%28) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "all_of"}> ({
      %22 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %23 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %24 = "irdl.any_of"(%22, %23) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %25 = "irdl.all_of"(%24, %23) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%25) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "any"}> ({
      %21 = "irdl.any"() : () -> !irdl.attribute
      "irdl.results"(%21) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dyn_type_base"}> ({
      %20 = "irdl.base"() <{base_ref = @testd::@parametric}> : () -> !irdl.attribute
      "irdl.results"(%20) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dyn_attr_base"}> ({
      %19 = "irdl.base"() <{base_ref = @testd::@parametric_attr}> : () -> !irdl.attribute
      "irdl.attributes"(%19) <{attributeValueNames = ["attr1"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "named_type_base"}> ({
      %18 = "irdl.base"() <{base_name = "!builtin.integer"}> : () -> !irdl.attribute
      "irdl.results"(%18) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "named_attr_base"}> ({
      %17 = "irdl.base"() <{base_name = "#builtin.integer"}> : () -> !irdl.attribute
      "irdl.attributes"(%17) <{attributeValueNames = ["attr1"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "dynparams"}> ({
      %13 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %14 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %15 = "irdl.any_of"(%13, %14) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      %16 = "irdl.parametric"(%15) <{base_type = @testd::@parametric}> : (!irdl.attribute) -> !irdl.attribute
      "irdl.results"(%16) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "constraint_vars"}> ({
      %10 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %11 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %12 = "irdl.any_of"(%10, %11) : (!irdl.attribute, !irdl.attribute) -> !irdl.attribute
      "irdl.results"(%12, %12) <{names = ["foo", "bar"], variadicity = #irdl<variadicity_array[single, single]>}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "attrs"}> ({
      %8 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %9 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      "irdl.attributes"(%8, %9) <{attributeValueNames = ["attr1", "attr2"]}> : (!irdl.attribute, !irdl.attribute) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "regions"}> ({
      %2 = "irdl.region"() : () -> !irdl.region
      %3 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %4 = "irdl.is"() <{expected = i64}> : () -> !irdl.attribute
      %5 = "irdl.region"(%3, %4) <{constrainedArguments}> : (!irdl.attribute, !irdl.attribute) -> !irdl.region
      %6 = "irdl.region"() <{numberOfBlocks = 3 : i32}> : () -> !irdl.region
      %7 = "irdl.region"() <{constrainedArguments}> : () -> !irdl.region
      "irdl.regions"(%2, %5, %6, %7) <{names = ["foo", "bar", "baz", "qux"]}> : (!irdl.region, !irdl.region, !irdl.region, !irdl.region) -> ()
    }) : () -> ()
    "irdl.operation"() <{sym_name = "region_and_operand"}> ({
      %0 = "irdl.any"() : () -> !irdl.attribute
      %1 = "irdl.region"(%0) <{constrainedArguments}> : (!irdl.attribute) -> !irdl.region
      "irdl.operands"(%0) <{names = ["foo"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
      "irdl.regions"(%1) <{names = ["bar"]}> : (!irdl.region) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"##,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept irdl_dialect_cover_2 {
            input: r#"!rich_t = i32
irdl.dialect @rich_d {
  irdl.operation @op {
    %0 = irdl.is i32
    %1 = irdl.any_of(%0)
    irdl.operands(x: %1)
  }
}
func.func @rich(%rich_c: i1, %x: !rich_t) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %0 = arith.addi %x, %x : !rich_t
      scf.yield
    }
    scf.yield
  }
  cf.br ^bb2
^bb2:
  return
}
"#,
            custom: r#"module {
  irdl.dialect @rich_d {
    irdl.operation @op {
      %0 = irdl.is i32 
      %1 = irdl.any_of(%0) 
      irdl.operands(x: %1)
    }
  }
  func.func @rich(%arg0: i1, %arg1: i32) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %0 = arith.addi %arg1, %arg1 : i32
        scf.yield
      }
      scf.yield
    }
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "rich_d"}> ({
    "irdl.operation"() <{sym_name = "op"}> ({
      %1 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
      %2 = "irdl.any_of"(%1) : (!irdl.attribute) -> !irdl.attribute
      "irdl.operands"(%2) <{names = ["x"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i32) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1, %arg1: i32):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "arith.addi"(%arg1, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "scf.yield"() : () -> ()
      }) : () -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
