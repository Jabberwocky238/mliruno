//! gpu 方言的类型（上游 `GPUBase.td`、`GPUDialect.h`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};

/// 异步操作的令牌
#[mlir::ty("gpu.async.token")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AsyncToken;

/// 命名屏障
#[mlir::ty("gpu.named_barrier")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NamedBarrier;

/// 稠密张量句柄
#[mlir::ty("gpu.sparse.dntensor_handle")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SparseDnTensorHandle;

/// 稀疏矩阵句柄
#[mlir::ty("gpu.sparse.spmat_handle")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SparseSpMatHandle;

/// SpGEMM 运算句柄
#[mlir::ty("gpu.sparse.spgemmop_handle")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SparseSpGEMMOpHandle;

/// 协作矩阵 `!gpu.mma_matrix<16x16xf32, "COp">`
#[mlir::ty(
    "gpu.mma_matrix",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmaMatrix {
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// 作哪个操作数：`AOp`、`BOp`、`COp`
    pub operand: String,
}

impl MmaMatrix {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut shape = Vec::new();
        p.ws();
        while p.peek().is_some_and(|c| c.is_ascii_digit()) {
            shape.push(p.number()?);
            p.expect("x")?;
        }
        let elem = p.ty()?;
        p.expect(",")?;
        let operand = p.string()?;
        p.expect(">")?;
        Ok(Self { shape, elem, operand })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push('<');
        self.shape.iter().for_each(|d| out.push_str(&format!("{d}x")));
        out.push_str(&format!("{}, {}>", Printer::type_text(ctx, self.elem), Printer::quoted(&self.operand)));
    }
}
