# Summary

[简介](introduction.md)

# 上手

- [快速开始](getting-started.md)
- [命令行](cli.md)

# 架构

- [总览](architecture/overview.md)
- [设计原则](architecture/principles.md)

# 各 crate

- [mlircontext：SSA 与 op 集合](crates/mlircontext.md)
- [mlirformat：读、写、校验](crates/mlirformat.md)
  - [声明 op](crates/mlirformat-op.md)
  - [方言与注册表](crates/mlirformat-dialect.md)
  - [interface](crates/mlirformat-interface.md)
- [mlirpass：变换](crates/mlirpass.md)
- [mlirtarget：导出](crates/mlirtarget.md)
- [mlirllvm：LLVM IR 到机器码](crates/mlirllvm.md)
- [moremath：数与执行器](crates/moremath.md)

# 从外部扩展 mliruno

- [上游还是插件？](extending/overview.md)
- [建立扩展 crate](extending/project.md)
- [op、方言与注册表](extending/dialect.md)
- [给自己的 op 实现 interface](extending/interfaces.md)
- [fold、canonicalize 与 pattern](extending/rewrites.md)
- [pass 与 pass 集合](extending/passes.md)
- [自己的驱动程序](extending/driver.md)
- [一直到机器码](extending/backend.md)
- [案例：玄铁 RISC-V C 编译器](extending/riscvc.md)

# 开发

- [测试与验收](dev/testing.md)
- [版本与发布](dev/versioning.md)
- [工程规则](dev/rules.md)
