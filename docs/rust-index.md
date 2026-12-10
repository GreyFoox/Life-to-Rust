# Rust 知识点索引

按知识点查讲义。这里列的是第一次集中讲解的位置。

| 知识点 | 讲义 | 用在哪 |
| --- | --- | --- |
| `struct` / `impl` | [第 1 讲](lec01-first-light.md) | 用一个类型表示粒子的坐标、速度和种类 |
| `f32` / 数值后缀 | [第 1 讲](lec01-first-light.md) | 表示小数坐标和速度，用 `1.0f32` 明确类型 |
| `for` 区间 / 下标 | [第 1 讲](lec01-first-light.md) | 逐像素写入 `Vec<u32>` |
| `Vec<T>` / `push` | [第 2 讲](lec02-swarm.md) | 保存 2,000 颗粒子 |
| `rand` / `SeedableRng` | [第 2 讲](lec02-swarm.md) | 生成可复现的随机初始状态 |
| `const` / 二维数组 | [第 3 讲](lec03-rules.md) | 定义不同颜色之间的作用规则 |
| `as` | [第 3 讲](lec03-rules.md) | 转换 `usize` 下标和 `f32` 坐标 |
| `rem_euclid` | [第 3 讲](lec03-rules.md) | 让越界的粒子从另一侧绕回 |
| `Option` / `if let` | [第 4 讲](lec04-mouse.md) | 处理鼠标可能不在窗口内的情况 |
| 元组 | [第 4 讲](lec04-mouse.md) | 一次返回 `(x, y)` |
| 闭包 | [第 4 讲](lec04-mouse.md) | 给 `retain` 和 `map` 传入操作 |
| 位运算 / `u32` 颜色 | [第 5 讲](lec05-visual.md) | 拆解和拼合 `0xRRGGBB` |
| `&mut [u32]` / `min` | [第 5 讲](lec05-visual.md) | 原地修改像素，限制颜色相加的上限 |
| `mod` / `use` / `pub(crate)` | [第 6 讲](lec06-refactor.md) | 拆分文件并限制可见性 |
| `Default` / `#[derive(Clone)]` | [第 6 讲](lec06-refactor.md) | 提供默认参数，复制模拟状态 |
| `&self` / `&mut self` / `clamp` | [第 6 讲](lec06-refactor.md) | 读写状态，把数值限制在合法区间 |
| `#[test]` / `assert!` | [第 6 讲](lec06-refactor.md) | 编写第一个自动化测试 |
| `enum` / `match` | [第 7 讲](lec07-tuning.md) | 用四个枚举变体表示四个滑块 |
| `#[derive(Clone, Copy, PartialEq)]` | [第 7 讲](lec07-tuning.md) | 让参数能复制、能比较 |
| `Option<Param>` | [第 7 讲](lec07-tuning.md) | 记住当前拖动的滑块 |
| `enumerate` / `into_iter` | [第 7 讲](lec07-tuning.md) | 生成并编号四块滑块 |
| 迭代器 `find` | [第 7 讲](lec07-tuning.md) | 找到鼠标下的滑块 |
| 3×5 点阵字体 | [第 7 讲](lec07-tuning.md) | 在面板上显示参数名和值 |
| `Instant` / `Duration` | [第 8 讲](lec08-concurrency.md) | 测量耗时，判断是否需要并发 |
| `thread::scope` / `'static` | [第 8 讲](lec08-concurrency.md) | 让线程借用栈上的数据 |
| `chunks_mut` / `move` | [第 8 讲](lec08-concurrency.md) | 把粒子分成互不重叠的块 |
| `mpsc::sync_channel` | [第 9 讲](lec09-pipeline.md) | 把模拟结果交给绘制线程 |
| `Arc` / `Mutex` | [第 9 讲](lec09-pipeline.md) | 讨论线程间如何共享只读配置 |
| `Drop` | [第 9 讲](lec09-pipeline.md) | 退出时关闭通道并等待线程结束 |
| 泛型 `R: Rng` / trait 约束 | [第 10 讲](lec10-config.md) | 在测试中传入固定的随机源 |
| `serde` 派生 | [第 10 讲](lec10-config.md) | 在 `Config` 和 JSON 之间转换 |
| 错误 `enum` / `?` / `From` | [第 10 讲](lec10-config.md) | 用一个类型表示读写和解析错误 |
| `trait` / `Box<dyn Trait>` | [第 11 讲](lec11-rules.md) | 让力的计算规则可以替换 |
| `macro_rules!` | [第 11 讲](lec11-rules.md) | 减少 `Param` 中重复的 `match` |
| `HashMap` | [第 12 讲](lec12-grid.md) | 按格子坐标给粒子分组 |
| 自定义 `Iterator` / `'a` | [第 12 讲](lec12-grid.md) | 用一个 `for` 遍历 9 个邻格 |
| `src/bin/` + `Instant` | [第 12 讲](lec12-grid.md) | 对比两种实现的耗时 |
| `#[cfg]` / Cargo features | [第 13 讲](lec13-wasm.md) | 让同一份代码分别在桌面和 WebAssembly 上运行 |
| `Rc` / `RefCell` | [第 13 讲](lec13-wasm.md) | 在单线程 wasm 回调里共享并修改 `App` |
| lib + bin / `pub use` | [第 14 讲](lec14-lib.md) | 将逻辑和窗口入口拆开 |
| 集成测试 / 文档测试 | [第 14 讲](lec14-lib.md) | 从 crate 外验证 API |
| `proptest` | [第 15 讲](lec15-fuzz.md) | 验证随机输入下的不变式 |
| `cargo-fuzz` | [第 15 讲](lec15-fuzz.md) | 用覆盖率引导的模糊测试查找崩溃 |

## 本教程之外的主题

- `async` / `await`、Tokio、Rayon 和无锁队列。线程练习用 `thread::scope` 和 `mpsc`。
- `unsafe`、FFI、自定义分配器和 `no_std`。项目是桌面应用，使用标准库。
- 过程宏及自定义派生宏。教程使用现成的派生宏，也用 `macro_rules!` 减少重复代码。
- GAT、HRTB 和 const generics。现有练习用基础类型系统就能完成。
- 网络、数据库、Web 服务、发布到 crates.io 和 Cargo workspace。参考实现是一个本地运行的 Cargo 包。
- SIMD、WebAssembly 多线程、原生 Android、四叉树和 BVH。性能练习围绕单线程网格展开。
- 命令行参数解析、动态库插件和热加载。配置使用 JSON，插件用 trait 表达。
