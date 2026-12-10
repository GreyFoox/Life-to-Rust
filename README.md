<div align="center">

<img src="docs/images/ferris-progress.png" width="144" alt="夹着绿叶的螃蟹">

# Life-to-Rust

**通过实现 Particle Life 粒子模拟学习 Rust。**

[![主分支 CI 状态](https://github.com/GreyFoox/Life-to-Rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/GreyFoox/Life-to-Rust/actions/workflows/ci.yml)

**[从第 1 讲开始](docs/lec01-first-light.md)** · **[快速开始](#快速开始)** · **[课程目录](#课程目录)** · **[参与贡献](#参与贡献)** · **[项目起源](docs/project-origin.md)**

![第 6 讲参考程序运行时，彩色粒子在深色窗口中移动、聚集并留下拖尾](docs/images/particle-life.gif)

</div>

## 学习方式

此教程面向具备编程基础、希望通过从零实现一个可运行的项目来学习 Rust 的读者。

练习从绘制并移动单个粒子开始，逐步加入多种粒子、吸引与排斥规则以及鼠标交互，同时介绍 Rust 编程基础与项目组织。

> [!NOTE]
> 15 讲的讲义已有初稿，前 7 讲已有参考实现。蟹壳的橙色部分表示参考实现的完成比例。

## 快速开始

教程在 Linux 上开发和验证。运行需要 Rust 1.85 或更新的版本（edition 2024），以及 X11 或 Wayland 的开发库。Ubuntu 下的依赖安装命令可参考 [CI 配置](.github/workflows/ci.yml)。

```bash
git clone https://github.com/GreyFoox/Life-to-Rust.git
cd Life-to-Rust/particle-life
cargo run --release --locked
```

运行后会打开粒子模拟窗口。按住左键吸引粒子，按住右键排斥粒子，按 <kbd>Esc</kbd> 退出。

> [!TIP]
> 跟着讲义练习时，从空目录建自己的项目。卡住时可以对照 `particle-life/` 里的参考实现。第 1 讲也会介绍 [jj](https://jj-vcs.github.io/jj/) 的安装和常用命令。

## 课程目录

### 第 1–7 讲 · 讲义与参考代码

「参考代码」链接到该讲完成时的仓库版本。运行这些历史版本时，请在仓库根目录运行 Cargo。

1. [第一束光](docs/lec01-first-light.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/36918bb7119edcd0ef90141c5e198e55c4466fab)
2. [粒子成群](docs/lec02-swarm.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/dc76615d298858c27884de239f6af673bbf326b7)
3. [第一次“活”](docs/lec03-rules.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/d5e7cd1ec4084029e4971ab2d1d7f17f660386ef)
4. [用手搅动粒子](docs/lec04-mouse.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/5a23a387488a704820356888a56cf804f3c299fc)
5. [让画面好看](docs/lec05-visual.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/8524fb3909b3c7b41c8f20d812315a5e264115ba)
6. [从脚本到结构](docs/lec06-refactor.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/f3565925a2a54fa4f51e791fc091b108be79cb58)
7. [带着滑块调参](docs/lec07-tuning.md) · [参考代码](https://github.com/GreyFoox/Life-to-Rust/tree/lec7)

### 第 8–15 讲 · 讲义初稿

8. [同一份代码跑进浏览器和手机](docs/lec08-wasm.md)
9. [先测量，再并发](docs/lec09-concurrency.md)
10. [把模拟和绘制分开](docs/lec10-pipeline.md)
11. [把参数存下来](docs/lec11-config.md)
12. [把力法则做成插件](docs/lec12-rules.md)
13. [空间网格与自定义迭代器](docs/lec13-grid.md)
14. [拆成 lib + bin](docs/lec14-lib.md)
15. [模糊测试](docs/lec15-fuzz.md)

想按 Rust 知识点找讲次，可以查阅[语法索引](docs/rust-index.md)。

## 参与贡献

欢迎通过 [Issue](https://github.com/GreyFoox/Life-to-Rust/issues) 反馈讲义问题、讨论教程结构，或分享 macOS、Windows 上的运行结果。已有修改也可以直接提 PR。

代码提交规范和检查命令见[贡献指南](CONTRIBUTING.md)。

## 许可证

- 代码采用 [MIT 许可证](LICENSE)。
- 讲义采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。转载或改编讲义请保留作者署名和原文链接。
