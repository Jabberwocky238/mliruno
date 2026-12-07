//! 循环的一个归约。



use super::Kind;

/// 一个归约：迭代参数的序号与种类
#[derive(Debug, Clone, Copy)]
pub(super) struct Reduction {
    pub(super) kind: Kind,
}
