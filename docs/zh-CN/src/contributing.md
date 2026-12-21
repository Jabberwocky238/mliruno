# 参与编写本书

- 本书在仓库根目录的 `docs/`。英文（`docs/src/`）是默认版本；中文（`docs/zh-CN/src/`）与之逐文件对应。改一页时两边都要改。
- 构建：`mdbook build docs`（英文 → `docs/book/`）、`mdbook build docs/zh-CN`（中文 → `docs/book/zh-CN/`）。
  预览用 `mdbook serve docs`。
- `SPEC.md` 是权威。本书与 `SPEC.md` 或代码不一致时，修正本书。
- 示例代码使用真实的 API 名字。尚未实现的内容标注*（计划中）*。
