# 12 · GPU Kernel 编程：Triton、Tile 与编译优化

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

用 tile 与数据布局分析 GPU 内核，并将可复现的计算能力逐步接入 Rust 库。

## 阶段任务

- [ ] 明确线程层级、全局/共享内存访问、tile 布局和同步需求，复现 GPU 矩阵乘法教程。
- [ ] 保留 Triton 等工具的研究原型，以 CPU 参考结果核验形状、边界、精度和 stride。
- [ ] 研究编译结果、占用率、访存与流水线，再根据硬件条件确定 Rust 调用后端和数据传输契约。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：GPU 计算原型、性能报告与 Rust 调用接口。当前尚无 GPU 依赖或实现。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B07 · Data Parallel C++: Programming Accelerated Systems Using C++ and SYCL

- 类型：开放教材；年份：2023; second edition。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：James Reinders; Ben Ashbaugh; James Brodman; Michael Kinsner; John Pennycook; Xinmin Tian。
- 链接：[来源](<https://link.springer.com/book/10.1007/978-1-4842-9691-2>) · [PDF](<https://elib.vnuf.edu.vn/bitstream/123456789/42335/1/2023_OER2_James%20Reinders_Data%20Parallel%20C%2b%2b.pdf>)
- 本地文件名：`materials/B07_Data_Parallel_CPP_SYCL_2023.pdf`
- 阅读定位 / 备注：数据并行、异构系统、内存模型与同步；本书以 SYCL 为主，不替代 NVIDIA CUDA、Tensor Core 或 FlashAttention 专题知识，需同时阅读 S03、S04 与原论文。 Springer 直链返回 Client Challenge，改从越南林业大学数字馆藏下载 2023 第二版（ISBN 978-1-4842-9691-2）：https://elib.vnuf.edu.vn/handle/123456789/42335 。

### S03 · NVIDIA CUDA Programming Guide

- 类型：官方技术手册；年份：在线版；访问于 2026-12-06。
- 阅读要求：专题补充（CUDA 必备）；获取方式：仅保存链接。
- 作者：NVIDIA。
- 链接：[来源](<https://docs.nvidia.com/cuda/cuda-programming-guide/index.html>)
- 阅读定位 / 备注：保存官方入口与专题链接：[编程模型](https://docs.nvidia.com/cuda/cuda-programming-guide/01-introduction/programming-model.html)、[SIMT Kernel](https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/writing-cuda-kernels.html)、[高级内核编程](https://docs.nvidia.com/cuda/cuda-programming-guide/03-advanced/advanced-kernel-programming.html)。用于补足 B07 的 SYCL 路线与 NVIDIA 硬件之间的知识缺口。

### S04 · GPU MODE Lectures

- 类型：课程资源仓库；年份：持续更新；访问于 2026-12-06。
- 阅读要求：专题补充；获取方式：仅保存链接。
- 作者：GPU MODE community。
- 链接：[来源](<https://github.com/gpu-mode/lectures>)
- 阅读定位 / 备注：只保存课程索引，不克隆仓库、下载代码或视频。优先参考 [Lecture 1: Profiling](https://github.com/gpu-mode/lectures/tree/main/lecture_001)、[Lecture 4: Memory Architecture](https://github.com/gpu-mode/lectures/tree/main/lecture_004)、[Lecture 8: Performance Checklist](https://github.com/gpu-mode/lectures/tree/main/lecture_008)、[Lecture 12: Flash Attention](https://github.com/gpu-mode/lectures/tree/main/lecture_012)、[Lecture 14: Triton](https://github.com/gpu-mode/lectures/tree/main/lecture_014)。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Triton: An Intermediate Language and Compiler for Tiled Neural Network Computations

- 类型：论文 Triton 原始论文；年份：2019。
- 作者：Philippe Tillet; H. T. Kung; David Cox。
- 链接：[来源](<https://doi.org/10.1145/3315508.3329973>) · [PDF](<https://www.eecs.harvard.edu/~htk/publication/2019-mapl-tillet-kung-cox.pdf>)
- 本地文件名：`materials/01_2019_Triton_An_Intermediate_Language_and_Compiler_for_Tiled_Neural_Network_.pdf`

### Flex Attention: A Programming Model for Generating Optimized Attention Kernels

- 类型：论文 可定制 GPU kernel；年份：2025。
- 作者：Juechu Dong; Boyuan Feng; Driss Guessous; Yanbo Liang; Horace He。
- 链接：[来源](<https://arxiv.org/abs/2412.05496>) · [PDF](<https://arxiv.org/pdf/2412.05496>)
- 本地文件名：`materials/02_2025_Flex_Attention_A_Programming_Model_for_Generating_Optimized_Attention_.pdf`
- 阅读定位 / 备注：2024 预印本，2025 发表。

### ML-Triton: A Multi-Level Compilation and Language Extension to Triton GPU Programming

- 类型：论文 近期编译器研究；年份：2025。
- 作者：Dewei Wang et al.。
- 链接：[来源](<https://arxiv.org/abs/2503.14985>) · [PDF](<https://arxiv.org/pdf/2503.14985>)
- 本地文件名：`materials/03_2025_ML_Triton_A_Multi_Level_Compilation_and_Language_Extension_to_Triton_G.pdf`

### Programming Massively Parallel Processors: A Hands-on Approach

- 类型：经典著作（延伸参考，无需下载）；年份：5th edition (2026)。
- 作者：Wen-mei W. Hwu; David B. Kirk; Izzat El Hajj。
- 链接：[来源](<https://shop.elsevier.com/books/programming-massively-parallel-processors/hwu/978-0-443-43900-1>)
- 阅读定位 / 备注：Chapters 4–6（计算/存储/性能）、Chapter 23（Advanced Optimizations for Matrix Multiplication，5th ed.）

### triton-lang/triton

- 类型：源码。
- 链接：[来源](<https://github.com/triton-lang/triton>)
- 阅读定位 / 备注：python/tutorials/03-matrix-multiplication.py；python/triton/compiler/、test 路径（以当前版本为准）

<!-- original-references:end -->
