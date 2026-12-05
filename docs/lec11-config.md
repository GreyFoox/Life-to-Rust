# lec11：把参数存下来

> 前置：lec7 的滑块已完成；lec10 的管线可选（本集不依赖线程）。  
> 本集目标：`Config` 能存成 `config.json`、启动时读回来；随机源从外面注入；错误用自定义 `enum` + `?` 往上抛。  
> 代码量：约 120 行。

## 0. 这一集要证明什么？

### 能证明什么？

- 泛型参数让 `World` 不绑死某个随机数实现，测试可控；
- `serde` 派生让“结构体 ↔ JSON”只写一行；
- 错误不是 `panic`，而是带上下文的 `Result`。

### 明确不做什么？

- 不做热重载（改文件自动生效）；
- 不做多预设、多槽位；
- 不做命令行参数（那是另一条路）。

### 怎么算通过？

- 删掉 `config.json` 启动，用默认值；
- 拖滑块后按 `S`，`config.json` 出现且内容正确；
- 改 `config.json` 里的 `count` 再启动，粒子数跟着变；
- 旧版配置（键叫 `rmax`、没有 `version`）能自动升级；
- 文件写坏（比如少个括号）时，打印错误并以退出码 2 结束；
- 随便丢一段垃圾字符串进去，不 panic；
- `cargo test` 绿；
- `jj commit`。

## 1. 怎么让函数接受“任意随机数”？

### 1.1 泛型参数怎么加约束？

```rust
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    let mut best = *xs.first()?;
    for &x in &xs[1..] {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

fn main() {
    println!("{:?}", largest(&[3, 9, 2]));
    println!("{:?}", largest(&[2.5, 1.0, 4.0]));
}
```

输出：

```text
Some(9)
Some(4.0)
```

这段在做什么：

- `<T: PartialOrd + Copy>` 是泛型参数加 trait 约束：`T` 必须能比较、能按值复制；
- 同一个函数同时服务 `i32` 和 `f64`，编译期各生成一份（单态化）；
- `Option<T>` 表示“可能没有”，空切片返回 `None`；
- 约束写多了会限制调用方，写少了编译不过——这是泛型的主要工作。

### 1.2 本步怎么把随机源抽出来？

**本步实现**：

1. `World::new` 改成 `pub(crate) fn new<R: Rng>(config: &Config, rng: &mut R) -> Self`；
2. 方法体里不再自己 `seed_from_u64`，直接用传进来的 `rng.random_range(...)`；
3. 生产代码传 `&mut StdRng::seed_from_u64(config.seed)`；
4. 测试里传一个固定种子的 `StdRng`，结果可复现；
5. `main` / `App::new` 相应改调用。

**预期结果**：`cargo test` 绿；`cargo run` 画面和之前一样。

## 2. 怎么让 `Config` 变成 JSON？

### 2.1 怎么给结构体加序列化？

先在 `Cargo.toml` 加依赖：

```toml
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Settings {
    count: usize,
    force: f32,
}

fn main() {
    let s = Settings { count: 5, force: 0.1 };
    let text = serde_json::to_string(&s).unwrap();
    let back: Settings = serde_json::from_str(&text).unwrap();
    println!("{text}");
    println!("{:?}", back);
}
```

输出：

```text
{"count":5,"force":0.1}
Settings { count: 5, force: 0.1 }
```

这段在做什么：

- `#[derive(Serialize, Deserialize)]` 生成“结构体 ↔ JSON”的代码；
- `to_string` 出紧凑 JSON，`to_string_pretty` 出带缩进的；
- `from_str` 要标类型（`Settings`），编译器才知道往哪个结构体里填；
- 字段名默认就是 JSON 的键；类型不匹配会在 `from_str` 时报错。

### 2.2 本步怎么让 `Config` 支持缺字段？

**本步实现**：

1. `Config` 上加 `#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]`；
2. 容器上加 `#[serde(default, deny_unknown_fields)]`：缺的字段取 `Config::default()`，多出来的键直接报错（防手滑写错 `cont`）；
3. 加 `Config::to_json(&self) -> String`（`to_string_pretty`）和 `Config::from_json(&str) -> Result<Config, String>`；
4. `colors` / `rules` 数组不用特殊处理，serde 会按长度校验。

**预期结果**：`Config::from_json("{}")` 等于 `Config::default()`；`{"count": 5}` 只改 `count`。

## 3. 怎么自定义错误类型？

### 3.1 为什么不用 `String` 当错误？

`Result<T, String>` 能跑，但调用方分不清“文件读不到”和“JSON 写坏了”。自定义 `enum` 把原因分类，还能实现 `Display` 给人看。

```rust
use std::fmt;

#[derive(Debug)]
enum LoadError {
    Io(String),
    Parse(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::Io(m) => write!(f, "io: {m}"),
            LoadError::Parse(m) => write!(f, "parse: {m}"),
        }
    }
}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        LoadError::Io(e.to_string())
    }
}

fn main() {
    println!("{}", LoadError::Parse("bad".into()));
}
```

输出：

```text
parse: bad
```

这段在做什么：

- `enum` 的两个变体分别表示 IO 失败和解析失败；
- `Display` 决定 `{}` 打出来是什么；
- `From<std::io::Error>` 让 `?` 能把 `io::Error` 自动转成 `LoadError`；
- 调用方 `match` 一下就能分情况处理，而不是靠字符串前缀。

### 3.2 本步怎么用 `?` 串起来？

**本步实现**：

1. 在 `config.rs` 定义 `enum ConfigError { Io(String), Parse(String) }`，实现 `Display` 和 `From<std::io::Error>`；
2. `pub(crate) fn load(path: &str) -> Result<Config, ConfigError>`：
   - 文件不存在 → `Ok(Config::default())`（首次启动的常态）；
   - `std::fs::read_to_string(path)?` 读文件；
   - `serde_json::from_str(&text).map_err(|e| ConfigError::Parse(e.to_string()))?`；
3. `pub(crate) fn save(&self, path: &str) -> Result<(), ConfigError>`：`to_string_pretty` + `std::fs::write(path, text)?`；
4. `main` 里 `match` 错误：打印 `e`，`std::process::exit(2)`。

**预期结果**：`cargo run` 首次没有文件也能跑；写坏 JSON 时退出码是 2。

## 4. 怎么按键保存？

**本步实现**：

1. `App::run` 里每帧检查 `window.is_key_pressed(Key::S, KeyRepeat::No)`；
2. 按了就 `self.config.save("config.json")`，成功打印一行，失败打印错误；
3. `App::new` 里用 `Config::load("config.json")` 替换 `Config::default()`；
4. 读失败直接返回错误，让 `main` 统一退出。

**预期结果**：拖滑块 → 按 `S` → 文件出现；删掉文件重启 → 默认值；改 `count` 重启 → 生效。

## 5. 配置升级了，旧文件怎么办？

参数会变：改名、加字段、改默认值。旧 `config.json` 不能一升级就废掉。

### 5.1 为什么要有版本号？

- 没有版本号，程序只能“猜”文件是哪一版；
- `deny_unknown_fields` 会把旧键当错误，直接启动失败；
- 更糟的是静默错位：旧键被忽略，参数悄悄回到默认值，用户以为设置生效了。

做法：文件里带 `version`，读的时候先看版本，再决定要不要迁移。

### 5.2 本步怎么加版本和迁移？

**本步实现**：

1. `Config` 加字段 `version: u32`，`Default` 里填 `1`，JSON 里写成 `"version": 1`；
2. `load` 不再直接 `from_str::<Config>`，先 `from_str::<serde_json::Value>`；
3. 读 `version`：缺这个键就当作 `0`（lec6 之前的老文件，那时字段还叫 `rmax`）；
4. `version == 0` 时做迁移：把 `rmax` 改名成 `r_max`，补上 `"version": 1`；
5. `version > 1`（未来版本）直接报错，不要硬读；
6. 迁移完再 `from_value::<Config>`，失败转成 `ConfigError::Parse`。

**预期结果**：一份 `{"count": 5, "rmax": 100}` 的老文件能读进来，`r_max` 是 `100`，`version` 变成 `1`。

### 5.3 本步怎么测迁移？

**本步实现**：

1. 加测试 `legacy_v0_is_migrated`：输入上面的老 JSON，断言 `r_max == 100.0`、`version == 1`；
2. 加测试 `future_version_is_rejected`：`{"version": 99}` 返回 `Err`；
3. 老文件、新文件、坏文件三条路径都覆盖，迁移才算有底。

**预期结果**：`cargo test` 里迁移两条通过；删掉 `version` 字段的老文件也能启动。

## 6. 怎么测这些？

**本步实现**：

1. `config.rs` 加 `#[cfg(test)] mod tests`；
2. `from_json("{}")` 等于 `Config::default()`（给 `Config` 加了 `PartialEq` 就是为了这个）；
3. `from_json(r#"{"count": 5}"#)` 的 `count == 5`，其他字段仍是默认；
4. `from_json("{")` 返回 `Err`；
5. 加测试 `garbage_does_not_panic`：用一个固定种子的线性同余生成器造 200 段随机字符串，逐段丢给 `from_json`，只要求不 panic；
6. `cargo test`。

**预期结果**：`7 passed`（环绕 1 + 配置 4 + 迁移 2）。

## 7. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "feat(lec11): load and save config as json"
jj log
```

**Commit checklist**

- [ ] 首次启动无文件也能跑
- [ ] 按 `S` 能写出 `config.json`
- [ ] 坏 JSON 退出码 2
- [ ] `cargo test` 通过（3 个）
- [ ] `jj diff` 只包含 `src/*.rs`、`Cargo.toml`、`Cargo.lock`
- [ ] `jj commit -m "feat(lec11): load and save config as json"`

**Reward**：`config.json` 出现在项目根目录，重启后参数还在。

## 8. 下一集会遇到什么？

参数能存了，但力法则还是写死的一种。下一集把“力怎么算”抽成 `trait`，用 `Box<dyn>` 在运行时切换，再用 `macro_rules!` 把重复的滑板块消掉。
