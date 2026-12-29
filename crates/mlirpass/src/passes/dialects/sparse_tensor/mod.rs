//! sparse_tensor 方言的 pass

mod assembler;
mod buffer_rewrite;

pub use assembler::SparseAssembler;
pub use buffer_rewrite::SparseBufferRewrite;

use mlircontext::{Attr, AttrData, Ty, TypeData};
use mlirformat::dialects::sparse_tensor::SparseEncoding;

/// 带稀疏编码的有秩张量类型的编码
fn encoding(t: Ty) -> Option<SparseEncoding> {
    let TypeData::Shaped(s) = t else { return None };
    if s.kind != mlircontext::ShapedKind::Tensor || s.shape.is_none() {
        return None;
    }
    s.extras.iter().find_map(|a| match a {
        AttrData::Extended { ext, .. } if &*ext.name == "sparse_tensor.encoding" => SparseEncoding::parse(ext.body.as_deref()?),
        _ => None,
    })
}

/// 稀疏存储各数组（位置 / 坐标 / 取值）的形状：打头的 batch 层，再加一维（上游 `getSparseFieldShape`）
fn field_shape(enc: &SparseEncoding, t: Ty) -> Vec<i64> {
    let dims = t.dims().unwrap_or_default();
    let mut shape: Vec<i64> = (0..enc.batch_lvl_rank()).map(|i| if enc.identity() { dims.get(i).copied().unwrap_or(i64::MIN) } else { i64::MIN }).collect();
    shape.push(i64::MIN);
    shape
}
