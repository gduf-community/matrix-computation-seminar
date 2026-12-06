# 项目约定

默认使用中文沟通。修改前阅读 README、相关路线及 docs 中的约定。

- 目标是从理论推导到经过验证的 Rust 高性能算法库；区分计划、参考实现、优化实现和已验证结论。
- 保持现有 14 条路线的编号与主题。本轮新增材料以 `资料总表.csv` 为准，修改后运行 `pwsh -File scripts/sync-resources.ps1`；只同步 `resources` 区块，保留 `original-references` 中的原始引用。原商业教材为延伸参考，不再要求下载全文。
- 路线笔记和实验结论放在对应 `routes/` 目录；可复用算法放在 `src/`。不按路线预建 14 个 crate，也不预建空的后端或矩阵类型体系。
- 优先简单、安全的参考实现，明确输入布局、形状、输出语义、错误行为和数值假设。新增优化时保留可比较的参考实现。
- `unsafe`、SIMD、线程、GPU 或 MPI 代码必须说明适用条件，并补充针对性的正确性验证。默认构建保持不依赖 GPU、MPI 或外部 BLAS。
- 浮点验证使用与问题有关的误差判据；有限域验证使用精确等式。性能结论必须关联硬件、编译配置、数据、正确性检查和测量记录。
- 保留既有资料及无关改动，不自动下载或提交大体积阅读材料。引用外部代码前检查许可证。

代码变更后的基本检查：

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo doc --locked --no-deps
```

涉及资料时加跑 `pwsh -File scripts/sync-resources.ps1 -Check`；涉及性能入口时执行相应 benchmark。同步检查文档、示例与状态描述是否仍准确。
