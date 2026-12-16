//! R39 过渡期：已改成直接建 op 的 IsolatedFromAbove 单位（目前是全局量）建在这里的 SsaCfg 里，
//! 组装 CGU 时打印成 custom 文本拼进 CGU 文本（还没改的部分照旧手拼）。全部改完后整个模块直接建、
//! 交给 [`Machine::object`](crate::target::Machine)，这里的打印和 target.rs 的整体读入一起删掉。

use mliruno::context::{ApInt, Attribute, BlockId, Const, Context, Extended, OpId, OperationState, Scalar, Str, Type, ValueId};
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::format::{At, Dialects, Exec, PrintFlags, SsaCfg};

/// 一个 CGU 已建好的单位
pub(crate) struct Built<'a> {
    ctx: Context,
    dialects: Dialects,
    ssa: SsaCfg<'a>,
}

impl<'a> Built<'a> {
    pub(crate) fn new() -> Self {
        let mut dialects = Dialects::new();
        dialects.add(BuiltinDialect::all());
        dialects.add(LlvmDialect::all());
        let mut ctx = Context::new();
        dialects.declare_traits(&mut ctx);
        let ssa = SsaCfg::new(&ctx);
        Built { ctx, dialects, ssa }
    }

    /// 在顶层末尾建一个 op（`dialect` / `name` 是 `XxxOp::DIALECT` / `XxxOp::NAME`，`state` 由调用点的
    /// `llvm::XxxOp { .. }.state()` 给出）；它的 region 都是空的
    pub(crate) fn top(&mut self, dialect: &'static str, name: &'static str, state: OperationState<'a>) -> OpId {
        let top = self.ssa.top();
        self.at(At::End(top), dialect, name, state)
    }

    /// 在 `block` 末尾建一个 op，返回它的第一个结果
    pub(crate) fn push(&mut self, block: BlockId, dialect: &'static str, name: &'static str, state: OperationState<'a>) -> Option<ValueId> {
        let op = self.at(At::End(block), dialect, name, state);
        self.ssa.op(op).results().first().copied()
    }

    /// 建 op：完整名字是 `方言.短名`（宏给的 `NAME` 不带方言前缀），登记的 op 编号按名字查好
    fn at(&mut self, at: At, dialect: &'static str, name: &'static str, state: OperationState<'a>) -> OpId {
        self.dialects.create_state(&mut self.ssa, format!("{dialect}.{name}"), state, at)
    }

    /// `block` 末尾加一个类型为 `ty` 的块参数
    pub(crate) fn arg(&mut self, block: BlockId, ty: Type<'a>) -> ValueId {
        let n = self.ssa.block(block).args().len();
        self.ssa.block_mut(block).insert_arg(n, ty, None)
    }

    /// `op` 的第 `i` 个 region 里新加一个块
    pub(crate) fn add_block(&mut self, op: OpId, i: usize) -> BlockId {
        let r = self.ssa.op(op).region(i);
        self.ssa.region_mut(r).add_block()
    }

    /// 建 op 用的上下文（函数各自的 SsaCfg 也从它建，见 fnbuild）
    pub(crate) fn ctx(&self) -> &Context {
        &self.ctx
    }

    /// 顶层各 op 的 custom 文本（不带别名定义，可直接拼进 `module { .. }` 里）
    pub(crate) fn print(&self, exec: &dyn Exec) -> String {
        self.print_other(&self.ssa, exec)
    }

    /// 同 [`print`](Self::print)，打印另一个同上下文建的 SsaCfg（fnbuild 建好的函数）
    pub(crate) fn print_other(&self, ssa: &SsaCfg<'_>, exec: &dyn Exec) -> String {
        let flags = PrintFlags { local_scope: true, ..PrintFlags::default() };
        let mut out = self.dialects.print_with(&self.ctx, ssa, &flags, exec);
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out
    }
}

/// `!llvm.ptr`
pub(crate) fn ptr() -> Type<'static> {
    llvm_type("llvm.ptr", None)
}

/// `!llvm.array<n x i8>`
pub(crate) fn bytes(n: usize) -> Type<'static> {
    llvm_type("llvm.array", Some(format!("<{n} x i8>")))
}

/// `!llvm.struct<packed (..)>`
pub(crate) fn packed(elems: &[Type<'_>]) -> Type<'static> {
    let fields: Vec<String> = elems.iter().map(ToString::to_string).collect();
    llvm_type("llvm.struct", Some(format!("<packed ({})>", fields.join(", "))))
}

/// 标量对 `!llvm.struct<(a, b)>`
pub(crate) fn pair(a: &Type<'_>, b: &Type<'_>) -> Type<'static> {
    llvm_type("llvm.struct", Some(format!("<({a}, {b})>")))
}

/// 函数类型 `!llvm.func<ret (params)>`，没有返回值是 `void`
pub(crate) fn func_type(params: &[Type<'_>], ret: Option<&Type<'_>>) -> Type<'static> {
    let params: Vec<String> = params.iter().map(ToString::to_string).collect();
    let ret = ret.map_or_else(|| "void".to_string(), ToString::to_string);
    llvm_type("llvm.func", Some(format!("<{ret} ({})>", params.join(", "))))
}

/// llvm 方言的类型：mlirformat 里它们按名字 + 尖括号里的正文存（没有逐项的构造函数）
fn llvm_type(name: &'static str, body: Option<String>) -> Type<'static> {
    Type::Extended(Box::new(Extended { name: Str::from(name), body: body.map(Str::from), params: Vec::new() }))
}

/// 方言属性 `#<dialect><<word>>`，如 `#llvm.linkage<internal>`
pub(crate) fn dialect_attr(dialect: &'static str, word: &str) -> Attribute<'static> {
    Attribute::Extended { ext: Box::new(Extended { name: Str::from(dialect), body: Some(Str::from(format!("<{word}>"))), params: Vec::new() }), ty: None }
}

/// 整数属性 `n : iW`
pub(crate) fn int_attr(n: i128, width: u32) -> Attribute<'static> {
    Attribute::of_int(n, Type::int(width))
}

/// `array<iW: ..>`
pub(crate) fn dense_array(width: u32, values: &[i128]) -> Attribute<'static> {
    Attribute::DenseArray { ty: Type::int(width), values: values.iter().map(|&v| v as i64).collect() }
}

/// 字节 → `dense<[..]> : tensor<Nxi8>`
pub(crate) fn dense_bytes(bytes: &[u8]) -> Attribute<'static> {
    let values = bytes.iter().map(|&b| Scalar::Int(ApInt::new(8, i128::from(b as i8)))).collect();
    Const { ty: Type::tensor(&[bytes.len() as i64], Type::int(8)), values, elements: true }.into()
}
