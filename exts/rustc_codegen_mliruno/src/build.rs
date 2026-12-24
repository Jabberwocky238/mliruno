//! 直接建 op（R39）：一个 CGU 的模块（[`ModuleIr`]）与从它派生的各部分（[`Built`]：全局量、声明、各函数、入口包装）。
//! op 一律由调用点的 `llvm::XxxOp { .. }.state()` 建，这里只收 `OperationState`。各部分在自己派生的 SsaCfg 里建
//! （函数可并行），最后按次序并回模块体（`SsaCfg::fork` / `absorb`）。

use mliruno::context::{ApInt, Attribute, BlockId, Const, Context, Extended, OpId, OperationState, Scalar, Str, Type, ValueId};
use mliruno::format::dialects::builtin::{BuiltinDialect, ModuleOp};
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::format::{At, Dialects, SsaCfg};

/// 一个 CGU 的模块：上下文（类型驻留表在里面，随模块交给发射端）、IR、`builtin.module` 及其体块
pub(crate) struct ModuleIr<'a> {
    pub(crate) ctx: Context,
    pub(crate) ssa: SsaCfg<'a>,
    pub(crate) module: OpId,
    pub(crate) body: BlockId,
}

impl<'a> ModuleIr<'a> {
    pub(crate) fn new() -> Self {
        let ctx = Context::new();
        let mut ssa = SsaCfg::new(&ctx);
        let top = ssa.top();
        let module = ssa.create(format!("{}.{}", <ModuleOp as mliruno::context::Op>::DIALECT, <ModuleOp as mliruno::context::Op>::NAME), mliruno::context::Op::state(&ModuleOp::default(), ssa.interners()));
        ssa.op_mut(module).insert(At::End(top));
        let r = ssa.op(module).region(0);
        let body = ssa.region_mut(r).add_block();
        ModuleIr { ctx, ssa, module, body }
    }

    /// 派生一个空的部分：ids 与模块及其他部分不重
    pub(crate) fn part(&self) -> Built<'a> {
        Built { ssa: self.ssa.fork() }
    }

    /// 把一个部分的顶层 op 依次接到模块体末尾
    pub(crate) fn absorb(&mut self, part: Built<'a>) {
        self.ssa.absorb(part.ssa, self.body);
    }

    /// `--emit=llvm-ir`：按 custom 形式打印整个模块（同原来读入文本再打印的 `validate`）
    pub(crate) fn print(&mut self, exec: &functable::MultiThreadExecutor) -> String {
        let mut dialects = Dialects::new();
        dialects.add(BuiltinDialect::all());
        dialects.add(LlvmDialect::all());
        dialects.declare_traits(&mut self.ctx);
        dialects.print(&self.ctx, &self.ssa, false, exec)
    }
}

/// 模块的一个部分（全局量、声明、一个函数、入口包装）：从 [`ModuleIr::part`] 派生的 SsaCfg
pub(crate) struct Built<'a> {
    pub(crate) ssa: SsaCfg<'a>,
}

impl<'a> Built<'a> {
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

    /// 建 op：完整名字是 `方言.短名`（宏给的 `NAME` 不带方言前缀）；op 编号在 `Machine::object` 里整模块 `stamp_kinds` 时设
    fn at(&mut self, at: At, dialect: &'static str, name: &'static str, state: OperationState<'a>) -> OpId {
        let op = self.ssa.create(format!("{dialect}.{name}"), state);
        self.ssa.op_mut(op).insert(at);
        op
    }

    /// `block` 末尾加一个类型为 `ty` 的块参数
    pub(crate) fn arg(&mut self, block: BlockId, ty: Type<'a>) -> ValueId {
        let n = self.ssa.block(block).args().len();
        let h_ty = self.ssa.interners().legacy_ty(&ty);
        self.ssa.block_mut(block).insert_arg(n, h_ty, None)
    }

    /// `op` 的第 `i` 个 region 里新加一个块
    pub(crate) fn add_block(&mut self, op: OpId, i: usize) -> BlockId {
        let r = self.ssa.op(op).region(i);
        self.ssa.region_mut(r).add_block()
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
    signature(params.iter().map(ToString::to_string).collect(), ret)
}

/// 变参函数的类型 `!llvm.func<ret (fixed, ...)>`：变参调用靠它知道哪些是固定参数
pub(crate) fn variadic_type(fixed: &[Type<'_>], ret: Option<&Type<'_>>) -> Type<'static> {
    signature(fixed.iter().map(ToString::to_string).chain([String::from("...")]).collect(), ret)
}

fn signature(params: Vec<String>, ret: Option<&Type<'_>>) -> Type<'static> {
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
