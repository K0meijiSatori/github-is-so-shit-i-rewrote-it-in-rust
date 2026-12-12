# 整个 GitHub 太狗屎了，所以我用 Rust 重写了。

然后我打开 GitHub，点了一下 **New repository**。

```console
$ cargo run -q -- actions 3
● #1  说好的重写 GitHub，为什么还要上 GitHub 下载？
├─ PR #5  Rust → Rust   ✓ 合并   ✓ 关闭 #1   ✓ 发布   ↻ 重开 #1
├─ PR #6  Rust → Rust   ✓ 合并   ✓ 关闭 #1   ✓ 发布   ↻ 重开 #1
├─ PR #7  Rust → Rust   ✓ 合并   ✓ 关闭 #1   ✓ 发布   ↻ 重开 #1
╰─ ★ 3 · 1 Open · 全部保存在内存里。
维护者下班了。GitHub 已被回收。
```

## 事情还得从一个方块说起

[cubk 写了篇文章](https://cubk.cn/articles/stop-rewriting-minecraft-stuff-with-llm)，劝大家别再拿大模型用 Rust 重写 Minecraft 的东西了。

[HelloAIXIAOJI 看完深受启发](https://github.com/HelloAIXIAOJI/stop-rewriting-minecraft-stuff-with-llm-rust-rewrite-with-llm/tree/c20920dbbd3032ccb373d84c96dbeca94d5d1193)，当场让大模型用 Rust 重写了这篇文章。

我让大模型读了一遍这个 Rust 项目，又让它用 Rust 重写了一遍。重写到最后，终端里蹦出来一句话。

> TRASH VS GARBAGE -> 各位别浪费 Token 了，洗洗睡吧。

我都准备关机了，突然发现，为了看这句话，我居然要上一个能托管**全世界所有项目**的网站。

我他妈只看这一个啊。

## 重大架构突破

于是我们把其他人的仓库全优化掉了。

| 功能 | 实现 |
| --- | --- |
| 代码托管 | 编译器用 `include_str!` 把整个仓库塞进可执行文件。想改 README？重新编译。 |
| 全文搜索 | 终于可以把这个需求交给 `grep` 了。 |
| Issues | 精选 4 个问题，全部配有维护者回复。用户没有发言权限，维护者终于有空写代码了。 |
| Pull Requests | 自动提，自动批，自动合。唯一的合并冲突发生在立场上。 |
| Stars | 进程结束时统一回收，杜绝刷星。 |
| 高可用 | 拔网线也能读源码。拔电源的情况正在跟进。 |

## 本地部署整个 GitHub

准备 Rust 1.75+ 和 Cargo。零第三方 crate，运行时不联网。

```sh
git clone https://github.com/K0meijiSatori/github-is-so-shit-i-rewrote-it-in-rust.git
cd github-is-so-shit-i-rewrote-it-in-rust
cargo run --locked --offline
```

| 命令 | 会发生什么 |
| --- | --- |
| `cargo run -q -- classic` | 用一行输出兼容上一代的全部标准输出 |
| `cargo run -q -- bench` | 原版 320，Horizon 680，Sodium 1050。换显卡也不影响结果，数字写在源码里 |
| `cargo run -q -- repo` | 列出编译时打包的文件和实际字节数 |
| `cargo run -q -- repo src/github.rs` | 审计整个 GitHub |
| `cargo run -q -- issues` | 查看这个平行宇宙的工单 |
| `cargo run -q -- issue 3` | 离线排查离线功能 |
| `cargo run -q -- actions 5` | 让同一个问题解决五次，可选 1～32 次 |
| `cargo run -q -- log` | 调用本机 Git，读取当前仓库最近十条真实提交 |
| `cargo test --locked --offline` | 检查重写后问题是否仍然存在 |

这是个用 LLM 写的离线终端整活项目。Issue、PR、星数、跑分和默认演出里的推送地址都是本地模拟，程序不会向 GitHub 发请求，也不会修改你的仓库。代码快照可在编译后脱离源码目录阅读。

## 许可证

[MIT](LICENSE) · 感谢 HelloAIXIAOJI 提供上一代的笑点和稳定到令人发指的帧率。

如果你也觉得这个项目太狗屎了，欢迎用 Rust 重写。

**发到 GitHub 以后记得给我个链接。**
