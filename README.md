# Life-to-Rust

![status: work in progress](https://img.shields.io/badge/status-work%20in%20progress-orange)

[![CI](https://github.com/GreyFoox/Life-to-Rust/actions/workflows/ci.yml/badge.svg)](https://github.com/GreyFoox/Life-to-Rust/actions/workflows/ci.yml)

一部从 Particle Life 出发的 Rust 教程：15 讲，一讲只加一个概念，加完立刻能在窗口里看到变化。

> **状态：施工中**。15 讲讲义已完成初稿；参考实现更新到 lec6，lec7–15 正在补。教程会持续修订。

## 缘起：GSE 与这门课

这个教程本身就是一次 GSE（Generative Software Engineering，生成式软件工程）思想的实践：把 AI 放进“提出—写作—review—验收”的循环，而不是让它一次性给出答案。

它受南京大学 jyy 老师《生成式软件工程》课程启发（[课程页面](https://jyywiki.cn/GSE/2026/)）：保留设计理由，让每一步都能被验收；用 [jj](https://jj-vcs.github.io/jj/) 管理版本也是从这门课学来的。

开发过程使用了 AI 辅助写作与代码 review。

## 这是一个教程

不是“一个项目附带教程”，而是教程本身：15 讲，从空目录开始，一讲只增加一处复杂度。

我自己在学 Rust 时没找到一套适合自己的教程：GitHub 上的教程大多停在语法，或者一上来就读成熟项目。这套教程反过来：在真实需求里引入语法和架构。

原则有两条：

- **fun-first**：先让画面动起来，再解释为什么；
- **first-principles**：每个结构都由具体痛点逼出来，不预先设计“完美架构”。

教程是主体，代码是讲义的产物。每一讲都有要思考的问题、要付的代价，以及一个能看见的 Reward。

这套方法不只适用于 Rust。配套的 skill 把“从项目学语言”的流程固化下来，目前还没完善，完善后会单独开源。

## 名字里的 Life-to-Rust

- **Life**：表面上是 Particle Life（粒子生命）；再往里，是“让程序活起来”——从一颗粒子，到一群会聚集、追逐的粒子。
- **to Rust**：从这个小世界出发，一路走到 Rust 的语言机制和工程习惯：所有权、trait、生命周期、并发、测试、wasm。
- 合起来：从一个活的模拟，走到 Rust。

## Particle Life 是什么

教程是核心，Particle Life 只是载体。

Particle Life 是一类极简的粒子模拟：每种颜色代表一类粒子，颜色之间有一套吸引/排斥规则。规则不复杂，但群体能表现出聚集、追逐、分裂等类似生命的行为。

选它，是因为它“看得见”：每加一条规则，窗口里的行为都会变。语法点不是孤立讲的，而是被这个世界的需求逼出来的。

## 适合谁

- 有编程基础，但 Rust 刚入门；
- 看语法书容易困，想从能跑的项目里学；
- 想观察一个小系统如何一步步演化，而不是一开始就设计完美架构。

不需要图形编程经验；需要能读简单的英文报错。

## 环境限制

本教程目前只支持 Linux 环境：作者在 Linux 上开发、运行和验证。macOS / Windows 没有测试过；窗口后端、系统依赖和 wasm 工具链都可能不同，能编译不代表能跑。

要求 Rust 1.85+（edition 2024）。Linux 需要 X11 或 Wayland 的开发库。

## 怎么学

从 [lec1：第一束光](docs/lec01-first-light.md) 开始，按顺序读。每讲结尾都有“本步实现”和验收标准；建议自己先敲一遍，再对照参考实现。

讲义里的命令假设你在自己的练习目录里从零创建 `particle-life` 项目。仓库里的 [`particle-life/`](particle-life/) 是我自己按这套讲义写出来的参考实现。

讲义用 [jj](https://jj-vcs.github.io/jj/) 演示版本管理；lec1 会讲安装和基本命令。

想直接跑参考实现：

```bash
cd particle-life
cargo run --release
```

- 按住左键：吸引粒子；
- 按住右键：排斥粒子；
- `Esc`：退出。

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## 教程

| 讲 | 主题 | Rust 知识点 | 代码 |
| :-- | :-- | :-- | :-- |
| [lec1](docs/lec01-first-light.md) | 第一束光：窗口、一颗粒子、四边环绕 | `struct`、`f32`、循环、`Vec<u32>` 下标 | ✅ |
| [lec2](docs/lec02-swarm.md) | 粒子成群：`Vec`、随机、两千颗 | `Vec<T>`、`for`、`&mut`、`rand` / seed | ✅ |
| [lec3](docs/lec03-rules.md) | 第一次“活”：颜色规则与相互作用 | 常量二维数组、嵌套循环、`as`、`rem_euclid` | ✅ |
| [lec4](docs/lec04-mouse.md) | 用手搅动粒子：鼠标输入 | `Option`、`if let`、元组、闭包 | ✅ |
| [lec5](docs/lec05-visual.md) | 让画面好看：拖尾与辉光 | 移位 / 位掩码、`u32` 颜色、`min` 饱和 | ✅ |
| [lec6](docs/lec06-refactor.md) | 从脚本到结构：MVC 与纯 `step` | `mod` / `use`、`pub(crate)`、`impl` / `Default` / `#[derive(Clone)]`、`&self`、`clamp`、`#[test]` | ✅ |
| [lec7](docs/lec07-tuning.md) | 带着滑块调参：配置外置与热调参 | `enum` / `match`、`Option<Param>`、`&mut Config`、`format!` | — |
| [lec8](docs/lec08-wasm.md) | 同一份代码跑进浏览器和手机：wasm | `#[cfg]`、crate features、wasm 目标、条件入口 | — |
| [lec9](docs/lec09-concurrency.md) | 先测量，再并发：线程与数据划分 | `Instant`、`'static` vs `'scope`、`thread::scope`、`chunks_mut`、`move` 闭包、`debug_assert!` | — |
| [lec10](docs/lec10-pipeline.md) | 把模拟和绘制分开：管线 | `mpsc::sync_channel`、`Arc`、`Drop`、线程退出 | — |
| [lec11](docs/lec11-config.md) | 把参数存下来：JSON 配置与版本迁移 | 泛型 `R: Rng`、trait 约束、`serde` 派生、错误 `enum` + `?` / `From` | — |
| [lec12](docs/lec12-rules.md) | 把力法则做成插件：trait 与宏 | `trait`、`Box<dyn Trait>`、静态 / 动态分发、`macro_rules!` | — |
| [lec13](docs/lec13-grid.md) | 空间网格与自定义迭代器：性能 | 自定义 `Iterator`、显式 `'a`、手写 benchmark | — |
| [lec14](docs/lec14-lib.md) | 拆成 lib + bin：包结构与测试 | lib / bin 拆分、`pub(crate)` 边界、集成测试、doc test、CI | — |
| [lec15](docs/lec15-fuzz.md) | 模糊测试：把输入打烂 | `proptest`、属性测试、`cargo-fuzz` | — |

参考实现按讲推进；讲义可以先读，代码后补。

## 语法索引

教程表按讲次排；这张表反过来，按语法点查讲次。同一个语法可能在多讲复用，这里标第一次系统讲它的地方。

| 语法点 | 讲 | 用来解决什么 |
| :-- | :-- | :-- |
| `struct` / `impl` | lec1 | 把坐标、速度、种类打包成一颗粒子 |
| `f32` / 数值后缀 | lec1 | 小数坐标与速度；`1.0f32` 消除类型歧义 |
| `for` 区间 / 下标 | lec1 | 逐像素写 `Vec<u32>` |
| `Vec<T>` / `push` | lec2 | 2,000 颗粒子的集合 |
| `rand` / `SeedableRng` | lec2 | 可复现的随机初始状态 |
| `const` / 二维数组 | lec3 | 颜色之间的规则表 |
| `as` | lec3 | `usize` 下标与 `f32` 坐标互转 |
| `rem_euclid` | lec3 | 越界后从另一侧绕回 |
| `Option` / `if let` | lec4 | 鼠标可能不在窗口里 |
| 元组 | lec4 | 一次返回 `(x, y)` |
| 闭包 | lec4 | 传给 `retain` / `map` |
| 位运算 / `u32` 颜色 | lec5 | 拆开、拼回 `0xRRGGBB` |
| `&mut [u32]` / `min` | lec5 | 原地改像素，加色不溢出 |
| `mod` / `use` / `pub(crate)` | lec6 | 拆文件，同时限制可见性 |
| `Default` / `#[derive(Clone)]` | lec6 | 默认参数；复制整个世界 |
| `&self` / `&mut self` / `clamp` | lec6 | 读写状态，把值压回合法区间 |
| `#[test]` / `assert!` | lec6 | 第一个自动化测试 |
| `enum` / `match` | lec7 | 四个滑块各对应一个变体 |
| `Option<Param>` | lec7 | 记住正在拖哪一个 |
| `format!` / `set_title` | lec7 | 标题实时显示参数 |
| `#[cfg]` / Cargo features | lec8 | 同一份代码分桌面与 wasm |
| `Instant` / `Duration` | lec9 | 先量耗时，再决定并发 |
| `thread::scope` / `'static` | lec9 | 让线程借用栈上的数据 |
| `chunks_mut` / `move` | lec9 | 把粒子切成互不重叠的块 |
| `mpsc::sync_channel` | lec10 | 模拟线程把帧交给绘制线程 |
| `Arc` / `Mutex` | lec10 | 多线程共享只读配置 |
| `Drop` | lec10 | 退出时关通道、join 线程 |
| 泛型 `R: Rng` / trait 约束 | lec11 | 测试时注入固定随机源 |
| `serde` 派生 | lec11 | `Config` 与 JSON 互转 |
| 错误 `enum` / `?` / `From` | lec11 | 把 IO、解析错误收成一个类型 |
| `trait` / `Box<dyn Trait>` | lec12 | 力法则做成可替换的插件 |
| `macro_rules!` | lec12 | 消掉 `Param` 的重复 `match` |
| `HashMap` | lec13 | 按格子坐标分组 |
| 自定义 `Iterator` / `'a` | lec13 | 9 个邻格写成一个 `for` |
| `src/bin/` + `Instant` | lec13 | 前后对比两种实现的耗时 |
| lib + bin / `pub use` | lec14 | 逻辑与窗口入口分开 |
| 集成测试 / doc test | lec14 | 从 crate 外验证 API |
| `proptest` | lec15 | 随机输入验证不变式 |
| `cargo-fuzz` | lec15 | 覆盖率引导找崩溃 |

## 参考实现

`particle-life/` 不是从别处拷来的成品，而是我自己按讲义从头写一遍的代码。

我既是教程的读者，也是教程的设计者：先以学习者的身份走一遍，卡住了就改讲义，走通了就留下代码。两边互相校验，所以教程里的步骤都是自己踩过的。

## 会碰到什么

- **Rust**：所有权与借用、`struct` / `enum` / `match`、`Option` / `Result`、迭代器与闭包、trait / 泛型 / 生命周期、线程与 channel、`serde`、wasm、`macro_rules!`、测试与模糊测试；
- **工程**：MVC、纯状态转移、依赖方向、增量重构、性能测量、配置迁移；
- **方法**：把大目标拆成可验收的小步，每一步都有可见结果。

## 没有覆盖的 Rust 主题

这个项目按需引入语法，下面这些刻意不碰——不是它们不重要，而是这里长不出真实需求。想继续深入，可以把它们当成下一站。

| 没覆盖 | 为什么 |
| :-- | :-- |
| `async` / `await`、tokio、rayon、无锁队列 | 项目没有 IO，并发只到 `thread::scope` 与 `mpsc` |
| `unsafe`、FFI、自定义分配器、`no_std` | 没有底层内存或嵌入式需求 |
| `Rc` / `RefCell`、多所有者共享 | 没有共享所有权场景，借用检查器够用 |
| 过程宏 / derive 宏 | 只用 `macro_rules!` 消除重复 |
| GAT、HRTB、const generics | 当前问题用不到更高级的类型系统 |
| 网络 / 数据库 / Web 服务、crates.io 发布、workspace | 单包、本地运行的项目 |
| SIMD、wasm 多线程、移动原生（APK）、四叉树 / BVH | 性能与平台不在主线 |
| CLI 参数解析、插件热加载（`.so`） | 配置走 JSON，插件是编译期 `trait` |

## 文件结构

```text
.
├── .github/workflows/ci.yml              # CI：测试、clippy、链接检查
├── docs/                                 # 讲义
│   ├── lec01-first-light.md
│   └── … lec15-fuzz.md
├── particle-life/                        # 参考实现
│   ├── src/
│   └── Cargo.toml
├── scripts/check_links.py                # 讲义相对链接检查
├── LICENSE                               # 代码许可（MIT）
└── README.md
```

## 路线图

- [x] 15 讲讲义初稿
- [x] 参考实现 lec1–6
- [ ] 参考实现 lec7–15
- [ ] 配套 skill 完善后开源
- [ ] 截图 / GIF

## 参与

项目还在早期，欢迎开 issue 指出讲义错误、讨论结构，或直接提 PR。如果你在 macOS / Windows 上试过，也欢迎补充结果。没有固定的贡献流程，把问题说清楚即可。

作者：[@GreyFoox](https://github.com/GreyFoox)

## 提交约定

提交信息用 [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/#summary)：`type(scope): summary`。

- `feat(lec7): add live tuning sliders`
- `fix(lec9): keep grid order stable`
- `refactor(lec6): split mvc`
- `docs: rewrite README`

常用类型：`feat` / `fix` / `refactor` / `docs` / `test` / `chore` / `ci`。一讲一个 commit；提交前跑 `cargo test` 和 `cargo clippy`。

## 许可

- 代码：MIT，见 [LICENSE](LICENSE)；
- 讲义：CC BY 4.0，见 [许可全文](https://creativecommons.org/licenses/by/4.0/)。

转载或改编讲义请保留作者署名和原文链接。
