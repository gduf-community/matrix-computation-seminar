# 07 · Roofline、算术强度与 CPU 性能分析

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

用可复现测量连接运算量、数据搬运与硬件瓶颈，支持其他路线的优化判断。

## 阶段任务

- [ ] 定义操作数、数据搬运和算术强度模型，区分理论上限与实测上限。
- [ ] 在现有计时入口上补充规模、重复实验及机器信息，使用 perf / LIKWID 等可用工具分析瓶颈。
- [ ] 研究 cache、SIMD、线程与 NUMA 的影响，为优化前后给出同条件报告。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

已有入口：[基础计时](../../benches/matmul.rs)、[实验约定](../../docs/benchmarking.md)。目前只有运行时间与吞吐量，尚无 Roofline、硬件计数器或绑核实验。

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

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Roofline: An Insightful Visual Performance Model for Floating-Point Programs and Multicore Architectures

- 类型：论文 Roofline 奠基；年份：2009。
- 作者：Samuel Williams; Andrew Waterman; David Patterson。
- 链接：[来源](<https://escholarship.org/uc/item/5tz795vq>) · [PDF](<https://www2.eecs.berkeley.edu/Pubs/TechRpts/2008/Archive/EECS-2008-134.pdf>)
- 本地文件名：`materials/01_2009_Roofline_An_Insightful_Visual_Performance_Model_for_Floating_Point_Pro.pdf`
- 阅读定位 / 备注：下载 UC Berkeley 2008 技术报告，期刊发表 2009。

### LIKWID: A Lightweight Performance-Oriented Tool Suite for x86 Multicore Environments

- 类型：论文 性能工具；年份：2010。
- 作者：Jan Treibig; Georg Hager; Gerhard Wellein。
- 链接：[来源](<https://arxiv.org/abs/1004.4431>) · [PDF](<https://arxiv.org/pdf/1004.4431>)
- 本地文件名：`materials/02_2010_LIKWID_A_Lightweight_Performance_Oriented_Tool_Suite_for_x86_Multicore.pdf`

### Computer Architecture: A Quantitative Approach

- 类型：经典著作（延伸参考，无需下载）；年份：7th edition (2025)。
- 作者：John L. Hennessy; David A. Patterson; Christos Kozyrakis。
- 链接：[来源](<https://shop.elsevier.com/books/computer-architecture/hennessy/978-0-443-15406-5>)
- 阅读定位 / 备注：Chapter 1（Quantitative Design）、2（Memory Hierarchy）、4（SIMD/GPU）

### RRZE-HPC/likwid

- 类型：源码。
- 链接：[来源](<https://github.com/RRZE-HPC/likwid>)
- 阅读定位 / 备注：likwid-perfctr、likwid-topology、affinity；结合 perf/采样解释指标限制

<!-- original-references:end -->
