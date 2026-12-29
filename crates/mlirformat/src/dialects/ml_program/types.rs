//! ml_program 方言的类型；参数、写法同上游 ODS。

use crate::mlir;

/// 排定全局变量访问次序的令牌
#[mlir::ty("ml_program.token")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenType;
