

> This article is bilingual: the Chinese version comes first, the English version follows below. 本文为双语：中文版在前，英文版在后。

# 中文版本

## 开场：什么是证明系统的可靠性

在零知识证明语境下，可靠性（Soundness）即指错误声称几乎一定被证明系统拦下：它被放过的概率可忽略。

关于可靠性，可以看三个方面。第一：对手能掌控什么，可能会采取什么策略，某一步一旦缺了，他能把什么变成他想要的。第二：为了可靠性，需要假设什么前提，这个假设能带来什么。第三：整套论证关键在哪些部分。

以下是以本人近期完成的一个基于一篇论文部分理论的证明系统工程为例，对于可靠性的讨论。上述三个问题在工程介绍后一一解答，必要时引用该工程和其所基于的理论的具体细节为例。工程的代码部分在 Hermes agent 框架（运行 DeepSeek 模型）协助下起草，本人负责人工审核和大方向的决策及细节的修改，改动记录可通过 `https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/tree/master/docs/notes`的文档了解。

对那三问的回答分两层：先按《现代密码学导论（第二版）》的一般原则给出宽泛回答，再以本工程的细节为例给出具体回答。

## 工程介绍

先大致介绍此工程，以便于在之后的内容中使用其举例。

理论方面，原论文使用sumcheck协议和hyrax承诺方案减少了需要的沟通量和时间开销，它们的可靠性依据Schwartz Zippel引理，依靠离散对数问题的困难性。其中离散对数问题的困难性是需要的假设前提。

[`Spartan-Commits-the-Full-Vector`](https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector) 是 Spartan（[ePrint 2019/550，CRYPTO 2020](https://eprint.iacr.org/2019/550.pdf)）部分理论的 Rust 实现，其没有完全按照论文，在协议的设计上与论文给出的方案有分歧。实现的范围为，§4 的 R1CS 到多项式编码、§5.1 的协议、§5.2 的 Fiat–Shamir 变换，域取 ristretto255 的标量域。它不是论文理论的完整实现：§6 的计算承诺（以及随之而来的次线性验证）、§7 的 SPARK、§8 的零知识变换都不在范围内。与论文方案的主要分歧是，承诺的不是见证部分，而是整个向量，这个分歧导致了一些代价，可以浏览此工程的README了解更多细节。

目前的工程大致结构为，代码约 6,700 行、10 个以上模块，11 个集成测试文件，1个 benches，1个 example，1个把 `microsoft/Spartan` 锁在某次提交上做差分测试的独立 crate，以及1个 `cargo-fuzz` 包，之后的更新可能改动这个状态。

模块：`field.rs`（ristretto255 标量域，4×64 Montgomery 实现，另有一套只在 `#[cfg(test)]` 下编译的旧版实现，可以对照测试，比对时间开销）、`r1cs.rs`（形状、三张稀疏三元组矩阵、见证、可满足性）、`mle.rs`（布尔立方体上的表：求值、绑定、相等表）、`encoding.rs`（三次多项式 `G_{io,τ}`，它在立方体上的和为零当且仅当实例成立）、`sumcheck.rs`（通用协议，以度数界为参数）、`group.rs`（曲线运算与多标量乘）、`pcs`（测试用的 `toy.rs` ，协议里用 `hyrax.rs`）、`transcript.rs`（随机挑战的生成）、`proof.rs`（证明对象及其字节格式）、`protocol.rs`（协议本体，包括证明和验证的入口）、`errors`（证明的错误信息，按照具体情况汇报不同的错误）。实现论文内容的模块各带一个 `PAPER_REF` 常量，写明它实现的是论文哪一节、哪一印刷页；工程自有的 `errors` 与测试专用的 `field_legacy`、`test_support` 除外。

协议按这份代码的步序，在工程内协议已经通过Fiat-Shamir变换成为非交互式协议，即全程只有证明者发送一次信息，验证者检查并决定是否通过，而不需两者间互相发送信息（编号是 crate 自己的；除注明处外与论文的协议框一致）：1，证明者在看到任何挑战之前就进行承诺并送出，这里的承诺可以理解为将多项式的向量形式锁定成一个简短值以缩短发送的沟通量，**分歧在这里开始，原论文承诺的是见证部分，而此工程承诺了整个向量**；2–4，验证方依次导出 `τ` 与 `r_x`，第一次sumcheck的参数确定，`T₁ = 0`、`μ₁ = log m`、`l₁ = 3`；5，第一次 sum-check， 把 “`G_{io,τ}` 在立方体上的和为零” 归约到 `G_{io,τ}(r_x)`；6–7，证明者计算并发送 `v_A, v_B, v_C`，验证方用 `(v_A v_B − v_C)·ẽq(r_x, τ)` 校验第 5 步的值；8–10，验证方依次抽 `r_A, r_B, r_C`，之后抽 `r_y`，第二次sumcheck的参数确定， `T₂ = r_A v_A + r_B v_B + r_C v_C`，`l₂ = 2`，`µ₂=logm`；11，第二次 sum-check 把该声称归约到 `e_y`；12–14，证明者报 `Z̃(r_y)`，按照原论文协议，在此处证明者报的是另一个值，由承诺方案用点积论证把它钉住；15，**分歧的后果**；16–17，验证方自己在 `O(n)` 内算出 `A, B, C` 在 `(r_x, r_y)` 处的值，并校验 `e_y = (r_A v₁ + r_B v₂ + r_C v₃)·Z̃(r_y)`；18，输出 1。原论文的版本见论文第20页。

证明是一个结构体；由多个字段组成，其中一些字段的值受到约束（样本数超过度数界、承诺长度与布局不符、非规范点、轮数与 `log m` 不符），每种拒绝各有错误变体，而证明长度本身是一条验收指标，有剩余和不足都会被拒绝。字段包括：一个 `u32` 轮数、以每行一个 ristretto 点表示的承诺、两串轮消息（每轮自带长度，且必须等于各自的某个值）、三个声称的求值、`Z̃(r_y)`，以及两条求值证明。验证方能自己算的一律不传——挑战不传，`A, B, C` 在 `(r_x, r_y)` 处的三个值也不传。每条拒绝规则都可读、都有独立测试、都有自己的错误变体。

生成挑战依靠 transcript.rs：在任何消息之前，它会“消化”问题陈述和之前的信息，据此给出挑战，从而让证明者无法挑选挑战，只能大量尝试去碰那极小的概率获得想要的挑战。

工程里的测试大致可以分成五类，另有一个不在其中的模糊测试包。数量上：单元测试 138、集成测试 43，再加 1 条文档里的示例，共 182；默认实跑 178，另 4 个标了 `#[ignore]`，它们是工具不是检查。**182 不含 `benches/`**：`cargo test` 根本不编译它们，它们由 `cargo bench` 单独驱动，里面另有 6 条断言，同样在 `scripts/check.py` 这道门禁里。后续修改可能改变上述情况。

1. **各模块末尾的单元测试（138 个）。** 每个源文件最后都挂了一段 `#[cfg(test)] mod tests`，只测那个文件自己的函数：域运算对不对（拿 dalek 和手算答案比）、多项式表求值对不对（拿暴力枚举比）、每条拒绝规则各有一个用例。好处是坏了一眼能看出是哪个文件；短处是只看局部，看不见几步连起来才出问题的地方。
2. **`tests/` 目录（43 个）。** Rust 把 `tests/` 下每个文件单独编成一个 crate，像外面的使用者那样链接这个库——所以它只能看见 `lib.rs` 导出的公开项，看不见私有字段，也调不到 `src/` 里的内部函数。它因此只能从外面走完整条路：造电路、证明、变成字节、读回来、验证。唯一的例外是工具：`test_support`，靠 `Cargo.toml` 里对自己的一份 dev-dependency 打开 `test-helpers`，生产构建里它不存在。

   这一层里值得单独点出的是 `tests/redteam.rs`（包含 17 项测试，最大的一个文件）。十七个测试或者说模拟的攻击者里，有五个造出来的是”合法的坏东西“；其余十二个测试防御的都是畸形输入或畸形形状（截断、空、多一个尾字节、非规范标量与点、头部轮数说谎、样本多一个少一个、承诺宽度不对、度数不同的两张轮消息表），外加一次 64 次单比特翻转的扫描。

四个是代数变换：值仍然规范、宽度与度数不变、位移后的承诺仍是合法承诺，格式检查一条都拦不住，拦住它们的只有 transcript 绑定和等式本身。**注：下文语境的"吸收"，指的是把当前信息连同角色标记与长度喂进 transcript 的哈希状态；此后抽出的挑战由这个状态派生，因此随先前吸收的信息变化（此前已抽出的挑战不受影响）。**

- `a_scaled_proof_is_rejected`（`tests/redteam.rs:210`）—— 整体乘 2：两串轮消息的每个样本、`v_abc`、`v_z` 都乘 2，承诺不动。在 sum-check #1 的最后一次比较被拒绝，`ClaimMismatch`。
- `a_shifted_commitment_is_rejected`（`:235`）—— 承诺每一行加同一个固定点：仍是一行一个元素、全是规范点、宽度也没变，所以”宽度不对“那条检查看不见它。拦住它的是承诺最先被吸收，根据之前信息生成的挑战`r_x` 因此被改变，导致连锁反应，`ClaimMismatch`。
- `the_two_evaluation_proofs_cannot_be_swapped`（`:262`）—— 对调两条求值证明（`eval` 与 `public_eval`）：两者形状相同、都能解析。但是`transcript`还是 按固定顺序吸收信息，结果第一个求值先跑，拿到的是另一个声明造的轮消息，`CommitmentMismatch`。
- `a_reordered_round_message_is_rejected`（`:278`）—— 同一串里对调两轮：先 `rounds_g[0] ↔ [1]`，再 `rounds_m[0] ↔ [1]`。同一串的每一轮样本数相同（3 和 2），所以度数检查全过。轮多项式本身是吸收的——每吸一轮立刻抽一个挑战（`src/protocol.rs:389`、`:424–425`）——只是不吸收轮序号：标签只有 `sc1`/`sc2` 两个、所有轮共用，样本流也没有长度前缀。所以交换不会被解析或绑定拦住，它只是把挑战全改了，错误因此在下游的等式里现形。拦住它的是最后的比较——`rounds_g` 那边断在 #1 的最后比较（`ClaimMismatch`），`rounds_m` 那边 `r_y` 移动、`v_Z` 的求值先失败（`CommitmentMismatch`）。两处报的不是同一种错，原因在两条链的收尾方式不同：#1 收在 `g(r_x)` 上，而 `g` 由公开的 `A/B/C` 与声明的 `v_abc` 即可算出，所以断在一处等式比较；#2 那一侧的多项式是私有的，验证者手里只有承诺，收尾因此是承诺在 `r_y` 的求值——错误先在那里现形。

特别的那个是拿一份诚实证明去试另一个实例：对象合法，语境错了。

- `a_proof_does_not_transfer_to_another_instance`（`:166`）—— 同形状的另一个电路。transcript 绑了 `shape`、`io` 和矩阵摘要——不是矩阵本身，是 `r1cs::matrices_digest` 对 A/B/C 的条目按 (行, 列) 排好之后做的 SHA3-256，32 字节，存在 `Instance.digest` 里——挑战因此全变，`verify` 报错。

3. **`benches/`（两个，不是通过/失败型）。** 它们是普通程序，跑出来是一张表：各规模下的证明时间、验证时间、证明字节数。
4. **差分测试（`difftest/`，一个独立 crate）。** 同一个电路同时喂给本实现和之前已有的同一篇论文的理论实现 [`microsoft/Spartan`](https://github.com/microsoft/Spartan)，测试两边是否”接受/拒绝“一致，以及双方对不同规模电路的时间开销与证明大小对比。除此之外，还在`boundary.rs`进行了边缘情况下的表现对比，详情可见README。
5. **`test_support`（`src/test_support.rs`）。** 它不是测试，是上面几处共用的工具：造一个电路和它的见证，供之前所述类型的测试使用以及一些其他用途，比如暴力计算，这用于检查其他求值函数是否正确。

（五类之外还有两件，这两件因为本人对其他编程语言的缺乏了解，完全由Aiagent给出，未能进行人工审核。`fuzz/` 是一个包：拿随机字节往里灌，规矩只有一条——除了那一份诚实的证明，别的都不许通过，它借用的正是第 5 项的素材。`scripts/mutate.py` 则往代码里塞 38 个一行的假 bug，一次一个，要求每次都有测试报错——那是在检验测试本身，不是在检验代码。）

这五处加起来，也只能说明实现没有偏离理论，不能说明这个协议本身就是可靠的。可靠性来自论文里的理论；测试只负责证明代码没无意偏离它。

2^20、单核下的记录成本：证明 38,820 字节，证明者约 3.8–4.0 秒，验证者约 215–221 毫秒，其中承诺约占证明者时间的四分之三。读者可以自己重跑，因为设备不同，结果可能有较大的区别，这里给出的数据来自单线程运行测试于 AMD Ryzen 7 9700X，134 GB 内存，Windows 11的环境。

下面三节逐一回答开场那三个问题。

## 一、对手能掌控什么，可能会采取什么策略

一般层面的回答是：可靠性的定义由两个成分构成——安全保证，即错误声称被放过的概率可忽略；威胁模型，即对手被赋予的能力。《现代密码学导论（第二版）》对此的总结是：只限定对手的能力，不限定他的策略——策略无法枚举，能力可以。定义写清之后，一个证明系统是否可靠才有判定标准。

**对手能直接控制的**：他能自己写出来的每一样东西。**间接控制的**：他不直接写、但能影响的东西——比如诚实验证者手里的输入从哪来。**无法控制的（至少很难控制）**：他改不了的东西。最容易漏考虑的是对手间接控制的。接下来以此工程中`protocol::prove(inst,w)`的视角为例，举例那三类的内容。

在举例那三类的内容之前，先说清一件事：此工程没有投入实际使用，目前的主要用途是做为论文理论的实现和测试，与那些已经投入实际使用的证明系统这方面的情况有差别。

- **能直接控制的**：证明者`prove(inst, w)` 的`()`里，`inst`（要证明的问题本身）与 `w`（见证）。
- **能间接控制的**：运行途中产生的变量 `pp` 由 `inst` 完全决定，是直接控制的延伸，不属于独立的影响渠道。
- **无法控制的（至少很难控制）**：验证者`verify(inst,proof)`的决断和中途计算出来的结果，生成的挑战。

### 对手可能尝试的弱点

以下表格列举的是对手试过、并且真的得手过的路。0xPARC 的 [`zk-bug-tracker`](https://github.com/0xPARC/zk-bug-tracker) 分析了27个真实发生过的重大证明系统错误，并把缺陷归成八类。类别名保留原文英文，便于对照。

| #   | 类别                                             | 在本 crate 里对此的防御措施举例                                                                                                                                   |
| --- | ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Under-constrained Circuits                     | 每个中间值进入下一步之前先被吸收或被比对：`absorb_statement`（`src/protocol.rs:359`）、`absorb_round`（`:389`）、`v_abc` 先吸后抽（`:545`）、`absorb_dot_round`（`src/pcs/hyrax.rs:318`） |
| 2   | Nondeterministic Circuits                      | 挑战全部由 transcript 派生，证明者是确定性的：同一实例只产出一份证明                                                                                                              |
| 3   | Arithmetic Over/Under Flows                    | 解析器的两处 checked 算术：`1usize.checked_shl(s)`（`src/proof.rs:154`）与 `count.checked_mul(…)`（`src/proof.rs:233`）                                             |
| 4   | Mismatching Bit Lengths                        | 样本长度必须符合预设（`src/sumcheck.rs:438–451`）                                                                                                                 |
| 5   | Unused Public Inputs Optimized Out             | 不涉及：没有编译器；且 `io` 在 `absorb_statement` 里先被吸收，换值必失败                                                                                                     |
| 6   | Frozen Heart: Forging of Zero Knowledge Proofs | `absorb_statement` 吸收问题陈述（`src/protocol.rs:359`），这是证明者和验证者的第一步                                                                                        |
| 7   | Trusted Setup Leak                             | 透明方案，没有这个弱点                                                                                                                                           |
| 8   | Assigned but not Constrained                   | 对于新定义的变量`r_pub`的约束（`src/protocol.rs:712`）                                                                                                             |

#### 从测试部分看工程对各种弱点的防御

先说清一件容易搞混的事：拦下攻击者的是生产代码部分的各种约束和检查，不是测试本身。测试只是证明工程能防御某些攻击。

- `src/r1cs.rs` 的 5 个 `#[should_panic]`（`:400`、`:521`、`:528`、`:535`、`:553`）—— 1和4
- `every_truncation_is_an_error`（`tests/redteam.rs:55`）、`an_empty_proof_is_an_error`（`:67`）、`trailing_bytes_are_an_error`（`:72`）—— 4
- `a_non_canonical_scalar_is_an_error`（`tests/redteam.rs:80`）、`a_non_canonical_point_is_an_error`（`:303`）—— 1
- `a_round_polynomial_with_too_few_samples_is_rejected`（`tests/redteam.rs:122`）、`a_round_polynomial_with_too_many_samples_is_rejected`（`:132`）、`a_commitment_of_the_wrong_width_is_rejected`（`:154`）—— 4
- `the_two_round_lists_cannot_be_exchanged`（`tests/redteam.rs:142`）—— 4和2
- `a_reordered_round_message_is_rejected`（`tests/redteam.rs:278`）—— 2
- `a_single_flipped_bit_is_never_accepted`（`tests/redteam.rs:175`）—— 1和2
- `a_scaled_proof_is_rejected`（`tests/redteam.rs:210`）、`a_shifted_commitment_is_rejected`（`:235`）、`the_two_evaluation_proofs_cannot_be_swapped`（`:262`）—— 2
- `a_proof_does_not_transfer_to_another_instance`（`tests/redteam.rs:166`）—— 6
- `tampered_round_polynomial_is_rejected`（`tests/tamper.rs:32`）——2
- `oversized_round_polynomial_is_rejected`（`tests/tamper.rs:72`）—— 4
- `tampered_commitment_is_rejected`（`tests/tamper.rs:42`）—— 2和6
- `tampered_public_input_is_rejected`（`tests/tamper.rs:55`）、`a_changed_declared_entry_is_refused`（`tests/public_block.rs:78`）、`a_changed_padding_slot_is_refused`（`:63`）—— 8
- `a_proof_does_not_transfer_to_a_circuit_that_differs_in_one_entry`（`tests/statement_binding.rs:21`）—— 6
- `a_reordered_matrix_is_the_same_circuit`（`tests/statement_binding.rs:50`）—— 6
- `a_lying_sum2_is_caught_by_the_final_comparison`（`tests/lying_prover.rs:16`）—— 1和2
- `group::tests::generators_are_reproducible_and_distinct`（`src/group.rs:177`）—— 1

有两类不在这张清单里。第 5 类：本 crate 没有编译器会自行优化（见上表第 5 项）。第 7 类：透明方案没有陷门可泄。

第 3 类不在上面的清单里，因为没有相关的测试，但生产代码也有对其的防御：

- `src/proof.rs:154`，`1usize.checked_shl(s)`
- `src/proof.rs:233`，`count.checked_mul(4 + expected * SCALAR_BYTES)`


## 二、为了可靠性，需要假设什么前提，这个假设能带来什么

一般层面的回答是：多数可靠性论证不能无条件成立，必须依赖假设。按《现代密码学导论（第二版）》的总结，对假设的要求是显式、精确、可研究，越低层越好，理由有三：可验证——只有精确陈述的假设才可能被研究乃至证伪；可比较——简单低层的假设（如「离散对数困难」）比自指的「本方案可靠」更值得信任；可替换——底层组件被攻破时，换一个满足同一假设的组件，论证结构不动。

对于某些证明系统，为了可靠性，需要假设某种运算在证明系统所使用的域或者群上难以计算，这种难以计算指的是对计算机而言的。常见的假设包括离散对数问题假设(DLP)，计算 Diffie–Hellman 假设(CDH)，素因子分解假设等。这些假设的作用是利用巨大的计算难度阻止对手获取某些关键信息。

比如，就此工程所基于的理论而言，需要的假设前提是离散对数问题的困难性，即对手需要花费极大的开销才能解决一例离散对数问题。此假设使得对手难以找到Hyrax承诺方案生成的那列群元素之间的线性关系，从而保证了Hyrax承诺方案的可靠性。

## 三、整套论证关键在哪些部分

一般层面的回答是：可靠性证明总是相对于定义与假设成立。《现代密码学导论（第二版）》指出，若定义没有覆盖对手的真实能力，或假设不成立，证明就与现实无关。由此引出判断论证关键处的方法：把每一步单独拿掉，检查可靠性是否还成立——后一方法是本文的展开，书中只给出前一句。

这里再次以此工程及其所基于的论文协议为例。

原论文协议里，对可靠性关键的是这三处：

- **第 7 步** —— 第一次 sum-check 之后，验证者把证明者给的声称值 $e_x$ 与公开可算的 $g(r_x)$ 比较；不一致就拒绝。这一步拦下错误声称的概率由 Schwartz–Zippel 引理保证。
- **第 12–14 步** —— 承诺方案的求值论证：如果没能证明多项式在某处的取值等于这一轮的声称值$v$，拒绝。这一步的保证来自 Hyrax 承诺方案和离散对数问题假设。
- **第 16–17 步** —— 第二次 sum-check 之后，与第 7 步类似：验证者把自己算出的值与证明者给的 $e_y$ 对比，不相等就拒绝。概率同样由 Schwartz–Zippel 引理保证。

# English Version

> This article is bilingual: the Chinese version comes first, the English version follows below.

## Opening: what soundness is

In the zero-knowledge setting, soundness means that a false claim is almost certainly stopped by the proof system: the probability that it gets through is negligible.

Three things are worth looking at: what an adversary can do, what your assumption actually buys you, and where the argument is critical.

What follows is a discussion of soundness, taking as its example a proof-system implementation I completed recently, based on part of a paper's theory. The three questions above are answered one by one after the implementation is introduced, drawing on concrete details of that crate and of the theory behind it where they help. The code was drafted with the assistance of the Hermes agent framework (running DeepSeek models); I was responsible for the manual review, the broad decisions and the detailed edits. The record of changes can be read in the documents under https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/tree/master/docs/notes.

## The Implementation

First a rough introduction, so that it can serve as the example below.

On the theory side, the paper uses the sum-check protocol and the Hyrax commitment scheme to cut communication and time. Their soundness rests on the Schwartz–Zippel lemma and on the hardness of discrete log; the discrete-log assumption is the thing that has to be assumed.

[`Spartan-Commits-the-Full-Vector`](https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector) is a Rust implementation of part of Spartan ([ePrint 2019/550, CRYPTO 2020](https://eprint.iacr.org/2019/550.pdf)), and it does not follow the paper exactly: the protocol's design diverges. In scope: §4's R1CS-to- polynomial encoding, §5.1's protocol, §5.2's Fiat–Shamir transform, over the ristretto255 scalar field. It is not the paper's full theory: §6's computation commitments (and the sub-linear verification that comes with them), §7's SPARK, and §8's zero-knowledge transform are out of scope. The main divergence is that the commitment covers the whole vector rather than the witness part, and that costs something; the README carries the account.

The shape of the crate: about 6,700 lines, more than ten modules, eleven integration test files, one `benches`, one example, a separate crate that pins `microsoft/Spartan` at a commit for differential testing, and a `cargo-fuzz` package; this may change if the implementation updated.

The modules: `field.rs` (the ristretto255 scalar field, a 4×64 Montgomery implementation, plus an older one compiled only under `#[cfg(test)]` so the two can be compared, timings included), `r1cs.rs` (shape, three sparse triplet matrices, the witness, satisfiability), `mle.rs` (tables over the Boolean cube: evaluation, binding, equality), `encoding.rs` (the cubic polynomial `G_{io,τ}`, whose sum over the cube is zero exactly when the instance holds), `sumcheck.rs` (the generic protocol, parameterized by a degree bound), `group.rs` (curve operations and multi-scalar multiplication), `pcs` (`toy.rs` for tests, `hyrax.rs` for the protocol), `transcript.rs` (challenge generation), `proof.rs` (the proof object and its byte format), `protocol.rs` (the protocol itself, including the proving and verifying entry points), `errors` (the failures, reported one variant at a time). Every module that implements part of the paper carries a `PAPER_REF` constant naming the section and printed page it implements; the exceptions are the crate's own error taxonomy (`errors`) and the test-only modules (`field_legacy`, `test_support`).

The protocol, in this code's step order — already non-interactive through Fiat–Shamir transformation, so the prover sends once and the verifier decides. (The numbering is the crate's, and matches the paper's box except where noted): 1, the prover commits and sends before it sees any challenge, a commitment here being the vector form of a polynomial locked into one short value, **and the divergence starts here: the paper commits to the witness part, this crate commits to the whole vector**; 2–4, the verifier derives `τ` and `r_x`, fixing the first sum-check's parameters, `T₁ = 0`, `μ₁ = log m`, `l₁ = 3`; 5, the first sum-check reduces "the sum of `G_{io,τ}` over the cube is zero" to `G_{io,τ}(r_x)`; 6–7, the prover computes and sends `v_A, v_B, v_C`, and the verifier checks step 5's value against `(v_A v_B − v_C)·ẽq(r_x, τ)`; 8–10, the verifier draws `r_A, r_B, r_C` and then `r_y`, fixing the second sum-check's parameters, `T₂ = r_A v_A + r_B v_B + r_C v_C`, `l₂ = 2`, `μ₂ = log m`; 11, the second sum-check reduces that claim to `e_y`; 12–14, the prover reports `Z̃(r_y)` — the paper's protocol reports a different value at this point, pinned by the commitment scheme with a dot-product argument; 15, **the consequence of the divergence**; 16–17, the verifier computes `A, B, C` at `(r_x, r_y)` itself in `O(n)` and checks `e_y = (r_A v₁ + r_B v₂ + r_C v₃)·Z̃(r_y)`; 18, output 1. The paper's version is on printed page 20.

The proof is a struct of several segments, some of whose values are constrained — a sample count past the degree bound, a commitment length that disagrees with the layout, a non-canonical point, a round count that disagrees with `log m` — each rejection with its own error variant, and the proof's length is itself an acceptance criterion: too long or too short is refused. The fields: a `u32` round count, the commitment as one ristretto point per row, two lists of round messages (each carrying its own length, which must equal a fixed value), three claimed evaluations, `Z̃(r_y)`, and two evaluation proofs. Anything the verifier can compute is not sent — no challenges, and not the three values of `A, B, C` at `(r_x, r_y)`. Every rejection rule is readable, tested on its own, and has its own error variant.

Challenges come from `transcript.rs`: before any message it digests the statement and everything so far, and hands out challenges accordingly, so the prover cannot pick a challenge — it can only try many times and hope to hit the tiny probability.

The tests fall into five kinds, plus a fuzz package that is not one of them. The counts: 138 unit, 43 integration, plus one doc example, 182 in all; 178 run by default, and four carry `#[ignore]` because they are tools rather than checks. **The 182 excludes `benches/`**: `cargo test` does not compile them; `cargo bench` drives them; they carry six assertions of their own, and they sit in the same gate.

1. **Unit tests at the foot of each module (138).** Each source file ends with a `#[cfg(test)] mod tests` that tests only that file's own functions: the field arithmetic against dalek and against hand-computed answers, the polynomial tables against brute force, one case per rejection rule. The good part is locality — a failure names the file. The limit is that it sees one module and cannot see what goes wrong only when several steps are joined.
2. **The `tests/` directory (43).** Rust compiles each file as its own crate linking the library the way an outside user would, so it sees only what `lib.rs` exports — no private fields, and no internal functions of `src/`. It can therefore only walk the whole path from outside: build a circuit, prove, turn into bytes, read back, verify. The one exception is tooling: `test_support`, opened by a dev-dependency on the crate itself in `Cargo.toml` under the `test-helpers` feature, which does not exist in production builds.

   Worth singling out at this layer is `tests/redteam.rs` (17 tests, the largest file). Of the seventeen tests — seventeen simulated attackers — five build "legal bad things"; the other twelve defend against malformed input or malformed shapes (truncation, empty, one extra trailing byte, non-canonical scalars and points, a lying round count in the header, one sample too few or too many, a commitment of the wrong width, two round-message lists of different degrees), plus one sweep of 64 single-bit flips.

   Four of the five are algebraic transforms: values still canonical, widths and degrees unchanged, a shifted commitment still a valid commitment — no format check catches any of them; only the transcript binding and the equations themselves do. **Note: in what follows, "absorbed" means that the current message, together with its role tag and length, is fed into the transcript's hash state; every challenge drawn afterwards derives from that state, and therefore changes with what was absorbed before it (challenges already drawn are unaffected).**

   - `a_scaled_proof_is_rejected` (`tests/redteam.rs:210`) — everything multiplied by two: every sample of both round lists, `v_abc` and `v_z`, with the commitment untouched. Rejected at sum-check #1's final comparison, `ClaimMismatch`.
   - `a_shifted_commitment_is_rejected` (`:235`) — the same fixed point added to every row of the commitment: still one element per row, all canonical, width unchanged, so the "wrong width" check cannot see it. What stops it is that the commitment is absorbed first, so the challenge `r_x` derived from everything before it changes and the chain reaction ends in `ClaimMismatch`.
   - `the_two_evaluation_proofs_cannot_be_swapped` (`:262`) — the two evaluation proofs (`eval` and `public_eval`) exchanged: same shape, both parse. But the transcript still absorbs in a fixed order, so the first evaluation runs first and receives rounds built for the other claim: `CommitmentMismatch`.
   - `a_reordered_round_message_is_rejected` (`:278`) — two rounds swapped within one list: first `rounds_g[0] ↔ [1]`, then `rounds_m[0] ↔ [1]`. Every round of one list carries the same sample count (3 and 2), so the degree checks all pass. The round polynomials themselves are absorbed — one challenge drawn right after each round is absorbed (`src/protocol.rs:389`, `:424–425`) — only the round index is not: the labels are just `sc1`/`sc2`, shared by every round, and the sample stream carries no length prefix. So the swap is caught by neither parsing nor binding; it only moves every challenge, and the error surfaces in a downstream equation. What stops it is the final comparison — on the `rounds_g` side it breaks at #1's final comparison (`ClaimMismatch`); on the `rounds_m` side `r_y` moves and the `v_Z` evaluation fails first (`CommitmentMismatch`). The two are not the same error, because the two chains end differently: #1 ends at `g(r_x)`, computable from the public `A/B/C` and the claimed `v_abc`, so it breaks at an equation comparison; #2's polynomial is private, the verifier holds only the commitment, so the ending is the commitment's evaluation at `r_y` — the error surfaces there first.

   The special one tries one honest proof against another instance: the object is legal, the context is wrong.

   - `a_proof_does_not_transfer_to_another_instance` (`:166`) — another circuit of the same shape. The transcript binds the `shape`, the `io` and a matrix digest — not the matrices themselves, but `r1cs::matrices_digest`, a 32-byte SHA3-256 over the entries of A/B/C sorted by (row, column), stored in `Instance.digest` — so every challenge moves and `verify` refuses.

3. **`benches/` (two, and not pass/fail).** Plain programs that print a table: prover time, verifier time and proof bytes per size.
4. **Differential testing (`difftest/`, a separate crate).** The same circuit goes to this implementation and to the existing implementation of the same paper, [`microsoft/Spartan`](https://github.com/microsoft/Spartan), pinned at a commit; the two verdicts must agree, and the two are compared for time and proof size across sizes. `boundary.rs` adds edge-case comparisons; the README has the details.
5. **`test_support` (`src/test_support.rs`).** Not a test: the material the places above share. It builds a circuit and its witness for those tests and for other uses, brute force among them, which is how the evaluation functions are checked.

(Outside the five, two things that — because of my limited knowledge of other programming languages — were produced entirely by an AI agent and not reviewed by hand. `fuzz/` is a package: random bytes go in, and the one rule is that nothing but the honest proof may pass; it borrows item 5's material. `scripts/mutate.py` plants 38 one-line bugs, one at a time, and requires a test to go red on each — a check on the tests, not on the code.)

Together these five can only say that the implementation has not drifted from the theory; they cannot say that the protocol itself is sound. Soundness comes from the paper's theory; the tests only show that the code has not drifted from it without noticing.

Recorded cost at `m = 2^20` on one core: 38,820 bytes, prover about 3.8–4.0 s, verifier about 215–221 ms, with the commitment taking roughly three quarters of the prover's time. A reader can rerun it; different machines will differ considerably. The data provided here was obtained from tests conducted on a single CPU core of AMD Ryzen 7 9700X with 134GB RAM running on Windows 11.

The three sections below answer the opening's three questions, one at a time.

## 1. What the adversary controls, and what it might try

The general answer: a soundness definition has two components — the security guarantee, that a false claim is let through with negligible probability, and the threat model, the abilities granted to the adversary. Katz & Lindell’s *Introduction to Modern Cryptography* puts it this way: “we specify what we assume about the adversary’s abilities, but we do not assume anything about how it uses those abilities” — strategies cannot be enumerated, abilities can. Once the definition is written down, whether a proof system is sound has a standard against which to be judged.

**Directly controlled**: everything it can write itself. **Indirectly controlled**: what it does not write but can influence — where the honest verifier's input comes from, for instance. **Out of reach (at least, hard to control)**: what it cannot change. The class most easily forgotten is the indirect one. Here are examples of the three, from the viewpoint of this crate's `protocol::prove(inst, w)`.

One thing first: this crate is not deployed. Its present use is as an implementation and test of a paper's theory, which puts it in a different position from proof systems actually in use.

- **Directly controlled**: the arguments of `prove(inst, w)` — `inst` (the problem being proved) and `w` (the witness).
- **Indirectly controlled**: The variable `pp` produced during the run is fully determined by `inst`, an extension of what is directly controlled, not an independent channel of influence.
- **Out of reach (at least, hard to control)**: the verifier `verify(inst, proof)`'s verdict and the results it computes along the way, and the challenges it draws.

### What the adversary might try

The table lists paths an adversary has tried and got away with. 0xPARC's [`zk-bug-tracker`](https://github.com/0xPARC/zk-bug-tracker) which has collected 27 real, serious proof-system bugs and groups the defects into eight classes. 

| #   | Class                                          | Example defences in this crate                                                                                                                                                                                    |
| --- | ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Under-constrained Circuits                     | Every intermediate value is absorbed or compared before the next step: `absorb_statement` (`src/protocol.rs:359`), `absorb_round` (`:389`), `v_abc` absorbed before `r_abc` is drawn (`:545`), `absorb_dot_round` |
| 2   | Nondeterministic Circuits                      | Every challenge comes from the transcript and the prover is deterministic, so one instance yields exactly one proof                                                                                               |
| 3   | Arithmetic Over/Under Flows                    | Two checked operations in the parser: `1usize.checked_shl(s)` (`src/proof.rs:154`) and `count.checked_mul(…)` (`src/proof.rs:233`)                                                                                |
| 4   | Mismatching Bit Lengths                        | The sample length must match the preset (`src/sumcheck.rs:438–451`)                                                                                                                                               |
| 5   | Unused Public Inputs Optimized Out             | Does not apply: no compiler, and `io` is absorbed in `absorb_statement` first, so changing it fails                                                                                                               |
| 6   | Frozen Heart: Forging of Zero Knowledge Proofs | `absorb_statement` absorbs the statement (`src/protocol.rs:359`), the first step for both prover and verifier                                                                                                     |
| 7   | Trusted Setup Leak                             | Transparent; this weakness does not exist here                                                                                                                                                                    |
| 8   | Assigned but not Constrained                   | The constraint on the newly introduced variable `r_pub` (`src/protocol.rs:712`)                                                                                                                                   |

#### The crate's defence against the classes, seen from the tests

One thing to get straight: what stops an attacker is the production code's constraints and checks, not the test. A test only shows that the crate can refuse certain attacks.

- the five `#[should_panic]` cases in `src/r1cs.rs` (`:400`, `:521`, `:528`, `:535`, `:553`) — 1 and 4
- `every_truncation_is_an_error` (`tests/redteam.rs:55`), `an_empty_proof_is_an_error` (`:67`), `trailing_bytes_are_an_error` (`:72`) — 4
- `a_non_canonical_scalar_is_an_error` (`tests/redteam.rs:80`), `a_non_canonical_point_is_an_error` (`:303`) — 1
- `a_round_polynomial_with_too_few_samples_is_rejected` (`tests/redteam.rs:122`), `a_round_polynomial_with_too_many_samples_is_rejected` (`:132`), `a_commitment_of_the_wrong_width_is_rejected` (`:154`) — 4
- `the_two_round_lists_cannot_be_exchanged` (`tests/redteam.rs:142`) — 4 and 2
- `a_reordered_round_message_is_rejected` (`tests/redteam.rs:278`) — 2
- `a_single_flipped_bit_is_never_accepted` (`tests/redteam.rs:175`) — 1 and 2
- `a_scaled_proof_is_rejected` (`tests/redteam.rs:210`), `a_shifted_commitment_is_rejected` (`:235`), `the_two_evaluation_proofs_cannot_be_swapped` (`:262`) — 2
- `a_proof_does_not_transfer_to_another_instance` (`tests/redteam.rs:166`) — 6
- `tampered_round_polynomial_is_rejected` (`tests/tamper.rs:32`) — 2
- `oversized_round_polynomial_is_rejected` (`tests/tamper.rs:72`) — 4
- `tampered_commitment_is_rejected` (`tests/tamper.rs:42`) — 2 and 6
- `tampered_public_input_is_rejected` (`tests/tamper.rs:55`), `a_changed_declared_entry_is_refused` (`tests/public_block.rs:78`), `a_changed_padding_slot_is_refused` (`:63`) — 8
- `a_proof_does_not_transfer_to_a_circuit_that_differs_in_one_entry` (`tests/statement_binding.rs:21`) — 6
- `a_reordered_matrix_is_the_same_circuit` (`tests/statement_binding.rs:50`) — 6
- `a_lying_sum2_is_caught_by_the_final_comparison` (`tests/lying_prover.rs:16`) — 1 and 2
- `group::tests::generators_are_reproducible_and_distinct` (`src/group.rs:177`) — 1

Two classes are not in this list. Class 5: no compiler here optimises anything away (see row 5 above). Class 7: a transparent scheme has no trapdoor to leak.

Class 3 is not in the list either, because there is no test for it — but the production code does defend: `src/proof.rs:154`, `1usize.checked_shl(s)`, and `src/proof.rs:233`, `count.checked_mul(4 + expected * SCALAR_BYTES)`.

## 2. What has to be assumed, and what that assumption buys

The general answer: most soundness arguments cannot be unconditional and must rest on assumptions. Katz & Lindell’s *Introduction to Modern Cryptography* requires such assumptions to be “made explicit and mathematically precise”, and the lower-level the better, for three reasons: validation — only a precisely stated assumption can be studied and, potentially, refuted; comparison — a simple, low-level assumption (such as “discrete log is hard”) is more trustworthy than the self-referential “this construction is sound”; replacement — if the underlying component is broken, another component believed to satisfy the same assumption can be put in its place, and the structure of the argument stands.

Some proof systems need an assumption that a certain computation is hard in the field or group they work over — hard for a computer. The usual ones are discrete log (DLP), computational Diffie–Hellman (CDH), and factoring and so on. Their job is to use that hardness to keep an adversary from recovering something it would need.

For this crate's underlying theory the assumption is discrete-log hardness: solving one instance has to cost an adversary enormously. That is what makes it hard to find linear relations among the group elements Hyrax's generators form, and hence what makes the Hyrax commitment sound.

## 3. Where the argument is critical

The general answer: a soundness proof is always relative to the definition and the assumptions. Katz & Lindell’s *Introduction to Modern Cryptography*: “a proof of security is always relative to the definition being considered and the assumption(s) being used” — if the definition does not cover the adversary’s real abilities, or the assumption turns out false, the proof says nothing about reality. From this follows the criterion for where the argument is critical: remove each step one at a time and check whether soundness still holds — the criterion is this article’s own development; the book gives only the relativity.

For a proof system, the critical part is how it refuses a false claim with overwhelming probability — again with this crate and the paper behind it as the example.

Three places in the paper's own protocol carry soundness:

- **step 7** — after the first sum-check, the verifier compares the prover's claimed $e_x$ with the publicly computable $g(r_x)$ and refuses on a mismatch; Schwartz–Zippel lemma is what bounds the chance that a false claim slips through here.
- **steps 12–14** — the commitment scheme's evaluation argument: if the polynomial's value at a point cannot be shown to equal this round's claimed value $v$, refuse; the guarantee comes from the Hyrax commitment scheme and the discrete-log assumption.
- **steps 16–17** — after the second sum-check, as at step 7: the verifier compares its own computation with the prover's $e_y$ and refuses on inequality, again by Schwartz–Zippel lemma.
