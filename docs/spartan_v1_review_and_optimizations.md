# `spartan_v1`（Spartan-Commits-the-Full-Vector）深度评估与优化建议报告

- **评估对象**：`spartan_v1` (`Anonymous-svg538/Spartan-Commits-the-Full-Vector`)
- **对照论文**：Srinath Setty, *Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*, CRYPTO 2020 / IACR ePrint 2019/550（全 41 页版本）
- **对照参考实现**：`microsoft/Spartan`（锁定提交 `d62b961`）
- **评估日期**：2026-12-07

---

## 一、总体评估：理论还原度与工程水准

### 1. 对论文理论边界的定位精准清晰

对照论文 Figure 1（p. 4）的四层技术路线，本工程完整且独立地从论文数学定义出发，实现了 **Spartan 的核心交互式知识论证与非交互化层（Non-ZK NIARK，即论文 `SpartanNIZK` 的非零知识内核）**：

| 论文模块 | 论文位置 | 仓库实现模块 | 完成度与评价 |
|---|---|---|---|
| R1CS 编码为三次多项式 $\mathcal{G}_{\mathrm{io},\tau}(x)$ | §4, Theorem 4.1, Lemma 4.1–4.3 (pp. 16–18) | `src/r1cs.rs`, `src/encoding.rs`, `src/mle.rs` | 完整精确；严格区分度数 3 多项式闭式求值与立方体表的多线性延拓 |
| 两阶段 Sum-Check + 随机线性组合归约 | §3 (pp. 12–15), §5.1 Theorem 5.1 & Lemma 5.1 (pp. 18–21) | `src/sumcheck.rs`, `src/protocol.rs` | 完整精确；压缩了 $g_i(1)$ 传输，单趟遍历计算轮多项式采样 |
| 透明多线性多项式承诺（Hyrax-PC） | §2.4 Definition 2.11 (pp. 11–12), Wahby et al. [103] §6.1 & App. A.3 | `src/group.rs`, `src/pcs/hyrax.rs`, `src/field.rs` | 完整精确；矩阵行 Pedersen 承诺 + 对折点积论证（IPA） |
| 见证扩展仿真与安全纪律 | Appendix A, Lemma A.1 & Theorem A.1 (p. 40) | `src/transcript.rs`, `src/proof.rs`, `src/errors.rs` | 完整精确；域分离、长度前缀、度数越界拒绝、规范编码检查齐全 |
| 计算承诺 `Encode` / SPARK / 零知识编译器 | §6 (p. 22), §7 (pp. 23–31), §8 (pp. 31–32) | 明确划为 v2（见 `docs/scope.md`, `docs/zk-gap.md`） | 边界诚实透明：明确标注当前为 $O(n)$ 验证且非零知识，并量化了 §8 的代价 |

### 2. 学术严谨度与工程闭环远超常规科研原型

1. **对原论文细节与排版勘误的独立甄别**：代码并非照搬参考实现，而是从公式推演并主动识别了原论文的多处细节问题：
   - 论文 p. 19 公式 $\widetilde{M}_{r_x}(r_y) = (r_A \widetilde{A}(r_x,r_y) + r_B \widetilde{C}(r_x,r_y) + r_C \widetilde{C}(r_x,r_y))\widetilde{Z}(r_y)$ 中间项将 $\widetilde{B}$ 误印为 $\widetilde{C}$ （同页 Lemma 5.1 中还将 $r_B \cdot v_B$ 误印为 $r_y \cdot v_B$ ）；
   - 论文 p. 19–20 闭式 $\widetilde{Z}(r_y) = (1 - r_y[0])\widetilde{w}(r_y[1..]) + r_y[0]\widetilde{(\mathrm{io}, 1)}(r_y[1..])$ 在大端序下要求 $w$ 在前半段、 $(\mathrm{io}, 1)$ 在后半段，与 Definition 2.2 的 $z = (\mathrm{io}, 1, w)$ 顺序相反；
   - 论文 §5.1 假设 WLOG $\lvert w \rvert = \lvert \mathrm{io} \rvert + 1$ ，但论文自身 §9.1 实验（ $\lvert \mathrm{io} \rvert = 10, m = 2^{20}$ ）并不满足该假设。
2. **四层验证体系非常扎实**：
   - 特别是针对 Finding F6 构造的 `tests/lying_prover.rs`：准确意识到在 Fiat-Shamir 变换下直接篡改 `rounds_m` 会改变后续挑战点 $r_y$ ，导致证明在 `eval_verify` 阶段提前失败，从而使 Sum-Check #2 末尾的关键校验 `m_at_ry != expected` 在常规篡改测试下不可达，专门引入 `prove_with_lying_sum2` 杀死了第 36 号变异体。
   - 结合黄金字节摘要（`tests/golden.rs`）、与 `microsoft/Spartan` 的差分验证（`difftest/`）、38 项语义变异测试（`scripts/mutate.py` 100% 击杀）以及 `cargo-fuzz` 解析器模糊测试，整体工程完成度极高。

---

## 二、协议与数学层面的两大核心优化建议（强烈推荐）

针对本仓库最核心的设计分歧（`Divergence #1`：对完整向量 $Z = (\mathrm{io}, 1, w)$ 做承诺）以及 Sum-Check #1 的三次多项式结构，有两个**纯代数层面的优化**可以同时降低证明大小、消除公共输入对齐限制并提升速度：

### 1. 将公共块校验并入 Sum-Check #2：零额外打开证明（省 1,280 B）且彻底解除 $\lvert \mathrm{io} \rvert + 1 = 2^k$ 限制

#### 现状痛点

在 `docs/divergences.md`（第 1 条及第 41 行表格）中，为了在对完整 $Z$ 承诺后绑定公共前缀 $(\mathrm{io}, 1)$ ，当前方案引入了：
1. 要求 $\lvert \mathrm{io} \rvert + 1$ 必须是 2 的幂（调用方需手动将 `io` 补零对齐到 $2^k - 1$ ，在 `|io|=4, |w|=2^18-4` 等边界处会直接触发整个立方体 $m$ 翻倍，导致 Prover 慢 2 倍以上）；
2. 第二次 Hyrax 点值打开证明 `Proof::public_eval`（在 $m = 2^{20}$ 下增加 **1,280 B** 证明体积，以及额外的 Prover/Verifier IPA 开销）。

在 `docs/divergences.md:41` 中曾讨论过单变量多项式读法 $u(\gamma) = \sum_{j \lt \ell_{\mathrm{pub}}} Z_j \gamma^j$ ，但当时判断它“不是点值求值，因此需要 **第三个度数 2 的 Sum-Check + 第三次打开** $\widetilde{Z}$ （+2,560 B）”而放弃。

#### 核心数学观察

**不需要第三个 Sum-Check！因为第 11 步的 Sum-Check #2 本身就是在超立方体 $\{0, 1\}^s$ 上计算“公开多线性权重表与 $\widetilde{Z}(y)$ 的内积”！**

设公共块 $(\mathrm{io}, 1)$ 的真实长度为 $\ell_{\mathrm{pub}} = \lvert \mathrm{io} \rvert + 1$ （**任意正整数，完全无需 2 的幂对齐**）。
在第 8 步吸收 `v_abc` 后，Transcript 额外派生挑战 $\gamma \in \mathbb{F}$ 与第四个线性组合系数 $r_{\mathrm{pub}} \in \mathbb{F}$ ，定义支撑集仅在前 $\ell_{\mathrm{pub}}$ 个顶点上的函数 $P_\gamma : \{0, 1\}^s \to \mathbb{F}$ ：

$$
P_\gamma(j) = \gamma^j \quad (0 \le j \lt \ell_{\mathrm{pub}}), \qquad P_\gamma(j) = 0 \quad (\ell_{\mathrm{pub}} \le j \lt m)
$$

显然，若承诺向量 $Z$ 的前 $\ell_{\mathrm{pub}}$ 项确实等于 $(\mathrm{io}, 1)$ ，则必有：

$$
\sum_{y \in \{0, 1\}^s} \widetilde{P_\gamma}(y)\cdot \widetilde{Z}(y) = v_{\mathrm{pub}} := \sum_{j=0}^{\ell_{\mathrm{pub}}-1} (\mathrm{io}, 1)_j \cdot \gamma^j
$$

反之，若前 $\ell_{\mathrm{pub}}$ 项中有任意一项不一致，差多项式为关于 $\gamma$ 的次数 $\lt \ell_{\mathrm{pub}}$ 的非零一元多项式，由 Schwartz-Zippel 引理，碰撞概率 $\le \lvert \mathrm{io} \rvert / \lvert \mathbb{F} \rvert$ （因为承诺 $C$ 在第 1 步早已吸收进 Transcript， $Z$ 在 $\gamma$ 采样前已固定）。

利用 Lemma 5.1，直接将该等式作为第 4 项并入 Sum-Check #2 的被加函数与初始声明：

$$
M'_{r_x}(y) = \Big(r_A \widetilde{A}(r_x, y) + r_B \widetilde{B}(r_x, y) + r_C \widetilde{C}(r_x, y) + r_{\mathrm{pub}} \widetilde{P_\gamma}(y)\Big)\cdot \widetilde{Z}(y)
$$

$$
T'_2 = r_A v_A + r_B v_B + r_C v_C + r_{\mathrm{pub}} v_{\mathrm{pub}}
$$

#### 代价与收益核算

1. **度数不变**： $\widetilde{P_\gamma}(y)$ 是多线性多项式， $M'_{r_x}(y)$ 依然是两个多线性因子之积（度数 $\ell_2 = 2$ ），轮消息格式一字不改。
2. **Prover 端几乎零成本**：在 `m_summand_tables`（`src/protocol.rs:156`）生成 `weights` 后，只需对前 $\ell_{\mathrm{pub}}$ 个位置累加 `weights[j] += r_pub * gamma_pow`（当 $\lvert \mathrm{io} \rvert = 10$ 时仅 **11 次域乘**，约 160 ns）。
3. **Verifier 端几乎零成本**：在 `verify_on` 第 16–17 步（`src/protocol.rs:720`），Verifier **本来就已经构造了整张 `ey = mle::eq_evals(&ry)` 表**！因此计算 $\widetilde{P_\gamma}(r_y) = \sum_{j=0}^{\ell_{\mathrm{pub}}-1} \gamma^j \cdot \mathrm{ey}[j]$ 仅需 $\ell_{\mathrm{pub}}$ **次域乘**，闭式验证等式变为：

$$
e_y \overset{?}{=} \big(r_A v_1 + r_B v_2 + r_C v_3 + r_{\mathrm{pub}} \widetilde{P_\gamma}(r_y)\big)\cdot v_Z
$$

4. **直接收益**：
   - **彻底移除 `Proof::public_eval`**：在 $m = 2^{20}$ 下证明体积直降 **1,280 B**（从 `38,820 B` 降至 **`37,540 B`**），同时省掉 Prover 和 Verifier 各自整整一次 Hyrax 点值证明与验证；
   - **彻底解除 `(num_io + 1).is_power_of_two()` 限制**：调用方无需再对 `io` 手动补零，也彻底消除了 `README.md` 边界对比表第 1 行中因公共块跨 2 的幂边界而导致 $m$ 翻倍的问题！

> **补充备选（零附加可靠性误差的 Hyrax 行对齐方案）**：如果希望连 $\lvert \mathrm{io} \rvert / \lvert \mathbb{F} \rvert$ 的统计误差项也彻底消除，还可以利用 Hyrax 的 $\mathrm{rows}\times\mathrm{cols}$ 矩阵结构：只要 $\ell_{\mathrm{pub}} \le \mathrm{cols} = 2^{\lceil s/2 \rceil}$ （ $m = 2^{20}$ 时即 $\lvert \mathrm{io} \rvert \le 1023$ ），将第 0 行专用于存放公开向量 $Z_0 = (\mathrm{io}, 1, 0, \dots, 0)$ ，私有 witness 从第 1 行开始存放。仅消耗 $\sqrt{m} / m \approx 0.098\%$ 的槽位（远小于原论文 $50\%$ 的浪费），Prover 无需承诺第 0 行（省 32 B 和一次行 MSM），Verifier 在打开 $\widetilde{Z}(r_y)$ 时自己算出第 0 行贡献 $\chi_{\mathrm{hi}}[0]\langle Z_0, \chi_{\mathrm{lo}}\rangle$ ，同样无需 `public_eval` 且实现 100% 确定性绑定。

---

### 2. Sum-Check #1 的代数降次：利用 $\widetilde{\mathrm{eq}}(\tau, x)$ 的秩-1 张量可分离性（Gruen 技巧）

在 `src/protocol.rs:139` 中，代码已经把 `eq~(tau, .)` 提取为 `ProductSum` 的 `common` 因子。可以进一步利用 $\widetilde{\mathrm{eq}}$ 独有的**逐变量乘积结构**（参见 Gruen, ePrint 2024/108 *Some Improvements for the PIOP for ZeroCheck*）：

因为 $\widetilde{\mathrm{eq}}(\tau, x) = \prod_{k=1}^s \mathrm{eq}(\tau_k, x_k)$ ，在 Sum-Check #1 的第 $k$ 轮（前 $k - 1$ 个变量已绑定为 $r_1, \dots, r_{k-1}$ ，当前求和变量为 $X$ ，其余未绑定变量为 $x' \in \{0, 1\}^{s-k}$ ）：

$$
g_k(X) = \Big(\prod_{j=1}^{k-1} \mathrm{eq}(\tau_j, r_j)\Big)\cdot \mathrm{eq}(\tau_k, X) \cdot h_k(X)
$$

其中前缀因子 $\big(\prod_{j=1}^{k-1} \mathrm{eq}(\tau_j, r_j)\big)\cdot \mathrm{eq}(\tau_k, X)$ **只依赖 $X$ ，与求和下标 $x'$ 完全无关**；而内部求和多项式：

$$
h_k(X) = \sum_{x' \in \{0, 1\}^{s-k}} \widetilde{\mathrm{eq}}(\tau_{\gt k}, x')\Big(\widetilde{Az}(X, x')\widetilde{Bz}(X, x') - \widetilde{Cz}(X, x')\Big)
$$

**关于 $X$ 仅为 2 次多项式（degree 2）！**

**带来的两项本质提升**：
1. **内层求和从三次降为二次**：求和号内的 $h_k(X)$ 关于 $X$ 度数仅为 **2**（因为 $\widetilde{\mathrm{eq}}(\tau_{\gt k}, x')$ 不含 $X$ ）！而且由上一轮声明 $e = g_k(0) + g_k(1)$ 可直接反推出 $h_k(1)$ 的约束关系，因此内层循环对每个下标对只需累加 $\mathbf{h_k(0)}$ 与**二次首项系数** $h_k(\infty) = \sum_{x'} \widetilde{\mathrm{eq}}(\tau_{\gt k}, x') \cdot \Delta Az \cdot \Delta Bz$ （注意线性的 $\widetilde{Cz}$ 对二次项系数贡献恒为 0！），循环结束后用 $O(1)$ 次运算乘上一次线性因子 $\mathrm{eq}(\tau_k, X)$ 即可输出 $g_k$ 在采样点的值。内层乘法次数可砍掉一半以上。
2. **省去 `32 MB` 的 `eq_evals(tau)` 全表与每轮 `bind`**：不再需要构造长度 $2^s$ 的 `eq_evals(tau)` 并在每轮折叠，只需预构造后缀表（最大长度 $2^{s-1}$ ）逐轮切片复用。

---

## 三、密码学边界与代码健壮性审计（4 处具体细节）

### 1. `TripletMat` 重复 `(row, col)` 三元组导致电路摘要 `matrices_digest` 不唯一

- **位置**：`src/r1cs.rs:167-182`（`TripletMat::new`）与 `src/r1cs.rs:271-286`（`matrices_digest`）
- **现象**：`TripletMat::new` 未限制重复的 `(row, col)` 坐标，而求值函数 `mac_vec` / `col_weights` / `eval_tables` 均对同坐标项求和。但在计算电路绑定摘要 `matrices_digest` 时：
  ```rust
  if !v.windows(2).all(|w| (w[0].0, w[0].1) <= (w[1].0, w[1].1)) {
      v.sort_unstable_by_key(|&(row, col, _)| (row, col));
  }
  ```
  如果构造方对同一逻辑矩阵分别传入 `[(0, 2, F(1)), (0, 2, F(2))]` 与 `[(0, 2, F(2)), (0, 2, F(1))]`（或合并后的 `[(0, 2, F(3))]`），它们表示完全相同的矩阵 $M$ ，但两者都满足 `(0,2) <= (0,2)` 不会触发排序（即使触发，`sort_unstable_by_key` 也不比较 `val`），从而产生**不同的 `matrices_digest`**，导致同一电路的合法证明验证失败（违背 `src/r1cs.rs:267` 注释所述不变量）。更极端地，传入 `[(0, 2, F(1)), (0, 2, -F(1))]` 还会使实质零元素混入非零计数。此外，未来若扩展 §7 SPARK，论文 Lemma 7.6（p. 30）的绑定性证明明确依赖稀疏矩阵 `(row, col, val)` 表示的唯一性。
- **修复建议**：在 `TripletMat::new` 中直接按 `(row, col)` 排序并合并同坐标项（合并后若为 `ZERO` 则报错或剔除），或显式 `assert!` 坐标严格唯一。这样 `TripletMat` 内部天然有序且规范，`matrices_digest` 也可直接流式哈希而无需 `collect` + 排序。

### 2. `Instance` 的公开字段可被可变引用修改，绕过构造器安全检查

- **位置**：`src/r1cs.rs:295-302`（以及过时注释 `src/r1cs.rs:112`）
- **现象**：F7 修复为 `Instance` 增加了私有字段 `digest: [u8; 32]`（因此外部已无法用结构体字面量构造 `Instance`，`src/r1cs.rs:112` 处的注释已过时），但 `pub shape`、`pub a`、`pub b`、`pub c`、`pub io` 仍为 `pub`。调用者创建 `mut inst = Instance::new(...)` 后若直接修改 `inst.a = ...`、`inst.io[0] = ...` 或 `inst.shape.num_vars = ...`，会导致：
  1. `inst.digest` 与真实矩阵脱节（破坏 F7 语句绑定）；
  2. 绕过 F8 的矩阵维度检查（可能触发越界访问）与 `public_block_bits` 的 2 的幂断言。
- **修复建议**：将 `shape, a, b, c, io` 改为私有字段并提供只读访问器（`shape(&self)`、`a(&self)`、`io(&self)` 等），由类型系统保证 `Instance` 一旦构造即不可破坏其不变量。

### 3. `hyrax::eval_{prove,verify}` 作为独立模块时的 Fiat-Shamir 自包含性

- **位置**：`src/pcs/hyrax.rs:328`（`eval_prove`）、`src/pcs/hyrax.rs:390`（`eval_verify`）
- **现象**：在当前 `protocol.rs` 调用链中是安全的，因为 `protocol.rs` 在外部提前吸收了 `COMMIT`、`ry` 与 `V_Z`。但对照论文 §2.4 Definition 2.11（pp. 11–12），`PC.Eval` 的公开声明包含 `(pp, C, point, value)`，而 `hyrax::eval_prove` / `eval_verify` 内部并未将 `(c, point, value)` 写入 `Transcript`。若未来实现 §6 计算承诺（对 `C_A, C_B, C_C` 调用 `PC.Eval`）或复用 `pcs::hyrax` 时调用方漏吸了其中一项，将导致自适应挑战安全漏洞。
- **修复建议**：在 `hyrax::eval_{prove,verify}` 入口显式将 `(point, value)`（以及承诺摘要或要求调用方传入已绑定标签）吸入 `Transcript`；同时修正 `audits/2026-12-05-red-team.md:93` 中的一处微小表述偏差（报告写“The commitment and the two evaluations use variable-time MSM”，实际代码与 `docs/divergences.md:129` 中两个 evaluation 仍走常数时间 `group::msm`）。

### 4. 若保留 `public_eval` 时的稀疏退化路径优化

- **位置**：`src/pcs/hyrax.rs:340-345` 与 `src/pcs/hyrax.rs:410`
- **现象**：若暂不合并 `public_eval`，当 $k = \log_2(\lvert \mathrm{io} \rvert + 1) \le \lfloor s/2 \rfloor$ 时，`r_pub` 的前 $\lfloor s/2 \rfloor$ 个行坐标全为 0，故行权重 `chi_hi` 恒为 `[ONE, ZERO, ZERO, ..., ZERO]`。但目前 `eval_prove` 仍遍历全部 $2^{20}$ 个元素做乘加，而 `eval_verify` 仍调用 `group::msm(&chi_hi, c.elements())` 执行 1,024 点常数时间 MSM 来计算 `c.elements()[0]`。跳过 `weight.is_zero()` 行并对单位向量跳过 MSM 可白省一半点值打开开销。

---

## 四、具体工程与算术性能优化清单（不改变安全假设）

在当前 $m = 2^{20}$ 的单线程剖析中：`commit` 占 2.88 s（74%），Sum-Check #1 占 0.44 s（11%），Sum-Check #2 占 0.29 s（8%），两次 `eval` 占 0.16 s（4%），`v_abc` 占 0.07 s（2%），Verifier 占 215 ms，峰值内存约 829 MB（790 B/entry）。

### 1. 零成本省去 `v_abc` 阶段与 `96 MB` 内存克隆（`src/protocol.rs:518-537`）

- **现状**：`prove_on_with` 为了在第 6 步求 `v_abc = [(Az)~(rx), (Bz)~(rx), (Cz)~(rx)]`，在进入 Sum-Check #1 前执行了 `az.clone(), bz.clone(), cz.clone()`（多分配 **96 MB**），Sum-Check #1 结束后又调用三次 `mle::eval_tables` 遍历 $2^{20}$ 表（耗时 **70 ms**）。
- **优化**：多线性表逐轮按 $r_{x,0}, \dots, r_{x,s-1}$ 执行 `bind` 折叠 $s$ 次后，最终长度为 1 的表中的唯一元素**恒等于该多线性延拓在 $r_x$ 处的点值**（`src/mle.rs:245` 已有单元测试验证此性质）！因此 Sum-Check #1 结束时，`sum` 内部被绑定到长度 1 的三个因子表直接就是 `v_A, v_B, v_C`（`common` 因子也直接就是 `eq_at(tau, rx)`）。直接读取终值即可**零开销省掉 70 ms 和 96 MB 峰值内存**。

### 2. Verifier 端 Hyrax IPA 多标量乘展开（`src/pcs/hyrax.rs:410-450`）

- **现状**：Verifier 全程只处理公开数据（即使未来升级到 §8 零知识，Verifier 也绝无秘密输入，无需防侧信道），但 `eval_verify` 目前：
  1. 在每轮对折中调用 `2 * half` 次独立的常数时间点乘 `group::scale(ch_inv, g_l[k]) + group::scale(ch, g_r[k])`（单次验证 2,046 次常数时间标量乘，两次验证共 **4,092 次**！）；
  2. 对公开行承诺调用常数时间 `group::msm(&chi_hi, c.elements())`。
- **优化**：采用 Bulletproofs §3.1 标准展开技巧：不在椭圆曲线群中逐轮对折 `gens`，而是先用 `1,024` 次域乘法（仅约 15 µs）将挑战 $c_1, \dots, c_{10}$ 展开成标量张量向量 $s \in \mathbb{F}^{\mathrm{cols}}$ ，左端直接复用 `Params` 中**已有的预计算表 `pp.pre`（`msm_precomp`）** 一次算出 $\langle \mathrm{claim}\cdot s, \mathbf{g}\rangle$ ，右端用一次 `RistrettoPoint::vartime_multiscalar_mul` 合并 `c.elements()` 与各轮 $L_k, R_k$ 。预计可将 $2^{20}$ Verifier 从 `215 ms` 压至 **`~100–130 ms`**（比上游 `microsoft/Spartan` 的 326 ms 快近 3 倍）。

### 3. 有限域 `src/field.rs` 的三处微架构提速

1. **利用 $\ell = 2^{252} + \delta$ 的稀疏高字与 No-Carry CIOS（`src/field.rs:30, 294-322`）**：
   - Ristretto255 标量域阶 $\ell$ 的 4 个 64 位字中，`ELL[2] == 0`，`ELL[3] == 0x1000_0000_0000_0000 == 1 << 60`，且最高位满足 $\ell \lt 2^{253} \lt \frac{2^{256}-1}{2}$ （留有 3 bit 余量）。
   - 由无进位蒙哥马利乘法（No-Carry CIOS）定理，累加器无需第 5 个字 `t[4]`；更关键的是约减步 `m * ELL` 中，`ELL[2]` 项恒为 0，`ELL[3]` 项仅为移位 `(m as u128) << 60`，**一半的模数字不需要 64×64 乘法指令**！手工展开内层循环并特化 `ELL[2], ELL[3]` 可将 `mont_mul` 的 64 位乘法从 32 次减至 **24 次**（再配合对称平方 `mont_sq` 可减至 **18 次**），同时为 `Add::add`、`Sub::sub`、`Mul::mul`、`mont_mul` 加上 `#[inline(always)]` 消除跨模块调用栈溢出。
2. **移除 `Sub::sub` 与 `F::is_zero` 中冗余的 `reduce_once`**：
   - `src/field.rs:352`：当 `self, rhs < ell` 时，无借位则差在 $[0, \ell)$ 中，有借位则加回 `ell` 后也严格在 $[0, \ell)$ 中，第 352 行的 `reduce_once(&mut r)` 永远为恒等操作，可直接删去。
   - `src/field.rs:277-278`：由于 `F` 在所有运算出口均严格维持 `< ell` 的规范表示，`is_zero` 中连续两次 `reduce_once` 完全多余，直接判 `self.0 == [0, 0, 0, 0]` 即可。
3. **优化 `commit` 阶段的 `F::inner` 转换与零/一快路径（`src/field.rs:147-149`）**：
   - `curve25519-dalek` 的 `Scalar` 内部存储即 `[u8; 32]`。当前 `Scalar::from_bytes_mod_order(self.to_bytes())` 会对已经规范（ $\lt \ell$ ）的字节再做一次 5×52-bit 解包、模约减与重打包（ $2^{20}$ 下执行百万次）；改用 `Scalar::from_canonical_bytes(self.to_bytes()).unwrap()` 并在 `F == ZERO` / `F == ONE` 时跳过 `mont_mul` 转换，可进一步削减承诺阶段开销。

### 4. 内存峰值减半、缓存局部性与小热点清理

- **原地绑定 `bind_in_place` + 融合 `m_summand_tables`**：
  - `mle::bind`（`src/mle.rs:130`）改为原地更新前半段并 `truncate(half)`；
  - `m_summand_tables`（`src/protocol.rs:156-170`）避免调用三次 `mat.col_weights` 分配三个 `32 MB` 临时 `Vec<F>`，改为 `mat.add_scaled_col_weights(r, eq_x, &mut weights)` 直接累加进同一个 `weights`。配合省去 `az/bz/cz` 克隆，峰值内存可下降约 40%，单机可运行规模上限从 $2^{27}$ 扩展至 $\mathbf{2^{28}}$ 。
- **稀疏矩阵 L3 缓存局部性与 `u32` 索引压缩（`src/r1cs.rs:150`）**：
  - 在 $m = 2^{20}$ 下，`ex`（32 MB）+ `ey`（32 MB）共 **64 MB**，超出主流桌面 CPU 的 32 MB L3 缓存。在 `TripletMat::new` 中将三元组按 `(row, col)` 排序，并将 `rows, cols` 从 `Vec<usize>`（8 字节）改为 `Vec<u32>`（4 字节，索引带宽减半），可显著降低 `mac_vec`、`col_weights` 和 Verifier `eval_tables` 的缓存未命中率。
- **`RoundPoly::at` 预计算重心插值常数（`src/sumcheck.rs:87-108`）**：
  - 当前每轮插值在内层循环对固定节点差 `(xj - xk).inv()` 反复调用费马小定理求逆（每次约 260 次蒙哥马利乘法），40 轮累计多做了约 10 万次域乘；将 $\ell = 2, 3$ 对应的拉格朗日分母逆元（ $\pm 1, \pm 2^{-1}, \pm 6^{-1}$ ）提取为编译期常量即可消除。
- **增加可选 `parallel` Feature（`rayon`）**：
  - 默认保持单线程以严格对齐论文 §9 基准规则；同时可提供一个可选 feature `parallel`，对 `hyrax::commit`（占总耗时 74%）中完全独立的 `1,024` 行调用 `par_chunks_exact(pp.cols)`。仅需数行代码，在 8 核机器上即可将 $2^{20}$ Prover 从 `~4.0 s` 推进到 **`~0.6–0.7 s`**。

---

## 五、总结

`spartan_v1` 是一个非常少见的、兼具**数学纯粹性**（概念命名严格一一对应、页码与定理逐行锚定、主动勘正原论文公式）与**工业级验证闭环**（黄金字节锁定、差分测试、语义变异测试、Fuzzing、红队审计与阶段性能归因）的高水准实现。

若后续迭代优先落地 **（1）公共块校验并入 Sum-Check #2（省去 `public_eval` 与 $\lvert \mathrm{io} \rvert + 1 = 2^k$ 限制）**、**（2）Sum-Check #1 的 $\widetilde{\mathrm{eq}}$ 张量分离降次**、以及 **（3）Verifier IPA 展开 + 稀疏模数 No-Carry CIOS**，本项目不仅在可读性与可审计性上远胜参考实现，在单核速度、内存占用与证明尺寸三项硬指标上也将全面超越 `microsoft/Spartan` 同层级实现。
