//! amdgpu 方言的类型；参数、写法同上游 ODS。

use mlircontext::Ty;

use crate::mlir;

/// 数据共享屏障的状态
#[mlir::ty("amdgpu.ds_barrier_state")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DsBarrierStateType;

/// 张量 DMA 的基址
#[mlir::ty(
    "amdgpu.tdm_base",
    format = "`<` $elementType `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TDMBaseType {
    pub elementType: Ty,
}

/// 张量 DMA 描述符
#[mlir::ty("amdgpu.tdm_descriptor")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TDMDescriptorType;

/// 带下标表的张量 DMA 基址
#[mlir::ty(
    "amdgpu.tdm_gather_base",
    format = "`<` $elementType `,` $indexType `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TDMGatherBaseType {
    pub elementType: Ty,
    pub indexType: Ty,
}
