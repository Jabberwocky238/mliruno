#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `ptr.from_ptr %p [metadata %m] : t -> u` (PtrOps.td): the metadata `!ptr.ptr_metadata<u>`
#[mlir::op(
    "ptr.from_ptr",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "ptr" = Tp::Dialect("ptr.ptr"),
        "metadata" = Tp::Dialect("ptr.ptr_metadata")
    )
)]
pub struct FromPtrOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(metadata_ty)]
    pub metadata: alloc::vec::Vec<ValueId>,
    pub ptr_ty: Type<'a>,
    pub metadata_ty: alloc::vec::Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for FromPtrOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.ptr)?;
        if let Some(m) = self.metadata.first() {
            p.write_str(" metadata ")?;
            p.value(*m)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        // the `!ptr.ptr` written without its name
        let full = alloc::format!("{}", self.ptr_ty);
        let shown = full.strip_prefix("!ptr.ptr").filter(|r| r.starts_with('<')).unwrap_or(&full);
        write!(p, " : {shown} -> {}", self.result)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for FromPtrOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for FromPtrOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let ptr = p.value()?;
        let metadata: alloc::vec::Vec<ValueId> = if p.eat_kw("metadata") { alloc::vec![p.value()?] } else { alloc::vec::Vec::new() };
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ptr_ty = p.stripped_ty("ptr.ptr")?;
        p.expect("->")?;
        let result = p.ty()?;
        let metadata_ty = match metadata.len() {
            0 => alloc::vec::Vec::new(),
            _ => match metadata_of(&result) {
                Some(t) => alloc::vec![t],
                None => return p.err("no metadata type of the result"),
            },
        };
        let (__ptr, __metadata, __ptr_ty, __metadata_ty, __result, __attrs, __loc,) = (ptr, metadata, ptr_ty, metadata_ty, result, attrs, p.opt_loc()?,);
        let op = FromPtrOp { metadata_ty: __metadata_ty, ..Default::default() };
        let state = FromPtrOp::state(p, FromPtrOpParts { ptr: __ptr, metadata: __metadata, ptr_ty: __ptr_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept from_ptr_upstream {
            input: r#"func.func @test_to_ptr_1(%ptr: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
  %mrf = ptr.from_ptr %ptr : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  %res = ptr.to_ptr %mrf : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
  return %res : !ptr.ptr<#ptr.generic_space>
}

// Check the folding of `from_ptr -> to_ptr` chains.
"#,
            custom: r#"module {
  func.func @test_to_ptr_1(%arg0: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.from_ptr %arg0 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    %1 = ptr.to_ptr %0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    return %1 : !ptr.ptr<#ptr.generic_space>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>, sym_name = "test_to_ptr_1"}> ({
  ^bb0(%arg0: !ptr.ptr<#ptr.generic_space>):
    %0 = "ptr.from_ptr"(%arg0) : (!ptr.ptr<#ptr.generic_space>) -> memref<f32, #ptr.generic_space>
    %1 = "ptr.to_ptr"(%0) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%1) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for FromPtrOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`FromPtrOp`: its custom form is not read yet (phase 4 2c)")
    }
}
