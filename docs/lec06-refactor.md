# lec6：从脚本到结构

> 前置：lec5 已 commit；拖尾、光晕、加色都在跑。  
> 本集目标：MVC + 纯 `step` + 5 个文件 + 第一个 `#[test]`。  
> 代码量：约 250 行，分 5 个文件。

## 0. 这一集要做出什么？

### 这一集想证明什么？

- 重构不是重写：画面不变；
- 变化有归属：Model / View / Controller / Config / 启动各管一摊；
- 可拓展性来自依赖方向，不是文件数量。

### 已经定了什么？

- 目前先试 5 个文件：`main.rs` / `app.rs` / `config.rs` / `model.rs` / `view.rs`；这只是实验布局，不是终态；
- Model：`Config` / `Particle` / `Input` / `World` / `World::step`；
- View：`draw_world`；
- Controller：`App` / `run` / `read_input`；
- 所有标量 `const` 进 `Config`；配置先只有 `Config::default()`，不读文件、不解析参数；
- 坐标只在 view 的边界转一次：`clamp` 收范围，`add_pixel` 只收 `usize`；
- 纯状态转移：`step(&self, input) -> World`，旧状态不改；
- 第一个测试覆盖 `step` 的环绕；
- 痛了再拆/合，不为了保持 5 个而保留空壳。

### 明确不做什么？

- 不改物理和视觉；
- 不加 MVVM / Service 层 / `Renderer` trait；
- 不做 CLI / JSON / 环境变量 / 文件 IO；运行中热调参留到下一集；
- 现在不拆目录（5 个文件先试；长大或痛了再拆）。

### 怎么算通过？

- 画面和 lec5 一样；
- `cargo test` 绿；
- `jj commit`。

## 1. 为什么要拆？

现在 `main` 是一个封闭脚本：常量、生成、更新、鼠标、绘制、窗口全在同一段。每加一种能力，都要改同一段。

按 MVC 的职责拆：

- Model：`Config` / `Particle` / `Input` / `World` / `step`；
- View：`draw_world`；
- Controller：`App` / `run` / `read_input`；
- Config：所有可调参数 + `Default`；
- main：只启动。

代价：`WIDTH` / `HEIGHT` 从全局常量变成显式字段；每个函数都要从 `config` 或 `world` 取。

### 1.1 MVC 的三块职责怎么分？

MVC 用三个问题拆：

- 系统知道什么？→ Model：`World` + `Config` + `Input`；
- 怎样展示？→ View：`draw_world`；
- 怎样接收和解释输入？→ Controller：`App` + `run`。

依赖方向：

```text
main   -> app, config
app    -> model, view, config
model  -> config
view   -> model
config -> std
```

Model 不认识窗口、像素、配置输入；View 只读 Model；Controller 是唯一知道“窗口 + 输入 + 调 model + 调 view”的地方。

### 1.2 为什么不是 MVVM / MVS / trait？

- MVVM：我们没有被框架绑定的派生 UI 状态（筛选词、选中行那种）；`buffer` 是每帧重算的立即模式，ViewModel 是空层。
- MVS / Service：`step` 就是唯一用例，再包一层 Service 只是转发；等出现多个用例/编排再拆。
- trait / 事件总线：现在只有一个 view、一个输入源；不要提前猜中一切。

### 1.3 为什么是 5 个文件，不是 3 个或 10 个？

3 个文件时，Controller 和 Config 都塞在 `main`：改参数、改输入都会碰同一段，MVC 只是名义上的。

5 个文件让每个变化轴有归属：

| 加什么 | 改哪里 | 不动 |
|---|---|---|
| 新规则 / 力 | `model.rs`（以后 `model/rules.rs`） | view / main |
| 新视觉 | `view.rs` | model / config |
| 新输入 | `app.rs` + `Input` | view |
| 新配置来源（JSON / 滑块） | `config.rs` + `app.rs` | model / view |
| 第二个输出 | 新 view 模块 + `app` 选择（此时才考虑 trait） | model |
| 新测试 | 对应模块 `tests` | 其他 |

10 个文件是空模块，不产生可拓展性。以后长大再拆目录：

- `model.rs` → `model/{mod,particle,world,rules}.rs`；
- `view.rs` → `view/{mod,draw,effects}.rs`；
- `config.rs` → `config/{mod,defaults,file}.rs`。

`pub use` 保持 `crate::model::World` 这类路径不变，调用方不用改。

这 5 个文件**只是目前**的尝试，不是最终架构。判断标准不是“文件数对不对”，而是：

- 某个文件是否真的只承担一个变化轴？如果只是转发，合并回去；
- `model.rs` / `view.rs` 是否已经长到难读？是就拆目录；
- 某个文件半年没改过？它可能只是提前抽象。

痛了再拆，不为了保持 5 个而保留空壳。

## 2. 怎么让 const 变成可改的 Config？

### 2.1 怎么用 Default 给一组配置初值？

```rust
struct Config {
    count: usize,
    force: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self { count: 2000, force: 0.05 }
    }
}

fn main() {
    let c = Config::default();
    println!("{} {}", c.count, c.force);
}
```

这段在做什么：

- `Default` 是“默认值”的 trait；
- `impl Default for Config` 给 `Config::default()` 一个实现；
- `Self { ... }` 构造当前类型；
- 字段都可以在运行时改，不再是 `const`。

### 2.2 `pub(crate)` 是什么意思？

Rust 里默认全是私有：`struct` 和字段只有**定义它的模块**能碰。`config.rs` 是一个模块，`main.rs` 是另一个；不加修饰，`main` 就看不见 `Config.width`。

`pub(crate)` 把可见范围放大到**整个 crate**（这一次编译的整个程序），但仍然不对外：

```rust
mod inner {
    pub(crate) struct Item {
        pub(crate) weight: u32,
    }
}

fn main() {
    let it = inner::Item { weight: 3 };
    println!("{}", it.weight);
}
```

这段在做什么：

- `mod inner { ... }` 就是一个模块，等价于 `inner.rs`；`main` 在 crate 根模块；
- `struct` / 字段默认私有，只有 `inner` 里面能读；
- 可见性不继承：`pub(crate) struct` 只放行类型本身，字段各自还有自己的可见性；
- `pub(crate)` 让 crate 里所有模块都能用：`main` 能构造 `Item`、能读 `weight`；
- 结构体上的 `pub(crate)` 去掉会报 `E0603`（结构体私有）；只去掉字段上的会报 `E0616`（字段私有）；
- 函数同理：普通函数默认只在定义它的模块里能用，跨文件要 `pub(crate) fn`；但 trait 实现里的方法（`impl Default for Config` 的 `default`）**不能**加可见性修饰，写了会报 `E0449`，能被谁调用由 trait 决定；
- `pub` 是给**别的 crate**看的；这里只有一个二进制 crate，用 `pub(crate)` 就够，也更准确。

### 2.3 本步怎么把 10 个标量和两张表搬进 config.rs？

**本步实现**（按顺序做，前一步通过再做下一步）：

1. 新建 `src/config.rs`，写 `pub(crate) struct Config`：每个字段只写 `名字: 类型`，字段之间用逗号，12 个字段**每个**前面都加 `pub(crate)`；
2. `impl Default for Config` 里用 `Self { ... }` 一次填完初值；注意 `RMAX` 这次顺手改名成 `r_max`——多词字段统一带下划线，跟 `particle_size`、`mouse_radius` 一致；
3. `main.rs` 顶部加 `mod config;`，然后在 `main` 里 `let config = Config::default();`；
4. 把旧的常量用法逐个换成字段，对照表：

| 旧常量 | 换成 |
|---|---|
| `COUNT` | `config.count` |
| `WIDTH` | `config.width` |
| `HEIGHT` | `config.height` |
| `PARTICLE_SIZE` | `config.particle_size` |
| `SEED` | `config.seed` |
| `RMAX` | `config.r_max` |
| `FORCE` | `config.force` |
| `FRICTION` | `config.friction` |
| `MOUSE_RADIUS` | `config.mouse_radius` |
| `MOUSE_FORCE` | `config.mouse_force` |
| `COLORS` | `config.colors` |
| `RULES` | `config.rules` |

5. 12 个 `const` 连同两张表的定义一起删掉；
6. `cargo check`，再 `cargo run`。

**五处最容易错**：

- 字段漏 `pub(crate)`：结构体加了、字段没加，`main` 一读就报 `E0616: field ... is private`；
- 函数拿不到 `main` 里的 `config`：`config` 是 `main` 的局部变量，`add_pixel` / `draw_glow` / `draw_particle` 看不到它，会报 `E0423: cannot find value config`。别照编译器提示改成 `config::width`（那是模块路径），正确做法是给函数加参数 `config: &Config`，调用处传 `&config`；
- 字段名写错：是 `config.colors`，不是 `config.color`；是 `config.mouse_force`，不是 `config.mouse_config.force`；
- 初值抄错：`mouse_force` 是 `5.5`，不是 `150.0`——后者是 `mouse_radius`；
- 改名没同步：旧常量 `RMAX` 小写化就是 `rmax`，但字段定成 `r_max`；`Default` 和 `main` 里别一半 `rmax` 一半 `r_max`，否则以后按 `r_max` 搜不到；

**预期结果**：`cargo check` 零警告；`cargo run` 画面和 lec5 一模一样；`main.rs` 顶部 12 个常量消失。

## 3. 怎么把状态和迁移收进 model.rs？

### 3.1 怎么用 &self 返回新状态？

```rust
struct Counter {
    value: u32,
}

impl Counter {
    fn step(&self) -> Self {
        Self { value: self.value + 1 }
    }
}

fn main() {
    let c = Counter { value: 0 };
    let c = c.step();
    println!("{}", c.value);
}
```

这段在做什么：

- `step` 收 `&self`，返回 `Self`；
- 它不改原对象，而是返回一个新状态；
- `let c = c.step()` 用新状态覆盖旧变量；
- 这就是“旧状态 + 动作 → 新状态”的最小形状。

### 3.2 怎么复制一份状态？

```rust
#[derive(Clone)]
struct Point { x: i32, y: i32 }

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();
    println!("{} {}", b.x, b.y);
}
```

这段在做什么：

- `#[derive(Clone)]` 让编译器自动生成复制方法；
- `a.clone()` 复制一份，`a` 还能继续用；
- 复制是浅的：字段逐个复制；
- `World` 里 `Vec<Particle>` 会连粒子一起复制。

### 3.3 `Option<(f32, f32)>` 和 `impl Default` 怎么写？

`Option` 只收**一个**类型参数：要么 `Some(值)`，要么 `None`。鼠标位置是两个数，得先打包成元组 `(f32, f32)`，再塞进 `Option`：

```rust
#[derive(Debug, Default)]
struct Input {
    mouse: Option<(f32, f32)>,
    left: bool,
    right: bool,
}

fn main() {
    let input = Input::default();
    println!("{:?} {}", input.mouse, input.left);
}
```

输出：

```text
None false
```

这段在做什么：

- `Option<(f32, f32)>` 表示“可能有一对数，也可能没有”；
- 写成 `Option<f32, f32>` 会报 `E0107: enum takes 1 generic argument but 2 were supplied`——`Option` 不是“装两个值”的容器，装两个值要先拼元组；
- `#[derive(Default)]` 让每个字段取自己的默认值：`Option` → `None`，`bool` → `false`，数字 → `0`；
- 手写 `impl Default for Input` 也行（就是 2.1 的写法），但字段全是“有默认值的类型”时 clippy 会建议改成派生；
- `#[derive(Debug)]` 只是为了让 `{:?}` 能打印，和 `Default` 无关。

### 3.4 本步怎么在 model.rs 写 World::new / step？

**本步实现**：

1. 新建 `src/model.rs`，顶部 `use crate::config::Config;`；
2. 三个结构体照下面这个形状写（可直接照抄；`pub(crate)` 在名字前，类型后逗号，最后一行也带逗号）：

```rust
use crate::config::Config;

#[derive(Clone)]
pub(crate) struct Particle {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    pub(crate) kind: usize,
}

#[derive(Default)]
pub(crate) struct Input {
    pub(crate) mouse: Option<(f32, f32)>,
    pub(crate) left: bool,
    pub(crate) right: bool,
}

#[derive(Clone)]
pub(crate) struct World {
    pub(crate) particles: Vec<Particle>,
    pub(crate) config: Config,
}
```

3. 接着写 `impl World`，先 `pub(crate) fn new(config: Config) -> Self`：用 `StdRng::seed_from_u64(config.seed)` 建随机数，循环 `0..config.count` 生成粒子，`kind` 取 `i % config.colors.len()`，最后返回 `Self { particles, config }`；
4. `pub(crate) fn step(&self, input: &Input) -> Self`：开头 `let mut next = self.clone();`；
5. 把 `main.rs` 帧循环里的物理段（粒子力、鼠标力、摩擦、环绕）搬进来，做三处替换：`particles` → `next.particles`、`config.` → 局部变量、`RULES` 已在 `config.rules`；
6. 搬之前先把配置拷成局部变量，避免 `&next.config` 和 `&mut next.particles` 同时借用：`let width = next.config.width;`、`height`、`r_max`、`force`、`friction`、`rules` 各拷一份，循环里用这些名字；
7. 最后 `next` 返回；`self` 一个字节都不改。

**预期结果**：`cargo check` 通过；画面不变；测试可以比较旧 / 新状态。

## 4. 怎么把绘制收成 view.rs？

### 4.1 怎么借用 buffer 和只读数据？

```rust
struct Point { x: usize, y: usize }

fn draw(buf: &mut [u32], p: &Point) {
    buf[p.y * 4 + p.x] = 0xFFFFFF;
}

fn main() {
    let mut b = vec![0u32; 16];
    draw(&mut b, &Point { x: 1, y: 2 });
    println!("{:X}", b[9]);
}
```

这段在做什么：

- `&mut [u32]` 借用像素，不拿走 `Vec`；
- `&Point` 只读；
- 下标 `y * 4 + x` 把二维压成一维；
- 调用方保留 `buffer` 的所有权。

### 4.2 本步怎么在 view.rs 写 draw_world？

**本步实现**：

1. 新建 `src/view.rs`；
2. `use crate::model::{Input, World};`；
3. `pub fn draw_world(buffer: &mut [u32], world: &World, input: &Input)`；
4. 循环 `world.particles`，画 `world.config.particle_size` 的方块，颜色取 `world.config.colors[p.kind]`；
5. 下标和边界用 `world.config.width` / `height`；
6. 有 `input.mouse` 就画 3×3 光标点；
7. 不修改 `World`，不 `use minifb`。

**预期结果**：`cargo check` 通过；View 只依赖 Model。

### 4.3 `clamp` 是干什么的？

它把超出范围的数拉回区间：

```rust
fn main() {
    let values = [-5, 0, 7, 12];
    for v in values {
        print!("{} ", v.clamp(0, 10));
    }
    println!();
}
```

输出：

```text
0 0 7 10
```

这段在做什么：

- `v.clamp(0, 10)`：小于 `0` 取 `0`，大于 `10` 取 `10`，区间内原样返回；
- 等价于 `if v < 0 { 0 } else if v > 10 { 10 } else { v }`，但只写一次、不用自己判两遍；
- 两头都包含：`-5` 变 `0`，`12` 变 `10`；
- 整数、浮点、字符这些能比大小的类型都有；
- `min > max` 会 panic，所以写成 `clamp(0, w - 1)` 时 `w` 至少是 1；
- 项目里用它把粒子方块和光晕的起止夹进 `0..=width-1`，夹完的区间天然合法。

### 4.4 本步怎么让 `as` 只出现在边界？

现在的绘制里，`draw_glow` 每格都要 `x as usize`、`y as usize`，`add_pixel` 里再来两次——7×7 的循环等于每格 4 次转换。

转换本身躲不掉：粒子位置是 `f32`（连续），`buffer` 下标是 `usize`（离散）。但它只需要发生在“连续 → 离散”这道边界上，一颗粒子一次，不是一像素一次。

**本步实现**：

1. `add_pixel` 改成 `fn add_pixel(buffer: &mut [u32], x: usize, y: usize, color: u32, width: usize)`：函数体只算 `let i = y * width + x;`，不再出现 `as`；
2. `draw_particle` / `draw_glow` 开头各转一次：`let (cx, cy) = (p.x as i32, p.y as i32);`；`w` / `h` / `size` 从 `cfg` 取，也在开头各 `as i32` 一次；
3. 核心范围：`cx.clamp(0, w - 1)` 到 `(cx + size - 1).clamp(0, w - 1)`，各 `as usize` 一次；`y` 同理；
4. 光晕范围：`(cx - 3).clamp(0, w - 1)` 到 `(cx + 3).clamp(0, w - 1)`；`y` 同理；
5. 循环体里直接 `add_pixel(buffer, x, y, 颜色, w)`，没有 `if`、没有 `as`；
6. `cargo run`，画面应与 lec5 一致。

为什么不把 `x` / `y` 直接存成整数：物理是连续的，力、摩擦、`rem_euclid` 都在 `f32` 上算；每帧截成整数会丢小数，运动变顿。转换只该在“画”这一步发生。

代价：每颗粒子 6 次 `as`、4 次 `clamp`，换掉 49 格 × 4 次 `as`（约 200 次）和 49 次越界判断。

**预期结果**：画面不变；`view.rs` 里的 `as` 只剩每颗粒子开头和夹完端点那几行。

## 5. 怎么让 Controller 只做接线？

### 5.1 怎么用 mod / pub(crate) 把文件接起来？

```rust
mod math {
    pub(crate) fn add(a: i32, b: i32) -> i32 { a + b }
}

fn main() {
    println!("{}", math::add(2, 3));
}
```

这段在做什么：

- `mod math { ... }` 声明一个模块；
- `pub(crate)` 表示“同 crate 可见”，跨文件但不对外；
- `math::add(...)` 用模块路径调用；
- 拆文件后，`mod model;` 等价于把 `model.rs` 挂进来；
- 判断法：调用方和定义方在同一个文件吗？是就不用修饰，否就加 `pub(crate)`；拆到 `view.rs` 后 `draw_world` 必须写成 `pub(crate) fn`。

### 5.2 开窗失败怎么退出？

```rust
fn open(ok: bool) -> Result<u32, String> {
    if ok { Ok(1) } else { Err("no window".into()) }
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(1)
}

fn main() {
    match open(false) {
        Ok(n) => println!("{n}"),
        Err(e) => fail(&e),
    }
}
```

这段在做什么：

- `Result<T, E>` 是 `Ok(T)` 或 `Err(E)`；
- `match` 拆两个分支；
- `fail() -> !` 表示“不返回”，`exit` 直接退出；
- 退出码非 0 表示启动失败；
- 把 `false` 改成 `true` 就走成功分支；项目的 `App::new` 开窗失败时也这样处理。

### 5.3 本步怎么先拆一小步？

**本步实现**：

先只拆一小步，别一次搬 5 个：

1. **第一步**：只新建 `config.rs`，把 `Config` / `Default` 搬进去；`main` 先不拆，`cargo check` + `cargo run` 过；
2. **第二步**：新建 `model.rs`，搬 `Particle` / `Input` / `World` / `step` + tests；`cargo test` + `cargo run` 过；
3. **第三步**：新建 `view.rs`，搬 `draw_world`；按 4.4 收掉 `as`；`cargo run` 过；
4. **第四步**：新建 `app.rs`，搬 `App` / `run` / `read_input`；`main.rs` 只留 `mod` + `main`；
5. 直接 `App::new(Config::default())`：用 `config.width` / `height` 开窗、建 buffer；
6. `App::run` 每帧：`let input = self.read_input();`、`self.world = self.world.step(&input);`、`draw_world(...)`、`update_with_buffer(...)`；
7. 每步只搬一个文件，跑一次 `cargo check`；哪一步发现边界不对，就停在上一版，不硬拆。

**预期结果**：`src/main.rs` 只剩启动；`model.rs` 没有 `minifb`；`view.rs` 没有 `Window`。

## 6. 怎么让 step 可以被测试？

### 6.1 一个不依赖窗口的函数怎么测？

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adds() {
        assert_eq!(add(2, 3), 5);
    }
}
fn main() {
    println!("{}", add(2, 3));
}
```

这段在做什么：

- `#[cfg(test)]` 只在 `cargo test` 时编译；
- `mod tests` 放测试；
- `use super::*` 引入父模块；
- `#[test]` 标记测试；
- `assert_eq!` 失败时 panic。

### 6.2 本步怎么测一次环绕？

**本步实现**：

1. `model.rs` 底部加 `#[cfg(test)] mod tests`；
2. `let cfg = Config { count: 1, width: 100, height: 100, ..Config::default() };`——`..` 表示“其余字段取默认值”，避免 clippy 的 `field_reassign_with_default`；
3. `let mut world = World::new(cfg);`；
4. `world.particles[0].x = 99.0; world.particles[0].vx = 10.0;`；
5. `let next = world.step(&Input::default());`；
6. `assert!((0.0..100.0).contains(&next.particles[0].x));`；
7. 再断言 `world.particles[0].x == 99.0`，证明旧状态没被改；
8. `cargo test`。

**预期结果**：`1 passed`。这是本项目的第一个独立检查器。

## 7. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "refactor(lec6): split mvc"
jj log
```

**Commit checklist**

- [ ] `cargo clippy` 没有未解释的警告
- [ ] `cargo test` 通过
- [ ] `cargo run` 画面和 lec5 一致
- [ ] `jj diff` 只包含 5 个 `src/*.rs`
- [ ] `target/` 不在 diff 里
- [ ] `jj commit -m "refactor(lec6): split mvc"`
- [ ] `jj log` 能看到 `refactor(lec6)`
- [ ] 写错了：`jj describe @- -m "..."` 或 `jj undo`

**Reward**：`jj log` 里出现 `refactor(lec6)`，`@` 变成新的空 commit。

## 8. 什么时候算完成？

- [ ] 5 个文件各就各位；
- [ ] 所有标量 `const` 已变成 `Config` 字段；
- [ ] `World::step(&self)` 不修改入参；
- [ ] `model.rs` 不认 `minifb`；
- [ ] `view.rs` 不碰窗口；
- [ ] `view.rs` 的 `as` 只在每颗粒子的边界出现；
- [ ] `main.rs` 只有 `mod` + `main`；
- [ ] 参数唯一来源是 `Config::default()`；
- [ ] `cargo test` 绿；
- [ ] 已 commit。

## 9. 现在到哪了？

- `config.rs`：所有可调参数 + `Default`；
- `model.rs`：粒子 + 配置 + `step`；
- `view.rs`：粒子 + 光标；
- `app.rs`：窗口 + 输入 + 接线；
- `main.rs`：只启动；
- 1 个测试；
- 配置没有外部输入；5 文件只是目前布局，`model.rs` 长大再拆目录。

## 10. 下一集会遇到什么？

lec5 的视觉（衰减、光晕、加色）已经做完；重构时原样搬进 `view.rs`，`model.rs` / `app.rs` 不用为它改一行。搬完再按 4.4 把 `as` 收到边界上，画面不变、代码变短。

下一集（`lec07-tuning.md`）做运行中热调参：把 `Config` 从 `World` 外置到 `App`，`World::step(&self, input, config)`、`draw_world(..., config, input)` 显式收 `&Config`；右侧用滑块改它，数值显示在窗口标题。再往后（`lec11-config.md`）才用 `serde` 把 `Config` 存成 `config.json`：启动读、按键保存，那时 `Serialize` 和 `Deserialize` 对称。

布局也是临时的：5 个文件不是目标，只是当前变化轴的快照；以后痛了再拆或合并。
