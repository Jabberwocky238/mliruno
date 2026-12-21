# mliruno book

English | [中文](#中文)

Two books share this folder; English is the default.

| language | source | build |
| --- | --- | --- |
| English (default) | `src/` | `mdbook build` → `book/` |
| 中文 | `zh-CN/src/` | `mdbook build zh-CN` → `book/zh-CN/` |

Serve locally with `mdbook serve` (or `mdbook serve zh-CN`). The two books have the same chapter
structure and file names; change both when you change one.

## 中文

本目录有两本书，默认英文：英文源在 `src/`，中文源在 `zh-CN/src/`，章节结构与文件名一一对应，改一边要同步另一边。
构建：`mdbook build`（英文，输出 `book/`）、`mdbook build zh-CN`（中文，输出 `book/zh-CN/`）。
