use crate::mlir;

/// 映射到的 id：三维之一，或线性编号
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum MappingId {
    x,
    y,
    z,
    linear_dim_0,
    linear_dim_1,
    linear_dim_2,
    linear_dim_3,
    linear_dim_4,
    linear_dim_5,
    linear_dim_6,
    linear_dim_7,
    linear_dim_8,
    linear_dim_9,
}
