use crate::mlir;

/// 循环映射到的处理器（`#gpu.loop_dim_map` 的 `processor`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum Processor {
    block_x,
    block_y,
    block_z,
    thread_x,
    thread_y,
    thread_z,
    sequential,
}
