# lec15（专题）：模糊测试——把输入打烂

> 前置：lec11 的 `Config::from_json` 已实现；其余集不影响。  
> 阅读顺序：在 lec11 之后任意时间做，编号只是写作顺序。  
> 本集目标：用 `proptest` 写属性测试；用 `cargo-fuzz` 做覆盖引导；至少找到一条边界。  
> 代码量：约 60 行 + 一个 `fuzz/` 目录。

## 0. 这一集要证明什么？

### 能证明什么？

- 随机字符串只能证明“没崩”，属性测试能证明“满足某条性质”；
- `proptest` 失败时会自动收缩到最小反例；
- `cargo-fuzz` 用覆盖率找路径，不是瞎撞。

### 明确不做什么？

- 不做长时间 fuzz（先跑 60 秒）；
- 不把 `fuzz/` 加进正常构建；
- 不追求 100% 覆盖率。

### 怎么算通过？

- `proptest` 两条属性通过；
- `cargo fuzz run` 能跑起来，且跑满 60 秒没有 crash；
- 如果找到 crash，能复现并修掉；
- `cargo test` 绿；
- `jj commit`。

## 1. 为什么 lec11 的“垃圾输入”还不够？

lec11 里那个测试只是循环 200 段随机字符串、要求不 panic。它有三个问题：

- **没有收缩**：失败了，你只知道“某个 37 字节的串挂了”，不知道最小反例；
- **没有覆盖引导**：随机撞到深层分支的概率极低；
- **只测了“不崩”**：没测“读进来再写出去应该一样”这种性质。

## 2. `proptest` 怎么用？

### 2.1 怎么描述“对任意输入都成立”？

在 `Cargo.toml` 加开发依赖：

```toml
[dev-dependencies]
proptest = "1"
```

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn roundtrip_u32(x in any::<u32>()) {
        let s = x.to_string();
        prop_assert_eq!(s.parse::<u32>().unwrap(), x);
    }
}

fn main() {}
```

这段在做什么：

- `proptest! { ... }` 把里面的函数展开成普通的 `#[test]`；
- `x in any::<u32>()` 是“策略”：`proptest` 会生成各种 `u32`，包括 0 和 `u32::MAX`；
- `prop_assert_eq!` 失败时，`proptest` 会**收缩**输入，打印最小的反例；
- `cargo test` 就能跑，不需要额外命令。

### 2.2 本步给 `Config::from_json` 加哪两条属性？

**本步实现**：

1. 新建 `tests/proptest_config.rs`，`use particle_life::config::Config;`；
2. 属性一：任意字符串都不 panic——用 `any::<String>()` 或 `vec(any::<u8>(), 0..200).prop_map(...)` 生成；
3. 属性二：合法配置往返一致——写一个策略，从 `Config::default()` 出发，随机改 `count`（限 `0..5000`）、`force`（`0.0..1.0`）、`r_max`（`1.0..200.0`），`to_json` 再 `from_json`，断言相等；
4. `cargo test`，观察 `proptest` 的用例数（默认 256 个）。

**预期结果**：两条属性通过；把 `from_json` 里的 `?` 故意改成 `unwrap`，属性一会立刻抓到 panic 并收缩。

## 3. `cargo-fuzz` 怎么上？

### 3.1 怎么装、怎么初始化？

```bash
cargo install cargo-fuzz
cargo fuzz init
```

`cargo fuzz init` 会在项目根建一个 `fuzz/` crate，和主 crate 分开编译，**不参与** `cargo build`。

### 3.2 fuzz target 怎么写？

`fuzz/fuzz_targets/config.rs`：

```rust
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = particle_life::config::Config::from_json(s);
    }
});
```

- `#![no_main]`：入口由 libFuzzer 提供；
- `fuzz_target!` 每轮拿到一段字节；
- 非法 UTF-8 直接跳过（JSON 必须是 UTF-8）；
- `fuzz/` 的 `Cargo.toml` 要加 `particle_life = { path = ".." }`。

### 3.3 怎么跑、怎么看结果？

```bash
cargo +nightly fuzz run config -- -max_total_time=60
```

- `cargo-fuzz` 需要 nightly（libFuzzer 依赖）；
- `-max_total_time=60` 跑 60 秒；
- 崩溃会写到 `fuzz/artifacts/config/`，用 `cargo fuzz run config fuzz/artifacts/...` 复现；
- 语料在 `fuzz/corpus/config/`，下次会接着用。

**预期结果**：60 秒内要么无 crash，要么拿到一个可复现的输入——后者更值钱。

## 4. 本步怎么排序？

**本步实现**：

1. 先加 `proptest` 依赖和两条属性，`cargo test` 过；
2. 属性一先写“任意字符串不 panic”，确认 `from_json` 里没有 `unwrap`；
3. 再写往返属性，给 `Config` 加 `PartialEq`（lec11 已有）；
4. 最后上 `cargo-fuzz`，跑 60 秒；有 crash 就修，修完把输入加进回归测试；
5. 如果 `cargo-fuzz` 装不上（nightly 太旧），跳过第 4 步，只留 `proptest`——属性测试已经比 lec11 的 fuzz-lite 强。

**预期结果**：`proptest` 稳定通过；fuzz 至少跑过一次。

## 5. 怎么提交？

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
jj status
jj diff
jj commit -m "test(lec15): property tests and fuzzing for config parsing"
jj log
```

**Commit checklist**

- [ ] `proptest` 两条属性通过
- [ ] 至少跑过一次 `cargo fuzz run`（60 秒）
- [ ] 找到的 crash（如果有）已修并加回归测试
- [ ] `fuzz/` 没有混进主 crate 的构建
- [ ] `jj commit -m "test(lec15): property tests and fuzzing for config parsing"`

**Reward**：`cargo test` 里能看到 `proptest` 的用例；`fuzz/corpus/` 里躺着真实输入。

## 6. 之后还能往哪走？

- 把 fuzz 接到 CI：每天跑 5 分钟，crash 自动开 issue；
- 把属性测试扩到 `step`：同一 seed 两次跑结果一致、单线程与多线程一致；
- 给 `Config` 加范围校验（`count <= 100_000`、`r_max > 0`），让 fuzz 找不到 OOM 而不是崩溃。
