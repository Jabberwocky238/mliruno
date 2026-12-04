#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.parametric`: Constraints an attribute/type base and its parameters
///
/// `irdl.parametric` defines a constraint that accepts only a single type
/// or attribute base. The attribute base is defined by a symbolic reference
/// to the corresponding definition. It will additionally constraint the
/// parameters of the type/attribute.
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
///     irdl.operands(%1)
///     irdl.results(%0)
///   }
/// }
/// ```
///
/// The above program defines an operation `norm` inside the dialect `cmath` that
/// for any `T` takes a `cmath.complex` with parameter `T` and returns a `T`.
#[mlir::op(
    "irdl.parametric",
    format = "$base_type `<` $args `>` ` ` attr-dict",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            TypeOp,
            AttributeOp,
            OperationOp
        ]
    ),
    effects(),
    ods("base_type" = C::SymbolRef),
    types(
        "args" = Tp::Dialect("irdl.attribute"),
        "output" = Tp::Dialect("irdl.attribute")
    )
)]
pub struct ParametricOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub base_type: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept parametric_accept_0 {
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
        accept parametric_accept_1 {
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
        accept parametric_cover_0 {
            input: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "testd"}> ({
    "irdl.type"() <{sym_name = "self_referencing"}> ({
      %8 = "irdl.any"() : () -> !irdl.attribute
      %9 = "irdl.parametric"() <{base_type = @testd::@self_referencing}> : () -> !irdl.attribute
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
            custom: r#"module {
  irdl.dialect @testd {
    irdl.type @self_referencing {
      %0 = irdl.any
      %1 = irdl.parametric @testd::@self_referencing<> 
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
      %9 = "irdl.parametric"() <{base_type = @testd::@self_referencing}> : () -> !irdl.attribute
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
    }
}
