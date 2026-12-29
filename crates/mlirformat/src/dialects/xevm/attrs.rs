//! xevm 方言的属性；参数、写法，取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `AddrSpace`：`#xevm.addr_space<private>`
#[mlir::attr(
    "xevm.addr_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AddrSpace {
    private,
    global,
    constant,
    shared,
    generic,
}

/// 上游 `LoadCacheControl`：`#xevm.load_cache_control<Use_Default>`
#[mlir::attr(
    "xevm.load_cache_control",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LoadCacheControl {
    Use_Default,
    L1uc_L2uc_L3uc,
    L1uc_L2uc_L3c,
    L1uc_L2c_L3uc,
    L1uc_L2c_L3c,
    L1c_L2uc_L3uc,
    L1c_L2uc_L3c,
    L1c_L2c_L3uc,
    L1c_L2c_L3c,
    L1s_L2uc_L3uc,
    L1s_L2uc_L3c,
    L1s_L2c_L3uc,
    L1s_L2c_L3c,
    ir,
}

/// 上游 `MemScope`：`#xevm.mem_scope<lane>`
#[mlir::attr(
    "xevm.mem_scope",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MemScope {
    lane,
    subgroup,
    workgroup,
    cluster,
    device,
    system,
}

/// 上游 `StoreCacheControl`：`#xevm.store_cache_control<Use_Default>`
#[mlir::attr(
    "xevm.store_cache_control",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum StoreCacheControl {
    Use_Default,
    L1uc_L2uc_L3uc,
    L1uc_L2uc_L3wb,
    L1uc_L2wb_L3uc,
    L1uc_L2wb_L3wb,
    L1wt_L2uc_L3uc,
    L1wt_L2uc_L3wb,
    L1wt_L2wb_L3uc,
    L1wt_L2wb_L3wb,
    L1s_L2uc_L3uc,
    L1s_L2uc_L3wb,
    L1s_L2wb_L3uc,
    L1s_L2wb_L3wb,
    L1wb_L2uc_L3uc,
    L1wb_L2wb_L3uc,
    L1wb_L2uc_L3wb,
}

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum TruncfSrcElemTypes {
    f16 = 9,
    bf16 = 8,
}

/// 转换前的元素类型
#[mlir::attr(
    "xevm.src_etype",
    format = "`src_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TruncfSrcElemType {
    pub etype: TruncfSrcElemTypes,
}

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum TruncfDstElemTypes {
    bf8 = 18,
    f8,
    e2m1 = 17,
}

/// 转换后的元素类型
#[mlir::attr(
    "xevm.dst_etype",
    format = "`dst_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TruncfDstElemType {
    pub etype: TruncfDstElemTypes,
}

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ExtfSrcElemTypes {
    bf8 = 18,
    f8,
    e2m1 = 17,
}

/// 转换前的元素类型
#[mlir::attr(
    "xevm.ext_src_etype",
    format = "`src_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ExtfSrcElemType {
    pub etype: ExtfSrcElemTypes,
}

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ExtfDstElemTypes {
    f16 = 9,
    bf16 = 8,
}

/// 转换后的元素类型
#[mlir::attr(
    "xevm.ext_dst_etype",
    format = "`dst_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ExtfDstElemType {
    pub etype: ExtfDstElemTypes,
}

/// 矩阵乘的形状 `m x n x k`
#[mlir::attr(
    "xevm.mma_shape",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MMAShape {
    pub m: i64,
    pub n: i64,
    pub k: i64,
}

/// 矩阵乘各操作数的元素类型
#[mlir::attr(
    "xevm.mma_types",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MMATypes {
    pub d: ElemType,
    pub a: ElemType,
    pub b: ElemType,
    pub c: Option<ElemType>,
}

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ElemType {
    bf16 = 8,
    f16,
    s8,
    u8,
    s4,
    u4,
    tf32,
    f32,
    s32,
    e2m1,
    bf8,
    f8,
}
