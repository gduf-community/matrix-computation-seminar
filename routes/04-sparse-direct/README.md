# 04 · 稀疏矩阵表示与稀疏直接法

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

从稀疏存储格式与符号结构进入数值分解，区分 symbolic 与 numeric 阶段。

## 阶段任务

- [ ] 明确 COO / CSR / CSC 的不变量、重复项、排序与零元素处理，以及稀疏三角求解。
- [ ] 实现小规模稀疏参考表示与求解，再逐步复现稀疏 Cholesky / LU 的符号和数值阶段。
- [ ] 研究超节点与并行分解，记录 nnz、fill-in、内存占用、残差和分阶段时间。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：稀疏表示、三角求解与直接分解。当前尚无实现。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B03 · Algorithms for Sparse Linear Systems

- 类型：开放教材；年份：2023。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Jennifer Scott; Miroslav Tůma。
- 链接：[来源](<https://link.springer.com/book/10.1007/978-3-031-25820-6>) · [PDF](<https://oer.usk.ac.id/files/original/d23aed8a00c715e3b9a396cbe162ae74.pdf>)
- 本地文件名：`materials/B03_Algorithms_for_Sparse_Linear_Systems.pdf`
- 阅读定位 / 备注：稀疏存储与图、Cholesky 符号/数值阶段、稀疏 LU 及重排序；按原书目录定位各讲阅读范围。出版社提供整本开放获取 PDF。 Springer 直链返回 Client Challenge，改从 USK 大学开放教材库下载同 ISBN 全文：https://oer.usk.ac.id/items/show/7560 。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Sparse Partial Pivoting in Time Proportional to Arithmetic Operations

- 类型：论文 经典方法 / 馆藏技术报告；年份：1988。
- 作者：John R. Gilbert; Tim Peierls。
- 链接：[来源](<https://hdl.handle.net/1813/6623>) · [PDF](<https://ecommons.cornell.edu/server/api/core/bitstreams/e9c63768-7c85-4a18-957a-2eaf26c067f3/content>)
- 本地文件名：`materials/01_1988_Sparse_Partial_Pivoting_in_Time_Proportional_to_Arithmetic_Operations.pdf`
- 阅读定位 / 备注：2026-12-06 从官方馆藏 citation_pdf_url 核对 bitstream 并下载；本地为 1986 年技术报告 86-783（19 页）；1988 为期刊发表年份。馆藏有时会限流或要求人机验证。

### Algorithm 887: CHOLMOD, Supernodal Sparse Cholesky Factorization and Update/Downdate

- 类型：论文 经典软件算法；年份：2008。
- 作者：Yanqing Chen; Timothy A. Davis; William W. Hager; Sivasankaran Rajamanickam。
- 链接：[来源](<https://doi.org/10.1145/1391989.1391995>) · [PDF](<https://people.clas.ufl.edu/hager/files/cholmod_alg.pdf>)
- 本地文件名：`materials/02_2008_Algorithm_887_CHOLMOD_Supernodal_Sparse_Cholesky_Factorization_and_Upd.pdf`

### GPU Accelerated Sparse Cholesky Factorization

- 类型：论文 近期 GPU 稀疏分解；年份：2024。
- 作者：M. Ozan Karsavuran; Esmond G. Ng; Barry W. Peyton。
- 链接：[来源](<https://arxiv.org/abs/2409.14009>) · [PDF](<https://arxiv.org/pdf/2409.14009>)
- 本地文件名：`materials/03_2024_GPU_Accelerated_Sparse_Cholesky_Factorization.pdf`

### Direct Methods for Sparse Linear Systems

- 类型：经典著作（延伸参考，无需下载）；年份：2006。
- 作者：Timothy A. Davis。
- 链接：[来源](<https://epubs.siam.org/doi/10.1137/1.9780898718881>)
- 阅读定位 / 备注：Chapters 2–6（CSC、三角求解、Cholesky、QR、LU）；Chapter 9（CSparse）

### DrTimothyAldenDavis/SuiteSparse

- 类型：源码。
- 链接：[来源](<https://github.com/DrTimothyAldenDavis/SuiteSparse>)
- 阅读定位 / 备注：CSparse/Source、CHOLMOD、UMFPACK；从存储格式到 symbolic/numeric 分解

<!-- original-references:end -->
