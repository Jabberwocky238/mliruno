#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.attributes`: Define the attributes of an operation
///
/// `irdl.attributes` defines the attributes of the `irdl.operation` parent
/// operation definition.
///
/// In the following example, `irdl.attributes` defines the attributes of the
/// `attr_op` operation:
///
/// ```mlir
/// irdl.dialect @example {
///
///   irdl.operation @attr_op {
///     %0 = irdl.any
///     %1 = irdl.is i64
///     irdl.attibutes {
///       "attr1" = %0,
///       "attr2" = %1
///     }
///   }
/// }
/// ```
///
/// The operation will expect an arbitrary attribute "attr1" and an
/// attribute "attr2" with value `i64`.
#[mlir::op(
    "irdl.attributes",
    verifier,
    format = "custom<AttributesOp>($attributeValues, $attributeValueNames) attr-dict",
    traits(HasParent = [OperationOp]),
    types("attributeValues" = Tp::Dialect("irdl.attribute"))
)]
pub struct AttributesOp<'a> {
    #[slot(attribute_values_ty, name = "attributeValues")]
    pub attribute_values: Vec<ValueId>,
    #[attr(name = "attributeValueNames")]
    pub attribute_value_names: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub attribute_values_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AttributesOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let n = ssa.operands(op).len();
            let k = super::Rules::count(crate::Op::prop(self, "attributeValueNames").as_ref());
            if k != n {
                return Err(alloc::format!("the number of attribute names and their constraints must be the same but got {k} and {n} respectively"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept attributes_upstream {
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
        reject_verify attributes_cover_0 {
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
      "irdl.attributes"() <{attributeValueNames = ["attr1"]}> : () -> ()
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
            error: r#"'irdl.attributes' op the number of attribute names and their constraints must be the same but got 1 and 0 respectively"#,
        }
    }
}
