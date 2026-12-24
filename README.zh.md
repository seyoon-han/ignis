<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-zh-dark.jpg">
    <img src="docs/assets/banner-zh-light.jpg" alt="Ignis。用 Web 技术做游戏，以独立程序发布。">
  </picture>
</h1>

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | **简体中文** | [हिन्दी](README.hi.md) | [Español](README.es.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

你的编程智能体已经能用 JavaScript 写出一整个游戏。Ignis 把这个游戏文件夹变成 Windows 和 macOS 程序，有自己的窗口、图标和存档。

<a href="docs/assets/app.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero.jpg"><source type="image/avif" srcset="docs/assets/app.avif"><img src="docs/assets/app.webp" width="100%" alt="Windows 桌面。双击“Trollvei 84”图标，一个拉力赛游戏在自己的窗口里打开：标题栏上是游戏名，任务栏上是游戏图标。赛车驶过潮湿的秋日森林，先是窗口画面，再是全屏，视角从驾驶座切换到车后。最后窗口关闭，桌面又空了。"></picture></a>

<sub>[Matthew Abides](https://x.com/matthewabides) 用 Claude Opus 制作的 [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench)，这里是用 Ignis 构建出的 Windows 程序。视频录自一台租用的 Windows 机器的屏幕，显卡是 NVIDIA L40S。声音、等待时间和部分驾驶过程已剪掉，鼠标和按键由脚本操作（[下载视频](https://github.com/seyoon-han/ignis/raw/main/docs/assets/app.mp4)）。游戏是他们的作品，不是我们的（[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)）。</sub>

这个游戏由一个人和一个编程智能体为浏览器制作，于 2026 年 12 月 22 日发布。作者[这样介绍](https://github.com/matthewthedude/rallybench#how-it-was-made)（以下为译文）：

> 这里的一切都由 Anthropic 的 AI 模型 Claude Opus 在 Claude Code 中完成，由 Matthew Abides 指导：影片、渲染器、物理、声音，还有菜单里的文字。背后没有游戏引擎。

我们没有改动它的任何文件。视频里的程序是用 `ignis build` 生成的。作者没有参与 Ignis，也没有为它背书。

**[在浏览器里玩](https://rallybenchbymatthewabides.xyz)**（作者自己的页面）。想自己动手：**[生成这个程序](examples/rallybench/)**（英文）。

<a href="docs/assets/person-moving.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/person.jpg"><source type="image/avif" srcset="docs/assets/person-moving.avif"><img src="docs/assets/person-moving.webp" width="100%" alt="一位数字女性，深色短卷发，脸上有雀斑，穿灰色针织毛衣，窗外照进温暖的光。她从侧面把头转向我们，眨了两次眼，卷发随之摆动。"></picture></a>

<sub>动态的数字人，由我们浏览器的一个试验构建渲染（[下载 1440p 视频](https://github.com/seyoon-han/ignis/raw/main/docs/assets/person-moving.mp4)，7 MB）。每一帧都是页面画出的原样，逐帧保存。在 RTX 5090 上实时运行时，页面开头短暂卡了一下，之后在 2560×1440 下保持每秒 60 帧。这是一个实验：DLSS 5 以及她的皮肤、眼睛和头发的绘制代码，都不在这个预览版里。</sub>

> [!IMPORTANT]
> **这是预览版**。做一个游戏并在 Chrome 里玩，几分钟就行。把它变成程序则需要我们的运行时，而运行时目前还不提供下载：你要从源码构建一次（约 100 GB 硬盘空间、32 GB 内存、几个小时）。运行时还不会自动更新，也不会对钓鱼网站发出警告，所以请只用它来跑你的游戏，不要当作日常浏览器。

这个项目还在不断成长，我们在找愿意一起做的人：[加入我们](#加入我们)。

## 为什么选 Web

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/way-zh-dark.svg">
  <img src="docs/assets/way-zh-light.svg" alt="示意图。你的编程智能体编写并试玩你的游戏文件夹。ignis build 命令把它变成网页、Windows 程序和 macOS 程序：这些现在可用。Steam 和 Epic Games Store 在开发中。Linux 和 Steam Deck 在计划中。">
</picture></p>

编程智能体已经在用 three.js 写完整的游戏。大型引擎是为在编辑器里手工制作的人设计的；如果一个小团队的代码由智能体来写，其中大部分功能都用不上。这样的团队缺的是最后一步：把文件夹变成能发布的东西。Ignis 就是做这件事的。我们为中小型工作室和独立开发者开发它。

这是我们从自己的工作中得出的看法，理由很容易验证：

- 整个游戏就是一个文件夹里的文本，旁边放着模型和声音。智能体能读到全部内容，也能修改全部内容。
- 保存文件，正在运行的游戏就会重新加载。
- 智能体可以[自己](#让智能体试玩你的游戏)启动游戏、看画面、按键、读报错。
- 用什么库由你决定：three.js、Babylon.js、PlayCanvas、我们的套件，或者什么都不用。
- 一个文件夹同时用于 Web、Windows 和 macOS，没有第二套代码。
- Ignis 采用 BSD 许可证，免费，也不从你的销售额里抽成。你的游戏仍然是一个普通的 Web 文件夹，随时可以带去别处。

## 从 Chrome 开始

你需要 [Rust](https://rustup.rs)、它要求安装的编译工具，以及 Chrome。在本仓库的副本里运行（下载约 235 MB，几乎全是那个拉力赛游戏）：

```sh
cargo install --locked --path tool/build --bin ignis
ignis new my-game
ignis run my-game --browser "/Applications/Google Chrome.app"
```

在 Windows 上，浏览器路径是 `"C:\Program Files\Google\Chrome\Application\chrome.exe"`。你会看到一个可以走动的小型 3D 场景。修改 `my-game/web/game.js` 并保存，它就会重新加载；报错显示在终端里。也可以直接告诉你的智能体，要在这个文件夹里做什么。

从文件夹到程序这一步需要运行时。它由 Chromium 加上[我们的补丁](docs/PATCHES.md)构建而成，[`browser/build`](browser/README.md) 里有一条命令可以完成。从空文件夹开始的完整流程，我们只走通过一次：在 Linux 上为 Windows 构建，用 96 个处理器线程花了 20 分钟；普通 PC 预计要几个小时。在 Windows 本机和 Mac 上我们还没有走过全程，如果你卡在哪一步，请告诉我们。构建好之后，[第一个小时](docs/START.md)会带你继续，直到把游戏安装好。

## 让智能体试玩你的游戏

`ignis-mcp` 是一个小型 Model Context Protocol 服务器。有了它，智能体可以在 Chrome 或 Ignis 里打开你的游戏、截图、按键、移动被锁定的鼠标或操作手柄、读取控制台，还能查看一帧的内部：pass、draw call、着色器。它现在就能在 Windows 和 macOS 上使用。

一次真实的过程：我们让智能体把初始项目改成一座傍晚的围墙花园，玩家走近时灯笼会亮起。它写好代码，打开游戏，用按键走到第一盏灯笼前。从自己截的图里，它发现傍晚太亮、小路的石板互相穿插，于是把两处都修好了。接着它走到其余灯笼前，在页面上读到 `lamps 5 of 5`，再用 `ignis build` 生成了 macOS 程序。[完整记录](docs/agent-session.txt)（英文）。

这个服务器默认关闭，由你来启动。每个智能体有自己的令牌，只能看到自己的标签页，也无法查看已完成并签名封装的游戏。macOS 上通过 115 项检查，Windows 上通过 110 项；恶意页面发起的 19 种攻击，没有一种得手。[配置方法](mcp/README.md)。

## 和原生构建相比，Web 游戏缺什么

| 差距 | Ignis 的做法 | 状态 |
|---|---|---|
| 谁都能改文件 | 把文件签名后放进一个包。每个部分在首次使用前都要校验，游戏运行中也一样。文件仍然可以被读取。 | ✅ 现在可用 |
| 只是别人浏览器里的一个标签页 | 生成有自己的窗口、图标和名称的程序，支持 Windows 和 macOS | ✅ 现在可用 |
| 清理浏览器，存档就没了 | 每个程序有自己的数据文件夹，更新版本后存档还在。在文件被锁、文件损坏、磁盘写满等 96 种情形下，运行时没有删掉任何存档。 | ✅ 现在可用 |
| 每次上传，玩家正在玩的游戏就跟着变 | 面向已有 Ignis 的玩家：按版本安装游戏，先校验整个文件，新版本损坏就退回上一个版本。用真实窗口做了检查，Windows 上 53 项，macOS 上 47 项。 | ✅ 现在可用 |
| 没有硬件光线追踪，没有超分 | 把两者都加进 WebGPU：在你的着色器里用光线查询，DLSS 或 MetalFX 只需一次调用 | ✅ 现在可用，[只测过少数显卡](#图形) |
| 编译着色器时画面空白 | 套件先用较简单的光照起步，等其余部分就绪后一次性切换 | ✅ 现在可用 |
| 没有上架商店的途径 | 写好上传到 Steam 或 Epic 所需的文件夹和脚本 | 🚧 开发中：[从未用真实账号试过](#商店) |
| 没有商店登录、成就和好友 | 一小组 JavaScript 调用，两家商店通用：登录、成就、邀请好友进房间 | 🚧 开发中：[用模拟库测试过，还没有在真实的商店里试过](#商店) |
| 用 WebSocket 联机：丢一个包，后面的全被堵住 | 面向 Web 游戏的房间，加密，走 UDP。以你的游戏服务器的判定为准。 | 🔒 [在我们的构建中可用](#多人联机与安全模块)，不公开 |
| 没有反作弊 | 可选的安全模块：在启动前和运行中检查游戏，并向你的游戏服务器作出答复 | 🔒 [在我们的 Windows 构建中可用](#多人联机与安全模块)，不公开 |

✅ *现在可用*：代码在这里，并通过了我们的测试。其中一部分测试目前只能在我们自己的机器上跑。程序、安装版游戏、光线查询和超分都需要运行时。🔒 *在我们的构建中可用*：它在那里能运行，也通过了我们的测试，但不在预览版里，代码也不公开；你可以申请试用。🚧 *开发中*：代码已经有了，但不在预览版里，或者还没有得到验证。

## 为什么不用 Electron？

如果你只需要给网页套一个窗口，或者这个月就要用上 Steam 成就，请用 Electron。它很成熟，也有现成的插件。

Ignis 改的是浏览器引擎本身。你的着色器可以使用硬件光线查询，DLSS 或 MetalFX 在 WebGPU 里只是一次调用。表里的其余部分你也可以自己动手拼出来；在这里，一条命令就能给包签名、给程序单独的数据文件夹、关掉开发者工具，而且在你开发时，智能体可以试玩游戏。目前的代价是，运行时要你自己构建。

## 独立的程序

```sh
ignis build my-game
```

它会生成两样东西：一个自带运行时的程序，和一个给已有 Ignis 的玩家用的小文件。我们在 x64 Windows（Windows Server，图形部分也在 Windows 11 上测过）和搭载 Apple 芯片、运行 macOS 27 的 Mac 上做过测试。

一个文件夹，两种形式：本页开头的拉力赛游戏是一个[网页](https://rallybenchbymatthewabides.xyz)，有浏览器就能打开；同样的文件也能变成 Windows 程序，有自己的窗口、图标和任务栏位置。[具体步骤](examples/rallybench/)。玩这样的程序时，屏幕会一直亮着，只用手柄也一样。

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/seal-zh-dark.svg">
  <img src="docs/assets/seal-zh-light.svg" alt="四个步骤。你用只有自己持有的密钥签名。启动时，启动器校验运行时。游戏运行中，每个部分在首次使用前都要校验。如果有部分被改动，运行时就结束游戏。">
</picture></p>

**签名封装意味着什么**。游戏文件用只有你持有的密钥签名。启动时，启动器校验运行时。运行时在首次使用游戏的每个部分之前先校验它，如果有部分被改动，就结束游戏。没有地址栏，没有开发者工具，也没有扩展。在每个系统上，我们试了 25 种对普通应用窗口有效的启动参数、环境变量和策略，对签名封装的游戏都不起作用。游戏只能访问你列出的服务器（WebRTC 不受这份列表限制）。

**它不意味着什么**。你的文件没有被隐藏：拿到程序的人可以读取它们。每个部分只在首次使用前校验一次，内存不做校验。电脑是玩家的，所以分数、金钱、道具这类重要的东西，请在你的服务器上判定。

程序体积很大，因为它带着一个浏览器引擎：在 Windows 上约占 600 MB 硬盘空间，在 macOS 上约 380 MB。Windows 程序在 Windows 上构建，macOS 程序在 Mac 上构建，两者都用你自己的证书签名。程序里的引擎一直是构建时的那个版本，直到你重新构建。[版本、存档和签名](docs/PACKAGING.md)。

<img src="docs/assets/updates.png" alt="三个提示窗口：是否把 Lamp Hunt 从 1 更新到 2？Field Lamp 的版本 23 已损坏，已恢复版本 22，存档还在。Broken Lamp 无法启动，请重试。">

<sub>安装版游戏的玩家在 Windows 上看到的窗口：有新版本、某个版本已损坏、游戏无法启动。独立程序则由你或商店来更新。</sub>

### 我的游戏必须用你们的网络功能吗？

不必。`fetch`、`WebSocket` 和 WebRTC 的行为和在普通浏览器里一样。在完成的游戏里，`fetch` 和 `WebSocket` 可以访问你在 `ignis.game.json` 里列出的服务器；WebRTC 不受这份列表限制。我们的房间和安全模块是独立的可选部分，给需要它们的游戏用。

### 我的游戏能在线加载内容吗，还是必须全部打包进去？

可以在线加载。你的代码在程序里，会经过校验。模型、贴图、音乐和数据也可以来自你列出的服务器，前提是那些服务器允许（CORS）；从那里来的内容不在签名校验的范围内。玩家只会看到你的游戏：没有地址栏，没有标签页，没有开发者工具。

目前不支持从服务器加载游戏代码本身。[签名封装的游戏还有哪些限制](docs/PACKAGING.md#what-a-sealed-game-cannot-do)（英文）。

### 使用 three.js

把你的文件夹原样交给 `ignis build` 就行。用 import map 的页面不需要打包工具，Vite 输出的文件夹也可以。我们打包了 three.js 的官方示例（release 181），一行都没改：一个用到 addons，一个用 Draco 模型，一个用 KTX2 贴图和 Meshopt 几何体，还有一个用 `WebGPURenderer` 绘制。加上一个 Vite 构建和另外两种 import map，一共七个页面。做成程序后，它们都能启动、显示画面，升到下一个版本后存档还在：Windows 上在断网状态下做了 77 项检查，macOS 上做了 63 项。

- 如果 import map 指向别的服务器，构建会停下来并说明原因：这时加上 `--fetch`。脚本会一次性下载到你的程序里，并记录每个脚本的哈希。它只下载脚本：解码器请放进你的文件夹；模型和贴图如果不来自列表中的服务器，也要放进去。
- `MeshoptDecoder.useWorkers()` 以及其他由文本创建的 worker，在签名封装的游戏里不能用。请去掉这个调用。

你的游戏不会自动获得光线追踪或超分。你要在自己的 WebGPU 代码里调用它们，或者用我们的套件来绘制。我们[在找人](CONTRIBUTING.md#where-we-look-for-people)做 three.js 的适配器。

### 使用其他引擎

如果你的引擎已经能给你需要的原生构建，就继续用它。Ignis 是为只有 Web 版的游戏准备的，也是为你的下一个游戏准备的。

| 引擎 | 我们打包过的 Web 导出 |
|---|---|
| Unity | 不压缩、Gzip、Gzip 加解压回退、Brotli、PWA 模板、WebGPU |
| Godot 4 | 开启线程、不开线程、PWA |
| three.js、PlayCanvas | Vite |
| Babylon.js | webpack |

这十二种都用 `ignis build` 完成了打包。其中 Unity 的 Gzip、Brotli、PWA 和 WebGPU 这几种，是我们先在一份公开的导出上改了几行得到的；其余的不需要其他步骤。做成程序后，它们都能启动、显示画面、存档，升到下一个版本后存档还在：Windows 上在断网状态下做了 142 项检查，macOS 上做了 118 项。作为普通网页，十种引擎的 45 个公开演示在两个系统的运行时里都跑起来了。没有测试过的：Unreal Engine、Construct，以及在这些导出里使用真实手柄。

## 商店

`ignis build my-game --channel steam` 会写好上传文件夹、`app_build.vdf` 和 depot 脚本，并设置成第一次运行时不上传任何东西。我们还没有用真实的 Steam 账号试过。如果你在那里有应用，愿意和我们一起试，请[告诉我们](CONTRIBUTING.md#game-developers)。对于其他商店，你得到的是 Windows 上的一个普通文件夹和 macOS 上的一个 `.app`。

**Steam 和 Epic：开发中**。你的游戏通过一个模块使用商店功能：谁在玩（一张由你的服务器验证的票据）、成就、语言，以及邀请好友进房间。同样几行代码在两家商店都能用；放在网站上时，模块只会说明这里没有商店。商店的库运行在自己的小进程里，所以它崩溃了也不会让游戏退出。这些都在 Windows 和 macOS 上通过了我们的测试，用的是我们自己编写的、代替商店库的模拟库。还没有在任何真实的商店里跑过。商店的游戏内覆盖层（overlay）不会显示在游戏画面上。商店的要求、调用方法和上传步骤见 [docs/STORES.md](docs/STORES.md)（英文）。

## 多人联机与安全模块

两者现在都能在我们自己的 Ignis 构建中运行，但都不在预览版里。它们的代码不公开，因为细节会帮到攻击游戏的人。我们先提供给少数选定的工作室。想试用的话，请[填写这份表单](../../issues/new?template=modules.yml)（英文）。

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/play-zh-dark.svg">
  <img src="docs/assets/play-zh-light.svg" alt="Windows 和 macOS 上的玩家通过加密 UDP 与你的游戏服务器通信，浏览器里的玩家通过 WebSocket。服务器接收每位玩家的按键，决定发生什么，再告诉所有人。安全模块是可选部分，向服务器提供关于某位玩家的签名答复。">
</picture></p>

**多人联机**。面向 Web 游戏的房间，支持 Windows 和 macOS。页面发送玩家的按键，由你的游戏服务器决定发生什么；有一个 TypeScript 初始项目演示做法。在 Ignis 里，流量走加密 UDP；在其他浏览器里，同一份游戏代码通过 WebSocket 联机。我们在模拟网络上单独测试了联机引擎：200 个移动物体，从发送方到服务器、从服务器到接收方这两段各有 25 ms 延迟和 5% 丢包，结果每 100 个位置数据中有 99 个的滞后不超过 119 ms。一个房间里有 200 个测试客户端时，服务器重启后约 9 秒全部重新连上。还没做的：完成的游戏里的登录功能（目前这类游戏只能加入对所有人开放的服务器），以及真实玩家在真实互联网线路上的测试。

**安全模块（反作弊）**。它在启动前检查程序的每个文件，在游戏运行时监视代码有没有被改动、有没有外来程序，并就每位连接的玩家向你的游戏服务器提供签名答复。在 Windows 上，它还能用 PC 的安全芯片证明这台 PC 是怎样启动的。游戏关闭后，它不会留下任何东西继续运行。我们只在一台 Windows 11 PC 上测量过，测试服务器也在同一台 PC 上：游戏启动晚 0.3 到 0.4 秒，模块占用不到单个处理器核心的 0.5%，100 次正常启动中没有一次误拒正常玩家。不过在 12 月 24 日，一项新测试发现了一个缺陷：在某些情况下，正常玩家的游戏会在约 30 秒后被结束；修复正在测试中。在 macOS 上，它还没有和浏览器接到一起。运行在玩家电脑上的程序，没有哪个能挡住所有作弊者；完全控制自己 PC 的人仍然能绕过这个模块：重要的事情必须在游戏的服务器上判定。

[两个部分做什么、我们怎样测量、还缺什么](docs/MODULES.md)（英文）。

除了这两个部分，这里的一切都是开放的，没有它们你的游戏也能运行。安全模块由我们和选定的人一起开发。

我们计划在安全工作中使用 OpenAI 和 Anthropic 专注安全的模型。这是我们的计划，两家公司都没有参与这个项目。我们在找有安全防御经验的人。如果你擅长这方面，很希望收到你的消息：[参与方式](CONTRIBUTING.md#the-private-security-work)。

## 图形

<img src="docs/assets/room.jpg" alt="阳光照进的房间：木桌上放着大理石半身像、几本书、一台相机、一副眼镜和一碗水果">

<sub>由套件在 Mac 上未经修改的 Chrome 159 中用路径追踪绘制。模型、贴图和天空来自 Poly Haven。</sub>

套件由 JavaScript 模块和着色器组成：没有构建步骤，没有依赖。你不一定要用它。

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });  // 检查浏览器和显卡
const world = await kit.load('level.glb');                 // glTF 2.0
const crate = world.add('crate', { rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) {
  crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
```

硬件光线查询和超分只存在于运行时中，而且只对游戏开放。没有它们时，套件会走别的路径，所以同样的文件可以在支持 WebGPU 的浏览器里运行。我们在 Chrome 159 中测试过套件；Safari、Edge 和 Firefox 是[待认领的任务](CONTRIBUTING.md#first-tasks)。

| 技术 | 在哪里 | 状态 |
|---|---|---|
| 供你自己的 WGSL 着色器使用的光线查询 | 运行时，Windows 和 macOS | ✅ 现在可用 |
| DLSS 超分辨率和光线重建（SDK 310.9.16） | 运行时，Windows 上的 NVIDIA RTX | ✅ 现在可用 |
| MetalFX 超分（macOS 14.4 起）和降噪器（macOS 26 起）；在 macOS 27 上测试 | 运行时，Apple 芯片 | ✅ 现在可用 |
| FSR 3.1.6 | 运行时，Windows 上的其他显卡 | 🚧 开发中：无需另外安装任何东西就能运行，但从未在 AMD 或 Intel 显卡上试过 |
| 路径追踪光照，用计算着色器或显卡的光线追踪硬件 | WebGPU；硬件方式在运行时中 | ✅ 现在可用 |
| 距离场光照，适合追踪不了足够多光线的显卡 | WebGPU | ✅ 现在可用 |
| 光栅化，带太阳和灯光阴影以及光照探针网格 | WebGPU | ✅ 现在可用 |
| 我们自己的降噪器和时域超分 | WebGPU | ✅ 现在可用 |
| 用于扫描网格的 cluster LOD，试过 20 亿个三角形（每个副本都计入） | WebGPU | ✅ 现在可用 |
| 蒙皮角色、blend shape、动画片段混合、粒子、玻璃、镂空 | WebGPU | ✅ 现在可用 |
| 皮肤、眼睛和发丝（strand）毛发 | WebGPU | 🚧 开发中，不在预览版里 |

我们测试过的显卡：RTX 5090、L40S、Apple M5 Max 和 M2 Max。DLSS 5：一个实验，不在这个预览版的补丁里。有 88 项检查会向光线查询和超分发送错误和危险的调用：页面收到报错，没有任何崩溃。

<img src="docs/assets/upscale.jpg" alt="同一张桌子的两幅画面。左：以 2560x1440 绘制，用我们自己的降噪器。右：以 1280x720 绘制，用 DLSS 光线重建还原。">

<sub>同一个动态场景，在 RTX 5090 上的运行时中。左：以 2560x1440 追踪光线，用我们自己的降噪器。右：以 1280x720 追踪光线，用 DLSS 光线重建。</sub>

### 人物

套件可以绘制 glTF 文件里的角色：带骨架的蒙皮网格、用于面部的 blend shape、动画片段和贴图。每个顶点保留影响最大的四根骨骼；blend shape 超过 512 个的网格会被拒绝。

**MetaHuman**。从 Unreal Engine 或 Blender 导出为 glTF 后，MetaHuman 也由这些部分组成，所以套件应该能绘制它。我们还没有试过这样的导出文件。发丝毛发、面部绑定的逻辑，以及分层的皮肤和眼睛材质不会一起导出。想做第一个尝试的人吗？这是[任务 9](CONTRIBUTING.md#first-tasks)。MetaHuman 是 Epic Games 的产品；本项目与他们没有关系。

## 游戏在 Ignis 里更快还是更慢？

在配备 RTX 5090 的高性能 PC 上，游戏在 Ignis 里的速度和在 Chrome、Edge 里差不多，启动时最流畅的是 Edge。在只有 8 个处理器线程的电脑上，游戏加载时在 Ignis 里的卡顿少得多。那台电脑是一台租用的 L40S 服务器，不是常见的游戏 PC。我们还没有测量过 8 线程的普通 PC。

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-zh-dark.svg">
  <img src="docs/assets/speed-zh-light.svg" alt="Ignis、Chrome 和 Edge 在两台电脑上的条形图。在配备 RTX 5090 的 PC 上，每秒帧数差不多，Edge 因卡顿损失的时间最少。在 8 线程服务器上，Ignis 因卡顿损失的时间远少于另外两者，但在编译着色器期间每秒帧数较低。具体数字见 docs/SPEED.md。">
</picture></p>

<details>
<summary>用表格看这些数字</summary>

| 电脑 | 测量项 | Ignis | Chrome 159 | Edge 159 | Ignis 的结果 |
|---|---|---|---|---|---|
| RTX 5090 | 拉力赛游戏，3840×2160：每秒帧数 | 169 (168-170) | 167 (166-167) | 167 (166-167) | 比 Chrome 和 Edge 高 1% ² |
| RTX 5090 | 拉力赛游戏，2560×1440：每秒帧数 | 282 (270-282) | 270 (266-280) | 270 (268-280) | 相同 |
| RTX 5090 | 拉力赛游戏，3840×2160：从打开页面到首帧，秒 | 7.14 (7.04-7.20) | 6.98 (6.81-7.10) | 7.43 (7.42-7.54) | 与 Chrome 相同，比 Edge 早 4% |
| RTX 5090 | 拉力赛游戏，2560×1440：卡顿损失的时间，ms | 502 (442-565) | 605 (588-662) | 384 (367-408) | 比 Chrome 少 17%，比 Edge 多 31% |
| RTX 5090 | 拉力赛游戏，3840×2160：最慢的 1% 帧，ms | 17.1 (15.1-20.3) | 16.9 (16.0-21.9) | 13.0 (12.0-14.4) | 与 Chrome 相同，比 Edge 长 32% |
| L40S | 拉力赛游戏，3840×2160：每秒帧数 | 112 (110-114) | 102 (101-102) | 102 (100-102) | 比 Chrome 高 10%，比 Edge 高 11% ¹ |
| L40S | 拉力赛游戏，2560×1440：Ignis 仍在编译时的每秒帧数 | 155 (153-158) | 178 (177-183) | 173 (173-184) | 比 Chrome 低 13%，比 Edge 低 10% |
| L40S | 拉力赛游戏，3840×2160：卡顿损失的时间，ms | 274 (249-299) | 1687 (919-1784) | 1788 (1002-2164) | 更少：Chrome 是它的 6.2 倍，Edge 是它的 6.5 倍 |

</details>

<sub>¹ 这个差距来自文件名，而不是我们的改动：我们互换文件名后又测了一次：名为 `chrome.exe` 的 Ignis 每秒 101 帧，和同一次测试里的 Chrome 一样；名为 `ignis.exe` 的 Chrome 则是每秒 110 帧。² 这个差距是否也来自文件名，我们没有测试过。</sub>

- **为什么在服务器上卡顿更少**：Ignis 编译着色器的优先级低于游戏自身的工作，最多用六个线程。只有 8 个线程时，编译要花更长时间，在完成之前，Ignis 在 2560×1440 下的每秒帧数较低。
- **首帧**：在 PC 上比 Chrome 晚 0.16 秒（中位数）。两者的区间有重叠，原因我们还不知道。
- **测量方法**：游戏是 Matthew Abides 的 [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench)，文件未经改动。脚本在上一帧完成后立刻开始下一帧，所以这里的一帧并不等于屏幕上的一帧。每次运行都是浏览器缓存为空的首次启动；我们没有测量第二次启动。在看到一部分数字之后，我们把卡顿相关的几行改成了统计整次运行。
- 数值为中位数（最低-最高），PC 上运行 5 次，服务器上 3 次，Ignis 的次数是两倍，测于 2026 年 12 月 24 日。“相同”表示区间有重叠。Chrome 159.0.8154.113；Edge 在 PC 上是 159.0.4402.72，在服务器上是 159.0.4402.78；Ignis 是基于 Chromium 159.0.8154.113 的预览版。
- 这里测的是浏览器里的一个页面、一个游戏、两台电脑。它不能说明 AMD 或 Intel 显卡以及 macOS 上的情况。全部数据、测试条件，以及我们放弃了什么：[docs/SPEED.md](docs/SPEED.md)（英文）。

## 还缺什么，接下来做什么

接下来要做的，顺序可能会变：

1. 可以直接下载的签名运行时，并提供安全更新。
2. 第一次真正上传到 Steam 和 Epic，带登录、成就和好友。覆盖层在那之后。
3. Linux 和 Steam Deck。

据我们所知，完成的游戏还会在这些地方露出我们的名字：在 Windows 上，程序文件名是 `ignis.exe`，任务管理器的“详细信息”选项卡里会这样显示。在 Mac 上，活动监视器里的辅助进程叫“Ignis Helper”。如果游戏文件损坏到连名字都读不出来，提示窗口的标题会是“Ignis”。

同样还缺：AMD 和 Intel 显卡上的测试、用真实的 Windows 和 Apple 证书签名的构建、手机和主机。安装版游戏在 Windows 上会自动更新；在 Mac 上，我们验证了各个环节，但还没有验证完整流程。我们的很多测试是为自己的机器写的，还没有放进这个仓库。

## 加入我们

我们是一个小团队，上面的清单就是我们需要帮助的地方。我们在找：

- 愿意打包一个真实游戏、告诉我们哪里会出问题的游戏开发者
- 懂图形、Chromium、Windows、macOS、Rust 或网络的人
- 能把文档写清楚的人
- 有软件防御经验、愿意参与非公开安全工作的人

[CONTRIBUTING.md](CONTRIBUTING.md) 里有一些入门任务，不需要用到我们的机器。告诉我们某个游戏跑不起来，也是一种贡献：[这里有表单](../../issues/new?template=game.yml)。

发现了安全漏洞？请[私下报告](SECURITY.md)。

## 项目结构

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-zh-dark.svg">
  <img src="docs/assets/how-zh-light.svg" alt="你的编程智能体编写并试玩你的游戏文件夹。ignis 工具把它变成网页版、安装版游戏和独立程序。套件在游戏里面，运行时在安装版游戏和独立程序之下。多人联机和安全模块是不公开的可选部分。">
</picture></p>

| 文件夹 | 内容 |
|---|---|
| [`kit/`](kit/README.md) | 图形套件：JavaScript 和 WGSL |
| [`tool/`](tool/README.md) | `ignis` 命令和启动器：Rust |
| [`mcp/`](mcp/README.md) | 给智能体用的服务器：Rust |
| [`browser/`](browser/README.md) | 运行时：Chromium 159 的[补丁](docs/PATCHES.md)和构建脚本 |
| [`examples/`](examples/README.md)、[`tests/`](tests/README.md) | Matthew Abides 的拉力赛游戏和我们的小示例；测试运行时的页面 |
| [`docs/`](docs/START.md) | [第一个小时](docs/START.md)、[图形](docs/GRAPHICS.md)、[打包](docs/PACKAGING.md)、[商店](docs/STORES.md)、[补丁](docs/PATCHES.md)、[速度](docs/SPEED.md)（均为英文） |

## 许可证

我们自己的部分采用 [BSD 3-Clause](LICENSE)。[`examples/rallybench/game/`](examples/rallybench/README.md) 里的游戏属于 Matthew Abides，保留它自己的许可证。补丁修改的是 Chromium，它有自己的许可证。DLSS、FSR 和 MetalFX 分别属于 NVIDIA、AMD 和 Apple，不在本仓库中；前两者由构建脚本下载。
