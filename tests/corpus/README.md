# Upstream corpus

The inputs the crates' tests take from llvm-project 23.1.5's `mlir/test`, kept once for the whole
workspace. A suite keeps only what is its own (expected outputs, arguments) and reads its inputs
from here by name.

| directory | what | written by | read by |
|---|---|---|---|
| `upstream/<name>.mlir` | the test file as llvm-project has it, for every file a vanilla `mlir-opt` reads whole | `crates/mlirformat/scripts/fixtures.py` | mlirformat (`tests/fixtures.rs`: chunks rejected or not) |
| `generic/<name>.mlir` | `mlir-opt --allow-unregistered-dialect --split-input-file --mlir-print-op-generic` of it, no pass run (chunks mlir-opt does not read back left out) | `crates/mlirformat/scripts/fixtures.py` | mlirformat (round trips, coverage); mlirpass and mlirtarget (a run's input where it is these bytes: `Fixtures::input`) |
| `spirv/Target__SPIRV__<name>.<k>.in.mlir` | each chunk of a `Target/SPIRV` test that serializes, printed generic | `crates/mlirpass/scripts/spirv_fixtures.py` | mlirpass (`spirv_types`), mlirtarget (`spirv_serialize`: written as `.spv`; `spirv_binary`), the root (`spirv_glsl`) |

`<name>` is the path below `mlir/test` with `/` turned into `__` and a leading `Dialect/` dropped
(`Dialect/Affine/ops.mlir` ⇒ `Affine__ops.mlir`). mlirpass names its runs by the whole path
(`Dialect__Affine__ops.<k>`) and drops that `Dialect__` to find a file here.

`crates/mlirpass/scripts/fixtures.py` writes a run's `.in.mlir` into the crate only when it differs
from `generic/<name>.mlir`, so regenerate the corpus (mlirformat's script) first.
