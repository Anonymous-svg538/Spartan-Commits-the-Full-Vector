# Spartan V1

[![CI](https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/actions/workflows/ci.yml/badge.svg)](https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/actions/workflows/ci.yml)

> **This README is bilingual: the Chinese version comes first, the English original follows below.**
> 本 README 为双语：中文版在前，英文原文在后。

## 中文版

Spartan **基础协议**（定理 5.1）的从论文出发的重新实现。

> **这里产生的证明不满足零知识性。** 轮多项式与若干打开值都是见证的线性泛函，重复观察即可恢复 `w`。缺的是什么、补在哪里、代价多大：见 `docs/zk-gap.md`。

依据：*Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*，[论文](https://eprint.iacr.org/2019/550.pdf)（ePrint 2019/550 / CRYPTO 2020），定理 4.1 + 定理 5.1 + 定理 A.1。对照工程：[`microsoft/Spartan`](https://github.com/microsoft/Spartan)（MIT）。

经 Fiat-Shamir 变换后，这是一个**非交互论证（NIARK）**：不是 NIZK（§8 零知识变换未实现），也不是 SNARK（§6 的次线性验证未实现——本工程验证者的开销是 `O(n)`）。
### 与论文的一处主动偏离

论文承诺 `w~`——仅见证部分的多线性延拓——前提是不失一般性假设 `|w| = |io| + 1`（第 5.1 节），验证者再用闭式重建赋值的延拓：

```
Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])
```

**本 crate 把整个 `Z = (io, 1, w)` 作为一个 `m = 2^s` 项的向量来承诺**——公共块 `(io, 1)` 先补零到 2 的幂，`m` 再取下一个 2 的幂。没有任何东西需要重建，因此闭式被**公共块检查**取代：验证者在 transcript 选定的、前导坐标为零的点上求值承诺向量，并经第二次求值证明与自己持有的 `(io, 1)` 的延拓比较。

动机是解除论文对见证长度的限制：论文的布局要求 `|w| <= m/2`，于是 `2^20` 个见证在那边会被逼到 `m = 2^21`，且每个夹具都必须虚构一个 `m/2` 大小的公共块；本布局让 `m` 跟随电路本身      （`|w| = 2^20 - 16` 时仍是 `m = 2^20`）。代价是用一个限制换另一个限制，外加一步：承诺覆盖 `m` 项而非 `m/2`；公共块检查是第二次求值证明（`2^20` 时 +1,280 B）；公共块本身必须是 2 的幂——这是论文没有的、对 `|io|` 的约束，`k/|F|` 可靠性项（`k = log2(|io| + 1)`）正由此而来。完整账目：`docs/divergences.md` 第 1 条。

### 本实现与`microsoft/Spartan`的开销比（difftest/tests/diff.rs）

下列数据均从同一台设备上获得，环境为，CPU：AMD Ryzen 7 9700X 8核（单线程运行），128GB内存，Windows 11操作系统。

**`2^20`规模的电路的测试数据如下**

|                     | 证明           | 证明者          | 验证者          |
| ------------------- | ------------ | ------------ | ------------ |
| 本 crate             | **38,820 B** | **4,068 ms** | **227.4 ms** |
| `microsoft/Spartan` | 48,352 B     | 3,246 ms     | 324.8 ms     |

需要说明：对照工程已经实现了 NIZK，而本工程还没有实现零知识，一般情况下，实现零知识后，证明大小会有一定程度的扩大，所以这里两边时间开销和证明大小的对比说服力有限。

以上数据可以通过在仓库根目录运行

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test diff -- --ignored --nocapture
```
在自己的设备上复测开销，因为环境不同，具体数据可能有极大的区别。
### 四个不同规模下本工程的开销状况（`benches/snark.rs`）


| 电路规模 | Hyrax 布局    | 证明者    | 验证者    | 证明       | 每承诺项字节 |
| ---- | ----------- | ------ | ------ | -------- | ------ |
| 2^14 | 128 x 128   | 70 ms  | 13 ms  | 8,372 B  | 0.51   |
| 2^16 | 256 x 256   | 260 ms | 30 ms  | 13,060 B | 0.20   |
| 2^18 | 512 x 512   | 993 ms | 75 ms  | 21,844 B | 0.08   |
| 2^20 | 1024 x 1024 | 3.86 s | 212 ms | 38,820 B | 0.04   |

"每承诺项字节"是证明大小除以承诺向量 `Z` 的项数，可以看出，随着规模的扩大，此比值在减少。

以上数据可以通过在仓库根目录运行
```bash
cargo bench --bench snark
```
在自己的设备上复测开销，因为环境不同，具体数据可能有极大的区别。

### 边界情况下，此工程与上游工程`microsoft/Spartan`的时间开销与证明大小对比（`difftest/tests/boundary.rs`）           

边界情况，即见证部分长度或者(io,1)部分长度接近2的幂，但又不等于2的幂的情况。见证部分长度处于这个情况时，按照论文，需要填充0，使得其为2的幂，并且因为原论文第20页的WLOG假设，见证长度需要等于总长的一半，这可能导致大量的填充，使得总长翻倍。对于见证部分长度处于边界的情况，此工程可能避免大量填充，但是，当(io,1)的长度处于边界时，也可能需要大量填充。

| 规模   | 电路                   | 本 crate `m`    | 上游总长 | 证明者，本 / 上游       | 证明，本 / 上游         |
| ---- | -------------------- | -------------- | ---- | ---------------- | ----------------- |
| 2^18 | io = 2, w = 2^18 - 4 | 2^18           | 2^19 | 995 / 904 ms     | 21,844 / 30,528 B |
| 2^18 | io = 3, w = 2^18 - 4 | 2^18           | 2^19 | 994 / 886 ms     | 21,844 / 30,528 B |
| 2^18 | io = 4, w = 2^18 - 4 | 2^19（补零使立方体翻倍） | 2^19 | 2,047 / 882 ms   | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 2 | 2^18           | 2^19 | 994 / 875 ms     | 21,844 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 1 | 2^19           | 2^19 | 2,021 / 872 ms   | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18     | 2^19           | 2^19 | 2,033 / 871 ms   | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 + 1 | 2^19           | 2^20 | 2,022 / 1,587 ms | 22,268 / 31,280 B |
| 2^10 | io = 2, w = 2^10 - 4 | 2^10           | 2^11 | 7 / 12 ms        | 4,116 / 9,408 B   |
| 2^10 | io = 3, w = 2^10 - 4 | 2^10           | 2^11 | 7 / 12 ms        | 4,116 / 9,408 B   |
| 2^10 | io = 4, w = 2^10 - 4 | 2^11（补零使立方体翻倍） | 2^11 | 13 / 12 ms       | 4,540 / 9,408 B   |
| 2^10 | io = 1, w = 2^10 - 2 | 2^10           | 2^11 | 7 / 12 ms        | 4,116 / 9,408 B   |
| 2^10 | io = 1, w = 2^10 - 1 | 2^11           | 2^11 | 14 / 12 ms       | 4,540 / 9,408 B   |
| 2^10 | io = 1, w = 2^10     | 2^11           | 2^11 | 13 / 12 ms       | 4,540 / 9,408 B   |
| 2^10 | io = 1, w = 2^10 + 1 | 2^11           | 2^12 | 14 / 19 ms       | 4,540 / 10,160 B  |

以上数据可以通过在仓库根目录运行
```bash
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture                              #测试电路规模2^18
```
和
```powershell
$env:BOUNDARY_SCALE = "10"

cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture                              #测试电路规模2^10
```
在自己的设备上复测开销，因为环境不同，具体数据可能有极大的区别。

### 差异的原因

首先声明，两边都没有实现论文的 §6 计算承诺，两边的验证者都读完整实例，验证时间都是线性的，另外，用于对照的上游工程`microsoft/Spartan`实现了零知识，而本工程没有实现零知识，下列是可能的导致上述比较结果的原因。

1. 本工程承诺的是完整的向量`Z`，而不只是对照工程承诺的长度为完整向量一半的见证部分，这增加了时间开销。
2. 在对完整向量承诺后，本工程的验证者需要检查被承诺的`Z`的公共块(io,1)是否等于声称的，增加了进行额外的一次Hyrax承诺方案的求值证明，这导致了证明者的时间开销和证明大小的上升。
3. 本工程未实现零知识，没有会增大证明的那些部分。

### 与对照工程的重叠

与对照工程的重叠由本仓库的 overlap workflow 实测（jPlag 5.1.0，rust，对照版本d62b961）：238 个跨仓库文件对，最高平均相似度 0.38%，无一对超过 0.5%。

### 优化项

本工程目前进行了七项优化，每项对应`docs/notes`中的一份记录，详情见对应的记录文件。

① `2026-12-03-the-msm-was-70-percent.md`

② `2026-12-03-the-sumcheck-single-pass.md`

③ `2026-12-03-the-intermediates-that-were-recomputed.md`

④ `2026-12-03-pulling-the-factor-out.md`

⑤ `2026-12-03-the-generators-are-the-reusable-intermediate.md`

⑥ `2026-12-03-the-check-that-was-a-second-traversal.md`

⑦ `2026-12-03-a-second-field-that-is-4-5x-faster.md`

### 使用说明

在仓库根目录运行

```bash
cargo test
```

确定工程完好。

无配置、无密钥、无数据文件，干净克隆加 `cargo test` 就是全部准备。

### 状态

本工程实现了论文的一部分理论（基础协议，定理 5.1），论文其余部分留待将来实现。

### 历史

本实现自 2026-11-16 起以本地项目形式开发，仓库于 2026-12-07 发布——因此提交历史与 `docs/notes/` 里记录的时间线不对应。本文所有日期均为 UTC+8，即本机本地时间。

### 本实现不做什么

- **不零知识。** v1 是非 ZK 内核；三处泄露点及其代价在 `docs/zk-gap.md`。
- **无 §6 计算承诺**，因此验证对陈述是线性的而非次线性。这就是本档与论文完整 SNARK 的差距。
- **无 §7 SPARK**（数据并行与 RAM 证明），也**无 §8 零知识变换**。
### 测试环境

- Windows 11 + git-bash；`rustc` / `cargo` 经 `rust-toolchain.toml` **锁定到 1.98.0**（锁定而非浮动 `stable`，使基准数字跨会话可比）
- 必须单线程运行
- `.cargo/config.toml` 设 `-C target-cpu=native`，与对照工程一致

### 运行命令

前置条件只有 Rust 工具链。首次构建下载三个直接依赖（`curve25519-dalek 4.1.3`、`rand 0.8.8`、`sha3 0.10.8`；共 18 个 crate、约 25 MB 缓存，正常连接约 10 s）。版本与校验和由提交的 `Cargo.lock` 锁定，下载可复现。

**对开销的测试。** 

`benches/snark.rs`测试四个不同规模的电路的开销；`benches/sumcheck.rs` 测 sum-check 第一轮（花费最大的那轮，约等于剩下轮的花费总和）与一次调用的开销。

```bash
cargo bench --bench snark                            #测试电路规模2^14至2^20的开销情况
cargo bench --bench sumcheck              #测试sumcheck在电路规模2^10至2^18时的开销情况
```

**差分测试。** 

`difftest/tests/diff.rs`： 使用2^20规模电路测试，比较此工程与`microsoft/Spartan`(d62b961)的开销。

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test diff -- --ignored --nocapture
```

`difftest/tests/boundary.rs`：使用2^18规模电路测试，比较之前所述边界条件下此工程与`microsoft/Spartan`的开销。

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
```

`difftest/tests/boundary.rs`：使用2^10规模电路测试，比较之前所述边界条件下此工程与`microsoft/Spartan`的开销。

```powershell
$env:BOUNDARY_SCALE = "10"

cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture  
```

**模糊测试。** 需要 nightly 与地址消毒器运行时。

```bash
cargo +nightly fuzz run parse -- -dict=parse.dict -max_total_time=300
```



### 模块 → 论文对照

实现论文内容的模块各带一个 `PAPER_REF` 常量，指明其章节与印刷页（例外：工程自有的 `errors`、测试专用的 `field_legacy` 与 `test_support`）。

| 模块 | 论文位置 |
|---|---|
| `field` | §2.1（p. 8）；库选择在 §9（p. 31） |
| `group` | §2.4（pp. 11-12）；§9 的 ristretto255 群（p. 31） |
| `transcript` | §5.2 收尾段（p. 22）、§8（p. 31） |
| `sumcheck`（含轮多项式） | §3（pp. 12-15）、图 3（p. 13）、§5.1 第 5 与 11 步（p. 20） |
| `mle` | §2.3（p. 10）、§7.2.3 优化 4（p. 30） |
| `r1cs` | 定义 2.1（p. 8）、§5.1 第 16 步（p. 20） |
| `encoding` | 定理 4.1（p. 16）、§4、引理 5.1（p. 19） |
| `protocol` | §5.1（pp. 18-21）、§5.2（p. 22）、§8（p. 31） |
| `proof` | §5.1（pp. 20-21）、§5.2（p. 22）——对象与其字节格式 |
| `errors` | — |
| `pcs/{toy,hyrax}` | 定义 2.11（pp. 11-12）、§2.4、[103] Hyrax |

页码是 ePrint PDF 的印刷页脚（40 页）。两个容易弄错的锚点值得一提：引理 A.1（连同 `(6 log m + 1)/|F|` 界）在 **p. 40**，协议第 5-17 步在 **p. 20**。

布局刻意小于对照工程：`sparse_mlpoly` 与 `product_tree`（合计 2,153 行）只服务 §7、未镜像；`timer`、`math`、`random` 由 std / `rand` 覆盖。原 `unipoly` 并入 `sumcheck`，`r1csproof` + `nizk` 并入 `protocol`——证明对象与其字节格式拆出为 `proof`，因为其中没有一行是协议逻辑。

### 改动记录

`docs/notes/` 保存着本项目迄今的大部分改动记录：每项改动对应一个由 agent 生成的 `.md` 文件，内容涵盖重大决策、注释措辞、性能优化等；已有一百多个文件，文件名带有改动日期与大致内容；索引见 `docs/notes/README.md`。

### 依赖政策（摘要）

主 crate 恰好依赖三个 crate，全在白名单内：`curve25519-dalek`（域 + 群）、`rand`（RNG）、`sha3`（transcript 的哈希）。主 crate **禁止**依赖任何已实现 sum-check 或 R1CS 证明系统的 crate。差分测试所用的对照工程在独立的 `difftest/` crate 中（锁定 `d62b961`）。

### 致谢

本实现、笔记与审计在 Hermes agent 框架（运行 DeepSeek 模型）协助下起草；每个设计决定与每个发布数字都经作者核验——唯二例外是模糊测试与变异测试工具（`fuzz/` 与 `scripts/mutate.py`），由 AI agent 产出、未经人工审核，以及 `field.rs` 中 4×64 的蒙哥马利（Montgomery）算术实现——本人并未对其进行人工复核，而是通过与原有实现进行对比测试来完成验证。

### 许可证

MIT。见 `LICENSE`。

---

## English version

A from-the-paper reimplementation of Spartan's **base protocol** (Theorem 5.1).

> **The proof produced here is NOT zero-knowledge.** The round polynomials and several opened values are linear functionals of the witness, so repeated observations recover `w`
Basis: *Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*, [Paper](https://eprint.iacr.org/2019/550.pdf) (ePrint 2019/550 / CRYPTO 2020), Theorem 4.1 + Theorem 5.1 + Theorem A.1. Comparison baseline: [`microsoft/Spartan`](https://github.com/microsoft/Spartan) (MIT).

With Fiat-Shamir this is a **non-interactive argument (a NIARK)**: not a NIZK (the §8 zero-knowledge transform is not implemented) and not a SNARK (neither is §6's sublinear verification -- in this engineering, the cost on verifier side is `O(n)`). 

## The one deliberate divergence from the paper

The paper commits to `w~`, the multilinear extension of the witness alone, under the WLOG `|w| = |io| + 1` (Section 5.1), and rebuilds the assignment's extension by the closed form

```
Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])
```

**This crate commits to all of `Z = (io, 1, w)` as one vector of `m = 2^s` entries** -- the public block `(io, 1)` rounded up to a power of two, then `m` the next power of two. Nothing is left to rebuild, so the closed form is replaced by a **public-block check**: the verifier evaluates the committed vector at a transcript-chosen point whose leading coordinates are zero and compares it with its own `(io, 1)`'s extension, through a second evaluation proof.

The motivation was to lift the paper's restriction on the witness length: the paper's layout needs `|w| <= m/2`, so a `2^20` witness forces `m = 2^21` there and every fixture has to invent a public block of size `m/2`; this layout lets `m` follow the circuit as written (`|w| = 2^20 - 16` keeps `m = 2^20`). The cost is one restriction traded for another, plus one extra step: the commitment covers `m` entries instead of `m/2`; the public-block check is a second evaluation proof (+1,280 B at `2^20`); and the block itself must be a power of two -- a constraint on `|io|` where the paper had none -- which is where the `k/|F|` soundness term (`k = log2(|io| + 1)`) comes from. The full accounting: `docs/divergences.md` entry 1.

## Cost: this crate against `microsoft/Spartan` (difftest/tests/diff.rs)

All data below comes from the same machine: AMD Ryzen 7 9700X (8 cores, single-threaded runs), 128 GB of RAM, Windows 11.

**The `2^20` circuit's test data:**

| | proof | prover | verifier |
|---|---|---|---|
| this crate | **38,820 B** | **4,068 ms** | **227.4 ms** |
| `microsoft/Spartan` | 48,352 B | 3,246 ms | 324.8 ms |

Note: upstream already implements NIZK, while this crate has no zero knowledge yet. Implementing zero knowledge generally enlarges the proof, so the timing and proof-size comparisons between the two sides carry limited weight.

The data above can be re-measured on your own machine by running, from the repository root:

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test diff -- --ignored --nocapture
```

Costs can differ greatly on other hardware.

## This crate's costs at four scales (`benches/snark.rs`)

| scale | Hyrax layout | prover | verifier | proof | bytes per committed entry |
|---|---|---|---|---|---|
| 2^14 | 128 x 128 | 70 ms | 13 ms | 8,372 B | 0.51 |
| 2^16 | 256 x 256 | 260 ms | 30 ms | 13,060 B | 0.20 |
| 2^18 | 512 x 512 | 993 ms | 75 ms | 21,844 B | 0.08 |
| 2^20 | 1024 x 1024 | 3.86 s | 212 ms | 38,820 B | 0.04 |

"Bytes per committed entry" is the proof size divided by the number of entries in the committed vector `Z`; the ratio shrinks as the scale grows.

The data above can be re-measured on your own machine by running, from the repository root:

```bash
cargo bench --bench snark
```

Costs can differ greatly on other hardware.

## The boundary cases: time cost and proof size, this crate against `microsoft/Spartan` (`difftest/tests/boundary.rs`)

A boundary case is when the witness length or the (io, 1) block length is close to a power of two but not equal to one. When the witness length is in this situation, the paper requires padding with zeros to make it a power of two, and, because of the WLOG assumption on printed page 20 of the paper, the witness length must equal half the total length -- this can force a large amount of padding and double the total. At the witness boundary this crate may avoid the large padding, but when the (io, 1) block is at a boundary, it too may need a large amount of padding.

| scale | circuit | this crate `m` | upstream total | prover, ours / upstream | proof, ours / upstream |
|---|---|---|---|---|---|
| 2^18 | io = 2, w = 2^18 - 4 | 2^18 | 2^19 | 995 / 904 ms | 21,844 / 30,528 B |
| 2^18 | io = 3, w = 2^18 - 4 | 2^18 | 2^19 | 994 / 886 ms | 21,844 / 30,528 B |
| 2^18 | io = 4, w = 2^18 - 4 | 2^19 (pad doubles the cube) | 2^19 | 2,047 / 882 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 2 | 2^18 | 2^19 | 994 / 875 ms | 21,844 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 1 | 2^19 | 2^19 | 2,021 / 872 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 | 2^19 | 2^19 | 2,033 / 871 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 + 1 | 2^19 | 2^20 | 2,022 / 1,587 ms | 22,268 / 31,280 B |
| 2^10 | io = 2, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 3, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 4, w = 2^10 - 4 | 2^11 (pad doubles the cube) | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 2 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 1 | 2^11 | 2^11 | 14 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 | 2^11 | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 + 1 | 2^11 | 2^12 | 14 / 19 ms | 4,540 / 10,160 B |

The data above can be re-measured on your own machine by running, from the repository root:

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture   # the 2^18 circuits
```
and

```powershell
$env:BOUNDARY_SCALE = "10"

cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture   # the 2^10 circuits
```

Costs can differ greatly on other hardware.

## Why the differences are what they are

Neither side implements the paper's §6 computation commitment; both verifiers read the whole instance, and both verification times are linear. Also, the upstream `microsoft/Spartan` used for comparison implements zero knowledge, while this crate does not. The following are possible reasons for the differences above.

1. This crate commits to the full vector `Z`, not just the witness part at half the full length that the upstream commits to. This adds time.
2. With the full vector committed, this crate's verifier must check that the public block `(io, 1)` of the committed `Z` equals what was claimed, which requires one extra evaluation proof in the Hyrax commitment scheme. This adds prover time and proof size.
3. This crate has no zero knowledge, so it does not have the parts that would enlarge the proof.

## The overlap with upstream

The overlap with the upstream is measured by this repository's overlap workflow (jPlag 5.1.0, rust, upstream revision d62b961): 238 cross-repository file pairs, the highest average similarity 0.38%, none above 0.5%.

## Optimizations

Seven optimizations have been made, each with a note in `docs/notes`:

① `2026-12-03-the-msm-was-70-percent.md`

② `2026-12-03-the-sumcheck-single-pass.md`

③ `2026-12-03-the-intermediates-that-were-recomputed.md`

④ `2026-12-03-pulling-the-factor-out.md`

⑤ `2026-12-03-the-generators-are-the-reusable-intermediate.md`

⑥ `2026-12-03-the-check-that-was-a-second-traversal.md`

⑦ `2026-12-03-a-second-field-that-is-4-5x-faster.md`

## Try it

From the repository root, run

```bash
cargo test
```

to confirm the crate is healthy.

No configuration, no keys, no data files: a clean clone plus `cargo test` is the whole setup.

## Status

This crate implements part of the paper's theory (the base protocol, Theorem 5.1); the rest of the paper is future work.

## History

The implementation was developed from 2026-11-16 onward as a local project, and the repository was published on 2026-12-07 -- so the commit history does not mirror the timeline recorded in `docs/notes/`. All dates here are UTC+8, the machine's local time.

## What this does not do

- **No zero knowledge.** v1 is the non-ZK kernel; the three leakage points and their cost are in `docs/zk-gap.md`.
- **No §6 computation commitment**, so verification is linear in the statement rather than sublinear. That is the difference between this tier and the paper's full SNARK.
- **No §7 SPARK** (data-parallel and RAM proofs) and **no §8 zero-knowledge transform**.

## Test environment

- Windows 11 + git-bash; `rustc` / `cargo` pinned to 1.98.0 via `rust-toolchain.toml` (pinned, not floating `stable`, so benchmark numbers stay comparable across sessions)
- Measurements must run single-threaded
- `.cargo/config.toml` sets `-C target-cpu=native`, matching upstream

## Running

Only a Rust toolchain is needed: the first build downloads the three direct dependencies (`curve25519-dalek 4.1.3`, `rand 0.8.8`, `sha3 0.10.8`; 18 crates and ~25 MB of cache in total, about 10 s on a normal connection). Versions and checksums are pinned by the committed `Cargo.lock`, so the download is reproducible.

**Cost tests.** `benches/snark.rs` measures the circuit's cost at four scales; `benches/sumcheck.rs` measures the first sum-check round (the most expensive one; at large scales it is about equal to all the remaining rounds together) and one invocation.

```bash
cargo bench --bench snark                                        # the circuit's cost at 2^14 to 2^20
cargo bench --bench sumcheck                                     # sumcheck cost at 2^10 to 2^18
```

**Differential tests.**

`difftest/tests/diff.rs`: 2^20-scale circuits, comparing this crate's cost against `microsoft/Spartan` (d62b961).

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test diff -- --ignored --nocapture
```

`difftest/tests/boundary.rs`: 2^18-scale circuits, comparing this crate's cost against `microsoft/Spartan` in the boundary cases above.

```bash
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
```

`difftest/tests/boundary.rs`: 2^10-scale circuits, comparing this crate's cost against `microsoft/Spartan` in the boundary cases above.

```powershell
$env:BOUNDARY_SCALE = "10"

cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
```

**Fuzzing.** Nightly and the address-sanitizer runtime required.

```bash
cargo +nightly fuzz run parse -- -dict=parse.dict -max_total_time=300
```

## Module -> paper map

Every module that implements part of the paper carries a `PAPER_REF` constant naming its section and printed page; the exceptions are the crate's own error taxonomy (`errors`) and the test-only modules (`field_legacy`, `test_support`).

| Module                                   | Paper location                                                   |
| ---------------------------------------- | ---------------------------------------------------------------- |
| `field`                                  | §2.1 (p. 8); library choice in §9 (p. 31)                        |
| `group`                                  | §2.4 (pp. 11-12); the ristretto255 group in §9 (p. 31)          |
| `transcript`                             | §5.2 closing paragraph (p. 22), §8 (p. 31)                       |
| `sumcheck` (incl. the round polynomials) | §3 (pp. 12-15), Figure 3 (p. 13), §5.1 steps 5 and 11 (p. 20)    |
| `mle`                                    | §2.3 (p. 10), §7.2.3 optimisation 4 (p. 30)                      |
| `r1cs`                                   | Definition 2.1 (p. 8), §5.1 step 16 (p. 20)                      |
| `encoding`                               | Theorem 4.1 (p. 16), §4, Lemma 5.1 (p. 19)                       |
| `protocol`                               | §5.1 (pp. 18-21), §5.2 (p. 22), §8 (p. 31)                       |
| `proof`                                  | §5.1 (pp. 20-21), §5.2 (p. 22) -- the object and its byte format |
| `errors`                                 | —                                                                |
| `pcs/{toy,hyrax}`                        | Definition 2.11 (pp. 11-12), §2.4, [103] Hyrax                 |

Page numbers are the printed page footers of the ePrint PDF (40 pages). Two anchors worth noting because they are easy to get wrong: Lemma A.1 (and with it the `(6 log m + 1)/|F|` bound) is on **p. 40**, and the protocol steps 5-17 are on **p. 20**.

The layout is deliberately smaller than upstream: `sparse_mlpoly` and `product_tree` (2,153 lines together) are §7 only and are not mirrored, and `timer`, `math`, `random` are covered by std / `rand`. The former `unipoly` is folded into `sumcheck`, and `r1csproof` + `nizk` are merged into `protocol` -- with the proof object and its byte format split out into `proof`, since neither line of it is protocol logic.

## Change log

`docs/notes/` holds most of this project's change records to date: one agent-generated `.md` file per change, covering major decisions, comment wording and performance optimizations, among other things. There are over a hundred files; each filename carries the change date and roughly what changed. The index is `docs/notes/README.md`.

## Dependency policy (summary)

The main crate depends on exactly three crates, all on the allowed list: `curve25519-dalek` (field + group), `rand` (RNG) and `sha3` (the transcript's hash). **Forbidden** in the main crate: any crate that already implements sum-check or an R1CS proof system. The upstream implementation used for differential testing lives in the separate `difftest/` crate (pinned to `d62b961`).

## Acknowledgments

The implementation, its notes and its audits were drafted with the assistance of the Hermes agent framework (running DeepSeek models); every design decision and published number was verified by the author, except the fuzz and mutation tooling (`fuzz/` and `scripts/mutate.py`), which was produced by the AI agent without manual review and the 4×64 Montgomery arithmetic in field.rs, which the author has not hand-reviewed — it is checked by differential tests against the legacy implementation.

## License

MIT. See `LICENSE`.
