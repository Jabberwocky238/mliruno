/// 方言。op 只能注册到方言里（`dialect.register_op::<AddOp>()`，注册方式待定）。
pub trait Dialect {
    /// 方言命名空间，即 op 名中 `.` 之前的部分。
    const NAMESPACE: &str;
}
