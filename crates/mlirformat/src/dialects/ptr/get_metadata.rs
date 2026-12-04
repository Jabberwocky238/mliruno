#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from ptr_ops.rs ----

/// `ptr.get_metadata %p : t` (PtrOps.td): the result `!ptr.ptr_metadata<t>`
#[mlir::op("ptr.get_metadata", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), types("result" = Tp::Dialect("ptr.ptr_metadata")))]
pub struct GetMetadataOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for GetMetadataOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.ptr)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.ptr_ty)?;
        p.loc(&self.loc)
    }
}

impl<'a> Parse<'a> for GetMetadataOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let ptr = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ptr_ty = p.ty()?;
        let Some(result) = metadata_of(&ptr_ty) else { return p.err("no metadata type of the pointer") };
        let (__ptr, __ptr_ty, __result, __attrs, __loc,) = (ptr, ptr_ty, result, attrs, p.opt_loc()?,);
        p.typed(__ptr, __ptr_ty.clone());
        let op = GetMetadataOp { ..Default::default() };
        let mut state = OperationState::default().operand(__ptr).result(__result);
        state.attrs = __attrs;
        state.loc = __loc;
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_metadata_upstream {
            input: r#"func.func @test_get_metadata_static(%arg0: memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>> {
  %0 = ptr.get_metadata %arg0 : memref<10x20xf32, #ptr.generic_space>
  return %0 : !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>
}

// Tests extracting metadata from a dynamically-sized memref
"#,
            custom: r#"module {
  func.func @test_get_metadata_static(%arg0: memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>> {
    %0 = ptr.get_metadata %arg0 : memref<10x20xf32, #ptr.generic_space>
    return %0 : !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>, sym_name = "test_get_metadata_static"}> ({
  ^bb0(%arg0: memref<10x20xf32, #ptr.generic_space>):
    %0 = "ptr.get_metadata"(%arg0) : (memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>
    "func.return"(%0) : (!ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
