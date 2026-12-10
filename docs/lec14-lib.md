# lec14：拆成 lib + bin

> 前置：lec13 已 commit；wasm 路径已能编译；项目约 800 行。  
> 本集目标：把逻辑拆成库（`lib`）+ 启动器（`bin`）；加集成测试、文档测试和一条 CI。  
> 代码量：结构改动为主，约 60 行。

## 0. 这一集要证明什么？

### 能证明什么？

- 库和二进制是两个 crate，`pub(crate)` 在库外看不见——可见性由边界决定；
- 集成测试只能测库的公开 API，逼你把接口想清楚；
- 文档里的示例能当测试跑，文档不会腐烂。

### 明确不做什么？

- 不发布到 crates.io；
- 不做 workspace（只有一个包）；
- 不改物理与视觉。

### 怎么算通过？

- `cargo run` 行为不变；
- `cargo test` 跑单元测试 + 集成测试 + 文档测试；
- `cargo doc --no-deps` 能生成文档；
- CI 的桌面 job 和 wasm job 都能过；
- `jj commit`。

## 1. 为什么要把逻辑拆成库？

现在所有代码都在一个 bin crate 里。带来两个问题：

1. `tests/` 目录下的集成测试**只能测库**，测试 bin 只能靠“跑起来看”；
2. 别人（包括未来的你）想复用 `model` / `config`，只能复制粘贴。

拆成 `lib` + `bin` 之后：

- `src/lib.rs` 是库，公开 `config` / `model` / `view` / `app`；
- `src/main.rs` 只是启动器，`use particle_life::app::App;`；
- `tests/*.rs` 里能 `use particle_life::...`，按真实调用方式测。

## 2. 目录和可见性怎么改？

### 2.1 库和 bin 是两个 crate？

同一个包里，`src/lib.rs` 编译成库 crate，`src/main.rs` 编译成 bin crate。**它们是两个 crate**，所以：

- 库里 `pub(crate)` 的东西，bin **看不见**；
- bin 要用，必须写成 `pub`；
- `use` 路径是 `particle_life::...`（crate 名把 `-` 换成 `_`）。

### 2.2 本步怎么拆？

**本步实现**：

1. 新建 `src/lib.rs`：

```rust
pub mod app;
pub mod config;
pub mod model;
pub mod view;
```

2. `main.rs` 只留：

```rust
use particle_life::app::App;
use particle_life::config::Config;

fn main() {
    let mut app = match App::new(Config::default()) {
        Ok(app) => app,
        Err(err) => {
            eprintln!("{}", err);
            std::process::exit(1);
        }
    };
    app.run();
}
```

3. 把 lib 里被 bin / 测试用到的项从 `pub(crate)` 改成 `pub`：`Config` 及字段、`Particle` 及字段、`Input`、`World`、`App`、`draw_world`；
4. 只在模块内部用的（`add_pixel`、`wrap_delta`）保持私有；
5. `cargo run` 确认行为不变。

**预期结果**：`cargo run` 画面一致；`cargo check` 通过。

## 3. 集成测试怎么写？

### 3.1 集成测试放哪里？

`tests/` 目录下的每个 `.rs` 文件都是独立的测试 crate，能用库的公开 API，但看不见私有项。这正是“从外部视角测”的意思。

### 3.2 本步怎么写第一个集成测试？

**本步实现**：

1. 新建 `tests/sim.rs`；
2. `use particle_life::config::Config; use particle_life::model::{Input, World};`；
3. `use rand::rngs::StdRng; use rand::SeedableRng;`；
4. 写一个测试：固定种子建 `World`，`step` 十次，断言位置都在 `0..width` / `0..height`；
5. 再写一个：同一个种子建两个 `World`，各跑 10 帧，断言结果相同（确定性）；
6. `cargo test`。

**预期结果**：`cargo test` 里能看到单元测试和集成测试两组。

## 4. 文档测试怎么用？

### 4.1 文档里的代码会真的跑吗？

会。`///` 里的代码块默认会被 `cargo test` 编译执行，这叫 doc test：

```rust
/// ```
/// use particle_life::config::Config;
/// let cfg = Config::default();
/// assert_eq!(cfg.count, 2000);
/// ```
pub fn default_count() -> usize {
    Config::default().count
}
```

- 文档示例写错，`cargo test` 直接失败；
- 示例必须能 `use` 到公开 API，所以会逼你把接口设计成“从外面能用”；
- `cargo doc --no-deps --open` 能看生成出来的文档。

### 4.2 本步加什么文档？

**本步实现**：

1. 给 `World::step` 写一段说明 + 一个能跑的示例（用固定种子）；
2. 给 `Config` 的字段写一句注释（`///` 会进文档）；
3. `cargo test` 确认 doc test 通过。

**预期结果**：`cargo test` 输出里多一组 `Doc-tests`。

## 5. CI 怎么扩到第二个目标？

### 5.1 为什么还要加一个 job？

lec8 的 CI 只跑桌面目标。现在多了 lec13 引入的 wasm 编译路径，它和桌面共用 `model` / `view`，但 `cfg` 分支不同——桌面能过，不代表 wasm 能过。

两个 job 并行：`test` 跑桌面测试，`wasm` 只做交叉编译检查。

### 5.2 本步怎么加？

**本步实现**：

1. 保留 lec8 的 `test` job，不动；
2. 新增 `wasm` job：装 `wasm32-unknown-unknown`，跑 `cargo check --target wasm32-unknown-unknown`；
3. 本地先跑一次 `cargo check --target wasm32-unknown-unknown` 确认能过；
4. 推送后确认两个 job 都是绿的。

`.github/workflows/ci.yml` 完整形状：

```yaml
name: ci
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test
  wasm:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32-unknown-unknown
      - run: cargo check --target wasm32-unknown-unknown
```

**预期结果**：push 之后两个 job 都绿；任何一边坏了，PR 上直接标红。

## 6. 怎么提交？

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
cargo run
jj status
jj diff
jj commit -m "refactor(lec14): split lib and bin, add integration tests and ci"
jj log
```

**Commit checklist**

- [ ] `cargo run` 行为不变
- [ ] `cargo test` 包含单元 + 集成 + doc test
- [ ] `cargo clippy --all-targets -- -D warnings` 通过
- [ ] CI 文件已加
- [ ] `jj commit -m "refactor(lec14): split lib and bin, add integration tests and ci"`

**Reward**：`cargo test` 一次跑三组；`cargo doc` 能打开自己的文档。

## 7. 开源前还要做什么？

- 根目录 `README.md`：一句话介绍、怎么跑、教程目录、进度；
- `LICENSE`：代码 MIT 或 Apache-2.0，教程 CC BY 4.0（二选一写清楚）；
- 把教程挪进 `docs/`，仓库改名 `life-to-rust`；
- 确认 `.dsh/`、`jyy-gse-2026-md/` 没有进 git 历史；
- 一键脚本：`serve.sh`（wasm）和 `cargo run`（桌面）各一条命令；
- 录一张 GIF 放进 README，比十行字管用；
- 确认 `config.json` 的 `version` 写进了 README，别人知道格式会有迁移。

## 8. 下一集会遇到什么？

没有“下一集”了。接下来是自己写：一个 CLI 工具、一个 tokio 服务，或者读一个 crate 的源码。教程到这里把手松开。
