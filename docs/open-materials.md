# 本轮新增资料下载报告

日期：2026-12-06。按用户给定的 13 项材料补充，保持原有 14 讲结构；新增总清单见 [资料总表.csv](../资料总表.csv)，分工见 [阅读指南](reading-guide.md)。

## 处理结果

- B01–B07：七份核心教材均已下载，按对应讲次保存 14 份文件。
- P01、P02：两篇补充论文均已下载，保存 2 份文件；原论文的引用与 403 状态保留。
- S01、S03、S04：已保存在线章节、CUDA 官方入口和 GPU MODE 课程索引，不下载站点、仓库或视频。
- S02：课程页面可访问，其 pp.pdf 链接在 www2 与作者现用 www 站点均返回 404；保留入口与失败记录。
- 原有 41 份 PDF 校验值未变；新增 9 种 PDF 按讲次保存 16 份副本，当前共 57 份 PDF。materials 整个目录由 Git 忽略。

## 新增材料逐项状态

| 编号 | 对应讲次 | 材料 | 状态 |
| --- | --- | --- | --- |
| B01 | 1、2 | [Computational Linear Algebra](<https://comp-lin-alg.github.io/>) | PDF 已下载 |
| B02 | 3、7 | [The Science of Computing](<https://theartofhpc.com/istc.html>) | PDF 已下载 |
| B03 | 4、5 | [Algorithms for Sparse Linear Systems](<https://link.springer.com/book/10.1007/978-3-031-25820-6>) | PDF 已下载 |
| B04 | 6 | [Spectral and Algebraic Graph Theory](<https://www.cs.yale.edu/homes/spielman/sagt/>) | PDF 已下载 |
| B05 | 8、9 | [Parallel Programming for Science and Engineering](<https://theartofhpc.com/pcse.html>) | PDF 已下载 |
| B06 | 10、11 | [A Computational Introduction to Number Theory and Algebra (Version 2)](<https://www.shoup.net/ntb/>) | PDF 已下载 |
| B07 | 12、13、14 | [Data Parallel C++: Programming Accelerated Systems Using C++ and SYCL](<https://link.springer.com/book/10.1007/978-1-4842-9691-2>) | PDF 已下载 |
| P01 | 8 | [SLATE: Design of a Modern Distributed and Accelerated Linear Algebra Library](<https://doi.org/10.1145/3295500.3356223>) | PDF 已下载 |
| P02 | 11 | [Fast Computation of Linear Generators for Matrix Sequences and Application to the Block Wiedemann Algorithm](<https://members.loria.fr/EThome/>) | PDF 已下载 |
| S01 | 1、2 | [Fundamentals of Numerical Computation](<https://fncbook.com/>) | 在线入口已索引 |
| S02 | 3、8、9 | [Parallel Matrix Computations (Gentle intro into HPC)](<https://www2.karlin.mff.cuni.cz/~mirektuma/parallel_23.inc>) | PDF 404，保留课程入口 |
| S03 | 12、13、14 | [NVIDIA CUDA Programming Guide](<https://docs.nvidia.com/cuda/cuda-programming-guide/index.html>) | 在线入口已索引 |
| S04 | 12、13 | [GPU MODE Lectures](<https://github.com/gpu-mode/lectures>) | 在线入口已索引 |

## 本地文件

| 讲次 | 编号 | 本地 PDF | 页数 | MiB |
| --- | --- | --- | ---: | ---: |
| 01 | B01 | [B01_Computational_Linear_Algebra.pdf](<../routes/01-dense-factorizations/materials/B01_Computational_Linear_Algebra.pdf>) | 83 | 1.20 |
| 02 | B01 | [B01_Computational_Linear_Algebra.pdf](<../routes/02-spectral-low-rank/materials/B01_Computational_Linear_Algebra.pdf>) | 83 | 1.20 |
| 03 | B02 | [B02_The_Science_of_Computing.pdf](<../routes/03-blocked-gemm/materials/B02_The_Science_of_Computing.pdf>) | 487 | 42.80 |
| 07 | B02 | [B02_The_Science_of_Computing.pdf](<../routes/07-cpu-performance/materials/B02_The_Science_of_Computing.pdf>) | 487 | 42.80 |
| 04 | B03 | [B03_Algorithms_for_Sparse_Linear_Systems.pdf](<../routes/04-sparse-direct/materials/B03_Algorithms_for_Sparse_Linear_Systems.pdf>) | 254 | 4.66 |
| 05 | B03 | [B03_Algorithms_for_Sparse_Linear_Systems.pdf](<../routes/05-fill-reducing-orderings/materials/B03_Algorithms_for_Sparse_Linear_Systems.pdf>) | 254 | 4.66 |
| 06 | B04 | [B04_Spectral_and_Algebraic_Graph_Theory.pdf](<../routes/06-laplacian-solvers/materials/B04_Spectral_and_Algebraic_Graph_Theory.pdf>) | 400 | 2.77 |
| 08 | B05 | [B05_Parallel_Programming_for_Science_and_Engineering.pdf](<../routes/08-communication-avoiding-qr/materials/B05_Parallel_Programming_for_Science_and_Engineering.pdf>) | 658 | 32.92 |
| 09 | B05 | [B05_Parallel_Programming_for_Science_and_Engineering.pdf](<../routes/09-distributed-gemm/materials/B05_Parallel_Programming_for_Science_and_Engineering.pdf>) | 658 | 32.92 |
| 10 | B06 | [B06_Computational_Number_Theory_and_Algebra_v2.pdf](<../routes/10-finite-fields/materials/B06_Computational_Number_Theory_and_Algebra_v2.pdf>) | 598 | 3.48 |
| 11 | B06 | [B06_Computational_Number_Theory_and_Algebra_v2.pdf](<../routes/11-black-box/materials/B06_Computational_Number_Theory_and_Algebra_v2.pdf>) | 598 | 3.48 |
| 12 | B07 | [B07_Data_Parallel_CPP_SYCL_2023.pdf](<../routes/12-gpu-kernels/materials/B07_Data_Parallel_CPP_SYCL_2023.pdf>) | 648 | 9.32 |
| 13 | B07 | [B07_Data_Parallel_CPP_SYCL_2023.pdf](<../routes/13-flash-attention/materials/B07_Data_Parallel_CPP_SYCL_2023.pdf>) | 648 | 9.32 |
| 14 | B07 | [B07_Data_Parallel_CPP_SYCL_2023.pdf](<../routes/14-inference/materials/B07_Data_Parallel_CPP_SYCL_2023.pdf>) | 648 | 9.32 |
| 08 | P01 | [P01_SLATE_Design_2019.pdf](<../routes/08-communication-avoiding-qr/materials/P01_SLATE_Design_2019.pdf>) | 18 | 2.01 |
| 11 | P02 | [P02_Thome_Fast_Block_Wiedemann_2001.pdf](<../routes/11-black-box/materials/P02_Thome_Fast_Block_Wiedemann_2001.pdf>) | 9 | 0.16 |

同一教材在不同讲次的文件具有相同 SHA-256。逐个文件的下载来源、大小、状态与校验值见 [机器可读记录](open-material-downloads.csv)。

## 来源与版本

- B01 当前公开讲义为 2026.0 版，原作者 Colin J. Cotter，2026 年修订者 Anna Broms；B04 是 Spielman 未完成草稿。
- B03 和 B07 的 Springer 直链返回 Client Challenge 网页，未保存为 PDF。B03 从 [USK 大学开放教材库](https://oer.usk.ac.id/items/show/7560) 获取 2023 版，254 页；B07 从 [越南林业大学数字馆藏](https://elib.vnuf.edu.vn/handle/123456789/42335) 获取 2023 第二版，648 页。原出版社引用与实际 PDF 下载地址都记录在新清单中。
- B02、B05 从作者网页指向的书籍 PDF 仓库下载单个 PDF，没有克隆该仓库。
- B07 的 SYCL 路线与 NVIDIA CUDA 分开阅读；S03/S04 及原始 GPU 和注意力论文继续承担后者的专题内容。

## 验证

57 份 PDF 均通过 pdfinfo 解析和页数检查；原 41 份文件大小与 SHA-256 保持一致，新增文件校验值与下载记录一致。下载脚本复用已有文件，按相同 URL 分组复制到其他对应讲次；无残留 .part 文件。
