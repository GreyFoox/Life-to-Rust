# lec7：带着滑块调参

> 前置：lec6 已 commit；5 个文件、纯 `step`、1 个 test。  
> 本集目标：`Config` 移出 `World`；右侧 4 个滑块实时改参数；数值显示在标题。  
> 代码量：约 120 行，新增 `Param` / `Slider`。

## 0. 这一集要做出什么？

### 这一集想证明什么？

- 参数是“环境”，不是粒子状态；
- 改参数不碰物理代码；
- 拖一下就看到效果，不用重启、不用重编译。

### 已经定了什么？

- `Config` 从 `World` 挪到 `App`；
- `World::step(&self, input, config)`、`draw_world(buffer, world, config, input)` 显式收 `&Config`；
- 4 个滑块：`force` / `friction` / `r_max` / `mouse_force`；
- 滑块在右侧面板；按下落在面板上只调参，不施加粒子力；
- 数值显示在窗口标题（minifb 没有文字渲染）。

### 明确不做什么？

- 不做文字 / 字体渲染；
- 不做 JSON 预设（下一集）；
- 不做输入框、滚轮、多页参数；
- 不改颜色和物理公式。

### 怎么算通过？

- 拖 `force`，粒子聚散立刻变；
- 拖 `r_max`，作用半径跟着变；
- 拖滑块时不会吸粒子；
- 标题数值实时更新；
- `cargo test` 绿；
- `jj commit`。

## 1. 为什么要让 Config 离开 World？

现在 `World { particles, config }`，每帧 `step` 返回一份克隆。参数被状态“带着走”：

- 改参数等于改状态，和“纯 `step`”的边界混在一起；
- 测试想换参数，得重建整个 `World`；
- 参数不是“这一刻的粒子状态”，是外部环境。

所以：`App` 持 `Config`，`step` / `draw_world` 显式收 `&Config`。lec6 结尾已经预告了这一步：热调参时把 `Config` 从 `World` 外置到 `App`。

代价：函数签名多一个参数，4 个调用点要改；`World` 不再自带参数，测试要自己传。

## 2. 怎么用 enum 表示“哪一个滑块”？

### 2.1 怎么从几个固定值里选一个？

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
- 项目里 4 个滑块各对应一个 `Param` 变体，`match` 负责“取当前值 / 写新值 / 给范围”。

### 2.2 本步怎么把 Config 挪到 App？

**本步实现**：

1. `model.rs` 的 `World` 删掉 `config` 字段，只剩 `particles`；
2. `World::new(config: &Config)`：生成粒子时从 `config` 读 `count` / `width` / `height` / `seed` / `colors`，不再存一份；
3. `World::step(&self, input: &Input, config: &Config) -> World`：内部把 `next.config.x` 改成 `config.x`；
4. `view.rs` 的 `draw_world(buffer, world, config, input)`，`config` 用参数，不再 `&world.config`；
5. `app.rs` 的 `App` 加字段 `config: Config`，`new` 里存下来；
6. `run` 里调用改成 `self.world.step(&input, &self.config)`、`draw_world(..., &self.config, &input)`；
7. 测试改成 `World::new(&cfg)`、`world.step(&input, &cfg)`。

**预期结果**：`cargo test` 还是 `1 passed`；`cargo run` 画面和 lec6 一模一样——这一步只是搬参数，不加功能。

## 3. 怎么把鼠标位置换算成参数值？

### 3.1 怎么把 0..1 映射到 min..max？

```rust
fn main() {
    let (x0, x1) = (100.0f32, 300.0);
    let (min, max) = (0.5, 2.0);
    for mx in [100.0, 200.0, 300.0] {
        let t = ((mx - x0) / (x1 - x0)).clamp(0.0, 1.0);
        println!("{:.2}", min + t * (max - min));
    }
}
```

输出：

```text
0.50
1.25
2.00
```

这段在做什么：

- 先把鼠标 x 归一化成 `t`：滑块最左是 `0`，最右是 `1`；
- `clamp(0.0, 1.0)` 保证拖出边界也算两端；
- `100.0f32` 的后缀只是为了确定类型；项目里鼠标坐标本来就是 `f32`，不会遇到 `E0689` 那种歧义；
- 再按 `min + t * (max - min)` 缩放到参数区间；
- 项目里 `force` 用 `0.0..=0.3`、`friction` 用 `0.80..=1.0`、`r_max` 用 `20.0..=200.0`、`mouse_force` 用 `0.0..=20.0`。

### 3.2 本步怎么算滑块的值？

**本步实现**：

1. `config.rs` 加 `pub(crate) enum Param { Force, Friction, RMax, MouseForce }`；
2. `Param` 上加三个方法：`range() -> (f32, f32)`、`get(&Config) -> f32`、`set(&mut Config, f32)`，内部用 `match`；
3. 加 `pub(crate) struct Slider { param: Param, x: usize, y: usize, w: usize, h: usize }`；
4. 加 `pub(crate) fn sliders(config: &Config) -> Vec<Slider>`：面板贴右边，宽 150，四个滑块从上往下排，每个高 16、间隔 70；
5. 滑块横向范围用 `(x, x + w - 1)` 算 `t`，再 `set` 进 `config`。

**预期结果**：`cargo check` 通过；还没有界面，但 `Param` 的 `get` / `set` 拿 `Config` 能来回改。

## 4. 怎么知道在拖哪一个滑块？

### 4.1 怎么用 Option 记住“正在拖”？

`Option<Param>` 有两种状态：`None`（没在拖）、`Some(Param::Force)`（正在拖 force）。这和鼠标位置 `Option<(f32, f32)>` 是同一个形状，不用新语法。

判断“点是否在矩形里”：`x >= x0 && x < x0 + w && y >= y0 && y < y0 + h`。

### 4.2 本步怎么接上鼠标？

**本步实现**：

1. `App` 加字段 `dragging: Option<Param>`，初值 `None`；
2. `run` 每帧顺序：先 `read_input`，再处理拖动，再 `step`，再画；
3. 左键按下且鼠标落在某个滑块矩形内 → `dragging = Some(param)`，并立刻按当前 x 设一次值；
4. 左键仍按着且 `dragging` 有值 → 每帧按 x 更新对应参数；
5. 左键松开 → `dragging = None`；
6. 拖动期间把 `input.left` 置 `false`，避免同时吸粒子；
7. `cargo run`：拖滑块粒子不乱动，放开后再按左键恢复正常吸引。

**预期结果**：能拖，但还看不见滑块——下一步画出来。

## 5. 怎么把滑块画出来？

### 5.1 怎么画一条实心矩形？

复用 `view.rs` 里的 `add_pixel`，两层循环从 `(x, y)` 写到 `(x + w, y + h)` 就行；新 API 只有一个 `for`，不用示例。

### 5.2 本步怎么画面板和滑块？

**本步实现**：

1. `draw_world` 末尾调 `draw_panel(buffer, config, sliders)`；
2. 面板底色 `0x181820`，整块铺满右侧 150 像素；
3. 每个滑块先画底槽 `0x303040`，再按 `t` 画高亮部分 `0x7C9CFF`；
4. 高亮末端画 4×16 的白色方块当“把手”；
5. 面板最后画，盖在粒子上；拖动时把手位置实时变。

**预期结果**：右边一列四条滑块，拖动时亮条和把手跟着鼠标走。

## 6. 怎么把数值显示出来？

### 6.1 怎么拼字符串、改窗口标题？

```rust
use minifb::{Key, Window, WindowOptions};

fn main() {
    let mut w = Window::new("Title", 320, 200, WindowOptions::default()).unwrap();
    w.set_title(&format!("force {:.2}", 0.08));
    let buf = vec![0u32; 320 * 200];
    while w.is_open() && !w.is_key_down(Key::Escape) {
        w.update_with_buffer(&buf, 320, 200).unwrap();
    }
}
```

这段在做什么：

- `format!` 和 `println!` 一样拼字符串，但返回 `String` 不打印；
- `{:.2}` 保留两位小数；
- `set_title(&str)` 改窗口标题，窗口开着也能改；
- 标题就是本项目的“文字面板”——minifb 没有字体，画字要自带点阵，不值当。

### 6.2 本步怎么把四个值放进标题？

**本步实现**：

1. `run` 每帧（或参数变化时）拼一行：`force` / `friction` / `r_max` / `mouse` 四个值，各自带精度（`.2` / `.2` / `.0` / `.1`）；
2. `self.window.set_title(&text)`；
3. 拖动时标题立刻变，松手后保持。

**预期结果**：标题显示四个当前值，拖滑块时数字实时跳动。

## 7. 本步怎么分几次做？

**本步实现**：

1. **第一步**：只做 2.2（Config 外置），`cargo test` + `cargo run` 过，画面不变；
2. **第二步**：加 `Param` / `Slider` / `sliders()`，`cargo check` 过；
3. **第三步**：接拖动（4.2），`cargo run` 里拖一下，`cargo test` 仍绿；
4. **第四步**：画面板（5.2）；
5. **第五步**：标题（6.2）；
6. 每步只跑一次 `cargo check`，哪一步乱了就退回上一版。

**预期结果**：五步之后，右侧有滑块，拖动实时改参数，标题显示数值。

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
- [ ] 标题数值实时更新
- [ ] `jj diff` 只包含 `src/*.rs`
- [ ] `jj commit -m "feat(lec7): add live tuning sliders"`
- [ ] `jj log` 能看到 `feat(lec7)`

**Reward**：`jj log` 里出现 `feat(lec7)`，`@` 变成新的空 commit。

## 9. 下一集会遇到什么？

参数调爽了会想存下来：下一集用 `serde` 把 `Config` 存成 `config.json`，启动时读、按一个键保存当前值。那时 `Serialize` 和 `Deserialize` 对称，文件和错误处理也各有落点。
