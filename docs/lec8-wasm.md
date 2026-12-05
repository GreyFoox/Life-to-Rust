# lec8：同一份代码跑进浏览器和手机

> 前置：lec6 已 commit；lec7 可选，不挡路。  
> 本集目标：把同一份 `model.rs` / `view.rs` 编成 wasm，手机浏览器能打开。  
> 代码量：约 40 行改动 + 1 个 `index.html`。

## 0. 这一集要证明什么？

### 能证明什么？

- 一份代码两个目标：桌面和浏览器共用 `model.rs` / `view.rs`，只改窗口那一层；
- wasm 没有 GC：帧时间由你的循环决定，不会被垃圾回收打断；
- 零拷贝：`&[u32]` 像素缓冲直接贴给 canvas，没有逐像素的 JS 调用。

### 明确不做什么？

- 不改物理和视觉；
- 不做 APK（那是另一条路：`winit` + `wgpu` + `cargo-ndk`）；
- 不做 wasm 多线程（要 `SharedArrayBuffer` + COOP/COEP，留到以后）。

### 怎么算通过？

- 电脑浏览器打开页面，粒子和桌面版一样；
- 手机（同一 Wi-Fi）浏览器也能跑，手指能拖；
- `cargo test` 仍然绿；
- `jj commit`。

## 1. 为什么 minifb 能直接编到 wasm？

`minifb` 0.29 带 wasm 后端：它在页面里找一个容器元素，往里塞一个 `<canvas>`，每帧把 `Vec<u32>` 转成 `ImageData` 贴上去。所以 `view.rs` 里写 buffer 的代码一行不用改。

差别只有一个：wasm 上 `Window::new` 的第一个参数是**容器元素的 id**，不是窗口标题。

## 2. 怎么从零配好环境？

### 2.1 先确认现在是干净的？

```bash
rustup target list --installed
cargo install --list | grep wasm-bindgen
```

第一条应该只有 `x86_64-unknown-linux-gnu`；第二条没有输出，说明没装过。如果之前装过，先删：

```bash
rustup target remove wasm32-unknown-unknown
cargo uninstall wasm-bindgen-cli
```

### 2.2 怎么装目标？

```bash
RUSTUP_DIST_SERVER=https://static.rust-lang.org rustup target add wasm32-unknown-unknown
rustup target list --installed
```

`wasm32-unknown-unknown` 出现在列表里就算成功。

> 如果报 404：`~/.bashrc` 里把 `RUSTUP_DIST_SERVER` 固定成清华镜像了，而镜像缺这个组件。行内赋值会盖住它；还不行就先 `source ~/.bashrc` 再试一次。

### 2.3 怎么装 wasm-bindgen？

```bash
cargo install wasm-bindgen-cli --version 0.2.130
wasm-bindgen --version
```

版本必须和 `Cargo.lock` 里的 `wasm-bindgen` 一致（本项目是 `0.2.130`）。版本对不上，后面会报 `schema version mismatch`，只能重装。

## 3. 怎么让 `rand` 在 wasm 上编译过？

`rand` 默认特性带 `os_rng`，它依赖 `getrandom`；`getrandom` 在 `wasm32-unknown-unknown` 上要额外配置。我们只用 `seed_from_u64`，不需要系统熵，直接关掉默认特性：

```toml
[dependencies]
minifb = "0.29"
rand = { version = "0.9", default-features = false, features = ["std", "std_rng"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "0.2"
```

- `std_rng` 提供 `StdRng`，`std` 提供标准库相关实现；
- 关掉默认特性后没有 `thread_rng`，但我们也从来不用它。

## 4. 怎么让窗口层分平台？

`app.rs` 里开窗那一句改成按目标选参数：

```rust
#[cfg(not(target_arch = "wasm32"))]
let container = "Particle Life";
#[cfg(target_arch = "wasm32")]
let container = "canvas-container";

let window = Window::new(container, width, height, WindowOptions::default())?;
```

`#[cfg]` 是编译期裁剪：桌面版根本不会编译 wasm 那行，反之亦然。这就是“一份代码两个目标”的代价——只在边界处写两条。

## 5. 怎么给 wasm 一个入口？

桌面版从 `fn main()` 进；wasm 版需要 `wasm-bindgen` 的 start 函数：

**本步实现**：

1. 把 `main` 的函数体抽成 `fn run()`；
2. 桌面保留 `#[cfg(not(target_arch = "wasm32"))] fn main() { run(); }`；
3. wasm 加 `use wasm_bindgen::prelude::*;`，再写 `#[cfg(target_arch = "wasm32")] #[wasm_bindgen(start)] pub fn start() { run(); }`；
4. `cargo check --target wasm32-unknown-unknown` 过。

## 6. 怎么写 index.html？

`web/index.html`：

```html
<!doctype html>
<meta charset="utf-8">
<title>Particle Life</title>
<style>
  body { margin: 0; background: #101018; display: flex; justify-content: center; }
  canvas { touch-action: none; }
</style>
<div id="canvas-container"></div>
<script type="module">
  import init from './particle_life.js';
  init();
</script>
```

- `id="canvas-container"` 必须和 `app.rs` 里的字符串一致，否则报 `get_element_by_id` 返回 `None` 的 panic；
- `touch-action: none` 让手指拖动交给 canvas，而不是滚动页面；
- `type="module"` 是 wasm-bindgen `--target web` 的固定写法。

## 7. 怎么构建、起服务、上手机？

```bash
cargo build --release --target wasm32-unknown-unknown

wasm-bindgen --target web --out-dir web \
  target/wasm32-unknown-unknown/release/particle_life.wasm

python3 -m http.server 8000 --directory web
```

电脑打开 `http://localhost:8000`，应该看到和桌面一样的画面。手机连同一个 Wi-Fi，用 `ip addr` 查到电脑的局域网地址，打开 `http://<电脑IP>:8000`。

注意：**不能直接双击 `index.html`**，`file://` 下浏览器不允许加载 wasm 模块，必须走 HTTP。

把这三条写进 `serve.sh`（构建、打包、起服务），以后一条命令；发给室友时也只说这一条——发布摩擦是质量的一部分。

## 8. 体积能压到多大？

`Cargo.toml` 的 release 配置加：

```toml
[profile.release]
opt-level = "z"
lto = true
panic = "abort"
codegen-units = 1
```

再跑一次 `wasm-bindgen`，然后用 `wasm-opt -Oz -o web/particle_life_bg.wasm web/particle_life_bg.wasm`（要装 binaryen）。通常能从几 MB 压到几百 KB。

## 9. 遇到错误怎么排查？

| 现象 | 原因 | 修法 |
|---|---|---|
| `404` 下载 `rust-std-wasm32` | 镜像缺组件 | 行内 `RUSTUP_DIST_SERVER=https://static.rust-lang.org` |
| `schema version mismatch` | CLI 版本 ≠ crate 版本 | 重装 `--version 0.2.130` |
| `getrandom` 编译失败 | `rand` 默认特性带 `os_rng` | 关默认特性，只留 `std` / `std_rng` |
| 页面白屏、控制台 `get_element_by_id` | 容器 id 不一致 | `index.html` 的 id 与 `app.rs` 对齐 |
| `file://` 打不开 | 浏览器禁止本地加载 wasm | 用 `http.server` |
| 手机打不开 | 不同网段 / 防火墙 | 同一 Wi-Fi，放行 8000 端口 |

## 10. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
jj status
jj diff
jj commit -m "feat(lec8): run in browser via wasm"
jj log
```

**Commit checklist**

- [ ] 桌面 `cargo run` 正常
- [ ] 浏览器页面正常，拖动能吸引粒子
- [ ] 手机能打开
- [ ] `cargo test` 通过
- [ ] `jj diff` 只包含 `src/*.rs`、`Cargo.toml`、`web/index.html`
- [ ] `jj commit -m "feat(lec8): run in browser via wasm"`

**Reward**：手机上能看到自己的粒子在跑。

## 11. 想多练一点可以做什么？

1. **把 FPS 放进页面标题**：每 60 帧算一次，用 `web_sys::window().document().set_title(...)`；练 `web-sys` 和 `cfg` 分支（要在 wasm 依赖里加 `web-sys`，features 开 `Window` / `Document`）。
2. **给滑块再加一个 `particle_size`**：`Param` 加变体、`range` 填 `1.0..=8.0`，`set` 里 `as usize` 取整；练 enum 扩展和类型转换。
3. **对比体积**：改 `opt-level = "z"`、开 `lto` / `panic = "abort"` 前后各跑一次 `ls -lh web/*.wasm`，看省了多少。

## 12. 下一集会遇到什么？

并发：桌面版用 `std::thread::scope` 把物理计算分到多核；wasm 版用 `cfg` 走单线程。同一份 `model.rs`，两条编译分支——这是 Rust 最拿手的地方。
