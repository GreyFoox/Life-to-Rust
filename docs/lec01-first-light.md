# lec1：第一束光

> 先跑，再解释。  
> 第一次打开：直接跳到 **§3** 敲代码；卡住再看 **§3.5** 的折叠参考。  
> 建仓库、装/配 jj 看 **§2**；跑通 + commit 后写 **§5.4**；jj 速查看 **§10**。  
> 本集结束：一颗粒子斜向移动，四边环绕；按 `Esc` 退出；commit。  
> 本集代码：`Cargo.toml` + `src/main.rs`，约 65 行。

---

## 0. 这一集要做出什么？

### 这一集想证明什么？

先证明一条端到端链路是通的：

```text
Particle 状态 → 每帧更新 → 画进 buffer → 推上窗口
```

这一集不追求“好看的粒子系统”，只追求**最小可运行的垂直切片**。

### 已经定了什么？

- 窗口 900×600，60 fps，深色背景。
- 一颗粒子，4×4 方块，青色。
- 初始位置 `(450, 300)`，速度 `(2.0, 1.2)` 像素/帧。
- 用 `f32::rem_euclid` 做四边环绕。
- `Esc` 退出。

### 明确不做什么？

- 不用 `Vec<Particle>`、`World`、`Renderer`、`Vec2`。
- 不做鼠标、拖尾、碰撞、随机。
- 不引入 `rand`；初始状态固定，方便复现。
- 不写单元测试：这一集还没有纯逻辑函数，视觉验收就是主检查器。

### 还有什么没定？

- 粒子大小、颜色、速度：先照抄，跑通后再调。
- 以后要不要把 4×4 方块换成圆/发光：第 5 集再决定。

### 怎么算通过？

- [ ] cargo run 能看到青色方块斜向移动
- [ ] 方块从右边出去，从左边回来；上下同理
- [ ] Esc 能退出，没有 panic
- [ ] 没有残影（每帧都清屏）

---

## 1. 为什么不先设计架构，而是痛了再改？

先做最小端到端切片：一颗粒子跑通「状态 → 更新 → 渲染 → 上屏」。

一个渐变窗口只验证渲染；一颗粒子同时验证窗口、循环、更新、上屏，所以先用它。

不预先设计 `Vec/World/Renderer/Vec2`。它们不是“架构要求”，而是某个具体痛点的解。

怎么判断“疼了”：

- 同样的代码第二次出现；
- 一个函数同时做两件事（更新 + 绘制）；
- 改一个需求要动三个地方；
- 测试必须开窗口才能跑；
- 性能数字开始难看。

疼了之后只做一件事：**抽一个缝，行为不变**。先写“现在哪里疼”，再改；改完用 `cargo run` 确认画面没变。

接下来会这样长：

| 痛点 | 抽出来的结构 |
|---|---|
| 1 个粒子 → 2,000 个 | `Vec<Particle>` + `World` |
| 更新和绘制混在一起 | `World::step` vs `Renderer::draw` |
| O(n²) 太慢 | `SpatialHash` |
| 规则写死 | `Rules` + 配置 |

这就是**延迟表示 + 修改局部性**：不先画架构图，但每次抽象都有具体的痛作为理由。先做单帧、让独立解码器读回原文，再扩展。

---

## 2. 怎么从空目录开始？

### 2.0 怎么装 jj、配身份？

Jujutsu（命令叫 `jj`）是 Git 兼容的版本控制工具。先记住四个和 Git 不一样的地方：

- **工作区本身就是一个 commit**（`@`），没有 staging area；
- 修改文件后，`jj` 在下一次命令时自动快照；
- `jj describe -m "..."` 给当前 commit 写 message；
- `jj new` 在当前 commit 之上开一个新的空 commit；`jj commit` = `describe` + `new`。

一张图：

```text
Git: working tree --(git add)--> index --(git commit)--> commit
jj:  working copy = @；改文件自动快照；jj commit 给 @ 写 message，再开一个新 @
```

所以 jj 没有“暂存区”这个概念；不需要 `git add`，也不会出现“改了但忘了 add”的状态。官方 Git 对照：https://jj-vcs.github.io/jj/latest/git-comparison/

> jj 还有 operation log：任何一次操作都可以 `jj undo` 回退。先改，坏了就 undo，不用重装仓库。

安装 jj 有两种常见方式，选择可下载的方式：

**A. 从 crates.io 编译（通用，慢一点）**

```bash
cargo install --locked --bin jj jj-cli
```

**B. 官方预编译二进制（快，但依赖 GitHub Releases 可达）**

去官方安装页下载对应平台的包：https://jj-vcs.github.io/jj/latest/install-and-setup/

示例按 jj 0.47.x 写；0.47.1 要求 Rust >= 1.97.1。版本不同时以 `jj --version` 和官方文档为准。`cargo install` 会装到 `~/.cargo/bin/jj`，确保它在 PATH 里；编译需要几分钟。

验证：

```bash
jj --version
```

配置身份。可以直接复用现有的 git 身份：

```bash
jj config set --user user.name "$(git config user.name)"
jj config set --user user.email "$(git config user.email)"
jj config list --user
```

如果 `git config` 是空的，就手动写：

```bash
jj config set --user user.name "NAME"
jj config set --user user.email "EMAIL"
```

#### 2.0.1 5 分钟 jj 实验（推荐，先玩坏再说）

不要拿 `particle-life` 练手；先在 `/tmp` 里建一个一次性仓库：

```bash
mkdir -p /tmp/jj-lab && cd /tmp/jj-lab
jj git init
echo hello > a.txt
jj status
jj commit -m "first"
jj log
jj undo
```

> 两个不要：不要用 `/temp`（Linux 的临时目录是 `/tmp`）；不要 `sudo jj`。`sudo` 不继承用户的 `~/.cargo/bin` PATH，还会把 `.jj`/`.git` 变成 root 所有。jj 是用户级工具，永远不用 sudo。

输出如下：

- `jj status` 里 `a.txt` 是新增；
- `jj commit` 后 `@` 变空，`@-` 是 `first`；
- `jj undo` 把刚才的 commit 撤掉，`a.txt` 回到未提交状态。

两个小坑：

- jj 默认没有 `cm` 别名；写全 `jj commit`。想少打字可以自己配 alias，但不急。
- 如果在改文件前就 `jj commit`，会得到一个 `(empty)` commit；`jj log` 会标 `(empty)`，这不是错。

这就是 jj 最值钱的地方：**先改，坏了 undo**。实验完 `cd` 回项目；`/tmp/jj-lab` 可以留着，也可以删。

先认三个符号，后面天天见：

```text
@    当前工作区 commit
@-   它的父 commit
@--  再上一层
```

`jj log` 会把它们画出来。官方教程：https://jj-vcs.github.io/jj/latest/tutorial/

**Reward**：`jj --version` 打印版本；`jj config list --user` 打印身份配置。

### 2.1 起点干净吗？

```bash
mkdir -p ~/rust-practice
cd ~/rust-practice
ls -la
```

目录中不应有 `particle-life`；其他文件可以保留。

**Reward**：`ls -la` 输出一个干净目录，没有旧项目干扰。

### 2.2 怎么建项目并初始化 jj？

```bash
cargo new particle-life --vcs none
cd particle-life
jj git init
```

预期：目录里出现 `.jj/` 和 `.git/`；`jj status` 能看到 `Cargo.toml` 和 `src/main.rs` 被标记为新增。

```bash
jj status
jj log
```

`jj log` 中，`@` 是当前工作区 commit，`@-` 是它的父 commit（空仓库的 root）。

> `--vcs none` 是故意的：VCS = Version Control System（Git/jj 这类工具）。Cargo 默认通常会 `git init`；这里让它别动，交给 `jj git init`。
> `jj git init` 默认创建 **colocated** 仓库：`.jj/` 和 `.git/` 并排，`git` 只读命令也能用；但提交/改历史用 `jj`。

此时目录里是：

```text
particle-life/
├── .jj/
├── .git/
├── Cargo.toml
└── src/
    └── main.rs
```

`.jj` 和 `.git` 是隐藏目录，`ls -a` 才看得到。

**Reward**：`jj status` 列出 `Cargo.toml`/`src`；`jj log` 画出 `@` 和 `@-`。

### 2.3 工具链能跑吗？

```bash
cargo run
```

预期输出：

```text
Hello, world!
```

这一步是为了把“工具链问题”和“minifb 问题”分开。先确认 `cargo` 本身是好的。

**Reward**：终端打印 `Hello, world!`。

### 2.4 怎么让 `target/` 不进版本控制？

新建 `particle-life/.gitignore`，内容只有一行：

```gitignore
/target
```

`.gitignore` 对 jj 同样生效，因为 jj 用 Git 后端。现在跑 `jj status`，`target/` 不应该出现在改动里。

**Reward**：`jj status` 里不再出现 `target/`。

### 2.5 怎么声明依赖？

把 `Cargo.toml` 整个换成：

```toml
[package]
name = "particle-life"
version = "0.1.0"
edition = "2024"

[dependencies]
minifb = "0.29"

[profile.dev]
opt-level = 1
```

三行解释：

- `minifb = "0.29"`：只负责开窗和把 `Vec<u32>` 像素推上屏，不负责模拟。
- `[profile.dev] opt-level = 1`：`cargo run` 默认不优化，粒子一多会卡；加一点优化，但保留调试信息。
- `edition = "2024"`：需要 Rust 1.85+；如果工具链更旧，保留 cargo 生成的 `2021`，代码写法不变。

**Reward**：`cargo build` 不再报 manifest / 依赖名错误。

### 2.6 依赖能编译吗？

```bash
cargo build
```

第一次会编译 `minifb` 和它的依赖，大约 30 秒。预期最后一行：

```text
Finished `dev` profile [optimized + debuginfo] target(s) in ...
```

如果这里就报错，先停下来贴给我；不要带着依赖错误往下写代码。

---

**Reward**：终端出现 `Finished ...`，`minifb` 编译通过。

## 3. 怎么让窗口里出现一颗粒子？

先猜一下：这段代码跑起来，窗口里会出现什么？如果什么都没有，最可能的原因是什么？  
猜完再往下看。

### 3.0 这一步怎么学？

每一步一屏闭环：

1. 先用 3–5 行讲清这一步的 Rust 点；
2. 给一个 5–10 行的独立小例子；
3. 说明本步实现内容；
4. 用 `cargo check` / `cargo run` 验收；
5. 卡住再看本步末尾的折叠参考。

不要一次读完四步；写完一步，再下一步。

**Reward 规则**：每一步结束都必须有终端输出或窗口变化；没有就说明这一步还没完成。

**本集检查器**：终端输出 + 窗口；还没有单元测试。lec2 抽出 `World::step` 后加第一个 `#[test]`。

### 3.1 怎么定义一个粒子？

Rust 里怎么把两个 `f32` 绑成一个类型？

```rust
struct Point {
    x: f32,
    y: f32,
}

fn main() {
    let p = Point { x: 1.0, y: 2.0 };
    println!("{} {}", p.x, p.y);
}
```

这段在做什么：

- `struct Point` 定义了一个新类型，里面有两个 `f32` 字段；
- `Point { x: 1.0, y: 2.0 }` 是结构体字面量，字段必须全部写出来；
- `p.x` 读取字段；`println!` 里的 `{}` 会把 `f32` 显示成文本。


**本步实现**：

1. 在 `main` 上面定义 `struct Particle`，字段 `x: f32`、`y: f32`；
2. 在 `main` 里构造一颗粒子，坐标 `(450.0, 300.0)`，用 `println!` 打印出来。

**验收 / Reward**：`cargo run` 在终端打印类似 `particle at (450, 300)`。先看到这行字，再去开窗口。

### 3.2 怎么建窗口和像素缓冲？

> 平台：本教程以 Linux 桌面为主；Windows/macOS 的窗口依赖不同，按 minifb 的安装说明准备图形环境。

一维像素数组怎么创建、怎么按颜色写？

```rust
fn main() {
    let mut pixels = vec![0u32; 4];
    // 0x00RRGGBB
    pixels.fill(0xFF0000);
    pixels[1] = 0x00FF00;
    println!("{pixels:?}");
}
```

这段在做什么：

- `vec![0u32; 4]` 创建一个长度 4 的 `Vec<u32>`，每个元素都是 `0`；
- `pixels.fill(0xFF0000)` 把每个元素都改成同一个颜色；
- `pixels[1] = 0x00FF00` 用下标写单个像素；
- `0x00RRGGBB` 是颜色格式，红、绿、蓝各占 8 位。

像素下标：`y * WIDTH + x`。

> 读法：`0u32` 是“值为 0、类型为 `u32`”的字面量；`0x00FF00` 里的 `0x` 表示十六进制。

**本步实现**：

1. 文件顶部：`const WIDTH: usize = 900;`、`const HEIGHT: usize = 600;`
2. 在 `main` 里建 `Window`，标题 `"Particle Life - Day 1"`，尺寸 `WIDTH`/`HEIGHT`；
3. `window.set_target_fps(60);`
4. `let mut buffer = vec![0u32; WIDTH * HEIGHT];`
5. `let particle = Particle { x: 450.0, y: 300.0 };`
6. 用 `println!` 打印 `buffer.len()`。

API 签名：

```rust
Window::new(title: &str, width: usize, height: usize, opts: WindowOptions)
    -> Result<Window, minifb::Error>
window.set_target_fps(fps: usize)
```

**验收 / Reward**：`cargo run` 看到 `buffer: 540000 pixels`；窗口可能一闪而过，下一步才让它留住。会有 `unused` 警告，正常；不要加 `#[allow]`。

### 3.3 怎么先只开一个深色窗口？

函数怎么借一段像素来修改，而不拿走整个 `Vec`？

```rust
fn fill(buf: &mut [u32]) {
    buf.fill(0x101018);
}

fn main() {
    let mut buffer = vec![0u32; 4];
    fill(&mut buffer);
    println!("{buffer:?}");
}
```

这段在做什么：

- `fill` 接收 `&mut [u32]`，意思是“借一段可写的像素”，不拥有 `Vec`；
- 调用 `fill(&mut buffer)` 时，`&mut Vec<u32>` 会自动变成 `&mut [u32]`；
- 函数返回后，`buffer` 的改动还在，因为借的是同一块内存。


**本步实现**：

- `while window.is_open() && !window.is_key_down(Key::Escape) { ... }`
- 循环里先只做两件事：
  1. `buffer.fill(0x101018);`
  2. `window.update_with_buffer(&buffer, WIDTH, HEIGHT)`，错误用 `.expect(...)` 先顶着。

**验收 / Reward**：`cargo run` 看到深色窗口，`Esc` 退出。**先不要画方块。**

### 3.4 怎么把粒子画成方块？

小数坐标怎么变成数组下标？

```rust
fn main() {
    let x: f32 = 3.9;
    let i = x as usize;
    println!("{i}"); // 3，直接截断
}
```

这段在做什么：

- `x as usize` 把 `f32` 转成 `usize`，直接截断小数（`3.9` → `3`）；
- 下标必须是 `usize`，不能直接用 `f32`；
- 负数转 `usize` 会变成 `0` 或巨大值，所以要先 `rem_euclid` 再转。

**本步实现**：

- `const PARTICLE_SIZE: usize = 4;`
- `fn draw_particle(buffer: &mut [u32], p: &Particle)`
- `p.x as usize`、`p.y as usize`
- 4×4 双层循环
- 越界跳过
- 颜色 `0x7DF9FF`
- 在 `buffer.fill(...)` 之后调用 `draw_particle(&mut buffer, &particle);`

**Trick：二维坐标压成一维下标**

`buffer` 是一维的：先存第 0 行，再存第 1 行。屏幕坐标 `(x, y)` 用行优先映射：

```rust
// Row-major: y * WIDTH + x maps (x, y) to a flat pixel index.
buffer[y * WIDTH + x] = 0x7DF9FF;
```

`y * WIDTH` 跳过前面 `y` 整行，`+ x` 走到这一行的第 `x` 列。

> 别写成 `x * HEIGHT + y`：那是列优先，会把图像转置；非方形窗口还会越界。

**验收 / Reward**：`cargo run` 看到 4×4 青色方块，`Esc` 退出。

**卡住再看循环骨架**：

<details>
<summary>4.4 循环骨架（先自己写，卡住再展开）</summary>

```rust
for dy in 0..PARTICLE_SIZE {
    for dx in 0..PARTICLE_SIZE {
        let x = px + dx;
        let y = py + dy;
        if x < WIDTH && y < HEIGHT {
            // 这里写颜色
        }
    }
}
```

</details>

### 3.5 卡住了看哪里？

先自己写；跑通后再展开对比。第一遍不要直接抄。

<details>
<summary>卡住再看：静止粒子参考实现</summary>

```rust
use minifb::{Key, Window, WindowOptions};

const WIDTH: usize = 900;
const HEIGHT: usize = 600;
const PARTICLE_SIZE: usize = 4;

struct Particle {
    x: f32,
    y: f32,
}

fn main() {
    let mut window = Window::new(
        "Particle Life - Day 1",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .expect("failed to open window");

    window.set_target_fps(60);

    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let particle = Particle { x: 450.0, y: 300.0 };

    while window.is_open() && !window.is_key_down(Key::Escape) {
        buffer.fill(0x101018);
        draw_particle(&mut buffer, &particle);
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("failed to update window");
    }
}

fn draw_particle(buffer: &mut [u32], p: &Particle) {
    let px = p.x as usize;
    let py = p.y as usize;

    for dy in 0..PARTICLE_SIZE {
        for dx in 0..PARTICLE_SIZE {
            let x = px + dx;
            let y = py + dy;
            if x < WIDTH && y < HEIGHT {
                // Row-major: y * WIDTH + x maps (x, y) to a flat pixel index.
                buffer[y * WIDTH + x] = 0x7DF9FF;
            }
        }
    }
}
```

</details>

> 参考实现里保留了英文注释：`// Row-major: y * WIDTH + x ...`。

运行：

```bash
cargo run
```

第一次会编译 `minifb`，约 30 秒；之后是秒开。

**预期结果**：

- 一个 900×600 的深色窗口；
- 正中间附近有一个 4×4 的青色方块（左上角在 450,300）；
- 按 `Esc` 窗口关闭。

**如果没看到**：

- 窗口开了但全黑：检查 `draw_particle` 是否被调用、颜色是否 `0x7DF9FF`、坐标是否在屏幕内。
- 没窗口：`echo $DISPLAY`；为空说明当前终端没有图形环境。具体值取决于桌面环境（常见 `:0` 或 `:1`），不要照抄。
- 编译报错：先看错误第一行的 `error[EXXXX]` 和箭头指向的行，再看下面的 `help:`。

---

## 4. 怎么让它动起来？

先猜：速度是 `(2.0, 1.2)`，粒子从 `(450, 300)` 出发。它先碰到哪条边？碰边后是停住、反弹，还是从另一边出来？  
猜完再改。

### 4.1 为什么需要 `mut` 和 `rem_euclid`？

怎么让坐标循环回到 `[0, n)`？

```rust
fn main() {
    let mut n = 1.0_f32;
    n += 2.0; // 没有 mut 这里编译不过

    // rem_euclid(4.0) always returns [0, 4).
    for x in [-1.0_f32, 0.0, 9.0] {
        println!("{x} -> {}", x.rem_euclid(4.0));
    }
}
```

输出：

```text
-1 -> 3
0 -> 0
9 -> 1
```

这段在做什么：

- `let mut n` 允许修改 `n`；没有 `mut`，`n += 2.0` 编译不过；
- `rem_euclid(4.0)` 把任意浮点数映射到 `[0, 4)`；
- `-1.0` 变成 `3.0`，`9.0` 变成 `1.0`；
- 在项目里，`(x + vx).rem_euclid(WIDTH as f32)` 让粒子从右边出去后从左边回来。

**读法：`1.0_f32` 是什么**

- `1.0_f32` 是带类型后缀的字面量：值是 `1.0`，类型是 `f32`；
- 等价于 `let n: f32 = 1.0;`；
- `1.0f32` 也能写，下划线只是分隔符；
- 同理 `0u32` 是 `u32` 的 `0`，`0x7DF9FF` 是十六进制整数；
- 它不是 cast；`1.0 as f32` 才是 cast。

**`rem_euclid` 和 `mod` 的关系**

- 对正数 `n`，`x.rem_euclid(n)` 就是数学上的 `x mod n`，结果在 `[0, n)`；
- Rust 的 `%` 是截断余数：`-1.0 % 4.0` 还是 `-1.0`，可能为负；
- Python 的 `%` 对正数 `n` 也是非负，和 `rem_euclid` 一致；
- 这里 `WIDTH`/`HEIGHT` 都是正数，所以可以直接把 `rem_euclid` 当 `mod` 用。


**本步修改**（下面用 `position` 和 `draw_particle`；函数名不同时，按实际名称替换）：

1）`Particle` 加两个字段：

```diff
 struct Particle {
     x: f32,
     y: f32,
+    vx: f32,
+    vy: f32,
 }
```

2）`position` 要能改，并给初速度：

```diff
- let position = Particle { x: 450.0, y: 300.0 };
+ let mut position = Particle { x: 450.0, y: 300.0, vx: 2.0, vy: 1.2 };
```

3）在 `buffer.fill(...)` 之后、`draw_particle(...)` 之前加两行：

```diff
     buffer.fill(0x101018);
+
+    position.x = (position.x + position.vx).rem_euclid(WIDTH as f32);
+    position.y = (position.y + position.vy).rem_euclid(HEIGHT as f32);
+
     draw_particle(&mut buffer, &position);
```

4）跑 `cargo run`。

**验收 / Reward**：方块斜向右下移动；从右边出去后从左边回来，上下同理。

**卡住再看参考实现**：

<details>
<summary>卡住再看：运动参考实现</summary>

```rust
use minifb::{Key, Window, WindowOptions};

const WIDTH: usize = 900;
const HEIGHT: usize = 600;
const PARTICLE_SIZE: usize = 4;

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

fn main() {
    let mut window = Window::new(
        "Particle Life - Day 1",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .expect("failed to open window");

    window.set_target_fps(60);

    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut particle = Particle {
        x: 450.0,
        y: 300.0,
        vx: 2.0,
        vy: 1.2,
    };

    while window.is_open() && !window.is_key_down(Key::Escape) {
        buffer.fill(0x101018);

        particle.x = (particle.x + particle.vx).rem_euclid(WIDTH as f32);
        particle.y = (particle.y + particle.vy).rem_euclid(HEIGHT as f32);

        draw_particle(&mut buffer, &particle);
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("failed to update window");
    }
}

fn draw_particle(buffer: &mut [u32], p: &Particle) {
    let px = p.x as usize;
    let py = p.y as usize;

    for dy in 0..PARTICLE_SIZE {
        for dx in 0..PARTICLE_SIZE {
            let x = px + dx;
            let y = py + dy;
            if x < WIDTH && y < HEIGHT {
                // Row-major: y * WIDTH + x maps (x, y) to a flat pixel index.
                buffer[y * WIDTH + x] = 0x7DF9FF;
            }
        }
    }
}
```

</details>

### 4.2 改一个参数会发生什么？

改一个数，跑一次，观察差异；改完记得改回来。

1. 把 `vx` 改成 `0.0`：粒子还动吗？为什么？
2. 把 `vx` 改成 `20.0`：它还会从左边回来吗？
3. 把 `vy` 改成 `-1.2`：方向变了吗？`rem_euclid` 对负数还成立吗？

这三个实验是为了建立“参数 → 行为”的直觉，不用提交，也不用写报告。

---

**Reward**：改一个参数，画面立刻变；开始有“这是我的世界”的感觉。

## 5. 怎么确认它真的对了，并提交？

### 5.1 提交前要跑哪三件套？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
```

- `cargo fmt`：统一格式；如果它改了文件，重新跑一次 `cargo run`。
- `cargo clippy`：静态检查；有建议先读懂再改，不要盲目 `#[allow]`。
- `cargo test`：这一集是 `running 0 tests`，正常；还没有纯逻辑函数。下一集抽出 `World::step` 后才加第一个测试。
- `cargo run`：最后用眼睛验收。

**Reward**：`cargo fmt` / `clippy` 干净，`cargo test` 通过，`cargo run` 窗口仍然能动。

### 5.2 怎么用 jj 提交？

```bash
jj status
jj diff
jj commit -m "feat(lec1): add moving particle"
jj log
```

> message 规范：[Conventional Commits](https://www.conventionalcommits.org/)

- `jj status`：看当前改动；没有 staging area，不需要 `git add`。
- `jj diff`：看具体 diff。
- `jj commit`：把 message 写到当前 commit，并自动开一个新的空 `@`。
- `jj log`：应该看到 `@`（空）和 `@-`（`feat(lec1): add moving particle`）。

**Commit message 格式（Conventional Commits）**

```text
<type>(<scope>): <description>
```

- `feat`：新功能；`fix` / `docs` / `refactor` / `test` / `chore` 也常用；
- `scope` 可省；这里用 `lec1` 标第 1 集；
- 描述用祈使句、小写、不加句号；
- 规范：[Conventional Commits](https://www.conventionalcommits.org/)

> 规范只管 commit message，不管 diff 里有哪些文件；文件是否拆成多个 commit，是另一个问题。

如果 message 写错了：

```bash
jj describe -m "新的 message"      # 还没 commit 时
jj describe @- -m "新的 message"   # 已经 commit 后
```

如果手滑了：

```bash
jj undo
```

> 这一集只有一个 commit。不要把 `cargo fmt` 的格式改动单独拆成一个 commit；第一集还没有那么多历史要讲。

**Commit checklist**

- [ ] `cargo fmt` 没有留下格式问题
- [ ] `cargo clippy` 没有未解释的警告
- [ ] `cargo test` 通过（现在 0 tests；lec2 加第一个）
- [ ] `cargo run` 能看到方块动
- [ ] `jj diff` 只包含预期文件：`Cargo.toml`、`Cargo.lock`、`src/main.rs`、`.gitignore`
- [ ] `target/` 不在 diff 里
- [ ] `jj commit -m "feat(lec1): add moving particle"`
- [ ] `jj log` 能看到 `feat(lec1)`
- [ ] message 符合 [Conventional Commits](https://www.conventionalcommits.org/) 的 `<type>(<scope>): <description>`
- [ ] 写错了：`jj describe @- -m "..."` 或 `jj undo`

> `Cargo.lock` 是二进制项目要提交的；`target/` 不提交。commit 是带证据的 checkpoint，不是“保存一下”。

**Reward**：`jj log` 里出现 `feat(lec1)`，`@` 变成新的空 commit。

### 5.3 什么时候算完成？

- [ ] cargo run 能看到青色方块斜向移动
- [ ] 四边都能环绕，没有 panic
- [ ] Esc 能退出
- [ ] 没有残影（每帧都 buffer.fill）
- [ ] cargo fmt 后 cargo run 仍正常
- [ ] cargo clippy 没有未解释的警告
- [ ] cargo test 通过（0 tests 也算通过）
- [ ] 能用三句话解释：Particle 是事实源；buffer 是派生；每帧先更新再画
- [ ] jj log 能看到 feat(lec1) 和空的 @
- [ ] 已 commit：feat(lec1): add moving particle

---

### 5.4 怎么用三行笔记逆向出设计？

不要提前写。先让方块动起来、commit，再回头用三行命名刚才发生的事：

- 链路：哪一步产生了状态，哪一步改了状态，哪一步把状态变成像素？
- 事实源 / 派生：哪个东西没了就恢复不了？哪个东西删了还能重算？
- 为什么现在不抽象：哪个抽象现在还没有第二个使用者？

写完后可以对照这个示例：

```text
1. 链路：Particle 状态 → 每帧更新 → 画进 buffer → 推上窗口。
2. Particle 是事实源，buffer 是派生；buffer 存盘不能恢复粒子。
3. 现在不抽 Vec/World，是因为只有一个粒子、一个使用者；等 2000 个粒子时再抽。
```

**Reward**：最后跑一次 `cargo run` + `jj log`：看到的不只是一个窗口，是一个能动的项目和一条可回退的历史。

---

## 6. 如果规模变大，哪里会先坏？

不用写答案，先在心里过一遍；想清楚比写下来重要。

1. 如果明天要画 2,000 个粒子，当前代码哪一行会先撑不住？为什么？
2. 如果要把方块换成圆形/发光，应该改 `main` 还是 `draw_particle`？为什么？
3. `Particle` 是事实源，`buffer` 是派生。如果把 `buffer` 存到磁盘再读回来，能恢复粒子状态吗？为什么？
4. 当前 `draw_particle` 依赖 `WIDTH`/`HEIGHT` 常量。如果窗口可缩放，需要改哪里？

---

## 7. 换一个项目，这些能力还能用吗？

学完这一集，应能在**另一个项目**里独立写出：

- 一个 `struct`，用结构体字面量创建，读取字段；
- 一个只读函数 `fn show(p: &Point)` 和一个原地修改函数 `fn shift(p: &mut Point, dx: f32)`；
- 一个接收 `&mut [u32]` 的函数，往调用方的缓冲里写数据；
- 用 `as` 在 `f32` 和 `usize` 之间转换；
- 用 `rem_euclid` 做循环坐标；
- 用 `Vec<u32>` 当像素缓冲，用 `y * WIDTH + x` 定位。

---

## 8. 现在到哪了？

```text
现在能跑：cargo run → 青色方块斜向移动，四边环绕，Esc 退出
已 commit：feat(lec1): add moving particle

本集概念：struct / & 与 &mut / f32 与 usize / Vec<u32> / rem_euclid
设计点：垂直切片；Particle 是事实源，buffer 是派生；draw_particle 只依赖最小接口
还没做：Vec<Particle>、World、Renderer、Vec2、测试、鼠标
```

---

## 9. 下一集会遇到什么？

下一集，粒子会从 1 个变成 2,000 个。教程：[lec02-swarm.md](./lec02-swarm.md)。

第一次会遇到：

- `Vec<Particle>` 的所有权：`main` 拥有它，`draw` 只能借；
- 为什么不能一边 `for p in &mut particles` 一边 `for p in &particles`；
- 什么时候该把 `Particle` 从 `main.rs` 抽到 `particle.rs`——不是“老师要求”，而是“再不抽，`main.rs` 就看不下去了”。

那时会先疼，再抽象。这比一开始就上六个模块更像真实项目。

---

## 10. jj 命令忘了怎么办？

| 目标 | 命令 |
|---|---|
| 看状态 | `jj status` / `jj st` |
| 看历史 | `jj log` |
| 看当前改动 | `jj diff` |
| 给当前 change 写 message | `jj describe -m "..."` |
| 提交并开始下一个 | `jj commit -m "..."` |
| 开一个新的空 change | `jj new` |
| 撤销上一次 jj 操作 | `jj undo` |
| 看某个命令帮助 | `jj help <command>` |

再记一遍：

```text
@    当前工作区 commit
@-   它的父 commit
```

- 没有 staging area，改完直接 `jj commit`。
- `jj commit` = 给当前 change 写 message + 开一个新的空 `@`。
- 手滑先 `jj undo`，不要急着重装。

官方文档：

- [Jujutsu 主页](https://jj-vcs.github.io/jj/latest/)
- [官方教程](https://jj-vcs.github.io/jj/latest/tutorial/)
- [Git 兼容说明](https://jj-vcs.github.io/jj/latest/git-compatibility/)
- [CLI 参考](https://jj-vcs.github.io/jj/latest/cli-reference/)
