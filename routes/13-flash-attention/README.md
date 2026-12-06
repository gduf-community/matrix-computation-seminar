# 13 · FlashAttention 1–4：从 IO-aware 到 CuTe-DSL

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

从 online softmax 与 IO 复杂度出发研究精确注意力的分块和硬件调度。

## 阶段任务

- [ ] 推导缩放点积注意力和 online softmax 的不变量，明确 mask、精度与数值稳定性。
- [ ] 实现小规模注意力参考计算，对照分块算法的输出，明确全遮蔽行等边界语义。
- [ ] 比较 FA1–4 的 IO、并行和流水线设计，在可用 GPU 上逐项复现并规划 Rust 接口。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：注意力参考算法、分块注意力与适用硬件上的优化后端。当前尚无实现。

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

### FlashAttention: Fast and Memory-Efficient Exact Attention with IO-Awareness

- 类型：论文 FA1 奠基；年份：2022。
- 作者：Tri Dao; Daniel Y. Fu; Stefano Ermon; Atri Rudra; Christopher Ré。
- 链接：[来源](<https://arxiv.org/abs/2205.14135>) · [PDF](<https://arxiv.org/pdf/2205.14135>)
- 本地文件名：`materials/01_2022_FlashAttention_Fast_and_Memory_Efficient_Exact_Attention_with_IO_Aware.pdf`

### FlashAttention-2: Faster Attention with Better Parallelism and Work Partitioning

- 类型：论文 FA2；年份：2023。
- 作者：Tri Dao。
- 链接：[来源](<https://arxiv.org/abs/2307.08691>) · [PDF](<https://arxiv.org/pdf/2307.08691>)
- 本地文件名：`materials/02_2023_FlashAttention_2_Faster_Attention_with_Better_Parallelism_and_Work_Par.pdf`
- 阅读定位 / 备注：2023 预印本，ICLR 2024。

### FlashAttention-3: Fast and Accurate Attention with Asynchrony and Low-Precision

- 类型：论文 FA3；年份：2024。
- 作者：Jay Shah; Ganesh Bikshandi; Ying Zhang; Vijay Thakkar; Pradeep Ramani; Tri Dao。
- 链接：[来源](<https://arxiv.org/abs/2407.08608>) · [PDF](<https://arxiv.org/pdf/2407.08608>)
- 本地文件名：`materials/03_2024_FlashAttention_3_Fast_and_Accurate_Attention_with_Asynchrony_and_Low_P.pdf`

### FlashAttention-4: Algorithm and Kernel Pipelining Co-Design for Asymmetric Hardware Scaling

- 类型：论文 FA4 / MLSys 2026；年份：2026。
- 作者：Ted Zadouri; Markus Hoehnerbach; Jay Shah; Timmy Liu; Vijay Thakkar; Tri Dao。
- 链接：[来源](<https://arxiv.org/abs/2603.05451>) · [PDF](<https://arxiv.org/pdf/2603.05451>)
- 本地文件名：`materials/04_2026_FlashAttention_4_Algorithm_and_Kernel_Pipelining_Co_Design_for_Asymmet.pdf`

### Programming Massively Parallel Processors: A Hands-on Approach

- 类型：经典著作（延伸参考，无需下载）；年份：5th edition (2026)。
- 作者：Wen-mei W. Hwu; David B. Kirk; Izzat El Hajj。
- 链接：[来源](<https://shop.elsevier.com/books/programming-massively-parallel-processors/hwu/978-0-443-43900-1>)
- 阅读定位 / 备注：Chapters 5–6、18（Deep Learning）、23（Advanced Matrix Multiplication）

### Dao-AILab/flash-attention

- 类型：源码。
- 链接：[来源](<https://github.com/Dao-AILab/flash-attention>)
- 阅读定位 / 备注：flash_attn/、hopper/、flash_attn/cute/，对照 FA1/FA2/FA3/FA4 不同设计

<!-- original-references:end -->
