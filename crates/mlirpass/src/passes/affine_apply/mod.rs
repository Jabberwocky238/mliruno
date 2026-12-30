//! 合并、折叠 `affine.apply` 的共用部件（上游 `AffineOps.cpp` / `Affine/Utils/Utils.cpp` 中的同名工具）。

mod builder;
mod composer;
mod for_loop;
mod ofr;

pub(crate) use builder::ComposedApply;
pub(crate) use composer::MapComposer;
pub(crate) use for_loop::AffineForLoop;
pub(crate) use ofr::Ofr;

/// 次恒等：结果是最内的几维、按顺序（上游 `isMinorIdentity`）
pub(crate) fn minor_identity(map: &mlirformat::AffineMap) -> bool {
    let (n, k) = (map.dims as usize, map.results.len());
    k <= n && map.results.iter().enumerate().all(|(i, e)| matches!(e, mlirformat::AffineExpr::Dim(d) if *d as usize == n - k + i))
}
