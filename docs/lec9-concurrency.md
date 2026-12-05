# lec9：先测量，再并发

> 前置：lec7 的 `2.2`（`Config` 外置）已完成；lec8 可选，不挡本集。  
> 本集目标：量出单帧物理耗时；用 `thread::scope` 并行；报告加速比；wasm 走单线程。  
> 代码量：约 120 行。

## 0. 这一集要证明什么？

### 能证明什么？

- 优化之前先有数字，不是“感觉卡”；
- 借用检查器能表达“每个线程只改自己那一块”；
- 并行不保证更快，得用加速比说话。

### 明确不做什么？

- 不改算法（空间网格在 lec13）；
- 不上线程池、不上 `rayon`；
- wasm 不并行（没有 `SharedArrayBuffer`）。

### 怎么算通过？

- 终端打印出单帧物理耗时（毫秒）；
- 多线程版和单线程版结果**逐位相同**；
- 4 核机器上加速比 > 1；
- 每次提交都有 fmt / clippy / test 三条门禁；
- 跑 1000 帧后状态满足不变式（坐标有限、在界内、`kind` 合法）；
- `cargo test` 绿；
- `jj commit`。

## 1. 怎么测一段代码的耗时？

### 1.1 怎么用 `Instant` 取时间差？

```rust
use std::time::Instant;

fn main() {
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..10_000_000u64 {
        sum += i;
    }
    let elapsed = start.elapsed();
    println!("{} ms, sum = {}", elapsed.as_millis(), sum);
}
```

这段在做什么：

- `Instant::now()` 取一个时间点；
- `.elapsed()` 返回 `Duration`，表示“从那一刻到现在”；
- `as_millis()` 转成整数毫秒；要小数就用 `as_secs_f64() * 1000.0`；
- 第一次测量有冷启动（缓存、页表），多跑几轮取平均。

### 1.2 本步怎么在 `App` 里量物理？

**本步实现**：

1. `run` 的循环里，`step` 前后各取一次 `Instant`；
2. 把耗时累加，每 60 帧打印一次平均值（毫秒）和粒子数；
3. 分别跑 `count = 2000` 和 `count = 5000`，把数字记下来——后面算加速比要用；
4. 只测 `step`，不要把 `draw_world` 算进去。

**预期结果**：终端每秒钟打印一行 `physics 3.20 ms (2000 particles)` 之类。

## 2. 为什么线程不能借栈上的数据？

`std::thread::spawn` 要求闭包是 `'static`：新线程可能活得比函数长，函数返回后栈就没了，借用就悬空。

`std::thread::scope` 换了个约束：它保证作用域结束前所有线程都 `join`，所以可以借**栈上**的数据。闭包拿到的是 `'scope`，不是 `'static`。

### 2.1 怎么让线程借用局部变量？

```rust
use std::thread;

fn main() {
    let xs = vec![1, 2, 3, 4];
    let sum = thread::scope(|s| {
        let handle = s.spawn(|| xs.iter().sum::<i32>());
        handle.join().unwrap()
    });
    println!("{sum}");
}
```

输出：

```text
10
```

这段在做什么：

- `scope(|s| ...)` 的返回值就是闭包的返回值；
- `s.spawn(...)` 借用了 `xs`，这是 `spawn` 做不到的（会报 `E0597`）；
- `join()` 拿线程返回值；`scope` 结束时还会兜底 `join` 剩下没 join 的；
- `handle.join().unwrap()` 里 `unwrap` 是因为线程可能 panic。

### 2.2 本步怎么把力计算拆出去？

**本步实现**：

1. 申请 `let mut acc = vec![(0.0f32, 0.0f32); n];`，长度和粒子数一样；
2. 用 `std::thread::scope`，把 `acc.chunks_mut(chunk)` 分给若干线程；
3. 每个线程遍历自己这段里的 `i`，内层照旧遍历所有 `j`，把受力累加进 `acc[i]`；
4. 所有线程结束后，再串行把 `acc` 加到 `vx` / `vy`、乘摩擦、做环绕；
5. 线程数先写死 4，粒子数小于 512 时直接走串行，避免线程开销倒挂。

**预期结果**：画面不变；`physics` 打印的耗时下降（具体多少看机器）。

## 3. 怎么切“互不重叠”的块？

### 3.1 `chunks_mut` 返回什么？

```rust
fn main() {
    let mut xs = [0u32; 8];
    for (k, chunk) in xs.chunks_mut(3).enumerate() {
        for (i, v) in chunk.iter_mut().enumerate() {
            *v = (k * 3 + i) as u32;
        }
    }
    println!("{xs:?}");
}
```

输出：

```text
[0, 1, 2, 3, 4, 5, 6, 7]
```

这段在做什么：

- `chunks_mut(3)` 把切片切成 `&mut [T]` 的若干段，最后一段可以短一点；
- 每段是**互不重叠**的可变借用，所以可以同时分给多个线程；
- `enumerate()` 给出段号和段本身；`k * 3 + i` 还原出全局下标；
- 如果两个线程拿同一个下标，编译器会拒绝——这正是借用检查器在并发里最值钱的地方。

### 3.2 本步怎么把 `chunks_mut` 用进 `step`？

**本步实现**：

1. `let chunk = (n + threads - 1) / threads;`，向上取整，保证每段不空转；
2. `thread::scope(|s| { for (k, out) in acc.chunks_mut(chunk).enumerate() { s.spawn(move || { ... }); } });`
3. 闭包用 `move` 搬走 `k`（`usize`）和 `out`（`&mut [(f32, f32)]`）；`particles` / 配置这些用 `&` 借用；
4. 内层循环里把 `particles[j]` 的坐标读出来，算完写 `out[i]`；
5. 作用域结束后 `acc` 已经填好，串行更新速度。

**预期结果**：`cargo run` 画面一致，`physics` 耗时下降；`cargo test` 仍绿。

## 4. 怎么让 wasm 还是单线程？

wasm 没有系统线程，代码里要用 `cfg` 分叉：

**本步实现**：

1. 抽一个 `fn physics(world: &World, config: &Config, acc: &mut [(f32, f32)])`；
2. `#[cfg(not(target_arch = "wasm32"))]` 版本用 `thread::scope`；
3. `#[cfg(target_arch = "wasm32")]` 版本就是一个普通 `for` 循环；
4. `step` 里调用同名函数，编译器按目标选版本；
5. 浏览器里 `physics` 打印仍会出现，只是数字更大。

**预期结果**：桌面多线程、浏览器单线程，两边都能跑。

## 5. 加速比怎么算、怎么解释？

- 加速比 `S = T1 / Tn`，`T1` 是单线程耗时，`Tn` 是 n 线程；
- 理想是 n，实际上受同步、内存带宽、串行部分限制（Amdahl 定律）；
- 2000 个粒子时线程开销占比高，可能只有 1.5–2 倍；把 `count` 调到 5000 再看，比例会好一些；
- **结果必须一致**：因为每个 `i` 的累加顺序没变（还是按 `j` 递增），多线程和单线程的浮点结果应当**逐位相同**。测试里可以直接 `assert_eq!` 比较前后位置。

**本步实现**：

1. 在测试里用同一个 seed 跑 10 帧，记录位置；
2. 把线程数设成 1 再跑一遍，比较所有粒子坐标；
3. 如果不等，先查是不是把 `acc` 的写回顺序改了。

## 6. 怎么让每次提交都过质量门？

### 6.1 为什么门禁要早，而不是最后一集？

质量门晚一天，坏代码就多待一天。`fmt` / `clippy` / `test` 是最便宜的三条：它们不保证对，但能挡住“格式混乱、常见坑、测试挂了还提交”。

这一集就上，后面每集都过。

### 6.2 本步怎么加第一条 CI？

**本步实现**：

1. 新建 `.github/workflows/ci.yml`：

```yaml
name: ci
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test
```

2. 本地先把三条命令跑一遍：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`；
3. 有历史警告先修掉，`-D warnings` 不接受“以后再说”；
4. 推送一次，确认 CI 绿。

**预期结果**：CI 页面三条全绿；之后每次提交都跑。

## 7. 怎么用不变式守住状态？

### 7.1 `debug_assert!` 什么时候生效？

```rust
fn average(xs: &[f32]) -> f32 {
    debug_assert!(!xs.is_empty(), "空切片没有平均值");
    xs.iter().sum::<f32>() / xs.len() as f32
}

fn main() {
    println!("{}", average(&[1.0, 2.0, 3.0]));
}
```

输出：

```text
2
```

这段在做什么：

- `debug_assert!` 只在 debug 构建里检查，release 里整条语句被优化掉，零成本；
- 第二个参数是失败时的信息；
- 它表达的是“这个函数的前提”，写下来比口头约定强；
- 测试默认跑 debug，所以测试能抓到；发布版不会因为断言崩掉。

### 7.2 本步加哪些不变式？

**本步实现**：

1. `step` 返回前遍历粒子，`debug_assert!` 三条：`x` / `y` 有限且在 `[0, width)` / `[0, height)`；`kind < config.colors.len()`；`vx` / `vy` 有限；
2. 写测试：随机 1000 个粒子、跑 1000 帧，每帧后检查同样的三条；
3. 再加一个“坏输入”测试：把某个粒子 `x` 设为 `f32::NAN`，确认断言会触发（`#[should_panic]`）；
4. `cargo test` 用 debug 构建跑，不要在 release 下测断言。

**预期结果**：正常跑不触发；人为注入 `NaN` 或越界时立刻失败。

## 8. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "perf(lec9): parallelize physics with scoped threads"
jj log
```

**Commit checklist**

- [ ] 终端能打印单帧物理耗时
- [ ] 多线程与单线程结果一致
- [ ] 加速比记录在 commit message 或 `progress.md`
- [ ] `cargo test` 通过
- [ ] `jj commit -m "perf(lec9): parallelize physics with scoped threads"`

**Reward**：`physics` 那行数字明显变小，`jj log` 出现 `perf(lec9)`。

## 9. 下一集会遇到什么？

物理快了，但绘制还卡在同一根线程上：下一集把模拟放进独立线程，用 `mpsc` 把每帧的 `World` 传给渲染线程，顺便讲 `Arc`、`Mutex` 和线程退出。
