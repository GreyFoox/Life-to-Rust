# lec3：第一次“活”

> 前置：lec2 已 commit；2,000 个彩色点在跑。  
> 本集目标：让粒子互相影响，长出结构。  
> 走法：每步只加一处，跑一次看变化；不先写大函数。

## 0. 这一集要做出什么？

### 这一集想证明什么？

- 结构不是设计出来的，是一点点试出来的；
- 每加一条规则，画面都会变；
- 先让它动，再让它好看。

### 现在手里有什么？

- 2,000 个粒子，随机位置/速度；
- 6 种颜色；
- 四边环绕；
- 每帧只做 `x += vx`；
- 还没有 `RULES`、`R_MAX`、`wrap_delta`；这一集从零加。

### 明确不做什么？

- 不抽 `World`；
- 不加 CLI / test / 空间哈希 / 并发。

### 怎么算通过？

- 粒子抱团/拉膜；
- `cargo run` 能看到结构；
- `jj commit`。

## 1. 为什么现在不会抱团？

每颗粒子只做 `x += vx`，从不看别人。要有结构，至少得让一颗粒子读到另一颗的位置，然后改自己的速度——这就是“互动”的全部起点。

## 2. 怎么让粒子互相影响？

### 2.1 怎么读一颗、改另一颗？

```rust
struct Item { x: f32 }

fn main() {
    let mut items = vec![Item { x: 0.0 }, Item { x: 10.0 }];
    let dx = items[1].x - items[0].x;
    items[0].x += dx * 0.1;
    println!("{}", items[0].x);
}
```

这段在做什么：

- `items[0]` / `items[1]` 按下标取元素；
- `dx` 是两颗的差；
- `items[0].x += ...` 只改第一颗，第二颗不动；
- 两个下标分开写，不会同时借整个 Vec。

### 2.2 两层循环怎么写？

```rust
fn main() {
    let xs = [10, 20, 30];
    for i in 0..xs.len() {
        for j in 0..xs.len() {
            if i != j {
                println!("{} -> {}", xs[i], xs[j]);
            }
        }
    }
}
```

这段在做什么：

- 外层 `i` 是“正在算的那颗”；
- 内层 `j` 是“邻居”；
- `i != j` 跳过自己；
- `0..len` 是下标范围。

### 2.3 本步怎么让所有粒子互相拉？

**本步实现**：

1. 在帧循环里、移动循环前，`let n = particles.len();`；
2. 写两层 `for i in 0..n` / `for j in 0..n`；
3. 跳过 `i == j`；
4. `let dx = particles[j].x - particles[i].x;`，`dy` 同理；
5. `particles[i].vx += dx * 0.00001;`，`vy` 同理；
6. `cargo run`。

**为什么不用迭代器？** `for p1 in &mut particles` 和 `for p2 in &particles` 会同时借整个 Vec；`for p1 in particles` 更糟，直接把 Vec 移走。下标每次只借一个元素，所以先用 `for i in 0..n`。比较的是下标 `i == j`，不是粒子本身；`p1 != p2` 会报 `E0369`，也不需要为了这个给 `Particle` 加 `PartialEq`。

**也别把 `&mut` 存起来。** `let p1 = &mut particles[i];` 会一直借到外层循环结束，内层再 `&mut particles[j]` 就是第二个可变借用，报 `E0499`。直接写下标 `particles[i]` / `particles[j]`，借用只活一条语句。

**也别按值取。** `let p1 = particles[i];` 会报 `E0507`（`Particle` 不是 `Copy`）；就算 `derive(Copy)`，`p1.vx += ...` 改的也是副本，原粒子不动。要读就 `particles[j].x`，要写就 `particles[i].vx`。

**预期结果**：所有粒子往中间塌，变成一个抖动的团。这是错的，但“互动”第一次生效了。

## 3. 怎么只让附近的有影响？

上一步不管多远都拉，所以全塌在一起。现在加两个限制：太远不算，越远越弱。

### 3.1 距离怎么算、怎么变弱？

```rust
fn main() {
    let (dx, dy) = (30.0f32, 40.0);
    let r = (dx * dx + dy * dy).sqrt();
    let f = 1.0 - r / 100.0;
    println!("{r} {f}");
}
```

这段在做什么：

- `sqrt` 开根号，得距离 `r = 50`；
- `1.0 - r / 100.0` 是线性衰减：r=0 时 1，r=100 时 0；
- 项目里 100 换成 `R_MAX`。

### 3.2 本步怎么加 R_MAX 和衰减？

**本步实现**：

1. 加 `const R_MAX: f32 = 80.0;`；
2. 加 `const FORCE: f32 = 0.01;`（先给一个，太大调小）；
3. 内层算 `let r2 = dx * dx + dy * dy;`；
4. 只处理 `r2 > 0.0 && r2 < R_MAX * R_MAX`；
5. `let r = r2.sqrt().max(1.0);`
6. `let f = (1.0 - r / R_MAX) / r;`
7. `particles[i].vx += dx * f * FORCE;`，`vy` 同理；
8. `cargo run`。

`/ r` 不是额外的力：`dx`、`dy` 带着距离长度，除 `r` 只留方向；不除的话，远处的箭头更长，力会被距离放大。

**预期结果**：不再是一个点，出现多个小团；团会漂、会抖。

## 4. 怎么让颜色决定行为？

现在所有颜色行为一样，抱成一团。让表决定谁吸谁。

### 4.1 二维表怎么按两个下标取值？

```rust
const GRID: [[i32; 3]; 2] = [
    [1, 2, 3],
    [4, 5, 6],
];

fn main() {
    let row = 1;
    let col = 2;
    println!("{}", GRID[row][col]);
}
```

这段在做什么：

- `[[i32; 3]; 2]` 是 2 行 3 列；
- `GRID[row]` 先取一行，`[col]` 再取该行；
- 下标必须是 `usize`；
- 行、列写反不会报错，但数不对。

### 4.2 本步怎么用 RULES？

**本步实现**：

表长这样，先直接用，跑起来再调：

```rust
const RULES: [[f32; 6]; 6] = [
    [ 0.8,  0.8,  0.5,  0.5, -0.3, -0.3],
    [ 0.8,  0.8,  0.5,  0.5, -0.3, -0.3],
    [-0.3, -0.3,  0.8,  0.8,  0.5,  0.5],
    [-0.3, -0.3,  0.8,  0.8,  0.5,  0.5],
    [ 0.5,  0.5, -0.3, -0.3,  0.8,  0.8],
    [ 0.5,  0.5, -0.3, -0.3,  0.8,  0.8],
];
```

这张表分三对：0–1、2–3、4–5。

- 同对 `+0.8`：抱团；
- 追下一对 `+0.5`：0/1 追 2/3，2/3 追 4/5，4/5 追 0/1；
- 躲上一对 `-0.3`。

行是 i 的颜色，列是 j 的颜色（0..6 对应 `COLORS` 的顺序）；正吸、负斥。

1. 在 `COLORS` 后面加这张表；
2. 把第 3 步的 `f` 换成：
   `let f = RULES[particles[i].kind][particles[j].kind] * (1.0 - r / R_MAX) / r;`
3. `cargo run`。

负的表值会把方向翻过来，所以是排斥。

**预期结果**：三个双色团互相追/躲（红+琥珀、翠绿+天蓝、紫+粉），绕圈跑，不会停在一个静态点。

## 5. 怎么处理世界的边缘？

左右、上下是接上的。现在粒子在边缘会把对面的粒子当成“很远”，力朝反方向。

### 5.1 负数怎么取余？

```rust
fn main() {
    let d: f32 = -13.0;
    let size: f32 = 10.0;
    println!("{}", d.rem_euclid(size));
}
```

这段在做什么：

- `-13.0.rem_euclid(10.0)` 得 `7`，不是 `-3`；
- 结果总在 `[0, size)`；
- 项目里用它先把差值折回一圈。

### 5.2 本步怎么用 wrap_delta 包住 dx/dy？

**本步实现**：

1. 写 `fn wrap_delta(d: f32, lap: f32) -> f32`：先把差值 `rem_euclid(lap)` 折进 `[0, lap)`，过半圈再减 `lap`；
2. `dx = wrap_delta(particles[j].x - particles[i].x, WIDTH as f32)`；
3. `dy = wrap_delta(particles[j].y - particles[i].y, HEIGHT as f32)`；
4. `cargo run`。

**预期结果**：右边的团和左边的团能接上；边缘不再有“看不见的墙”。

## 6. 怎么让运动稳定？

现在速度只增不减，团会抖、会飞。

### 6.1 怎么让速度每帧衰减？

```rust
struct Item { x: f32 }

fn main() {
    let mut items = vec![Item { x: 0.0 }, Item { x: 1.0 }];
    for item in &mut items {
        item.x *= 0.5;
    }
    println!("{}", items[1].x);
}
```

这段在做什么：

- `&mut items` 拿可改的引用；
- `item.x *= 0.5` 每帧乘一次衰减；
- 项目里 0.5 换成 `FRICTION`（0.96–0.99）。

### 6.2 本步怎么加 FRICTION？

**本步实现**：

1. 加 `const FRICTION: f32 = 0.98;`；
2. 在移动循环里、位置更新前：`p.vx *= FRICTION; p.vy *= FRICTION;`；
3. `cargo run`。

**预期结果**：抖动消失，三个团还在互相追，不会停。

## 7. 怎么调参、提交？

### 7.1 调参先动哪个数？

- 全散开：`FORCE` 调大，或 `R_MAX` 调大；
- 全塌成一团：`FORCE` 调小，或 `FRICTION` 调大；
- 太慢：`FRICTION` 调小；
- 抖：`FORCE` 调小。

一次只改一个数，跑 10 秒再判断。

### 7.2 怎么提交？

```bash
cargo fmt
cargo clippy
cargo run
jj status
jj diff
jj commit -m "feat(lec3): add particle rules"
jj log
```

**Commit checklist**

- [ ] `cargo fmt` 没有留下格式问题
- [ ] `cargo clippy` 没有未解释的警告
- [ ] `cargo run` 能看到抱团/结构
- [ ] `jj diff` 只包含 `src/main.rs`（这集不该动 `Cargo.toml` / `Cargo.lock`）
- [ ] `target/` 不在 diff 里
- [ ] `jj commit -m "feat(lec3): add particle rules"`
- [ ] `jj log` 能看到 `feat(lec3)`
- [ ] 写错了：`jj describe @- -m "..."` 或 `jj undo`

**Reward**：`jj log` 里出现 `feat(lec3)`，`@` 变成新的空 commit。

## 8. 什么时候算完成？

- [ ] 两层循环已加；
- [ ] `R_MAX` 外的邻居被跳过；
- [ ] 6×6 `RULES` 已用上；
- [ ] 环形最短距离 `wrap_delta` 已用上；
- [ ] `FRICTION` 已加；
- [ ] 粒子开始抱团/拉膜；
- [ ] 没有 panic；
- [ ] `jj log` 能看到 `feat(lec3)`；
- [ ] 已 commit。

## 9. 现在到哪了？

- 力循环 + 移动循环都在 `main` 里；
- 排序：先算力（只改速度），再移动（只改位置）；
- 还没有 `World` / CLI / test；lec6 再拆。

## 10. 下一集会遇到什么？

鼠标：左键吸引，右键排斥，滚轮生成/擦除。第一次能用手搅动粒子宇宙。
