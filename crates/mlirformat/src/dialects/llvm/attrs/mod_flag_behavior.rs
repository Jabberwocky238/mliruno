use crate::mlir;

/// 模块标志合并时的行为（上游 `ModFlagBehavior`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ModFlagBehavior {
    error = 1,
    warning,
    require,
    #[case = "override"]
    override_,
    append,
    append_unique,
    max,
    min,
}
