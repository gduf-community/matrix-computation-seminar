# Matrix Computation Seminar

从理论、数值分析与复杂度出发，逐步实现并验证高性能矩阵算法，最终形成一套 Rust 优化算法库。

保留原有 14 条路线，串联资料阅读、理论推导、参考实现、正确性验证、性能优化和可复现实验。研究按路线展开，可复用实现汇入同一个 Rust 库。本轮新增的 13 项材料见 [资料总表.csv](资料总表.csv) 与 [阅读指南](docs/reading-guide.md)，各讲保留原始参考文献。

## 当前进度

已建立 14 条路线的资料索引、无第三方依赖的 Rust 库、矩阵乘法参考内核、测试矩阵库、基础计时入口和 CI 配置。测试库提供 18 个固定小样例与 40 组参数化样例，覆盖结构、受控谱、数值难例、Poisson 和图拉普拉斯；见 [测试矩阵与 CI](docs/test-matrices.md)。其余算法尚未实现，当前内核尚无 BLAS 性能对照，不代表高性能目标已达成。

截至 2026-12-06，原有 41 份 PDF 全部保留，新增七份核心教材和两篇补充论文，按对应讲次分发后新增 16 份本地文件，共 57 份 PDF。S01、S03、S04 已保存在线阅读入口；S02 讲义直链返回 404，见 [本轮下载报告](docs/open-materials.md)。原商业教材改为延伸参考，不再作为必须下载的材料；两篇原始论文的 403 记录继续保留在 [首批下载快照](docs/resource-downloads.md)。

## 快速开始

安装 [Rust stable](https://rustup.rs/)。Windows MSVC 工具链还需 Visual Studio C++ Build Tools。当前开发与 CI 使用 stable，不承诺最低 Rust 版本。

```sh
cargo test --locked
cargo run --locked --example matmul
cargo run --locked --example matrix_catalogue -- 8 42
cargo bench --locked --bench matmul
```

库名为 `matrix_algorithms`。`dense::matmul` 对连续行主序的 `f64` 矩阵计算 `C = A × B`，调用者提供输出缓冲区。`test_matrices` 可按尺寸、谱参数和种子生成测试输入。见 [乘法示例](examples/matmul.rs)、[矩阵目录示例](examples/matrix_catalogue.rs) 和 `cargo doc --open`。

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo doc --locked --no-deps
```

## 14 条路线

| 编号 | 路线 | 当前状态 |
| --- | --- | --- |
| 01 | [LU、QR 与 Cholesky：正确性、稳定性和混合精度](routes/01-dense-factorizations/README.md) | 待研究 |
| 02 | [SVD、特征值与随机化低秩近似](routes/02-spectral-low-rank/README.md) | 待研究 |
| 03 | [分块矩阵乘法：Cache、Packing、Microkernel](routes/03-blocked-gemm/README.md) | 已有标量参考内核，分块优化待实现 |
| 04 | [稀疏矩阵表示与稀疏直接法](routes/04-sparse-direct/README.md) | 待研究 |
| 05 | [消元图、Fill-in 与填充优化排序](routes/05-fill-reducing-orderings/README.md) | 待研究 |
| 06 | [谱稀疏化、有效电阻与图拉普拉斯求解](routes/06-laplacian-solvers/README.md) | 待研究 |
| 07 | [Roofline、算术强度与 CPU 性能分析](routes/07-cpu-performance/README.md) | 已有计时入口，硬件分析待开展 |
| 08 | [Communication-Avoiding：TSQR 与 CAQR](routes/08-communication-avoiding-qr/README.md) | 待研究 |
| 09 | [分布式 GEMM：SUMMA、通信下界与 COSMA](routes/09-distributed-gemm/README.md) | 待研究 |
| 10 | [有限域矩阵计算：精确算术、分块与并行消元](routes/10-finite-fields/README.md) | 待研究 |
| 11 | [黑盒矩阵算法：Wiedemann、Block Wiedemann、LinBox](routes/11-black-box/README.md) | 待研究 |
| 12 | [GPU Kernel 编程：Triton、Tile 与编译优化](routes/12-gpu-kernels/README.md) | 待研究 |
| 13 | [FlashAttention 1–4：从 IO-aware 到 CuTe-DSL](routes/13-flash-attention/README.md) | 待研究 |
| 14 | [AI Infra：PagedAttention、KV Cache 与推理系统](routes/14-inference/README.md) | 待研究 |

编号保持资料清单顺序，研究可按依赖交叉推进。建议先衔接 01、03、07，再展开稀疏、精确算术、通信与 GPU 分支，见 [研究与实现流程](docs/development.md)。

## 项目结构

```text
资料总表.csv            本轮新增 13 项材料及对应讲次
routes/01-.../          每条路线的目标、阶段任务和资料索引
  README.md
  materials/           本地 PDF 等阅读材料（整个目录由 Git 忽略）
src/                   对外 Rust 库，包含 dense 与 test_matrices
tests/                 数值正确性和边界行为验证
examples/              可运行用法
benches/               性能实验入口
docs/                  实现流程与性能实验约定
scripts/               资料索引同步工具
```

后续推导、阅读笔记和实验结论放入对应路线目录，并从路线 README 链接；可复用算法进入 `src/`。GPU、MPI 等路线先给出 Rust 侧接口与可验证的参考实现，再按实际硬件需求接入后端；Triton 等研究原型保留在对应路线。

PDF 放入对应路线的 `materials/`，整个目录不纳入 Git。运行 `pwsh -File scripts/download-resources.ps1` 下载本轮新清单中的 PDF：已有有效文件会复用，相同材料下载一次后复制到对应讲次；在线教材、手册及课程仓库只记录链接。状态、大小和 SHA-256 写入 [本轮下载记录](docs/open-material-downloads.csv)。原有资料与首批下载记录保持保留。

更新 CSV 后，用 PowerShell 7 同步索引（只替换各 README 的资料区块）：

```powershell
pwsh -File scripts/sync-resources.ps1
pwsh -File scripts/sync-resources.ps1 -Check
```

性能记录方式见 [性能验证约定](docs/benchmarking.md)。当前禁止发布至 crates.io；对外发布前需确定许可证与 API 稳定性。
