//! xegpu 方言（按上游 XeGPUOps.td 由 scripts/port/td_dialect.py 生成，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Context, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{CachePolicy, FenceScope, MemorySpace};

#[mlir::dialect(
    "xegpu",
    types(
        MemDesc,
        NbarrierType,
        TensorDesc
    ),
    attrs(
        BlockTensorDesc,
        CachePolicy,
        FenceScope,
        LayoutAttr,
        MemLayout,
        MemorySpace,
        SliceAttr
    )
)]
pub struct XegpuDialect;

impl XegpuDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Xegpu)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AllocNbarrierOp>();
        d.register_op::<AtomicRMWOp>();
        d.register_op::<ConvertLayoutOp>();
        d.register_op::<CreateMemDescOp>();
        d.register_op::<CreateNdDescOp>();
        d.register_op::<DpasMxOp>();
        d.register_op::<DpasOp>();
        d.register_op::<FenceOp>();
        d.register_op::<InitNbarrierOp>();
        d.register_op::<LoadGatherOp>();
        d.register_op::<LoadMatrixOp>();
        d.register_op::<LoadNdOp>();
        d.register_op::<NbarrierArriveOp>();
        d.register_op::<NbarrierWaitOp>();
        d.register_op::<PrefetchNdOp>();
        d.register_op::<PrefetchOp>();
        d.register_op::<StoreMatrixOp>();
        d.register_op::<StoreNdOp>();
        d.register_op::<StoreScatterOp>();
        d.register_op::<TruncfOp>();
        d
    }
}

mod alloc_nbarrier;
mod atomic_rmw;
mod convert_layout;
mod create_mem_desc;
mod create_nd_tdesc;
mod dpas_mx;
mod dpas;
mod fence;
mod init_nbarrier;
mod load;
mod load_matrix;
mod load_nd;
mod nbarrier_arrive;
mod nbarrier_wait;
mod prefetch_nd;
mod prefetch;
mod store_matrix;
mod store_nd;
mod store;
mod truncf;
mod layout_attr;
mod tensor_desc;
mod mem_desc;

use crate::traits::{AllocNbarrier, AtomicRmw, ConvertLayout, CreateMemDesc, CreateNdDesc, Dpas, DpasMx, LoadGather, LoadMatrix, LoadMatrixElem, LoadNd, PrefetchNd, StoreMatrix, StoreMatrixElem, StoreNd, StoreScatter, TensorDescType, XeGPU_GatherScatterBaseAddrType, XeGPU_Nbarrier, XeGPU_SlmMemRef, XegpuPrefetch, XegpuTruncf};
pub use alloc_nbarrier::AllocNbarrierOp;
pub use layout_attr::{DistributeLayout, LayoutAttr, SliceAttr};
pub use tensor_desc::{BlockTensorDesc, TensorDesc};
pub use mem_desc::{MemDesc, MemLayout};
mod types;
pub use types::NbarrierType;
pub use atomic_rmw::AtomicRMWOp;
pub use convert_layout::ConvertLayoutOp;
pub use create_mem_desc::CreateMemDescOp;
pub use create_nd_tdesc::CreateNdDescOp;
pub use dpas_mx::DpasMxOp;
pub use dpas::DpasOp;
pub use fence::FenceOp;
pub use init_nbarrier::InitNbarrierOp;
pub use load::LoadGatherOp;
pub use load_matrix::LoadMatrixOp;
pub use load_nd::LoadNdOp;
pub use nbarrier_arrive::NbarrierArriveOp;
pub use nbarrier_wait::NbarrierWaitOp;
pub use prefetch_nd::PrefetchNdOp;
pub use prefetch::PrefetchOp;
pub use store_matrix::StoreMatrixOp;
pub use store_nd::StoreNdOp;
pub use store::StoreScatterOp;
pub use truncf::TruncfOp;

#[cfg(test)]
mod test_verify;
