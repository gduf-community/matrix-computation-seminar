# 03 · 分块矩阵乘法：Cache、Packing、Microkernel

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

从矩阵乘法的计算与访存模型出发，逐步实现可移植且可测量的 Rust GEMM 内核。

## 阶段任务

- [ ] 推导循环顺序、分块、packing 与 microkernel 的复用关系和工作量。
- [ ] 保留现有标量基线，加入分块版本，覆盖长方阵、不整除尺寸、空维度和布局契约。
- [ ] 逐项研究 packing、SIMD 与多线程，对照参考内核及外部 BLAS，解释缓存和带宽影响。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

已有入口：[参考内核](../../src/dense.rs)、[测试](../../tests/dense.rs)、[示例](../../examples/matmul.rs)、[计时](../../benches/matmul.rs)。当前仅计算连续行主序 f64 的 C = A × B，尚未实现分块、packing 或架构专用 microkernel。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B02 · The Science of Computing

- 类型：开放教材；年份：持续更新；本地版本见下载记录。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Victor Eijkhout。
- 链接：[来源](<https://theartofhpc.com/istc.html>) · [PDF](<https://raw.githubusercontent.com/VictorEijkhout/TheArtofHPC_pdfs/main/vol1/EijkhoutIntroToHPC.pdf>)
- 本地文件名：`materials/B02_The_Science_of_Computing.pdf`
- 阅读定位 / 备注：原名 Introduction to High-Performance Scientific Computing；计算机体系结构、存储层级、数值线性代数与性能模型。

### S02 · Parallel Matrix Computations (Gentle intro into HPC)

- 类型：大学课程讲义；年份：2022/2023 课程；PDF 版本见原文。
- 阅读要求：专题补充；获取方式：下载PDF。
- 作者：Miroslav Tůma; Charles University。
- 链接：[来源](<https://www2.karlin.mff.cuni.cz/~mirektuma/parallel_23.inc>) · [PDF](<https://www2.karlin.mff.cuni.cz/~mirektuma/ps/pp.pdf>)
- 本地文件名：`materials/S02_Parallel_Matrix_Computations.pdf`
- 阅读定位 / 备注：大学课程页面明确提供的完整课程讲义入口：分块与并行矩阵计算、Cannon、SUMMA、并行分解。课程页面为 2022/2023，PDF 本身可能持续修订。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Anatomy of High-Performance Matrix Multiplication

- 类型：论文 经典核心；年份：2008。
- 作者：Kazushige Goto; Robert A. van de Geijn。
- 链接：[来源](<https://doi.org/10.1145/1356052.1356053>) · [PDF](<https://www.cs.utexas.edu/~flame/pubs/GotoTOMS_final.pdf>)
- 本地文件名：`materials/01_2008_Anatomy_of_High_Performance_Matrix_Multiplication.pdf`

### BLIS: A Framework for Rapidly Instantiating BLAS Functionality

- 类型：论文 经典架构；年份：2015。
- 作者：Field G. Van Zee; Robert A. van de Geijn。
- 链接：[来源](<https://doi.org/10.1145/2764454>) · [PDF](<https://www.cs.utexas.edu/~flame/pubs/blis1_toms_rev3.pdf>)
- 本地文件名：`materials/02_2015_BLIS_A_Framework_for_Rapidly_Instantiating_BLAS_Functionality.pdf`

### GEMMFIP: Unifying GEMM in BLIS

- 类型：论文 近期优化；年份：2023。
- 作者：RuQing G. Xu; Field G. Van Zee; Robert A. van de Geijn。
- 链接：[来源](<https://arxiv.org/abs/2302.08417>) · [PDF](<https://arxiv.org/pdf/2302.08417>)
- 本地文件名：`materials/03_2023_GEMMFIP_Unifying_GEMM_in_BLIS.pdf`

### Matrix Computations

- 类型：经典著作（延伸参考，无需下载）；年份：4th edition (2013)。
- 作者：Gene H. Golub; Charles F. Van Loan。
- 链接：[来源](<https://www.press.jhu.edu/books/title/10678/matrix-computations>)
- 阅读定位 / 备注：Chapter 1: Matrix Multiplication

### flame/blis

- 类型：源码。
- 链接：[来源](<https://github.com/flame/blis>)
- 阅读定位 / 备注：检索 GEMM 的 five loops、packing routines、architecture-specific microkernels

<!-- original-references:end -->
