/// 编译上下文，对应 MLIR 的 `MLIRContext`。
///
/// 相对单例：一次编译建一个，显式传递 / 借用，用来避免重复构建、让类型与属性在其内唯一可匹配。
/// 不是进程级全局对象。
#[derive(Debug, Default)]
pub struct Context {}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }
}
