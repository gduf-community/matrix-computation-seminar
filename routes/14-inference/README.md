# 14 · AI Infra：PagedAttention、KV Cache 与推理系统

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

聚焦推理中矩阵内核与 KV Cache 的内存组织，连接分页、复用与实际端到端成本。

## 阶段任务

- [ ] 明确 KV Cache 逻辑布局、物理分页、块表、生命周期和注意力计算契约。
- [ ] 先实现可检查的分页索引与 CPU 参考计算，再比较连续布局及不同块大小。
- [ ] 研究 PagedAttention、RadixAttention 和 FlashInfer 的内核与复用策略，测量延迟、吞吐、内存和传输成本。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：KV Cache 布局、分页注意力及 Rust 内核接口；完整推理服务属于长期扩展。当前尚无实现。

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

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Efficient Memory Management for Large Language Model Serving with PagedAttention

- 类型：论文 vLLM 奠基；年份：2023。
- 作者：Woosuk Kwon et al.。
- 链接：[来源](<https://arxiv.org/abs/2309.06180>) · [PDF](<https://arxiv.org/pdf/2309.06180>)
- 本地文件名：`materials/01_2023_Efficient_Memory_Management_for_Large_Language_Model_Serving_with_Page.pdf`

### SGLang: Efficient Execution of Structured Language Model Programs

- 类型：论文 另一种系统架构与 RadixAttention；年份：2024。
- 作者：Lianmin Zheng et al.。
- 链接：[来源](<https://arxiv.org/abs/2312.07104>) · [PDF](<https://arxiv.org/pdf/2312.07104>)
- 本地文件名：`materials/02_2024_SGLang_Efficient_Execution_of_Structured_Language_Model_Programs.pdf`
- 阅读定位 / 备注：2023 预印本，NeurIPS 2024。

### FlashInfer: Efficient and Customizable Attention Engine for LLM Inference Serving

- 类型：论文 近期推理 Kernel / 工程系统；年份：2025。
- 作者：Zihao Ye et al.。
- 链接：[来源](<https://arxiv.org/abs/2501.01005>) · [PDF](<https://arxiv.org/pdf/2501.01005>)
- 本地文件名：`materials/03_2025_FlashInfer_Efficient_and_Customizable_Attention_Engine_for_LLM_Inferen.pdf`

### Programming Massively Parallel Processors: A Hands-on Approach

- 类型：经典著作（延伸参考，无需下载）；年份：5th edition (2026)。
- 作者：Wen-mei W. Hwu; David B. Kirk; Izzat El Hajj。
- 链接：[来源](<https://shop.elsevier.com/books/programming-massively-parallel-processors/hwu/978-0-443-43900-1>)
- 阅读定位 / 备注：Chapters 5、6、18、19（Multi-GPU API）、23；结合系统论文理解 KV Cache 内存分配

### vllm-project/vllm

- 类型：源码。
- 链接：[来源](<https://github.com/vllm-project/vllm>)
- 阅读定位 / 备注：检索 block manager、KV cache、paged attention、scheduler、continuous batching；路径随 vLLM 版本演进

<!-- original-references:end -->
