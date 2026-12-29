//! affine 方言：下标、循环界、条件都是仿射式的循环嵌套。custom 形式里仿射映射常写成 SSA 形式
//! （`%m[%i + 1, symbol(%n)]`），读写见 [`syntax`]。注册哪些 op 由使用者负责：
//! `AffineDialect::default()` 后逐个 `register_op`。

use mlircontext::{Attr, AttrTrait, Context, Interners, RegionId, StaticSingleAssignment, Ty, ValueId};

use crate::{AffineMap, Body, Cursor, IRParse, IRPrint, mlir, ParseError, Printer, Shaped};

#[allow(unused_imports)]
use syntax::{map_of, read_bound, read_call, read_exprs, read_grouped, show_arrow, show_bound, show_call, show_expr, show_exprs};

#[mlir::dialect("affine")]
pub struct AffineDialect;

impl AffineDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Affine)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<ApplyOp>();
        d.register_op::<DelinearizeIndexOp>();
        d.register_op::<DmaStartOp>();
        d.register_op::<DmaWaitOp>();
        d.register_op::<ForOp>();
        d.register_op::<IfOp>();
        d.register_op::<LinearizeIndexOp>();
        d.register_op::<LoadOp>();
        d.register_op::<MaxOp>();
        d.register_op::<MinOp>();
        d.register_op::<ParallelOp>();
        d.register_op::<PrefetchOp>();
        d.register_op::<StoreOp>();
        d.register_op::<VectorLoadOp>();
        d.register_op::<VectorStoreOp>();
        d.register_op::<YieldOp>();
        d
    }
}

mod syntax;
mod constraints;
#[cfg(test)]
mod test_verify;
#[allow(unused_imports)]
use constraints::{DmaStart, DmaWait, YieldParent};

/// 映射的操作数个数（维度加符号）
fn inputs(itn: &Interners, map: Attr) -> usize {
    let m = map_of(itn, map);
    (m.dims + m.syms) as usize
}

/// `#map(%d, ..)[%s, ..]`：映射属性与它的操作数；`check` 时维数须与映射一致（`affine.apply`）
fn read_mapped<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, check: bool) -> Result<(Attr, Vec<ValueId>), ParseError> {
    let a = p.attr()?;
    let Some(map) = AffineMap::of(a, p.interners()) else { return p.err("expected an affine map") };
    let (operands, dims) = read_call(p, ssa)?;
    if check && (map.dims as usize != dims || (map.dims + map.syms) as usize != operands.len()) {
        return p.err("dimension or symbol index mismatch");
    }
    Ok((a, operands))
}

/// ` #map(%d, ..)[%s, ..]`
fn show_mapped(p: &Printer<'_>, itn: &Interners, map: Attr, operands: &[ValueId]) -> String {
    format!(" {}{}", Printer::attr_text(itn, map), show_call(p, operands, map_of(itn, map).dims as usize))
}

/// `[%i + 1, symbol(%n)]`：读下标，得映射属性与操作数
fn read_access<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>) -> Result<(Attr, Vec<ValueId>), ParseError> {
    p.expect("[")?;
    let (map, operands) = read_exprs(p, ssa, "]")?;
    Ok((map.attr(p.interners()), operands))
}

/// `[%i + 1, symbol(%n)]`
fn show_access(p: &Printer<'_>, itn: &Interners, map: Attr, operands: &[ValueId]) -> String {
    format!("[{}]", show_exprs(p, &map_of(itn, map), operands))
}

mod apply;
mod delinearize_index;
mod dma_start;
mod dma_wait;
mod for_;
mod if_;
mod linearize_index;
mod load;
mod max;
mod min;
mod parallel;
mod prefetch;
mod store;
mod vector_load;
mod vector_store;
mod yield_;

pub use apply::ApplyOp;
pub use delinearize_index::DelinearizeIndexOp;
pub use dma_start::DmaStartOp;
pub use dma_wait::DmaWaitOp;
pub use for_::ForOp;
pub use if_::IfOp;
pub use linearize_index::LinearizeIndexOp;
pub use load::LoadOp;
pub use max::MaxOp;
pub use min::MinOp;
pub use parallel::ParallelOp;
pub use prefetch::PrefetchOp;
pub use store::StoreOp;
pub use vector_load::VectorLoadOp;
pub use vector_store::VectorStoreOp;
pub use yield_::YieldOp;

#[cfg(test)]
mod test_dialect;
