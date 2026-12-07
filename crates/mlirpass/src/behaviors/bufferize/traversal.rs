//! 沿 use-def 链反向找值时的规则（上游 `TraversalConfig`）。

/// 反向遍历的规则
#[derive(Debug, Clone, Copy)]
pub struct Traversal {
    /// 走到头（没有别名操作数、不跟、不认识的 op）的值也算进结果
    pub always_include_leaves: bool,
    /// 只沿等价关系走
    pub follow_equivalent_only: bool,
    /// 只沿原地的操作数走
    pub follow_in_place_only: bool,
    /// 只沿类型相同或经 cast 的走
    pub follow_same_type_or_casts_only: bool,
    /// 也穿过不认识的 op
    pub follow_unknown_ops: bool,
    /// 访问过的值再遇到时照常处理
    pub revisit: bool,
}

impl Default for Traversal {
    fn default() -> Self {
        Self {
            always_include_leaves: true,
            follow_equivalent_only: false,
            follow_in_place_only: false,
            follow_same_type_or_casts_only: false,
            follow_unknown_ops: false,
            revisit: false,
        }
    }
}
