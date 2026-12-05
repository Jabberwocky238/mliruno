# mlirtarget: export

mlirtarget is the end of the line: it writes lowered IR out, in one direction, as

| Output | From | Command line |
|---|---|---|
| LLVM IR text (`.ll`) | the llvm dialect | `mliruno translate --mlir-to-llvmir` |
| SPIR-V binary | the spirv dialect | `mliruno translate --serialize-spirv` |
| GLSL source | the spirv dialect | `mliruno translate --spirv-to-glsl` |
| GPU machine code and images | GPU ISA dialects (`agx`, `apple9`, `rdna2`, ...) | — |

## Boundaries

- mlirtarget runs no pass and does not depend on mlirpass: its input is already lowered.
- It reads IR from mlirformat; the `.ll` it writes is mlirllvm's input, the one place the two halves
  of the workspace meet.
- GPU instruction sets: where upstream has a dialect, it is a dialect (in mlirformat); where it has
  none, it is a target here.

## Layout

| Path | Contents |
|---|---|
| `src/targets/llvmir/` | the llvm dialect as LLVM IR text |
| `src/targets/spirv/` | SPIR-V serialization |
| `src/targets/glsl/` | GLSL from SPIR-V |
| `src/dialects/` | GPU ISA targets with no upstream dialect, and image writing |

> *In progress:* mlirtarget still has a `Plugin` / `Registry`. Phase 4 replaces them: exporters read
> `SSA<O>` directly, generic over the op set, with no run-time registry.
