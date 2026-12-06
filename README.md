# Matrix Computation Seminar

从理论到高性能计算的矩阵算法研究与 Rust 实现。

本项目围绕 14 条研究路线，把矩阵算法的数学原理、数值稳定性、计算复杂度与硬件性能联系起来。每条路线从教材和论文出发，经过理论推导、参考实现、正确性验证和性能实验，逐步将可复用的算法汇入 Rust 库 `matrix_algorithms`。

## 现有实现

- **[矩阵乘法](src/dense.rs)**：单线程、连续行主序 `f64` 的参考实现，计算 `C = A × B`，用于建立正确性与性能比较基线。
- **[测试矩阵库](docs/test-matrices.md)**：18 个固定小样例和 40 组参数化样例，包含结构矩阵、受控谱矩阵、病态矩阵、Poisson 矩阵和图拉普拉斯矩阵，支持按尺寸和随机种子生成输入。
- **[验证与 CI](.github/workflows/ci.yml)**：Windows、Linux 基础检查，扩展矩阵测试，以及可手动触发的大规模测试。

目前已实现的算法是矩阵乘法参考内核；分解、稀疏、有限域、分布式和 GPU 算法按下列路线逐步开展，性能优化从这套参考实现和测试库出发。

## 快速开始

安装 [Rust stable](https://rustup.rs/)。Windows 使用 MSVC 工具链时还需安装 Visual Studio C++ Build Tools。默认构建无第三方依赖，可直接在 CPU 上运行。

```sh
# 运行测试
cargo test --locked

# 运行矩阵乘法示例
cargo run --locked --example matmul

# 生成并查看测试矩阵目录（尺寸 8，随机种子 42）
cargo run --locked --example matrix_catalogue -- 8 42
```

调用方式见 [矩阵乘法示例](examples/matmul.rs) 和 [测试矩阵示例](examples/matrix_catalogue.rs)。查看 API 文档或运行乘法计时：

```sh
cargo doc --locked --no-deps --open
cargo bench --locked --bench matmul
```

## 14 条研究路线

| 编号 | 主题 |
| --- | --- |
| 01 | [LU、QR 与 Cholesky：正确性、稳定性和混合精度](routes/01-dense-factorizations/README.md) |
| 02 | [SVD、特征值与随机化低秩近似](routes/02-spectral-low-rank/README.md) |
| 03 | [分块矩阵乘法：Cache、Packing、Microkernel](routes/03-blocked-gemm/README.md) |
| 04 | [稀疏矩阵表示与稀疏直接法](routes/04-sparse-direct/README.md) |
| 05 | [消元图、Fill-in 与填充优化排序](routes/05-fill-reducing-orderings/README.md) |
| 06 | [谱稀疏化、有效电阻与图拉普拉斯求解](routes/06-laplacian-solvers/README.md) |
| 07 | [Roofline、算术强度与 CPU 性能分析](routes/07-cpu-performance/README.md) |
| 08 | [Communication-Avoiding：TSQR 与 CAQR](routes/08-communication-avoiding-qr/README.md) |
| 09 | [分布式 GEMM：SUMMA、通信下界与 COSMA](routes/09-distributed-gemm/README.md) |
| 10 | [有限域矩阵计算：精确算术、分块与并行消元](routes/10-finite-fields/README.md) |
| 11 | [黑盒矩阵算法：Wiedemann、Block Wiedemann、LinBox](routes/11-black-box/README.md) |
| 12 | [GPU Kernel 编程：Triton、Tile 与编译优化](routes/12-gpu-kernels/README.md) |
| 13 | [FlashAttention 1–4：从 IO-aware 到 CuTe-DSL](routes/13-flash-attention/README.md) |
| 14 | [AI Infra：PagedAttention、KV Cache 与推理系统](routes/14-inference/README.md) |

各路线的 README 列出研究目标、实现任务和参考资料。[阅读指南](docs/reading-guide.md) 说明教材与专题材料的搭配，[补充资料清单](资料总表.csv) 记录开放教材、讲义和补充论文的获取入口。

## 开发与实验

理论推导、阅读笔记和实验报告放在对应的 `routes/` 目录；可复用的 Rust 算法放在 `src/`，用法示例放在 `examples/`。新增优化时保留参考实现，使用相同输入验证正确性并比较性能。

- [研究与实现流程](docs/development.md)：路线衔接、接口约定与开发检查。
- [测试矩阵与 CI](docs/test-matrices.md)：矩阵类型、生成方法、误差判据和分层测试。
- [性能实验约定](docs/benchmarking.md)：基准运行方式、硬件与编译配置、测量记录。
