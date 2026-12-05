# lec10：把模拟和绘制分开

> 前置：lec9 已 commit；物理已经会并行。  
> 本集目标：物理跑在独立线程，主线程只收帧和画；用 `mpsc` 传 `World`；关窗时线程能退出。  
> 代码量：约 150 行。

## 0. 这一集要证明什么？

### 能证明什么？

- 线程之间传数据靠**所有权转移**，不靠共享内存；
- `sync_channel(1)` 让生产者不会跑飞；
- `Drop` + channel 关闭能让线程干净退出。

### 明确不做什么？

- 不做无锁队列、不做工作窃取；
- 不做多窗口；
- 不改物理与视觉。

### 怎么算通过？

- 物理慢的时候，窗口仍能响应鼠标、不假死；
- 拖动/按键后画面反馈及时；
- 关窗后进程退出，没有卡住的线程；
- `cargo test` 绿；
- `jj commit`。

## 1. 为什么要把模拟放到另一个线程？

现在 `run` 的循环是串行的：`step` 算完才画。物理一旦超过 16ms，帧率就掉；鼠标事件也被堵在后面，操作发涩。

拆开之后：

- 模拟线程：收 `Input` → `step` → 把新 `World` 发出去；
- 主线程：读鼠标/键盘 → 发 `Input` → 收最新的 `World` → 画。

两边节奏不同，靠 channel 解耦。

## 2. `mpsc` 怎么传所有权？

### 2.1 怎么在线程间发一条消息？

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send("done").unwrap();
    });

    println!("{}", rx.recv().unwrap());
}
```

输出：

```text
done
```

这段在做什么：

- `channel()` 返回发送端 `tx` 和接收端 `rx`；
- `tx` 被 `move` 进新线程，主线程只留 `rx`；
- `send` 把值的**所有权**交出去，发送后原线程不能再碰它；
- `recv()` 阻塞到有消息或所有 `tx` 被 drop；`tx` 一断，`recv` 返回 `Err`，循环就能结束。

### 2.2 `sync_channel(1)` 为什么不会积压？

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::sync_channel(1);
    tx.send(1).unwrap();
    println!("buffered {}", rx.recv().unwrap());
}
```

- `sync_channel(n)` 最多缓冲 n 条，满了 `send` 就阻塞；
- 模拟线程不会“跑在前面攒一堆旧帧”，主线程慢，它就等着——这叫背压；
- 普通 `channel()` 是无界的，生产快于消费时内存会一直涨。

### 2.3 本步怎么建立两条通道？

**本步实现**：

1. `let (world_tx, world_rx) = mpsc::sync_channel::<World>(1);`——模拟 → 渲染；
2. `let (input_tx, input_rx) = mpsc::channel::<Input>();`——渲染 → 模拟；
3. `thread::spawn` 里 `move` 走 `world_tx`、`input_rx`、`config` 和初始 `world`；
4. 模拟线程循环：`while let Ok(input) = input_rx.recv()` → `world = world.step(&input, &config)` → `world_tx.send(world.clone())`；
5. 主线程每帧 `input_tx.send(input)`，再用 `world_rx.try_recv()` 把最新一帧取出来。

**预期结果**：`cargo run` 画面照常，但物理慢时窗口不再假死。

## 3. `Arc` 什么时候才需要？

### 3.1 怎么让两个线程读同一份数据？

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let cfg = Arc::new(String::from("shared"));

    let c2 = Arc::clone(&cfg);
    thread::spawn(move || println!("{c2}")).join().unwrap();

    println!("{cfg}");
}
```

这段在做什么：

- `Arc<T>` 是引用计数的共享所有权，`clone` 只是计数 +1；
- 两个线程各持一份 `Arc`，都能读，最后一个 drop 才释放；
- `Arc` 只提供**共享只读**；要改就得配 `Mutex` 或 `RwLock`。

### 3.2 那 `Mutex` 呢？

`Mutex<T>` 让同一时刻只有一个线程能改。但本集**用不上**：模拟线程是 `World` 的唯一所有者，渲染线程只在收到消息后读——所有权已经通过 channel 转移了，再加锁是多余。

规则：

- 数据只在一个线程里改 → channel 传所有权，别加锁；
- 多个线程都要改 → `Arc<Mutex<T>>`；
- 多读少写 → `Arc<RwLock<T>>`。

### 3.3 本步怎么共享 `Config`？

**本步实现**：

1. `Config` 用 `Arc<Config>` 包起来；
2. 模拟线程拿一份 `Arc::clone`，主线程留一份；
3. 模拟里 `&config` 传参不变，`Arc` 会自动 deref；
4. 视图绘制也用 `&config`，不再从 `World` 里拿。

**预期结果**：`cargo check` 通过；`Config` 只构造一次，两个线程共享只读。

## 4. 怎么让线程干净退出？

channel 的“所有发送端被 drop”就是停止信号：

- 主线程关窗后，`input_tx` 被 drop；
- 模拟线程的 `input_rx.recv()` 返回 `Err`，`while let` 结束，线程退出；
- 主线程再 `join()`，确保真的结束了。

**本步实现**：

1. `run` 返回前先 `drop(self.input_tx)`（或让字段随 `App` 一起 drop）；
2. `join` 放到 `Drop for App` 里，保证任何退出路径都能收尾；
3. 模拟线程收到 `Err` 就 `break`，不要 `panic!`。

**预期结果**：`Esc` 关窗后进程立刻退出，`ps` 里没有残留线程。

## 5. 本步怎么分几次做？

**本步实现**：

1. 只建两条通道，模拟线程里 `step` 后 `send`，主线程 `recv` 后画——先不管背压；
2. 把 `world` 通道换成 `sync_channel(1)`，观察卡顿是否消失；
3. `Config` 换成 `Arc`，把视图签名里的 `&Config` 对齐；
4. 加退出逻辑（drop `input_tx` + `join`）；
5. 每步 `cargo run` 一次，卡住就退回上一版。

**预期结果**：物理和渲染解耦，关窗干净。

## 6. 怎么提交？

```bash
cargo fmt
cargo clippy
cargo test
cargo run
jj status
jj diff
jj commit -m "feat(lec10): run simulation in its own thread"
jj log
```

**Commit checklist**

- [ ] 物理慢时窗口仍响应
- [ ] 关窗后进程退出
- [ ] `Arc<Config>` 只构造一次
- [ ] `cargo test` 通过
- [ ] `jj commit -m "feat(lec10): run simulation in its own thread"`

**Reward**：`jj log` 出现 `feat(lec10)`；关窗即退，无残留进程。

## 7. 下一集会遇到什么？

参数调爽了、线程也顺了，下一步把 `Config` 存成文件：`serde` 派生、自定义错误类型、`?` 一路往上抛，启动时读、按键保存。
