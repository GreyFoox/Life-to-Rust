# lec2：粒子成群

> 前置：lec1 已 commit。  
> 本集目标：2,000 个彩色点同时漂移；第一次用 `Vec`；先跑起来，不急着拆。  
> 代码量：约 80 行。

## 0. 这一集要做出什么？

### 这一集想证明什么？

- 一颗粒子能跑，一列粒子也能；
- 2,000 个粒子不能靠 2,000 个变量；
- 先让画面动起来，架构留到 lec6。

### 已经定了什么？

- 2,000 颗粒子；
- 固定 seed 的随机位置/速度；
- 6 种颜色；
- 2×2 方块，深色背景，60fps；
- 四边环绕。

### 明确不做什么？

- 不抽 `World`；
- 不抽 view 辅助结构；
- 不加 CLI；
- 不加 test；
- 不加规则/力。

### 怎么算通过？

- `cargo run` 看到 2,000 个彩色点在飘；
- `jj commit`。

## 1. 为什么一颗粒子不够？

一颗粒子只有一个 `position`。2,000 个就需要 2,000 个变量，更新和绘制都要复制 2,000 次。

痛点：

- 同样的字段重复；
- 同样的更新重复；
- 同样的绘制重复。

先用 `Vec` 解决“重复的字段”。这一集只做这一件事；`World` / `draw_world` / CLI / test 都留到 lec6。

## 2. 怎么把一颗粒子变成一列粒子？

一个 `Vec<T>` 怎么创建、追加、遍历修改？

```rust
struct Item {
    value: f32,
}

fn main() {
    let mut items = Vec::new();
    for i in 0..3 {
        items.push(Item { value: i as f32 });
    }

    for item in &mut items {
        item.value += 1.0;
    }

    for item in &items {
        println!("{}", item.value);
    }
}
```

这段在做什么：

- `Vec::new()` 创建空数组；
- `push` 追加元素；
- `&mut items` 遍历并修改；
- `&items` 只读遍历。

### 2.1 怎么先让 2,000 个点出现？

一个固定 seed 的随机数怎么生成？

```rust
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

fn main() {
    let mut rng = StdRng::seed_from_u64(0x1234_5678);

    for _ in 0..3 {
        let x: f32 = rng.random_range(0.0..1.0);
        println!("{x}");
    }
}
```

这段在做什么：

- `StdRng` 是标准随机数生成器；
- `seed_from_u64` 固定种子：每次运行序列一样，方便调试；
- `Rng` trait 提供 `random_range`；
- `0.0..1.0` 是范围，结果是 `[0, 1)` 的 `f32`。

**本步实现**：

1. `Cargo.toml` 的 `[dependencies]` 加 `rand = "0.9"`；
2. `Particle` 保留 `x` / `y` / `vx` / `vy`；
3. 用 `Vec::new()` + `for _ in 0..2000` + `push` 生成 2,000 个粒子；
4. `x` / `y` 用 `rng.random_range(0.0..WIDTH as f32)` / `HEIGHT`；
5. `vx` / `vy` 用 `rng.random_range(-1.0..1.0)`；
6. 更新用 `for p in &mut particles`；
7. 绘制用 `for p in &particles`；
8. 打印 `particles.len()`。

**预期结果**：2,000 个青色点在飘，四边环绕；终端打印 `particles: 2000`。

### 2.2 怎么让不同粒子有不同颜色？

一组固定颜色怎么按索引取？

```rust
const COLORS: [u32; 3] = [0xFF0000, 0x00FF00, 0x0000FF];

fn main() {
    for i in 0..6 {
        println!("{:06X}", COLORS[i % COLORS.len()]);
    }
}
```

这段在做什么：

- `[u32; 3]` 是定长数组；
- `COLORS[i]` 按下标取颜色；
- `i % COLORS.len()` 让下标循环落在 `0..3`。

深色背景上可直接用这组（Tailwind 400）：

```rust
const COLORS: [u32; 6] = [
    0xF87171, // red
    0xFBBF24, // amber
    0x34D399, // emerald
    0x38BDF8, // sky
    0xA78BFA, // violet
    0xF472B6, // pink
];
```

**本步实现**：

1. `Particle` 加 `kind: usize`；
2. 生成时 `kind: i % COLORS.len()`；
3. `draw_particle` 里用 `COLORS[p.kind]` 写像素。

**预期结果**：2,000 个彩色点在飘，四边环绕。

## 3. 为什么只动一颗？

一帧只跑一次窗口循环；帧内先更新所有粒子，再画所有粒子。

```rust
while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
    buffer.fill(0x101018);

    for p in &mut particles {
        p.x = (p.x + p.vx).rem_euclid(WIDTH as f32);
        p.y = (p.y + p.vy).rem_euclid(HEIGHT as f32);
    }

    for p in &particles {
        draw_particle(&mut buffer, p);
    }

    window
        .update_with_buffer(&buffer, WIDTH, HEIGHT)
        .expect("failed to update window");
}
```

这段在做什么：

- `while` 在最外层：一帧一次；
- 第一个 `for` 更新全部；
- 第二个 `for` 绘制全部；
- `buffer.fill` 在帧内、粒子循环外：每帧清一次；
- 不要在 `for p` 里面再套 `while`，否则只会动第一颗。

`draw_particle` 先继续读全局 `WIDTH` / `HEIGHT`；这样能跑，但有点硬编码。lec6 再把它参数化。

**预期结果**：2,000 个彩色点同时漂移、四边环绕。

## 4. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "feat(lec2): add particle swarm"
jj log
```

Commit message 规范：[Conventional Commits](https://www.conventionalcommits.org/)。

**Commit checklist**

- [ ] `cargo fmt` 没有留下格式问题
- [ ] `cargo clippy` 没有未解释的警告
- [ ] `cargo test` 通过（现在 0 tests；lec6 加第一个）
- [ ] `cargo run` 能看到 2,000 个彩色点
- [ ] `jj diff` 只包含 `Cargo.toml` / `Cargo.lock` / `src/main.rs`
- [ ] `target/` 不在 diff 里
- [ ] `jj commit -m "feat(lec2): add particle swarm"`
- [ ] `jj log` 能看到 `feat(lec2)`
- [ ] message 符合 Conventional Commits 的 `<type>(<scope>): <description>`
- [ ] 写错了：`jj describe @- -m "..."` 或 `jj undo`

> `Cargo.lock` 是二进制项目要提交的；`target/` 不提交。

**Reward**：`jj log` 里出现 `feat(lec2)`，`@` 变成新的空 commit。

## 5. 什么时候算完成？

- [ ] `cargo run` 能看到 2,000 个彩色点在动
- [ ] 四边都能环绕，没有 panic
- [ ] `Esc` 能退出
- [ ] 没有残影（每帧都 `buffer.fill`）
- [ ] `cargo fmt` 后 `cargo run` 仍正常
- [ ] `cargo clippy` 没有未解释的警告
- [ ] `cargo test` 通过（0 tests 也算通过）
- [ ] 能用三句话解释：`Particle` 是事实源；`buffer` 是派生；每帧先更新全部再绘制全部
- [ ] `jj log` 能看到 `feat(lec2)` 和空的 `@`
- [ ] 已 commit：`feat(lec2): add particle swarm`

## 6. 现在到哪了？

- 2,000 个彩色点；
- `Vec<Particle>`；
- 一个 `main` + `draw_particle`；
- 还没有 `World` / `draw_world` / CLI / test；
- 代码集中在一个 `main` 里，这是故意的；lec6 再拆结构。

## 7. 下一集会遇到什么？

lec3 加规则矩阵：颜色之间吸引/排斥，粒子开始抱团；结构清理放到 lec6。
