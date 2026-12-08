# lec4：用手搅动粒子

> 前置：lec3 已 commit；三个双色团在追。  
> 本集目标：左键吸引、右键排斥。  
> 代码量：约 40 行。

## 0. 这一集要做出什么？

### 这一集想证明什么？

- 鼠标只是另一个“力源”，不用改 `RULES`；
- 输入 → 力 → 速度，和粒子之间的力同构；
- 先能用手搅动，再谈视觉。

### 已经定了什么？

- 左键吸引、右键排斥；
- 只影响鼠标半径内的粒子；
- 不改 `RULES` / `World` / CLI / test。

### 明确不做什么？

- 不做 UI 滑块；
- 不加空间哈希 / 并发；
- 不做滚轮生成/擦除（用不上）；
- 不改颜色和绘制风格（lec5 再动）。

### 怎么算通过？

- 按住左键，附近粒子被吸向光标；
- 按住右键，粒子被推开；
- `jj commit`。

## 1. 为什么鼠标能多出一种力？

粒子之间靠 `RULES` 和距离互动；鼠标不是粒子，没有 `kind`，也不在 `Vec` 里。

对每颗粒子来说，鼠标只是一颗临时力源：位置 `(mx, my)`、半径 `MOUSE_RADIUS`、强度 `MOUSE_FORCE`。公式和邻居力一样，只是没有表值。

## 2. 怎么读鼠标？

### 2.1 怎么拿鼠标位置和按键？

```rust
use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

fn main() {
    let mut window = Window::new("mouse", 400, 300, WindowOptions::default()).unwrap();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update();
        let pos = window.get_mouse_pos(MouseMode::Clamp);
        let left = window.get_mouse_down(MouseButton::Left);
        let right = window.get_mouse_down(MouseButton::Right);
        window.set_title(&format!("{pos:?} left={left} right={right}"));
    }
}
```

这段在做什么：

- `get_mouse_pos(MouseMode::Clamp)` 返回 `Option<(f32, f32)>`，左上角是 `(0, 0)`；
- `Clamp` 把坐标限制在窗口内；`Discard` 在窗口外返回 `None`；
- `get_mouse_down` 查按键是否按住；
- 用标题显示，避免每帧刷终端。

### 2.2 Option 和 if let 是什么？

```rust
fn main() {
    let pos: Option<(f32, f32)> = Some((1.0, 2.0));
    if let Some((x, y)) = pos {
        println!("{x} {y}");
    } else {
        println!("no mouse");
    }
}
```

这段在做什么：

- `Option<T>` 只有两种值：`Some(T)` 或 `None`；
- `Some((1.0, 2.0))` 是“有坐标”；
- `if let Some((x, y)) = pos` 匹配成功就绑定 `x` / `y`；
- `None` 走 `else`；
- `get_mouse_pos` 返回的就是 `Option<(f32, f32)>`。

### 2.3 f32 怎么变成数组下标？

```rust
fn main() {
    let m = 3.9f32;
    let p = m as usize;
    println!("{p}");
}
```

这段在做什么：

- `as usize` 把 `f32` 转成整数，小数直接截断（3.9 → 3）；
- 下标必须是 `usize`，不能拿 `f32` 直接索引；
- 负数 / NaN 会饱和成边界值，所以先 `Clamp` 再转；
- 项目里就是 `px = mx as usize`。

### 2.4 闭包是什么？

```rust
fn main() {
    let mut xs = vec![1, 2, 3, 4];
    xs.retain(|x| x % 2 == 0);
    println!("{xs:?}");
}
```

这段在做什么：

- `|x| x % 2 == 0` 是闭包：`x` 是参数，表达式是返回值；
- `retain` 对每个元素调用，返回 `true` 就保留；
- `map(|(_, y)| y)` 同理：拆 tuple，返回 `y`；
- 滚轮擦除原本用 `retain(|p| ...)`，读滚轮用 `map(|(_, y)| y)`；滚轮删了，闭包语法补在这里。

### 2.5 本步怎么先把鼠标画出来？

**本步实现**：

1. `use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};`
2. 帧循环里取 `let mouse = window.get_mouse_pos(MouseMode::Clamp);`
3. `if let Some((mx, my)) = mouse { ... }` 拆开；
4. `let (px, py) = (mx as usize, my as usize);`
5. 画 3×3：`x = px + dx`、`y = py + dy`，`x < WIDTH && y < HEIGHT` 才写 `buffer[y * WIDTH + x] = 0xFFFFFF`；`0..3` 只是点的大小，想小改 `0..2`；
6. 放在 `update_with_buffer` 之前；
7. `cargo run`，移动鼠标。

**预期结果**：光标处有一个白点跟着走，粒子照旧在追。

## 3. 怎么用左键吸引？

### 3.1 鼠标到粒子的力怎么算？

鼠标和粒子之间只有三件事：

- 方向：`dx = mx - p.x`、`dy = my - p.y`；
- 距离：`r = (dx * dx + dy * dy).sqrt().max(1.0)`；
- 强度：`f = (1.0 - r / MOUSE_RADIUS) / r * MOUSE_FORCE`。

只处理 `r < MOUSE_RADIUS`；然后 `p.vx += dx * f`、`p.vy += dy * f`。这段由你在 3.3 写，教程不给代码。

### 3.2 左键状态和批量改速度怎么写？

```rust
use minifb::{Key, MouseButton, Window, WindowOptions};
struct Item { vx: f32 }

fn main() {
    let mut window = Window::new("left", 400, 300, WindowOptions::default()).unwrap();
    let mut items = vec![Item { vx: 0.0 }, Item { vx: 0.0 }];
    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update();
        if window.get_mouse_down(MouseButton::Left) {
            for item in &mut items {
                item.vx += 0.5;
            }
        }
    }
    println!("{} {}", items[0].vx, items[1].vx);
}
```

这段在做什么：

- `get_mouse_down(MouseButton::Left)` 返回 `bool`，按住为 `true`；
- `if` 只在按住时执行；
- `for item in &mut items` 借整组，循环里改每个元素；
- `item.vx += 0.5` 改原数据，不是副本；
- 项目里把 `0.5` 换成每颗粒子的 `dx * f`。

### 3.3 本步怎么按住左键吸？

**本步实现**：

1. 加 `const MOUSE_RADIUS: f32 = 150.0;`、`const MOUSE_FORCE: f32 = 0.05;`
2. 在粒子力循环结束后、移动循环前：`let mouse = window.get_mouse_pos(MouseMode::Clamp);`、`let left = window.get_mouse_down(MouseButton::Left);`；
3. `if let Some((mx, my)) = mouse { if left { for p in &mut particles { ... } } }`
4. 每个粒子算 `dx` / `dy` / `r2`；只处理 `r2 < MOUSE_RADIUS²`；
5. `let r = r2.sqrt().max(1.0); let f = (1.0 - r / MOUSE_RADIUS) / r * MOUSE_FORCE;`
6. `p.vx += dx * f; p.vy += dy * f;`
7. `cargo run`，按住左键在画面上划。

**预期结果**：附近粒子被吸向光标，拖出一团跟着鼠标走。

## 4. 怎么用右键排斥？

### 4.1 怎么让同一个力反号？

```rust
fn main() {
    let (left, right) = (true, false);
    let sign = if left { 1.0 } else if right { -1.0 } else { 0.0 };
    println!("{sign}");
}
```

这段在做什么：

- 左键 `+1`，右键 `-1`，都没按 `0`；
- 乘到力上，方向就反过来；
- 两个都按，左键优先。

### 4.2 本步怎么左右键一起处理？

**本步实现**：

1. 取 `let right = window.get_mouse_down(MouseButton::Right);`
2. `let sign = if left { 1.0 } else if right { -1.0 } else { 0.0 };`
3. `if sign != 0.0 { for p in &mut particles { ... p.vx += dx * f * sign; ... } }`
4. `cargo run`，左键吸、右键推。

**预期结果**：左键把粒子拉过来，右键把它们赶开。

## 5. 怎么调参、提交？

### 5.1 调参先动哪个数？

- 吸不动：`MOUSE_FORCE` 调大，或 `MOUSE_RADIUS` 调大；
- 直接把粒子甩飞：`MOUSE_FORCE` 调小；
- 生成太多：每次 `push` 的数量调小；
- 擦除太狠：`MOUSE_RADIUS` 调小。

一次只改一个。

### 5.2 怎么提交？

```bash
cargo fmt
cargo clippy
cargo run
jj status
jj diff
jj commit -m "feat(lec4): add mouse interaction"
jj log
```

**Commit checklist**

- [ ] `cargo clippy` 没有未解释的警告
- [ ] 左键吸、右键推都能用
- [ ] `jj diff` 只包含 `src/main.rs`
- [ ] `target/` 不在 diff 里
- [ ] `jj commit -m "feat(lec4): add mouse interaction"`
- [ ] `jj log` 能看到 `feat(lec4)`
- [ ] 写错了：`jj describe @- -m "..."` 或 `jj undo`

**Reward**：`jj log` 里出现 `feat(lec4)`，`@` 变成新的空 commit。

## 6. 什么时候算完成？

- [ ] 鼠标位置能读到；
- [ ] 左键吸引生效；
- [ ] 右键排斥生效；
- [ ] 没有 panic；
- [ ] `jj log` 能看到 `feat(lec4)`；
- [ ] 已 commit。

## 7. 现在到哪了？

- 三个双色团还在追；
- 鼠标是临时力源，不改 `RULES`；
- 左键吸、右键推；
- 还没有视觉打磨 / CLI / test；lec5、lec6 再动。

## 8. 下一集会遇到什么？

视觉：拖尾、发光、颜色混合。第一次让画面“好看”，而不只是“能动”。
