# 参与编写本书

- 本书在仓库根目录的 `mdbook/`。英文（`mdbook/src/`）是默认版本；中文（`mdbook/zh-CN/src/`）与之逐文件对应。改一页时两边都要改。
- 构建：`mdbook build mdbook`（英文 → `mdbook/book/`）、`mdbook build mdbook/zh-CN`（中文 → `mdbook/book/zh-CN/`）。
  预览用 `mdbook serve mdbook`。
- `SPEC.md` 是权威。本书与 `SPEC.md` 或代码不一致时，修正本书。
- 示例代码使用真实的 API 名字。尚未实现的内容标注*（计划中）*。
