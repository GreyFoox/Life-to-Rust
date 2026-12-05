# lec12：把力法则做成插件

> 前置：lec11 已 commit；`Config` 能存 JSON。  
> 本集目标：把“力怎么算”抽成 `trait`，运行时切换；用 `macro_rules!` 消掉滑块代码的重复。  
> 代码量：约 100 行。

## 0. 这一集要证明什么？

### 能证明什么？

- `trait` 把“同一件事的不同做法”收成一个接口；
- `Box<dyn Trait>` 让选择发生在运行时，`enum` 分发让选择发生在编译期；
- 宏只在“重复已经痛了”的时候用。

### 明确不做什么？

- 不做插件热加载（不读 `.so`）；
- 不引入 `bevy` / `specs` 那种 ECS；
- 不给每个参数都套一层 trait。

### 怎么算通过？

- `config.json` 里写 `"law": "inverse"`，力随距离的变化肉眼可见不同；
- 三种法则切换不 panic；
- `Param` 的三个 `match` 由宏生成，行为不变；
- `cargo test` 绿；
- `jj commit`。

## 1. `trait` 怎么定义、怎么实现？

### 1.1 一个 trait 能被不同类型实现吗？

```rust
trait Shape {
    fn area(&self) -> f32;
}

struct Square;
struct Circle;

impl Shape for Square {
    fn area(&self) -> f32 { 4.0 }
}
impl Shape for Circle {
    fn area(&self) -> f32 { 3.14 }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square), Box::new(Circle)];
    let total: f32 = shapes.iter().map(|s| s.area()).sum();
    println!("{total:.2}");
}
```

输出：

```text
7.14
```

这段在做什么：

- `trait Shape` 只声明方法签名，不写实现；
- `impl Shape for Square` 给具体类型补上实现；
- `Box<dyn Shape>` 是“装着任意 Shape 的盒子”，大小统一，方法调用走虚表；
- `Vec<Box<dyn Shape>>` 里可以混放不同类型，这是 `Vec<Square>` 做不到的。

## 2. `dyn` 还是 `enum`？

两种都能“按情况选实现”，区别在什么时候决定：

| | `Box<dyn Trait>` | `enum` |
|---|---|---|
| 选择时机 | 运行时 | 编译期 |
| 调用开销 | 一次虚表跳转 | 零成本，编译器能内联 |
| 加新实现 | 新增 `impl`，不改调用方 | 要改 `enum` 和所有 `match` |
| 适合 | 插件、开放集合 | 封闭集合、少量固定分支 |

本项目的力法则只有三种、且都在自己代码里，**`enum` 更合适**；但为了学 `dyn`，这一集用 `Box<dyn ForceLaw>`，下一集你可以换回 `enum` 对比。

## 3. `macro_rules!` 怎么写？

```rust
macro_rules! color_names {
    ($($name:ident),* $(,)?) => {
        enum Color { $($name),* }
        impl Color {
            fn names() -> Vec<&'static str> {
                vec![$(stringify!($name)),*]
            }
        }
    };
}

color_names!(Red, Green, Blue);

fn main() {
    let _ = Color::Red;
    println!("{:?}", Color::names());
}
```

输出：

```text
["Red", "Green", "Blue"]
```

这段在做什么：

- `macro_rules!` 按模式匹配 token，`$name:ident` 表示“一个标识符”；
- `$(...),*` 表示“逗号分隔、重复零到多次”；
- `stringify!($name)` 把标识符变成字符串字面量；
- 展开后就是 `enum Color { Red, Green, Blue }` 加一个 `names()`；
- 宏只该消除**结构性重复**，不该用来藏逻辑。

## 4. 本步怎么改？

### 4.1 力法则怎么写成 trait？

**本步实现**：

1. 在 `model.rs` 加 `trait ForceLaw { fn force(&self, r: f32, r_max: f32) -> f32; }`；
2. 三个实现：`Linear` 返回 `1.0 - r / r_max`、`Inverse` 返回 `1.0 / r`、`Constant` 返回 `1.0`；
3. `Config` 加 `law: Law`（`enum Law { Linear, Inverse, Constant }`），实现 `Law::make(&self) -> Box<dyn ForceLaw>`；
4. `step` 里每次调用先 `let law = config.law.make();`（每帧一次，不要每对粒子建一次）；
5. 力的公式改成 `rules[i][j] * law.force(r, r_max) * force`；
6. JSON 里 `"law": "inverse"` 能反序列化（`Law` 加 `Serialize` / `Deserialize`，或用 `serde(rename_all = "lowercase")`）。

**预期结果**：改 `config.json` 的 `law`，粒子聚散形态明显不同；三种都不 panic。

### 4.2 怎么用宏消掉 `Param` 的重复？

**本步实现**：

1. 现在 `Param` 的 `range` / `get` / `set` 各有 4 个分支，加一个参数要改三处；
2. 写一个 `macro_rules! params!`，每行写成 `变体 => (min, max, 字段名)`；
3. 宏展开出：`enum Param`、三个 `match`、`const PARAMS: &[Param]`；
4. 原有的滑块、标题代码不用动——接口没变。

**预期结果**：`cargo test` 绿；加一个参数只改一行表。

## 5. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "feat(lec12): pluggable force laws and param macro"
jj log
```

**Commit checklist**

- [ ] 三种法则都能切换
- [ ] 加一个参数只改宏表一行
- [ ] `cargo test` 通过
- [ ] `jj diff` 只包含 `src/*.rs`、`config.json`
- [ ] `jj commit -m "feat(lec12): pluggable force laws and param macro"`

**Reward**：`config.json` 里改一个词，粒子行为就换一种——接口真的解耦了。

## 6. 下一集会遇到什么？

粒子数一上去，O(n²) 就不够用了：下一集用空间网格把“和所有人比”变成“只和邻居比”，再用 benchmark 证明快了多少。
