#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::NamedAttr;

/// `shape.function_library`: Represents shape functions and corresponding ops
///
/// Represents a list of shape functions and the ops whose shape transfer
/// functions they represent.
///
/// Example:
///
/// ```mlir
/// shape.function_library {
///   func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {
///     %0 = shape_of %arg : !shape.value_shape -> !shape.shape
///     return %0 : !shape.shape
///   }
/// } mapping {
///   std.atan = @same_result_shape
/// }
/// ```
///
/// `shape.function_library @name [attributes {..}] { .. } mapping {..}` (`FunctionLibraryOp::print`)
#[mlir::op(
    "shape.function_library",
    default_dialect = "shape",
    custom,
    traits(
        AffineScope,
        IsIsolatedFromAbove,
        NoRegionArguments,
        NoTerminator,
        SingleBlock,
        SymbolTable
    ),
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str
    )
)]
pub struct FunctionLibraryOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub mapping: Attribute<'a>,
    pub body: RegionId,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for FunctionLibraryOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Attribute::Str { lit: name, .. } = &self.sym_name else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(name)?;
        // its attributes, `sym_visibility` with them (`getAttrs`)
        let mut attrs = self.attrs.clone();
        if let Some(v) = &self.sym_visibility {
            let at = attrs.partition_point(|a| *a.name < *"sym_visibility");
            attrs.insert(at, NamedAttr { name: "sym_visibility".into(), value: Some(v.clone()) });
        }
        p.attr_dict("attributes ", &attrs, &[])?;
        p.write_char(' ')?;
        p.region(self.body, false)?;
        write!(p, " mapping {}", self.mapping)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for FunctionLibraryOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for FunctionLibraryOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, mlircontext::OperationState<'a>)> {
        let sym_name = Attribute::str(&p.sym_name()?);
        let mut attrs: Vec<NamedAttr<'_>> = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let sym_visibility = attrs.iter().position(|a| a.name == "sym_visibility").and_then(|i| attrs.remove(i).value);
        let body = p.region()?;
        p.ensure_block(body);
        p.expect_lit("mapping")?;
        let mapping = p.attr()?;
        let loc = p.opt_loc()?;
        let op = FunctionLibraryOp { sym_name, sym_visibility, mapping, ..Default::default() };
        let state = FunctionLibraryOp::state(p, FunctionLibraryOpParts { body, __lifetime: core::marker::PhantomData }, attrs, loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept function_library_hand {
            input: r#"shape.function_library @shape_lib {
  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {
    %0 = shape_of %arg : !shape.value_shape -> !shape.shape
    return %0 : !shape.shape
  }
} mapping {
  test.same_operand_result_type = @same_result_shape
}
"#,
            custom: r#"module {
  shape.function_library @shape_lib {
    func @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept function_library_cover_0 {
            input: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib", sym_visibility = "private"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  shape.function_library @shape_lib attributes {sym_visibility = "private"} {
    func @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib", sym_visibility = "private"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
