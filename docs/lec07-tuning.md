# lec7：带着滑块调参

> 前置：lec6 已 commit；5 个文件、纯 `step`、1 个 test。  
> 本集目标：`Config` 移出 `World`；右侧 4 个滑块实时改参数；数值画在面板上。  
> 代码量：约 180 行，新增 `Param` / `Slider` / 面板绘制。

## 0. 这一集要做出什么？

### 这一集想证明什么？

- 参数是“环境”，不是粒子状态；
- 改参数不碰物理代码；
- 拖一下就看到效果，不用重启、不用重编译。

### 这一集新语法多吗？

- 真正的新语法只有 `enum` 定义 + `match` 分支，在 `3.1` 讲；
- 其余都是标准库 API（`enumerate` / `find` / `push` / `saturating_sub` / `format!` 等）和旧语法复用；
- **只想补语法的话，可以只读 [`3.1`](#31-怎么从几个固定值里选一个)，其余整集跳过**；这一集的价值不在语法，在“参数是环境”和“改功能时动哪个文件”（见 [`10`](#10-如果再加一个参数要改哪里)）。

### 已经定了什么？

- `Config` 从 `World` 挪到 `App`；`World` 删掉 `config` 字段，`Config` 类型和 `src/config.rs` 保留；
- `World::step(&self, input, config)`、`draw_world(buffer, world, input, config)` 显式收 `&Config`；
- 4 个滑块：`force` / `friction` / `r_max` / `mouse_force`；
- 滑块在右侧面板；拖滑块时只调参，不施加粒子吸力；
- 每条滑块上方用 3×5 点阵字体显示标签和数值（窗口标题栏不一定可见，不依赖它）；
- 本集只改 4 个文件：`src/config.rs` / `src/model.rs` / `src/view.rs` / `src/app.rs`；`src/main.rs` 不动。

### 明确不做什么？

- 不做文字 / 字体渲染；
- 不做 JSON 预设（下一集）；
- 不做输入框、滚轮、多页参数；
- 不改颜色和物理公式。

### 怎么算通过？

- 拖 `force`，粒子聚散立刻变；
- 拖 `r_max`，作用半径跟着变；
- 拖滑块时不会吸粒子；
- 面板数字实时更新；
- `cargo test` 绿；
- `jj commit`。

## 1. 为什么要让 Config 离开 World？

先把最容易误会的一点说清楚：**这一步删的是 `World` 里的一个字段，不是 `Config` 这个类型。**

lec6 结束时，`src/model.rs` 里的 `World` 长这样：

```text
World
├── particles: Vec<Particle>
└── config: Config
```

lec7 之后，`src/app.rs` 里的 `App` 长这样：

```text
App
├── config: Config
└── world: World
    └── particles: Vec<Particle>
```

`Config` 结构体还在 `src/config.rs` 里，`Config::default()` 还在 `src/main.rs` 里，`colors` / `rules` / `force` 一个都没少。变的只是**谁持有它**：从“粒子状态的一部分”变成“`App` 手里的环境参数”。

打个比方：`World` 是这一帧的照片，`Config` 是拍照时的灯光和镜头设置。照片不需要把灯也装进去。

为什么值得改？

- **状态和环境分开**：`step` 只该依赖“上一帧的粒子 + 这一帧的参数”，参数不是粒子历史的一部分；
- **只有一个真相**：滑块要改的是 `App` 手里那份 `Config`。如果 `World` 也存一份，拖滑块改的是哪份？`step` 克隆时又复制一份，改完下一帧就被覆盖；
- **少一次克隆**：现在每帧 `self.clone()` 会把 `Config` 里的 `colors`、`rules` 一起复制；外置后只克隆粒子；
- **测试更好写**：想换参数，传一个 `&cfg` 进去就行，不用重建 `World`。

代价：`World::new`、`step`、`draw_world` 的签名各多一个 `&Config`，所有调用点都要改；`World` 不再“自带参数”，谁调用谁负责传。

## 2. 怎么把 Config 从 World 挪到 App？

### 2.1 谁拥有、谁借用？

先记住所有权：**`App` 拥有 `Config`，`World` 只借用。**

| 时刻 | 谁拥有 `Config` | 谁在借用 |
| :-- | :-- | :-- |
| 启动 | `App`（`App::new` 的参数） | `World::new(&config)` 生成粒子 |
| 每帧 | `App` | `step(&config)`、`draw_world(&config)` |
| 测试 | 测试函数里的 `cfg` | `World::new(&cfg)`、`step(&cfg)` |

按顺序改：`src/model.rs` → `src/view.rs` → `src/app.rs`。`model.rs` 删掉字段后，另外两个文件会立刻报错，这是预期的；三个文件都改完再 `cargo check`。

### 2.2 本步怎么改 src/model.rs？

**本步实现**：

1. `struct World` 里删掉 `config` 字段，只留 `particles`；
2. `World::new` 改收 `config: &Config`，只拿它生成粒子，最后构造 `Self { particles }`，不再存；
3. `step` 多收一个 `config: &Config`，函数体里所有 `next.config.xxx` 改成 `config.xxx`；
4. 文件末尾测试补参数：`World::new(&cfg)`、`world.step(&Input::default(), &cfg)`。

### 2.3 本步怎么改 src/view.rs？

**本步实现**：

1. `draw_world` 签名改成 `draw_world(buffer: &mut [u32], world: &World, input: &Input, config: &Config)`；
2. 删掉函数第一行 `let config = &world.config;`；后面的 `draw_glow` / `draw_particle` / `draw_cursor` 继续用这个参数，不用改。

### 2.4 本步怎么改 src/app.rs？

**本步实现**：

1. `struct App` 加字段 `config: Config`；
2. `App::new` 先用 `&config` 建 `World`，再把 `config` 移进 `Self`——借用结束后才能移动，顺序别反；
3. `run` 里 `step(&input, &self.config)`、`draw_world(&mut self.buffer, &self.world, &input, &self.config)`；
4. `update_with_buffer` 的宽高改用 `self.config.width` / `self.config.height`。

`src/main.rs` 不动：仍然是 `App::new(Config::default())`。

### 2.5 本步怎么验证？

```bash
cargo check
cargo test
cargo run
```

**预期结果**：`cargo test` 还是 `1 passed`；`cargo run` 画面和 lec6 一模一样。如果画面变了，说明物理代码被误改，先回退。

确认字段删干净：`grep -n "pub(crate) config" src/model.rs` 应该没有输出。

**Reward**：终端 `1 passed`，窗口里粒子照旧跑。

### 2.6 报错了看哪里？

| 报错 | 在哪 | 怎么改 |
| :-- | :-- | :-- |
| `no field 'config' on type 'World'` | `src/view.rs` / `src/app.rs` | 改用参数或 `self.config` |
| `this function takes 2 arguments but 1 was supplied` | `step` / `draw_world` 的旧调用点 | 补上 `&config` |
| `expected '&Config', found 'Config'` | `World::new` | 传 `&config` |
| `use of moved value: 'config'` | `App::new` | 先 `World::new(&config)`，最后再移进 `Self` |

不要顺手做的事：删 `src/config.rs`；把 `Config` 改成 `Copy`；把 `config` 又塞回 `World`；改物理公式和颜色表。

## 3. 怎么表示“哪一个参数”？

### 3.1 怎么从几个固定值里选一个？

```rust
enum Knob {
    Volume,
    Speed,
}

fn value(k: Knob, volume: f32, speed: f32) -> f32 {
    match k {
        Knob::Volume => volume,
        Knob::Speed => speed,
    }
}

fn main() {
    println!("{}", value(Knob::Speed, 3.0, 7.0));
}
```

输出：

```text
7
```

这段在做什么：

- `enum` 定义一个“只能取这几样之一”的类型；
- 变体用 `Knob::Speed` 访问，不是字符串；
- `match` 必须覆盖每个变体，漏一个编译报错；
- 项目里 4 个滑块各对应一个 `Param` 变体。

### 3.2 本步怎么加 Param？

**本步实现**（`src/config.rs` 末尾、`impl Default for Config` 之后，模块顶层）：

```text
config.rs
├── struct Config             已有
├── impl Default for Config   已有
├── enum Param                ← 新加
└── impl Param                ← 3.3 再加
```

1. 加 `pub(crate) enum Param { Force, Friction, RMax, MouseForce }`——和 `struct Config` 并列，不进任何 `impl`；
2. 在 enum 上面加一行派生：`#[derive(Clone, Copy, PartialEq)]`。

三个派生各管一件事：

| 派生 | 作用 | 不写会怎样 |
| :-- | :-- | :-- |
| `Clone` | 能 `.clone()` | `dragging` 存副本时麻烦 |
| `Copy` | 赋值、传参后原值还能用 | 从 `bars` 里取 `param` 后被借死 |
| `PartialEq` | 两个 `Param` 能用 `==` | 拖动时 `b.param == param` 报 `E0369` |

`derive` 见 [lec6 3.2](lec06-refactor.md#32-怎么复制一份状态)；`Copy` 比 `Clone` 更彻底，`Copy` 类型赋值不转移所有权。

### 3.3 本步怎么给 Param 写 range / get / set？

**本步实现**（接在 enum 下面）：

1. 新开 `impl Param { ... }`——`impl` 块里只能放 `fn`，`match` 写在函数体里；
2. 写三个方法，都带 `pub(crate)`（`app.rs` / `view.rs` 要调）：

| 方法 | 干什么 |
| :-- | :-- |
| `pub(crate) fn range(&self) -> (f32, f32)` | 返回这个参数的 `(最小值, 最大值)` |
| `pub(crate) fn get(&self, config: &Config) -> f32` | 读 `config` 里这个参数当前的值 |
| `pub(crate) fn set(&self, config: &mut Config, t: f32)` | 把 0..1 的 `t` 换算成实际值，写回 `config` |

`range` 的四个区间：

| 变体 | range 返回 |
| :-- | :-- |
| `Force` | `(0.0, 0.3)` |
| `Friction` | `(0.8, 1.0)` |
| `RMax` | `(20.0, 200.0)` |
| `MouseForce` | `(0.0, 20.0)` |

`get` 直接读字段，分支的最后一个表达式就是返回值，不用写赋值：

| 变体 | `get` 返回 |
| :-- | :-- |
| `Force` | `config.force` |
| `Friction` | `config.friction` |
| `RMax` | `config.r_max` |
| `MouseForce` | `config.mouse_force` |

`set` 先换算再写回：`let (min, max) = self.range();` → `let v = min + t * (max - min);` → 按变体赋值：

| 变体 | 赋值 |
| :-- | :-- |
| `Force` | `config.force = v` |
| `Friction` | `config.friction = v` |
| `RMax` | `config.r_max = v` |
| `MouseForce` | `config.mouse_force = v` |

**注意**：

- `match self` 的分支要写全路径 `Param::Force` 或 `Self::Force`；只写 `Force` 会被当成新变量、匹配一切，编译报 `E0170`；
- `set` 收 `&mut Config`，调用方要传 `&mut`，不能把整个 `Config` 搬过去；
- `get` 的参数是 `&Config`，只读。

### 3.4 本步怎么验证？

`cargo check` 通过；`Param` 的三个方法暂时没人调用，会有 `never used` 警告，正常。

**Reward**：`cargo check` 全绿，`cargo test` 仍绿。

## 4. 怎么把四块滑块摆到面板上？

### 4.1 怎么用 enumerate 拿到序号？

遍历四个变体时要同时知道“这是第几个”，用 `enumerate()`：

```rust
fn main() {
    let names = vec!["left", "middle", "right"];

    for (i, name) in names.iter().enumerate() {
        println!("{} {}", i, name);
    }
}
```

输出：

```text
0 left
1 middle
2 right
```

这段在做什么：

- `enumerate()` 在每次迭代时多给一个序号，从 0 开始；
- `for (i, name)` 的圆括号是元组模式，一次接住序号和元素；
- 不用 `enumerate()` 时，`for name in names.iter()` 只能拿到元素本身。

`iter()` 和 `into_iter()` 差在哪：

| 写法 | 每次拿到 | 之后还能用吗 |
| :-- | :-- | :-- |
| `.iter()` | `&T`（借用） | 能 |
| `.into_iter()` | `T`（拿走；`T` 是 `Copy` 时相当于复制） | 被消费掉 |

项目里 `Param` 是 `Copy`，`params.into_iter()` 直接给 `Param`；用 `.iter()` 会拿到 `&Param`，构造时要写 `*param`。

### 4.2 怎么用 push 和结构体字面量装一列？

```rust
struct Item {
    id: usize,
    price: f32,
}

fn main() {
    let mut items = Vec::new();

    for (i, price) in [3.0f32, 5.0].into_iter().enumerate() {
        items.push(Item { id: i, price });
    }

    println!("{} {}", items[0].id, items[0].price);
}
```

输出：

```text
0 3
```

这段在做什么：

- `Item { ... }` 是结构体字面量，花括号里逐字段填；
- `id: i` 是字段名和变量名不同，必须写 `字段: 值`；
- `price` 是简写，等价 `price: price`，变量名和字段名相同才能省；
- `items` 在循环前建好，并且是 `mut`，`push` 才能往里加。

### 4.3 本步怎么定义 Slider？

**本步实现**（`src/config.rs`，接在 `impl Param` 后面）：

```text
config.rs
├── enum Param
├── impl Param
└── struct Slider   ← 新加
```

| 字段 | 类型 | 含义 |
| :-- | :-- | :-- |
| `param` | `Param` | 这块滑块管哪个参数 |
| `x` / `y` | `usize` | 左上角位置（像素） |
| `w` / `h` | `usize` | 宽、高（像素） |

**注意**：结构体加 `pub(crate)`，**每个字段也要各自加 `pub(crate)`**——只给结构体加不够，`app.rs` 读 `bar.x` 时会报 `E0616: field 'x' is private`。

### 4.4 本步怎么在 config.rs 写 sliders()？

**本步实现**（按写代码的顺序）：

1. 写签名：`pub(crate) fn sliders(config: &Config) -> Vec<Slider>`；
2. 算左边界：`let x0 = config.width - 150 + 8;`；
3. 把四个变体按 `Force`、`Friction`、`RMax`、`MouseForce` 的顺序排成数组；
4. 循环前建一个空 `Vec`；
5. 遍历数组，`enumerate()` 同时拿序号 `i` 和当前 `param`；
6. 每个元素构造一个 `Slider` 再 push：

| 字段 | 值 |
| :-- | :-- |
| `param` | 当前变体（同名，可简写） |
| `x` | `x0` |
| `y` | `40 + i * 70` |
| `w` | `134` |
| `h` | `16` |

7. 循环结束返回这个 `Vec`。

`i` 是第几块，从 0 数起：`y` 依次是 `40 / 110 / 180 / 250`。`x` 从 `x0` 起，`w` 是 `134`，所以槽占 `x0..x0 + 134`。

### 4.5 本步怎么验证？

`cargo check` 通过；`sliders` 还没人调用，会有 `never used` 警告。

**Reward**：`cargo check` 全绿。

## 5. 怎么知道在拖哪一个滑块？

### 5.1 怎么用 Option 记住“正在拖”？

`Option` 只有两种结局：没值 `None`，有值 `Some(x)`。拖动状态正好是“有 / 没有”。

```rust
fn main() {
    let mut dragging: Option<usize> = None;
    println!("{}", dragging.is_none());

    dragging = Some(1);
    if let Some(i) = dragging {
        println!("dragging bar {}", i);
    }
}
```

输出：

```text
true
dragging bar 1
```

这段在做什么：

- `None` = 没在拖；`Some(i)` = 正在拖第 `i` 块；
- `is_none()` / `is_some()` 只回答“有没有值”；
- 项目里把 `usize` 换成 `Param`：`Some(Param::Force)` 就是“正在拖 force”。

`Option` 的两种拿法，方向相反：

| 写法 | 在干什么 | 拿到什么 |
| :-- | :-- | :-- |
| `let a = Some(b);` | 构造，把 `b` 包起来 | `Option<T>` |
| `let a = b;` | 普通绑定 | `T` |
| `if let Some(x) = a` | 匹配，是 `Some` 才拆开 | 分支里 `x: T` |
| `let Some(x) = a;` | 可失败模式，不能直接 `let` | 编译错误 |

`find` 返回 `Option`，所以必须 `if let` 拆，不能 `let bar = find(...)`。

### 5.2 本步怎么接线进 App？

**本步实现**（`src/app.rs`）：

1. `struct App` 加字段 `dragging: Option<Param>`；
2. `App::new` 的 `Self { ... }` 里写 `dragging: None`——结构体字面量必须写字段名，光写 `None` 会被当成叫 `None` 的字段，报 `E0560`；
3. 顶部 `use` 补 `Param` 和 `sliders`：`use crate::config::{Config, Param, sliders};`；
4. `run` 里 `let mut input = self.read_input();`——后面要改 `input.left`；
5. 每帧在 `step` 之前取矩形：`let bars = sliders(&self.config);`。

**注意**：`sliders` 是 `src/config.rs` 的自由函数，不是 `Window` 的方法，别写 `self.window.sliders(...)`。

### 5.3 整条循环长什么样？

先看骨架，后面四节只是往里填格子：

```text
run()
└── while 窗口开着
    ├── input = read_input()                    // 5.2
    ├── bars  = sliders(&self.config)           // 5.2
    ├── if 鼠标在窗口里                          // 5.4
    │   ├── hit = 找鼠标下那块滑块                // 5.4
    │   ├── if 刚按下 → 记 dragging、算 t、set    // 5.5
    │   └── if 拖中  → 找回矩形、算 t、set        // 5.6
    ├── if 没按 → dragging = None                // 5.6（鼠标分支外）
    ├── if dragging 有值 → input.left = false    // 5.7
    ├── world = world.step(&input, &self.config)
    ├── draw_world(...)
    └── update_with_buffer(...)
```

### 5.4 本步怎么找到鼠标下的滑块？

**本步实现**（`if let Some((mx, my)) = input.mouse` 的大括号内）：

1. 用 `bars.iter().find(|b| ...)` 找第一块满足条件的滑块。`b` 是当前试到的块（闭包见 [lec4 2.4](lec04-mouse.md#24-闭包是什么)）；
2. 条件同时满足：

| 方向 | 条件 | 说明 |
| :-- | :-- | :-- |
| 横向 | `mx >= b.x as f32 && mx < (b.x + b.w) as f32` | 鼠标 x 在这块宽度内 |
| 纵向 | `my >= b.y as f32 && my < (b.y + b.h) as f32` | 鼠标 y 在这块高度内 |

3. 结果存进 `hit`：`Some(bar)` 是命中，`None` 是没指到。`b.x` / `b.w` 是 `usize`，比较前 `as f32`。

**行为**：`hit` 只对这一帧的鼠标位置有效；鼠标一动，下一帧重新找。

### 5.5 本步怎么开始拖？

先看 `set` 这种“要改别人”的方法怎么调用：

```rust
struct Options {
    speed: f32,
}

enum Knob {
    Speed,
}

impl Knob {
    fn set(&self, options: &mut Options, t: f32) {
        match self {
            Knob::Speed => options.speed = t * 2.0,
        }
    }
}

fn main() {
    let mut options = Options { speed: 0.0 };
    Knob::Speed.set(&mut options, 0.5);
    println!("{:.1}", options.speed);
}
```

输出：

```text
1.0
```

这段在做什么：

- `&self` 是调用者自己，`&mut Options` 是“借一份可写的配置给我改”；
- 调用时必须是 `&mut options`；写 `options` 会把整个值搬走。

**本步实现**（接在 5.4 后面，仍在鼠标大括号里）：

1. 判断“刚按下”：`input.left` 为 `true`，且 `self.dragging.is_none()`；
2. 拆 `hit`：`if let Some(bar) = hit`；`None` 就跳过；
3. 记下拖的是谁：`self.dragging = Some(bar.param)`；
4. 算比例：`let t = ((mx - bar.x as f32) / (bar.w as f32 - 1.0)).clamp(0.0, 1.0)`；
5. 写回：`bar.param.set(&mut self.config, t)`。

**注意**：

- `hit` 是 `Option<&Slider>`，`let bar = hit` 拿到的是 `Option`，不能直接用；
- `set` 的参数是 `&mut self.config`，不是 `config`；
- `bar` 借的是 `bars`，`self.config` 是 `self` 的字段，不冲突。

**行为**：按下瞬间值跳到鼠标处；`dragging` 记住拖的是哪个参数。

### 5.6 本步怎么更新和松开？

拖动之后只剩两种状态：

| 状态 | 条件 | 动作 |
| :-- | :-- | :-- |
| 拖中 | `input.left && self.dragging.is_some()` | 找回矩形，重算 `t`，`set` |
| 松开 | `!input.left` | `dragging = None` |

**本步实现**（“拖中”在鼠标大括号里，“松开”在它外面）：

1. 判断“拖中”：`input.left` 为 `true`，且 `self.dragging.is_some()`；
2. 拆参数：`if let Some(param) = self.dragging`；
3. 找回矩形：`if let Some(bar) = bars.iter().find(|b| b.param == param)`；
4. 算比例：`let t = ((mx - bar.x as f32) / (bar.w as f32 - 1.0)).clamp(0.0, 1.0)`，再 `bar.param.set(&mut self.config, t)`；
5. 松开：`if !input.left { self.dragging = None; }`——写在鼠标大括号**外**。

**注意**：

- `let param = self.dragging` 拿到的是 `Option<Param>`，不是 `Param`，`b.param == param` 会类型不匹配；
- `bars` 每帧新算，必须重新 `find`；
- “拖中”这里不用再给 `self.dragging` 赋值；
- `b.param == param` 需要 `Param` 派生 `PartialEq`，否则 `E0369`；
- 松开写在外面：鼠标移出窗口时 `input.mouse` 是 `None`，写里面清不掉 `dragging`。

```text
if let Some((mx, my)) = input.mouse {
    5.4 找 hit
    5.5 刚按下
    5.6 拖中
}                        ← 这个 } 之后

if !input.left { ... }   ← 松开写在这里
```

### 5.7 本步怎么禁止拖时吸粒子？

**本步实现**（在 `step` 之前）：

1. `if self.dragging.is_some() { input.left = false; }`
2. 后面 `step` 用这个改过的 `input`。

**行为**：拖滑块时左键只调参；松手后 `dragging` 为 `None`，吸力恢复。

### 5.8 本步怎么验证？

`cargo run`，在右侧面板区域盲拖（这时还看不见滑块）：

- 粒子不再被吸走；
- 松开后在画布上按左键，恢复吸引；
- `cargo test` 仍绿。

**Reward**：右侧盲拖能改参数，粒子不乱吸。

## 6. 怎么把面板画出来？

### 6.1 怎么把值换算成位置？

`Param::get` 拿到实际值，`range` 拿到区间（`(min, max)`），反推比例：

`t = (value - min) / (max - min)`

这是 `3.3` 里 `set` 的逆运算：那边把 `t` 变成值，这里把值变回 `t`。`t` 为 0 时高亮宽度是 0，为 1 时铺满整条槽。

### 6.2 本步怎么画一块矩形？

`add_pixel` 是加色混合，拿它画面板会把粒子颜色叠上来，盖不住；面板需要**覆盖**写：`buffer[y * width + x] = color`。

矩形就是“左上角 + 宽高”铺一片像素：

```rust
fn main() {
    let (width, height) = (8, 6);
    let mut buffer = vec![0u32; width * height];

    let (x0, y0, w, h) = (2, 1, 4, 3);
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let i = y * width + x;
            buffer[i] = 0xFF0000;
        }
    }

    println!("{:X} {:X}", buffer[0], buffer[1 * width + 2]);
}
```

输出：

```text
0 FF0000
```

这段在做什么：

- 下标统一按 `y * width + x` 算；
- 半开区间 `x0..x0 + w` 右端不含，正好铺 `w` 列；
- 项目里把“算下标 + 赋值”抽成一个三行的 `set_pixel`，也可以不抽，直接写在循环里。

面板、槽、高亮、把手要用四次矩形，所以把循环包成一个 `fill_rect`：

**本步实现**（`src/view.rs`，放在 `add_pixel` / `set_pixel` 后面）：

1. 签名：`fn fill_rect(buffer: &mut [u32], x: usize, y: usize, w: usize, h: usize, color: u32, width: usize)`；
2. 算右下边界并夹住：`let x1 = (x + w).min(width);`、`let height = buffer.len() / width;`、`let y1 = (y + h).min(height);`；
3. 两层循环 `for y in y..y1 { for x in x..x1 { set_pixel(buffer, x, y, color, width); } }`；
4. `x1 <= x` 或 `y1 <= y` 时循环不执行，自动跳过空矩形。

### 6.3 本步怎么组装 draw_panel？

先看画面坐标（900×600，面板贴右边）：

```text
x:        750 758                 892 900
y=0    ┌──────────────────────────────┐
       │  面板 0x181820                │
y=40   │  ████████░░░░░░░░            │  ← Force
y=110  │  ████░░░░░░░░░░░░            │  ← Friction
y=180  │  ██████████░░░░░░            │  ← RMax
y=250  │  ██░░░░░░░░░░░░░░            │  ← MouseForce
y=600  └──────────────────────────────┘
```

| 块 | 范围 | 颜色 |
| :-- | :-- | :-- |
| 面板 | x `750..900`、y `0..600` | `0x181820` |
| 槽 | x `758..892`（宽 134）、y `40/110/180/250`、高 16 | `0x303040` |
| 高亮 | x 从 `758` 起、宽 `t * 134` | `0x7C9CFF` |
| 把手 | x 从 `758 + 高亮宽 - 2` 起、宽 4 | `0xFFFFFF` |

调用顺序只有两句：先铺面板一次，再对每块画三次。

**参考实现**（没有新语法，直接抄，不用手敲）。放的位置：`draw_panel` 写在 `src/view.rs` 的 `draw_world` 下面、`draw_glow` 上面；顶部 `use` 是 `use crate::config::{Config, Slider, sliders};`。

```rust
pub(crate) fn draw_panel(buffer: &mut [u32], config: &Config, bars: &[Slider]) {
    fill_rect(
        buffer,
        config.width - 150,
        0,
        150,
        config.height,
        0x181820,
        config.width,
    );

    for bar in bars {
        let (min, max) = bar.param.range();
        let t = (bar.param.get(config) - min) / (max - min);

        fill_rect(buffer, bar.x, bar.y, bar.w, bar.h, 0x303040, config.width);

        let w = (t * bar.w as f32) as usize;
        fill_rect(buffer, bar.x, bar.y, w, bar.h, 0x7C9CFF, config.width);

        let hx = bar.x + w.saturating_sub(2);
        fill_rect(buffer, hx, bar.y, 4, bar.h, 0xFFFFFF, config.width);
    }
}
```

再在 `draw_world` 末尾加两行（`draw_cursor` 的 `if let` 之后、函数右括号之前）：

```rust
let bars = sliders(config);
draw_panel(buffer, config, &bars);
```

**注意**：

- `for bar in bars` 在像素循环外面；套在像素循环里会把同一块画 150×600 遍；
- 顶部 `use` 要补 `Slider` 和 `sliders`；
- 面板最后画，才能盖住粒子和光标。

### 6.4 本步怎么验证？

`cargo run`：右侧出现面板和四条槽；拖滑块时高亮和把手跟着走；粒子走到面板下面被盖住。

**Reward**：屏幕上第一次出现滑块。

## 7. 怎么把数值画到面板上？

### 7.1 为什么不用窗口标题？

`set_title` 改的是窗口标题栏，不是画布；平铺窗口管理器、Wayland、全屏时可能根本看不到。所以把数字直接画进 buffer，放在每条滑块上方。

### 7.2 点阵字怎么表示？

每个字符用 3×5 字模：5 行、每行 3 位，`1` 是亮点：

```text
0:        8:        F:
111       111       111
101       101       100
101       111       111
101       101       100
111       111       100
```

数字存成 `[[u8; 5]; 10]`；字母用 `match` 一个个写，只补面板用得到的：`F O R C E I T N M A X S U`、`_`、空格、`.`。`.` 是最后一行中间一个点。显示时放大 2 倍，每个亮点画成 2×2。

宽度：字符 6 像素、前进 8。最长的 `FRICTION 0.98` 是 13 个字符 ≈ 104 像素，面板宽 134，放得下。

### 7.3 参考实现（直接抄）

放在 `src/view.rs` 末尾、`fill_rect` 后面：

```rust
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

fn glyph(ch: char) -> Option<[u8; 5]> {
    let g = match ch {
        '0'..='9' => return Some(DIGITS[(ch as u8 - b'0') as usize]),
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        '_' => [0b000, 0b000, 0b000, 0b000, 0b111],
        ' ' => [0b000; 5],
        'A' => [0b111, 0b101, 0b111, 0b101, 0b101],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'E' => [0b111, 0b100, 0b111, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b111, 0b100, 0b100],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'R' => [0b111, 0b101, 0b111, 0b110, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        _ => return None,
    };
    Some(g)
}

fn draw_text(buffer: &mut [u32], x: usize, y: usize, text: &str, color: u32, config: &Config) {
    let mut cx = x;
    for ch in text.chars() {
        if let Some(rows) = glyph(ch) {
            for (ry, bits) in rows.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) == 0 {
                        continue;
                    }
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let px = cx + col * 2 + dx;
                            let py = y + ry * 2 + dy;
                            if px < config.width && py < config.height {
                                set_pixel(buffer, px, py, color, config.width);
                            }
                        }
                    }
                }
            }
        }
        cx += 8;
    }
}
```

`draw_panel` 里每块滑块画完再补一段：放在 `for bar in bars` 的末尾、三次 `fill_rect` 之后。标签用 `match` 选，数字保留两位小数。

```rust
let label = match bar.param {
    Param::Force => "FORCE",
    Param::Friction => "FRICTION",
    Param::RMax => "R_MAX",
    Param::MouseForce => "MOUSE",
};
let text = format!("{} {:.2}", label, bar.param.get(config));
draw_text(buffer, bar.x, bar.y - 12, &text, 0xFFFFFF, config);
```

`y - 12` 让 10 像素高的字落在滑块上方；顶部 `use` 要补 `Param`。

### 7.4 本步怎么验证？

`cargo run`：每条滑块上方显示 `FORCE 0.08`、`FRICTION 0.98`、`R_MAX 80.00`、`MOUSE 5.50`；拖动时数字实时变，不依赖标题栏。

**Reward**：面板里能直接读出每个参数的名字和值。

## 8. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "feat(lec7): add live tuning sliders"
jj log
```

**Commit checklist**

- [ ] `cargo clippy` 没有未解释的警告
- [ ] `cargo test` 通过
- [ ] 拖 `force` / `r_max` 有肉眼可见的变化
- [ ] 拖滑块时粒子不被吸
- [ ] 面板数字实时更新
- [ ] `jj diff` 只包含 `src/*.rs`
- [ ] `jj log` 能看到 `feat(lec7)`

**Reward**：`jj log` 里出现 `feat(lec7)`，`@` 变成新的空 commit。

## 9. 什么时候算完成？

- [ ] `World` 里没有 `config` 字段；
- [ ] `step` 和 `draw_world` 都显式收 `&Config`；
- [ ] `App` 持有唯一一份 `Config`；
- [ ] 4 个滑块能拖，`force` / `r_max` 有肉眼可见变化；
- [ ] 拖滑块时粒子不被吸；
- [ ] 每条滑块上方用点阵字体显示标签和当前值；
- [ ] `cargo test` 绿；
- [ ] 已 commit。

## 10. 如果再加一个参数，要改哪里？

这是本集真正的收获：**变化有固定归属**。想加东西时，先问“它属于谁”，再只动那一个文件。

| 想加的东西 | 只改 | 不用动 |
| :-- | :-- | :-- |
| 一个新参数（比如 `jitter`） | `config.rs` + `view.rs` 的标签 `match` | `model.rs` / `app.rs` |
| 一种新视觉（比如网格） | `view.rs` | `model.rs` / `app.rs` / `config.rs` |
| 一种新输入（比如空格暂停） | `app.rs`（必要时 `model.rs` 的 `Input`） | `view.rs` |

加一个 `jitter` 的具体清单：

1. `Config` 加字段 `jitter: f32`，`Default` 给初值；
2. `Param` 加变体 `Jitter`；
3. `range` / `get` / `set` 各加一个 `Jitter` 分支；
4. `sliders()` 的数组里加上 `Param::Jitter`；
5. `view.rs` 的标签 `match` 加一行 `Param::Jitter => "JITTER"`；
6. `cargo run`：第五块滑块自动出现，能拖，数字实时变。

不需要改物理循环、不需要改 `step`、不需要改输入处理——因为参数是“环境”，粒子只读它。这就是 `1` 里把 `Config` 从 `World` 拿出来的回报。

## 11. 现在到哪了？

- `config.rs`：`Config` + `Param` + `impl Param` + `Slider` + `sliders()`；
- `model.rs`：粒子 + `step(&self, input, config)`，不再持有 `Config`；
- `view.rs`：粒子 + 光标 + `set_pixel` / `fill_rect` / `draw_panel` / `draw_text`；
- `app.rs`：窗口 + 输入 + `Config` + 拖动；
- `main.rs`：只启动，没改；
- 1 个测试；
- 参数能在运行时改，但还不能存盘。

## 12. 下一集会遇到什么？

参数调爽了会想存下来：下一集用 `serde` 把 `Config` 存成 `config.json`，启动时读、按一个键保存当前值。那时 `Serialize` 和 `Deserialize` 对称，文件和错误处理也各有落点。
