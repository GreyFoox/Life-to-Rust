# lec13：同一份代码跑进浏览器和手机

> 前置：lec12 已 commit；空间网格、线程管线、JSON 配置和法则插件都在。  
> 本集目标：把同一份 `model.rs` / `view.rs` 编成 wasm；桌面浏览器和手机浏览器都能跑，手指能拖。  
> 代码量：约 160 行改动 + 1 个 `index.html` + 1 个 `serve.sh`。

## 0. 这一集要证明什么？

### 能证明什么？

- 一份代码两个目标：桌面和浏览器共用 `model.rs` / `view.rs`，平台差异收在窗口与入口层；
- 浏览器帧回调跨帧持有状态时，用 `Rc` / `RefCell` 在单线程里共享和修改 `App`，对应桌面多线程里的 `Arc` / `Mutex`；
- wasm 没有 GC：帧时间由你的循环决定，不会被垃圾回收打断；
- 零拷贝：`&[u32]` 像素缓冲直接贴给 canvas，没有逐像素的 JS 调用。

### 这一集新语法多吗？

- `#[cfg(...)]` 条件编译（第 `4` 节）；
- `Rc` / `RefCell` 共享所有权与运行时借用（第 `5.1`、`5.2`、`5.3` 节）；
- `#[wasm_bindgen(start)]`、`Closure` 把 Rust 函数交给浏览器回调（第 `5.4`、`5.5` 节）；
- 其余是工具链、构建命令和 HTML/JS，不是 Rust 语法；
- **只想补语法的话，读 `4`、`5` 两节即可**；这一集的价值在“同一份代码两个目标”和构建流程。

### 明确不做什么？

- 不改物理和视觉（lec12 的网格版 `step` 本来就是单线程的）；
- 不做 APK（那是另一条路：`winit` + `wgpu` + `cargo-ndk`）；
- 不做 wasm 多线程（要 `SharedArrayBuffer` + COOP/COEP，留到以后）。

### 怎么算通过？

- 桌面 `cargo run` 行为不变；
- 电脑浏览器打开页面，粒子和桌面版一样，拖动能吸引粒子；
- 手机（同一 Wi-Fi）浏览器也能跑，手指能拖，帧率可接受；
- `cargo test` 仍然绿，`cargo check --target wasm32-unknown-unknown` 过；
- `jj commit`。

## 1. 为什么 minifb 能直接编到 wasm？

`minifb` 0.29 带 wasm 后端：它在页面里找一个容器元素，往里塞一个 `<canvas>`，每帧把 `Vec<u32>` 转成 `ImageData` 贴上去。所以 `view.rs` 里写像素缓冲的代码一行不用改。

但窗口层要补上 wasm 后端的两个平台差异：

- 它把像素字节原样交给 canvas：桌面格式是 `0x00RRGGBB`，canvas 要的是 `RGBA`，需要在窗口层做一次颜色字节转换；
- 它只监听鼠标事件，手机触屏要在页面里把 touch 事件转成鼠标事件。

这两件事都属于“窗口/浏览器适配”，放在 `app.rs` 的 wasm 分支和 `index.html` 里，不动 `model.rs` / `view.rs` 的共享逻辑。

## 2. 怎么从零配好环境？

### 2.1 先确认现在是干净的？

```bash
rustup target list --installed
cargo install --list | grep wasm-bindgen
```

第一条如果还没有 `wasm32-unknown-unknown`；第二条没有输出，说明没装过。如果之前装过旧版本，先删：

```bash
rustup target remove wasm32-unknown-unknown
cargo uninstall wasm-bindgen-cli
```

### 2.2 怎么装目标？

先更新 toolchain，让它和当前镜像的组件清单对齐，再装 wasm 目标：

```bash
rustup update stable
rustup target add wasm32-unknown-unknown
rustup target list --installed
```

`wasm32-unknown-unknown` 出现在列表里就算成功。

> 如果仍报 404：当前镜像没同步这个 release 的文件。用官方源重新拉取 toolchain，再装目标：
>
> ```bash
> RUSTUP_DIST_SERVER=https://static.rust-lang.org \
> RUSTUP_UPDATE_ROOT=https://static.rust-lang.org/rustup \
> rustup toolchain install stable --force
> rustup target add wasm32-unknown-unknown
> ```

### 2.3 怎么装 wasm-bindgen？

```bash
cargo install wasm-bindgen-cli --version 0.2.130
wasm-bindgen --version
```

版本必须和 `Cargo.lock` 里的 `wasm-bindgen` 一致（本项目是 `0.2.130`）。版本对不上，后面会报 `schema version mismatch`，只能重装。

## 3. 怎么让 `rand` 和 `web-sys` 在 wasm 上可用？

`rand` 默认特性带 `os_rng`，它依赖 `getrandom`；`getrandom` 在 `wasm32-unknown-unknown` 上要额外配置。我们只用 `seed_from_u64`，不需要系统熵，直接关掉默认特性；另外窗口层要用 `web-sys` 调 `requestAnimationFrame`：

```toml
[dependencies]
minifb = "0.29"
rand = { version = "0.9", default-features = false, features = ["std", "std_rng"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "0.2"
web-sys = { version = "0.3", features = ["Window"] }
```

- `std_rng` 提供 `StdRng`，`std` 提供标准库相关实现；
- 关掉默认特性后没有 `thread_rng`，但我们也从来不用它；
- `web-sys` 只在 wasm 目标下引入，`Window` feature 用来调用 `request_animation_frame`。

## 4. 怎么用 `#[cfg]` 划出平台边界？

### 为什么这些地方要分平台？

- `model.rs` 的网格物理和 `view.rs` 的像素投影不依赖平台，两个目标共用；
- 平台差异只有三处：开窗参数（标题 vs 容器 id）、帧调度（桌面线程循环 vs 浏览器回调）、文件配置（桌面读 `config.json` vs 浏览器用默认配置）；
- `#[cfg]` 在编译期裁剪：每个目标只编译自己需要的分支，不把桌面线程/文件代码带进 wasm，也不把浏览器 API 带进桌面。

### 4.1 怎么用 `#[cfg]` 管住一个 `use`？

```rust
#[cfg(debug_assertions)]
use std::collections::HashMap;

fn main() {
    #[cfg(debug_assertions)]
    {
        let mut map = HashMap::new();
        map.insert("k", 1);
        println!("debug: {}", map["k"]);
    }
    #[cfg(not(debug_assertions))]
    println!("release");
}
```

这段在做什么：

- `cargo run` 走 `debug_assertions` 为真的分支，输出 `debug: 1`；`cargo run --release` 走 `not(debug_assertions)`，输出 `release`；
- `#[cfg]` 只修饰紧跟它的**一个条目**：一个 `use`、一个 `fn`、一个 `let`、一个语句块（或一个 `mod`）；它不会把下面整段都包起来；
- 如果一组条目要在同一个条件下一起编译，就用 `mod` 把它们包起来，把 `#[cfg]` 写在 `mod` 上。

### 为什么 `#[cfg]` 也要管住 `use`？

编译是按目标进行的，某个目标不会加载不属于它的依赖。`use` 本身也是一个条目：如果它的路径只在 wasm 依赖里（比如 `wasm_bindgen`、`web_sys`），桌面目标就必须把这条 `use` 裁掉，否则编译器会尝试解析这个路径并报错。所以 `use` 要和用到它的代码**配套**：哪个目标需要某个条目，就给它同样的条件。

### 4.2 怎么让窗口容器 id 分平台？

位置：`particle-life/src/app.rs` 的 `App::new` 里，把原来的
`let window = Window::new("Particle Life", width, height, WindowOptions::default())?;`
替换成按目标选容器名，再传给 `Window::new`：

```rust
#[cfg(not(target_arch = "wasm32"))]
let container = "Particle Life";
#[cfg(target_arch = "wasm32")]
let container = "canvas-container";

let window = Window::new(container, width, height, WindowOptions::default())?;
```

`#[cfg]` 是编译期裁剪：桌面版根本不会编译 wasm 那行，反之亦然。这就是“一份代码两个目标”的代价——只在边界处写两条。

### 4.3 怎么把桌面线程管线和文件 IO 裁出 wasm？

lec09 的管线让桌面把 `step` 放进独立线程，用 `mpsc` 收发 `Input` / `World`；lec10 的配置又会在启动时读 `config.json`、按键保存。浏览器里没有系统线程，也没有本地文件，这两块都要在边界处用 `cfg` 分叉：

**本步实现**：

1. 在 `app.rs` 里给桌面管线字段（`input_tx`、`world_rx`、线程 `JoinHandle` 等）和桌面 `App::new` 里的建通道/`thread::spawn` 段落加 `#[cfg(not(target_arch = "wasm32"))]`；
2. wasm 的 `App` 只保留共享字段：`window`、`buffer`、`config`、`world`、`dragging`；wasm 的 `App::new` 直接建 `Window` 和 `World::new`；
3. `config.rs` 的 `Config::load` / `save` 以及 `App::run` 里的 `S` 键保存都用 `#[cfg(not(target_arch = "wasm32"))]` 裁掉，wasm 启动使用 `Config::default()`；`Config` 的 serde 结构和 JSON 测试保持桌面运行；
4. `model.rs` 用 lec12 的单线程网格版 `step`，两个目标都能直接编译，不需要再分平台；
5. `cargo check`（桌面）过一遍，确认桌面线程管线行为没变。

**验收**：桌面 `cargo check` 通过；wasm 目标不会因为找不到 `std::thread` / 文件读写而把桌面代码编进去。

## 5. 怎么让浏览器每帧驱动一次循环？

桌面版的 `while` 循环会一直占着当前线程；在 wasm 里这个线程就是浏览器主线程，死循环不返回，页面就画不出来、鼠标也没反应。浏览器要求每帧做完就把控制权还回去，用 `requestAnimationFrame` 预约下一帧。

回调需要跨帧持有同一个 `App`，还要在回调里修改它；这时用 `Rc` 共享所有权、用 `RefCell` 在运行时借用修改。

### 5.1 怎么用 `Rc` 共享一份数据？

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("{} {}", a, b);
    println!("strong = {}", Rc::strong_count(&a));
}
```

输出：

```text
shared shared
strong = 2
```

这段在做什么：

- `Rc::new(...)` 把值放到堆上，并维护一个引用计数；
- `Rc::clone(&a)` 不复制字符串，只把计数从 1 加到 2，`a` 和 `b` 指向同一份数据；
- `Rc::strong_count(&a)` 读出当前共享者数量；
- `Rc` 只能用于单线程；`Rc::clone` 不是深拷贝，最后一个 `Rc` 离开作用域时才释放数据。

### 5.2 怎么用 `RefCell` 在共享数据上改值？

```rust
use std::cell::RefCell;

fn main() {
    let value = RefCell::new(0);
    {
        let mut v = value.borrow_mut();
        *v += 1;
    }
    println!("{}", value.borrow());
}
```

输出：

```text
1
```

这段在做什么：

- `RefCell` 把“借用检查”从编译期挪到运行期：`borrow()` 拿共享借用，`borrow_mut()` 拿可变借用；
- `borrow_mut()` 返回的守卫离开作用域后借用结束，之后才能再 `borrow()`；
- 同一时刻出现两个可变借用（或借用期间再可变借用）会 panic，所以守卫要放在小块作用域里。

### 5.3 为什么 wasm 用 `Rc<RefCell<_>>` 而不是 `Arc<Mutex<_>>`？

lec09 的桌面管线用 `Arc<Config>` 在多线程之间共享只读配置；`Arc` 带原子计数，`Mutex` 提供跨线程互斥。wasm 是单线程，没有并发线程要防：

- `Rc` 的计数不加锁，开销比 `Arc` 小；
- `RefCell` 只做运行时借用检查，不需要 `Mutex` 的加锁解锁；
- 语义和桌面版本对应：`Rc` ≈ 单线程的 `Arc`，`RefCell` ≈ 单线程的 `Mutex`/可变借用。

### 5.4 怎么用 `Rc<RefCell<App>>` 和 `requestAnimationFrame` 跑帧循环？

位置：`particle-life/src/app.rs`。

**本步实现**：

1. 在 `app.rs` 的 wasm 分支里把原来 `run` 里的每帧工作抽成 `fn tick(&mut self) -> bool`：开头写 `if !self.window.is_open() || self.window.is_key_down(Key::Escape) { return false; }`，接着依次是读输入、拖滑块、`step`、`draw_world`、`update_with_buffer`，最后返回 `true`；
2. 给 `App::run` 写 wasm 版本 `#[cfg(target_arch = "wasm32")] pub(crate) fn run(self)`：
   - 先 `use std::{cell::RefCell, rc::Rc}` 和 `use wasm_bindgen::{closure::Closure, JsCast}`；
   - `let app = Rc::new(RefCell::new(self));` 把 `App` 包进共享可变状态；
   - 用 `let frame = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));` 存回调，再 `let next = frame.clone();` 给闭包自己用——闭包要重新预约自己，就需要一个指向自己的句柄，两个 `Rc` 合起来形成“存储 + 回调持有”的环；
   - 把 `Closure::wrap(Box::new(move || { ... }) as Box<dyn FnMut()>)` 存进 `frame.borrow_mut()`；闭包每帧做 `if app.borrow_mut().tick()`，返回 `true` 时从 `next.borrow()` 取出 `Closure`，通过 `web_sys::window().expect("no window").request_animation_frame(cb.as_ref().unchecked_ref())` 预约下一帧；
   - 最后在 `run` 末尾先预约第一帧：从 `frame.borrow()` 取出回调调用一次 `request_animation_frame`；
3. 桌面 `run(&mut self)` 保留 `#[cfg(not(target_arch = "wasm32"))]` 的线程管线循环，不调用 wasm 的 `run`；
4. 在 `tick` 里 `draw_world` 和 `update_with_buffer` 之间加 wasm 专用的颜色转换（见第 6 节），上传后再换回 `0x00RRGGBB`；
5. 把 wasm 相关的 `use` 和辅助函数放进 `#[cfg(target_arch = "wasm32")] mod wasm { ... }`，桌面目标整块不编译；`App::run` / `tick` 等方法仍写在 `impl App` 里，各自用 `#[cfg(target_arch = "wasm32")]` 单独标注；
6. `cargo check`（桌面）和 `cargo check --target wasm32-unknown-unknown` 都过，wasm 的 `clippy -D warnings` 不报 `dead_code`。

**验收**：桌面 `cargo run` 照常开窗；wasm 检查通过，浏览器里能持续出帧且不卡死。

### 5.5 怎么给 wasm 一个入口？

位置：`particle-life/src/main.rs`。

桌面入口仍是 `main`：先 `Config::load("config.json")`，再 `App::new(...)`、`app.run()`；wasm 没有文件系统，用 `Config::default()`。二进制 crate 在 wasm 上也必须有 `main` 符号，否则报 `E0601`，所以 wasm 保留一个空的 `main`，真正的启动函数用 `#[wasm_bindgen(start)]`：

**本步实现**：

1. 桌面 `main` 整段加 `#[cfg(not(target_arch = "wasm32"))]`，保持原有配置加载和错误退出；
2. 加 `#[cfg(target_arch = "wasm32")] fn main() {}`，只满足二进制 crate 的链接符号；
3. 在文件顶部加 `#[cfg(target_arch = "wasm32")] use wasm_bindgen::prelude::*;`（见 4.1，`use` 自己也要带 `cfg`）；
4. 写 wasm 启动函数：`#[cfg(target_arch = "wasm32")] #[wasm_bindgen(start)] pub fn start()`，函数体用 `App::new(Config::default()).expect("failed to create window").run()`；
5. `start` 的函数名不能叫 `main`：`wasm-bindgen 0.2.130` 不允许 start 函数和二进制入口 `main` 重名，否则报 `the name main is exported by multiple crates`；
6. `cargo check` 两个目标都过。

**验收**：`wasm-bindgen` 生成的 JS 里能调用到 start，页面 `init()` 后自动开始出帧。

## 6. 怎么处理 wasm 的颜色格式和手机触屏？

### 为什么 wasm 上要多一次颜色字节转换？

`view.rs` 写出的像素是 minifb 的 `0x00RRGGBB` 格式；`u32` 在小端内存里的字节顺序是 `[B, G, R, 0]`。桌面窗口按这个格式读；但 minifb 的 wasm 后端把这些字节直接交给浏览器的 canvas `ImageData`，而 canvas 要的是 `[R, G, B, A]`：高字节 0 变成 alpha 0，整块画布透明；红蓝位置也反了。

所以窗口层在 wasm 上负责格式转换：上传前把每个像素变成内存字节 `[R, G, B, 0xFF]`（`u32` 值写作 `0xFF_BB_GG_RR`），上传后换回 `0x00_RR_GG_BB`。`view.rs` 不用感知平台差异，仍然统一产出 `0x00RRGGBB`。

**本步实现**：

1. 在 `tick` 的 `draw_world` 之后、`update_with_buffer` 之前，用 `#[cfg(target_arch = "wasm32")]` 遍历 `self.buffer`：
   - 取出 `r = (*px >> 16) & 0xFF`、`g = (*px >> 8) & 0xFF`、`b = *px & 0xFF`；
   - 写回 `0xFF00_0000 | (b << 16) | (g << 8) | r`；
2. `update_with_buffer` 之后再遍历一次换回 `(r << 16) | (g << 8) | b`，下一帧的拖尾衰减和加色才能继续用同一套公式。

### 为什么要给手机写 touch → mouse 桥？

`minifb` 的 wasm 后端只监听 `mousedown` / `mousemove` / `mouseup`；手机上拖动是 touch 事件，浏览器不保证连续派发兼容鼠标事件。页面里把 `touchstart` / `touchmove` / `touchend` 换成合成 `MouseEvent` 发给 canvas，并自己设好相对 canvas 的 `offsetX` / `offsetY`，让 minifb 的鼠标处理代码不用改。

### 怎么写 index.html？

位置：`particle-life/web/index.html`。没有 `web/` 目录就先 `mkdir -p web`；不要放在项目根目录，后面的 HTTP 服务只发布 `web/`：

```html
<!doctype html>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Particle Life</title>
<style>
  body { margin: 0; min-height: 100vh; background: #101018; display: flex; justify-content: center; align-items: center; }
  canvas { display: block; max-width: 100vw; height: auto; touch-action: none; }
</style>
<div id="canvas-container"></div>
<script type="module">
  import init from './particle-life.js';

  init().then(() => {
    const canvas = document.querySelector('#canvas-container canvas');
    if (!canvas) return;

    const point = (touch) => {
      const rect = canvas.getBoundingClientRect();
      return {
        x: (touch.clientX - rect.left) * canvas.width / rect.width,
        y: (touch.clientY - rect.top) * canvas.height / rect.height,
      };
    };

    const sendMouse = (type, touch, buttons) => {
      const p = point(touch);
      const event = new MouseEvent(type, {
        bubbles: true,
        cancelable: true,
        clientX: touch.clientX,
        clientY: touch.clientY,
        button: 0,
        buttons,
      });
      Object.defineProperty(event, 'offsetX', { value: p.x });
      Object.defineProperty(event, 'offsetY', { value: p.y });
      canvas.dispatchEvent(event);
    };

    canvas.addEventListener('touchstart', (event) => {
      event.preventDefault();
      sendMouse('mousedown', event.touches[0], 1);
    }, { passive: false });

    canvas.addEventListener('touchmove', (event) => {
      event.preventDefault();
      sendMouse('mousemove', event.touches[0], 1);
    }, { passive: false });

    const endTouch = (event) => {
      event.preventDefault();
      const touch = event.changedTouches[0];
      if (touch) sendMouse('mouseup', touch, 0);
    };
    canvas.addEventListener('touchend', endTouch, { passive: false });
    canvas.addEventListener('touchcancel', endTouch, { passive: false });
  });
</script>
```

- 产物文件名跟 Cargo 包名一致，是 `particle-life.js`（带连字符），不是 `particle_life.js`；
- `init()` 加载 wasm 并执行 `start()`；`start()` 里的 `App::run` 会预约第一帧，并把 `<canvas>` 插到 `#canvas-container` 里；等 `init().then(...)` 跑起来时 canvas 已经存在；
- 触摸坐标先按 canvas 的 CSS 显示尺寸换算回内部像素尺寸（`canvas.width / rect.width`），再写进 `offsetX` / `offsetY`，否则手机小屏上坐标会缩水；
- 合成的 `MouseEvent` 构造参数里没有 `offsetX` / `offsetY`；minifb 的 wasm 后端读的正是这两个只读属性，所以用 `Object.defineProperty` 显式写进去；
- `id="canvas-container"` 必须和 `app.rs` 里的字符串一致，否则报 `get_element_by_id` 返回 `None` 的 panic；
- `touch-action: none` + `preventDefault()` 让手指拖动交给 canvas，而不是滚动页面；`max-width: 100vw` 让 canvas 适配手机宽度；
- `type="module"` 是 wasm-bindgen `--target web` 的固定写法。

### 为什么由 `requestAnimationFrame` 驱动循环？

`tick()` 返回后浏览器才有机会绘制画面、派发输入；每次返回 `true` 就再预约 `requestAnimationFrame(frame)`，这样每执行一帧都把控制权还给浏览器。`requestAnimationFrame` 与浏览器重绘同步，页面不可见时会暂停，不会像 `setInterval` 那样在后台堆积定时任务。

## 7. 怎么构建、起服务、上手机？

```bash
cargo build --release --target wasm32-unknown-unknown

wasm-bindgen --target web --out-dir web \
  target/wasm32-unknown-unknown/release/particle-life.wasm

python3 -m http.server 8000 --directory web
```

注意 wasm 文件名是 `particle-life.wasm`（包名带连字符），不是 `particle_life.wasm`。

电脑打开 `http://localhost:8000`，应该看到和桌面一样的画面。手机连同一个 Wi-Fi，用 `ip addr` 查到电脑的局域网地址，打开 `http://<电脑IP>:8000`。

注意：**不能直接双击 `index.html`**，`file://` 下浏览器不允许加载 wasm 模块，必须走 HTTP。

把这三条写进 `particle-life/serve.sh`（构建、打包、起服务），`chmod +x serve.sh` 后以后一条命令 `./serve.sh`；发给室友时也只说这一条——发布摩擦是质量的一部分。

`wasm-bindgen` 会往 `web/` 生成 `particle-life.js`、`particle-life_bg.wasm` 和 `.d.ts`。这些是构建产物，不提交；在 `particle-life/.gitignore` 里加：

```gitignore
/web/particle-life*
```

## 8. 体积能压到多大？

`Cargo.toml` 的 release 配置加：

```toml
[profile.release]
opt-level = "z"
lto = true
panic = "abort"
codegen-units = 1
```

再跑一次 `wasm-bindgen`，然后用 `wasm-opt -Oz -o web/particle-life_bg.wasm web/particle-life_bg.wasm`（要装 binaryen）。通常能从几 MB 压到几百 KB。

## 9. 遇到错误怎么排查？

| 现象 | 原因 | 修法 |
|---|---|---|
| `404` 下载 `rust-std-wasm32` | 镜像没同步这个 release，或 toolchain 的组件清单停在旧日期 | 先 `rustup update stable` 再装 target；还不行用官方源重装 toolchain（见 2.2） |
| `schema version mismatch` | CLI 版本 ≠ crate 版本 | 重装 `--version 0.2.130` |
| `getrandom` 编译失败 | `rand` 默认特性带 `os_rng` | 关默认特性，只留 `std` / `std_rng` |
| `wasm-bindgen` 报 `the name main is exported by multiple crates` | start 函数和二进制 `main` 重名 | wasm 保留空 `fn main() {}`，入口改名 `#[wasm_bindgen(start)] pub fn start()`（见 5.5） |
| 页面黑屏、`particle-life.js` 404 | 没跑 `wasm-bindgen`，或它报错后 `web/` 里只有 `index.html` | 看构建/打包命令输出，重新跑 `wasm-bindgen`（见 7 节） |
| 页面黑屏、canvas 全透明 | 没做 `0x00RRGGBB` → RGBA 字节转换 | 在 `tick` 上传前后转换像素字节（见 6 节） |
| 页面卡死 | wasm 里的 `while` 死循环占住浏览器主线程 | 用 `requestAnimationFrame` 回调 `tick`（见 5.4 节） |
| 手机点不动 | minifb 只监听鼠标事件 | 加 touch → mouse 桥并换算 `offsetX` / `offsetY`（见 6 节） |
| 页面白屏、控制台 `get_element_by_id` | 容器 id 不一致 | `index.html` 的 id 与 `app.rs` 对齐 |
| `file://` 打不开 | 浏览器禁止本地加载 wasm | 用 `http.server` |
| 手机打不开 | 不同网段 / 防火墙 | 同一 Wi-Fi，放行 8000 端口 |
| 手机很卡 | 物理仍是 `O(n²)` 或粒子数过高 | 确认用的是 lec12 网格版 `step`；必要时在 wasm 端调低 `count` |

## 10. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
jj status
jj diff
jj commit -m "feat(lec13): run in browser via wasm"
jj log
```

**Commit checklist**

- [ ] 桌面 `cargo run` 正常
- [ ] 浏览器页面正常，拖动能吸引粒子
- [ ] 手机能打开，手指能拖
- [ ] `cargo test` 通过
- [ ] `cargo check --target wasm32-unknown-unknown` 通过
- [ ] `jj diff` 只包含 `src/*.rs`、`Cargo.toml`、`Cargo.lock`、`web/index.html`、`serve.sh`、`.gitignore`（不含 `web/` 下生成的 js/wasm）
- [ ] `jj commit -m "feat(lec13): run in browser via wasm"`

**Reward**：手机上能看到自己的粒子在跑，手指能搅动它们。

## 11. 想多练一点可以做什么？

1. **把 FPS 放进页面标题**：每 60 帧算一次，用 `web_sys::window().document().set_title(...)`；练 `web-sys` 和 `cfg` 分支（`web-sys` 已经加了，features 再补一个 `Document`）。
2. **给滑块再加一个 `particle_size`**：`Param` 加变体、`range` 填 `1.0..=8.0`，`set` 里 `as usize` 取整；练 enum 扩展和类型转换。
3. **对比体积**：改 `opt-level = "z"`、开 `lto` / `panic = "abort"` 前后各跑一次 `ls -lh web/*.wasm`，看省了多少。

## 12. 下一集会遇到什么？

代码已经 800 行、5 个文件。下一集把它拆成 `lib` + `bin`：集成测试能直接用 crate 里的类型，文档测试能跑示例，再加一条 CI 把桌面和 wasm 两个目标都固定下来。
