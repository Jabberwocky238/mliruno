//! emitc 方言的类型；参数、写法同上游 ODS。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};

/// 可以赋值的左值
#[mlir::ty(
    "emitc.lvalue",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LValueType {
    pub value: Ty,
}

/// 原样写进 C++ 的类型名
#[mlir::ty(
    "emitc.opaque",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpaqueType {
    pub value: String,
}

/// 指针
#[mlir::ty(
    "emitc.ptr",
    format = "`<` $pointee `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerType {
    pub pointee: Ty,
}

/// `ptrdiff_t`
#[mlir::ty("emitc.ptrdiff_t")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PtrDiffTType;

/// `size_t`
#[mlir::ty("emitc.size_t")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SizeTType;

/// `ssize_t`
#[mlir::ty("emitc.ssize_t")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignedSizeTType;

/// C 数组 `!emitc.array<2x3xi32>`
#[mlir::ty(
    "emitc.array",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayType {
    pub shape: Vec<i64>,
    pub elem: Ty,
}

impl ArrayType {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let (shape, elem) = p.shape_and_elem()?;
        p.expect(">")?;
        Ok(Self { shape, elem })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}>", Printer::shape_and_elem(ctx, &self.shape, self.elem)));
    }
}
