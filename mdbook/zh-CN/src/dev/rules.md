# 工程规则

在[设计原则](../architecture/principles.md)之外，整个仓库都遵守的规则。

## 代码

- 不用 `static` 项（不用全局变量）；尽量不用 `'static`。
- 不写 `pub mod`（也不写 `pub(crate) mod`）：模块私有，对外的东西经 `pub use` 导出，取够用的最小可见性。例外：
  mlirformat 的方言模块。
- 一个 crate 不 `pub use` 别的 crate 的东西（自己的宏子 crate 除外）。
- 不用 `macro_rules!` 包装属性宏或函数式过程宏（例如批量生成一族 `#[mlir::op]` 结构体）。逐个写出来，或者改进过程宏本身。
- 过程宏 crate 里一个宏一个文件；`lib.rs` 只声明模块和转调过去的 `#[proc_macro*]` 入口。
- 建 op 用 `X { 必需字段, ..Default::default() }` 或 `X::state(XParts { .. }, ..)`，不写位置参数的 `new`。
- 任何地方都没有未注册 op：没有 `allowUnknownOperations`，没有原样保留的兜底。
- 只有测试用的 API 是错误的架构：删掉。

## crate

- 不在现有集合之外新增 crate（moremath、mlircontext、mlirformat、mlirpass、mlirtarget、mlirllvm、根包，以及 `fuzz/`）。
- 删除一个目录与修改提到它的 `Cargo.toml` 在同一次提交里完成。

## 搬代码

大规模搬移和机械改写由 `scripts/restructure/` 下的脚本完成；提交只含脚本输出，可以重放、便于审阅。

## 在仓库里工作

- 不用 git worktree，不把仓库复制到别处：所有修改都在工作目录里进行。
- 多人（和多个会话）同时工作：暂存和提交自己的文件放在同一步，绝不批量撤销别的文件。
- 仓库不是 `rustfmt` 干净的：只格式化你新建的文件，不格式化整个 crate。
