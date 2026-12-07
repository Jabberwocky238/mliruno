//! 合并、折叠 `affine.apply` 的共用部件（上游 `AffineOps.cpp` / `Affine/Utils/Utils.cpp` 中的同名工具）。

mod builder;
mod composer;
mod ofr;
mod validity;

pub(crate) use builder::ComposedApply;
pub(crate) use composer::MapComposer;
pub(crate) use ofr::Ofr;
pub(crate) use validity::AffineValidity;
