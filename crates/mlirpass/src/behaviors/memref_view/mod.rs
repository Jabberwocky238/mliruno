//! memref 视图类 op 的共用查询（subview 的混合参数与降维、重组分组、新建 extract_strided_metadata、下标折过别名 op）。

mod alias;
mod metadata;
mod reassociation;
mod subview;

pub(crate) use alias::AliasFolder;
pub(crate) use metadata::StridedMetadata;
pub(crate) use reassociation::Reassociation;
pub(crate) use subview::SubViewParts;
