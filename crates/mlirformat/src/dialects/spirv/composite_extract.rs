#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CompositeExtract %v[0 : i32] : vector<4xf32>`
#[mlir::op("spirv.CompositeExtract", custom, results(component), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct CompositeExtractOp<'a> {
    #[slot(composite_ty)]
    pub composite: crate::ValueId,
    pub indices: Attribute<'a>,
    pub composite_ty: crate::Type<'a>,
    pub component: crate::Type<'a>,
}

impl crate::op::Print for CompositeExtractOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if !self.attrs.is_empty() || element_at(&self.composite_ty, &self.indices).as_ref() != Some(&self.component) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.composite)?;
        write!(p, "{} : {}", self.indices, self.composite_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::op::Parse for CompositeExtractOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let composite = p.value()?;
        let indices = p.attr()?;
        p.expect(":")?;
        let composite_ty = p.ty()?;
        let Some(component) = element_at(&composite_ty, &indices) else { return p.err("indices pick no element of the composite type") };
        let op = CompositeExtractOp { composite, indices, composite_ty, component, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept compositeextract_accept_0 {
            input: r#"func.func @composite_extract_vector(%arg0 : vector<4xf32>) -> f32 {
  %0 = spirv.CompositeExtract %arg0[1 : i32] : vector<4xf32>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @composite_extract_vector(%arg0: vector<4xf32>) -> f32 {
    %0 = spirv.CompositeExtract %arg0[1 : i32] : vector<4xf32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> f32, sym_name = "composite_extract_vector"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "spirv.CompositeExtract"(%arg0) <{indices = [1 : i32]}> : (vector<4xf32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compositeextract_accept_1 {
            input: r#"func.func @composite_extract_array(%arg0: !spirv.array<4xf32>) -> f32 {
  %0 = spirv.CompositeExtract %arg0[1 : i32] : !spirv.array<4xf32>
  return %0: f32
}
"#,
            custom: r#"module {
  func.func @composite_extract_array(%arg0: !spirv.array<4 x f32>) -> f32 {
    %0 = spirv.CompositeExtract %arg0[1 : i32] : !spirv.array<4 x f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.array<4 x f32>) -> f32, sym_name = "composite_extract_array"}> ({
  ^bb0(%arg0: !spirv.array<4 x f32>):
    %0 = "spirv.CompositeExtract"(%arg0) <{indices = [1 : i32]}> : (!spirv.array<4 x f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept compositeextract_accept_2 {
            input: r#"func.func @composite_extract_struct(%arg0 : !spirv.struct<(f32, !spirv.array<4xf32>)>) -> f32 {
  %0 = spirv.CompositeExtract %arg0[1 : i32, 2 : i32] : !spirv.struct<(f32, !spirv.array<4xf32>)>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @composite_extract_struct(%arg0: !spirv.struct<(f32, !spirv.array<4 x f32>)>) -> f32 {
    %0 = spirv.CompositeExtract %arg0[1 : i32, 2 : i32] : !spirv.struct<(f32, !spirv.array<4 x f32>)>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.struct<(f32, !spirv.array<4 x f32>)>) -> f32, sym_name = "composite_extract_struct"}> ({
  ^bb0(%arg0: !spirv.struct<(f32, !spirv.array<4 x f32>)>):
    %0 = "spirv.CompositeExtract"(%arg0) <{indices = [1 : i32, 2 : i32]}> : (!spirv.struct<(f32, !spirv.array<4 x f32>)>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify compositeextract_reject_verify_3 {
            input: r#"func.func @composite_extract_invalid_index_type_2(%arg0 : !spirv.array<4x!spirv.array<4xf32>>) -> () {
  %0 = spirv.CompositeExtract %arg0[1] : !spirv.array<4x!spirv.array<4xf32>>
  return
}
"#,
            error: r#"'spirv.CompositeExtract' op attribute 'indices' failed to satisfy constraint: 32-bit integer array attribute"#,
        }
        reject_verify compositeextract_reject_verify_4 {
            input: r#"func.func @composite_extract_result_type_mismatch(%arg0: !spirv.array<4xf32>) -> i32 {
  %0 = "spirv.CompositeExtract"(%arg0) {indices = [2: i32]} : (!spirv.array<4xf32>) -> (i32)
  return %0: i32
}
"#,
            error: r#"'spirv.CompositeExtract' op invalid result type: expected 'f32' but provided 'i32'"#,
        }
    }
}
