# lec12：空间网格与自定义迭代器

> 前置：lec8 的并发、lec11 的法则插件都已 commit。  
> 本集目标：把 O(n²) 的两两比较换成网格邻居查询；用自定义 `Iterator` 遍历邻域；用 benchmark 证明收益。  
> 代码量：约 150 行。

## 0. 这一集要证明什么？

### 能证明什么？

- 复杂度比线程数更值钱：O(n²) → O(n·k)；
- 自定义迭代器可以把“9 个格子的拼接”藏成一个 `for`；
- 优化要有前后对比，不能只说“感觉快了”。

### 明确不做什么？

- 不做空间哈希的并发版（先单线程网格，再谈并行）；
- 不做 SIMD；
- 不换成四叉树 / BVH（网格够用）。

### 怎么算通过？

- `count = 20000` 能跑起来（或至少 `5000` 明显快于暴力版）；
- 网格版与暴力版结果在 `1e-4` 误差内一致；
- benchmark 有前后数字；
- `cargo test` 绿；
- `jj commit`。

## 1. 为什么 O(n²) 到头了？

2000 个粒子：每帧约 `2000² = 4×10⁶` 次距离计算，60 帧就是 `2.4×10⁸` 次/秒。

20000 个粒子：`4×10⁸` 次/帧，直接差两个数量级。线程只能把这个数除以核数，算法不变，迟早撞墙。

网格把“和所有人比”换成“和附近 9 个格子里的比”：每个粒子只和常数个邻居比，总复杂度回到 O(n)。

## 2. 怎么把空间切成格子？

### 2.1 `HashMap` 怎么按坐标分组？

```rust
use std::collections::HashMap;

fn main() {
    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();

    grid.entry((0, 0)).or_default().push(1);
    grid.entry((0, 0)).or_default().push(2);
    grid.entry((1, 0)).or_default().push(3);

    println!("{:?}", grid[&(0, 0)]);
    println!("{}", grid.len());
}
```

输出：

```text
[1, 2]
2
```

这段在做什么：

- 键是格子坐标 `(i32, i32)`，值是这个格子里的粒子下标；
- `entry(key)` 拿到“这一格”，不存在就占位；
- `or_default()` 在空位上放 `Vec::new()`，再 `push`；
- 查一格是 O(1) 平均；查 9 格就是常数。

### 2.2 本步怎么建网格、怎么查邻居？

**本步实现**：

1. 格子边长取 `r_max`（保证一个粒子的作用半径最多跨到相邻格）；
2. 每帧先 `grid.clear()`，再对每个粒子算 `(x / cell) as i32, (y / cell) as i32`，`entry(...).or_default().push(i)`；
3. 对每个粒子 `i`，算它所在格，遍历周围 3×3 共 9 个格；
4. 每个邻格里取出所有 `j`，跳过 `i == j`，照旧算 `wrap_delta` / 力；
5. 环绕边界要按格子取模，不能只在坐标上 `rem_euclid`，否则跨边界的邻居会漏。

**预期结果**：画面一致（误差范围内）；`count` 调大后不再卡死。

## 3. 怎么把“9 个格子”写成一个 `for`？

### 3.1 怎么实现自己的 `Iterator`？

```rust
struct Countdown<'a> {
    name: &'a str,
    left: u32,
}

impl<'a> Iterator for Countdown<'a> {
    type Item = (&'a str, u32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some((self.name, self.left + 1))
    }
}

fn main() {
    let c = Countdown { name: "tick", left: 3 };
    for (name, n) in c {
        println!("{name} {n}");
    }
}
```

输出：

```text
tick 3
tick 2
tick 1
```

这段在做什么：

- `impl<'a> Iterator for Countdown<'a>` 声明“这个类型能迭代”；
- `type Item = (&'a str, u32)` 是每次 `next()` 返回的类型；`'a` 不写就编译不过；
- `next()` 返回 `Some` 继续、`None` 停止；
- `for` 循环会自动调 `next()`，不需要手写。

### 3.2 本步怎么用迭代器遍历邻域？

**本步实现**：

1. 定义 `struct Neighborhood<'a>`：持 `&'a HashMap<(i32, i32), Vec<usize>>`、9 个格子坐标、当前格号、格内下标；
2. `impl<'a> Iterator for Neighborhood<'a> { type Item = usize; }`；
3. `next()` 跳过空格，返回粒子下标；
4. `step` 里写 `for j in Neighborhood::new(&grid, cell)`，不再手写三重循环；
5. 迭代器内部只读，不需要 `mut` 借用网格。

**预期结果**：代码短一截，行为不变；`cargo test` 绿。

## 4. 怎么证明网格更快？

### 4.1 怎么用 `Instant` 做一次前后对比？

```rust
use std::time::Instant;

fn work(n: u64) -> u64 {
    (0..n).map(|i| i * 2).sum()
}

fn main() {
    for n in [1_000_000, 4_000_000] {
        let t = Instant::now();
        let s = work(n);
        println!("n={n} {:?} sum={s}", t.elapsed());
    }
}
```

这段在做什么：

- 同一段代码跑两个规模，看耗时怎么涨；
- 规模翻 4 倍、耗时也翻 4 倍 → 线性；翻 16 倍 → 平方；
- 这就是“复杂度”的实测方式，不需要复杂工具。

### 4.2 本步怎么对比暴力版和网格版？

**本步实现**：

1. 在 `model.rs` 里保留一份 `forces_bruteforce`，仅 `#[cfg(test)]` 或 feature 下编译；
2. 写一个 `src/bin/bench.rs`：分别用两种实现跑 2000 / 5000 / 20000 粒子，各测 10 帧取平均；
3. 打印表格：`n | brute ms | grid ms | speedup`；
4. 把数字写进 commit message 或 `progress.md`。

**预期结果**：20000 粒子时网格版比暴力版快一个数量级以上。

## 5. 怎么保证网格没有改变物理？

**本步实现**：

1. 差分测试放在 `model.rs` 的 `#[cfg(test)] mod tests` 里——**不要放 `tests/`**：暴力版是 `#[cfg(test)]` 编译的，集成测试是另一个 crate，看不见它；
2. 固定 seed，建两个 `World`：一个走网格、一个走暴力，各跑 100 帧；
3. 逐粒子比较坐标，容差 `1e-4`（加法顺序变了，不能要求逐位相等）；
4. 再比较速度的均值，确认不是坐标刚好抵消；
5. 这条测试不是“人工比一次”，而是每次 `cargo test` 都跑——网格改坏了，它立刻报警。

**预期结果**：`cargo test` 里有差分测试；容差内通过；改成错误的邻域会失败。

## 6. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
cargo run --bin bench
jj status
jj diff
jj commit -m "perf(lec12): spatial grid for neighbor search"
jj log
```

**Commit checklist**

- [ ] 网格版与暴力版误差在 `1e-4` 内
- [ ] benchmark 有前后数字
- [ ] `count = 20000` 不卡死
- [ ] `cargo test` 通过
- [ ] `jj commit -m "perf(lec12): spatial grid for neighbor search"`

**Reward**：终端里 `grid` 那列比 `brute` 小一个量级；粒子数可以往前推一个数量级。

## 7. 下一集会遇到什么？

单线程网格让浏览器也有机会跑满：下一集把同一份代码编成 wasm，处理平台 `cfg`、`Rc`/`RefCell` 帧回调和手机触屏；再下一集才把项目拆成 `lib` + `bin`，补集成测试、文档测试和 CI。
