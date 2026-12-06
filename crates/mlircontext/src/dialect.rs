/// 方言。op 只能注册到方言里；注册表与查找在 mlirformat（`DialectRegistry`）。
pub trait Dialect {
    /// 方言命名空间，即 op 名中 `.` 之前的部分。
    const NAMESPACE: &str;
}
