# 测试与验收

## 参照输出

期望输出来自真实的上游工具（`mlir-opt`、`opt`、`llvm-mc` 23.1.5），并提交进仓库：`tests/corpus/`、各 crate 的
`tests/fixtures/`、op 文件里的 `mlir_cases!`。它们只由生成它们的脚本重新生成，从不手改；改动要在提交说明里写明原因。

每个测试都遵守：

1. 期望输出只来自参照文件，原样比较——绝不先用本项目的解析器和打印器读一遍、写一遍。
2. 不在运行时按错误信息跳过用例。排除项是一份显式的、纳入版本管理的清单（路径、chunk、原因），在报告中计数。
3. 不用底线数字代替通过。
4. 全量跑，默认不抽样。

## 测试放在哪里

| 位置 | 内容 |
|---|---|
| `crates/<crate>/tests/` | 这个 crate 的集成测试，只用它的公开接口 |
| `tests/`（根目录） | 跨 crate 的集成测试（根包的 `[[test]]`）；`tests/e2e` 是验收脚本用的语料 |
| `fuzz/` | 模糊测试：随机合法 IR 与 `mlir-opt` 对拍；唯一不发布的 crate |

`tests/` 目录里没有 crate：测试要用的方言和工具代码写成测试文件的模块（`mod test_dialect;`），放在用它的那个 crate 的
`tests/` 下。

## 运行

```sh
cargo test -p mlircontext
cargo test -p mlirformat --release
cargo test -p mlirpass --release
cargo test -p mlirllvm
cargo test --features cli,all-dialects,all-targets --test passes
```

## 验收

`SPEC.md` 的每个阶段有一个验收脚本 `scripts/accept/p<N>.sh`（`p1.sh`、`p3a.sh` 等）。它为每一项输出 `ok` / `FAIL` 和数字，
全部通过时才以 0 退出。一个阶段只有验收脚本通过才算完成；没写进验收脚本的不算承诺。
