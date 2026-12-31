<div align="center">

# 🧲 ShakeShelf · 摇摇匣 — Windows 摇一摇悬浮超级中转站

**“羡慕华为电脑的『超级中转站』和 Mac 的『Dropover』？给占 90% 的普通 Windows 电脑手搓了一个不到 5MB 的免费开源版！拖住文件晃两下鼠标召唤悬浮收纳舱，跨十几个文件夹收集完素材，切到微信一键 `Ctrl+V` 全部发出！”**

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011%20(x64)-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/SWJTU-daiyihui/ShakeShelf/releases/latest)
[![Size](https://img.shields.io/badge/体积-~5MB%20轻量免安装-E05A33?style=flat-square)](https://github.com/SWJTU-daiyihui/ShakeShelf/releases/latest)
[![Privacy](https://img.shields.io/badge/隐私-100%25%20纯本地零钩子-1D7A58?style=flat-square)](#1--60hz-零钩子丝滑摇一摇召唤--屏幕贴边隐身)
[![License](https://img.shields.io/badge/开源协议-MIT%20免费无广告-191917?style=flat-square)](./LICENSE)
[![Build & Release Windows EXE](https://github.com/SWJTU-daiyihui/ShakeShelf/actions/workflows/release.yml/badge.svg)](https://github.com/SWJTU-daiyihui/ShakeShelf/actions/workflows/release.yml)

[**📥 一键前往 Releases 下载 `.exe`**](https://github.com/SWJTU-daiyihui/ShakeShelf/releases/latest) · [**✨ 四大核心黑科技**](#-四大核心亮点为什么它是-windows-文件拖拽终结者) · [**🛡️ 蓝框安心运行教学**](#️-首次双击弹出蓝色框windows-已保护你的电脑怎么办) · [**🚀 3 步极速上手**](#-3-步极速上手指南) · [**🌌 纯净效率小神器宇宙**](#-独立开发者纯净-windows-效率小神器宇宙)

</div>

---

> 💡 **如果你是从小红书 `#TECHIRL` 独立开发连载种草找过来的朋友：**
> 不用懂任何代码！直接点击 **[👉 官方 Releases 下载页](https://github.com/SWJTU-daiyihui/ShakeShelf/releases/latest)**，下载 **`ShakeShelf_Windows_x64_Portable.exe`** 双击就能免费用！如果它帮你治好了跨文件夹找素材发微信的崩溃，欢迎顺手点亮本页右上角的 **⭐ Star（小星星）** 支持开源作者 ❤️

---

## 😩 为什么普通 Windows 电脑急需一个「摇摇匣」？

在 Windows 上凑齐散落在 **桌面、下载目录、D 盘项目夹、微信接收文件夹** 里的七八份报销发票、合同和截图发给同事时，你一定经历过这些抓狂瞬间：

| 高频崩溃场景 | ❌ 传统 Windows 折磨操作 | ✅ 用 **ShakeShelf · 摇摇匣** 之后 |
| :--- | :--- | :--- |
| **跨多文件夹凑文件** | 必须把资源管理器和微信窗口左右缩成两条缝，或者在桌面建个 `新建文件夹 (8)` 来回复制粘贴，发完还得手动删垃圾 | **拎起文件晃两下鼠标**，悬浮收纳舱秒闪现到指针旁！逛遍 10 个文件夹随手往舱里一丢，桌面干干净净 |
| **往微信 / 钉钉批量发送** | 一个个往微信里拖，手一抖直接单条发出去了；很多第三方悬浮架拖进微信/飞书还经常弹 **🚫 禁止拖入图标** | **原生 `CF_HDROP` 多文件剪贴板黑科技**！点一下「一键塞入剪贴板」，切到微信/钉钉/PPT 直接按 **`Ctrl + V`**，全部文件 100% 一次性整整齐齐上屏 |
| **发手机原图泄露住址** | 手机拍的照片传电脑直接发原图给客户或群聊，**EXIF 里隐藏的家庭 GPS 经纬度与设备型号**被一览无余 | 舱内一键 **「🛡️ 照片去定位隐私」**，纯本地像素重编码彻底剥离 GPS/EXIF 元数据，画质无损更安心 |
| **零散附件打包 & 拼长图** | 8 个零散文件发群里刷屏惹人嫌；4 张账单截图想拼一张长图还得打开几百 MB 的 PS 或满是水印的网页工具 | 舱内内置 **「📦 一键打包干净 ZIP」** 与 **「🖼️ 多图无缝拼长图」**，收完素材顺手 1 秒加工完直接 `Ctrl + V` 发走 |
| **生态壁垒与软件体积** | 华为「超级中转站」锁死华为电脑管家，Mac「Dropover」没有 Win 版；国产桌面助手又动辄 200MB 绑架全家桶 | **不到 5MB 单文件绿色免安装**，**任何品牌 Win10 / Win11 通用**，0 联网、0 广告、0 底层钩子注入，MIT 永久开源免费 |

---

## ✨ 四大核心亮点（为什么它是 Windows 文件拖拽终结者？）

### 1. 👋 60Hz 零钩子丝滑摇一摇召唤 & 屏幕贴边隐身
很多监听鼠标手势的小工具喜欢往 Windows 系统注入全局底层鼠标钩子（`WH_MOUSE_LL`），不仅一旦卡顿就会导致整个系统鼠标漂移假死，还极易被企业杀毒软件或反作弊系统误判为木马外挂。
- **纯用户态 `60Hz` 零钩子状态机**：ShakeShelf 采用纯 Rust 编写的方向反转振幅检测引擎，仅在后台轻量采样系统公开坐标 `GetCursorPos` 与按键态，**完全不挂载任何系统全局 Hook** —— 杀软零误报、系统零卡顿！
- **指哪打哪 + 贴边微胶囊**：按住文件左右轻晃两下鼠标（默认 `480ms` 内 3 次有效转向，灵敏度可调），摇摇匣自动在鼠标旁安全边界内丝滑现身；平时不收集时可一键 **「贴边隐身」** 折叠为极简边缘胶囊，绝不遮挡工作视野。

### 2. ⚡ 100% 兼容微信/钉钉/飞书的原生 `CF_HDROP` 多文件剪贴板黑科技
做过 Windows 桌面开发的人都知道：现代 WebView 或自定义窗口往微信 PC 版、企业微信、钉钉、飞书或老牌办公软件做跨进程 OLE `DoDragDrop` 时，极易遇到权限隔离或格式不认的尴尬。
- ShakeShelf 直接在 Rust 底层调用 Win32 数据交换接口，手写构造标准 20 字节对齐的 **`DROPFILES` UTF-16LE 宽字符内存块** 并写入系统 **`CF_HDROP`（文件列表剪贴板格式）**。
- 这意味着：**你在资源管理器里全选 15 个不同目录下的文件按 `Ctrl + C` 是什么原生最高兼容级别，点一下摇摇匣底部的「⚡ 一键塞入剪贴板」就是完全一模一样的系统级体验！**
- 无论是 **微信、QQ、钉钉、飞书、Outlook 邮件附件、PowerPoint 幻灯片，还是任意文件夹窗口**，切过去按一下 **`Ctrl + V`**，所有跨目录收集的文件 100% 零失败一次性粘贴到位！

### 3. 🪄 舱内三大顺手神仙操作（收集 + 加工一步到位）

```text
┌────────────────────────────────────────────────────────┐
│  🧲 ShakeShelf · 摇摇匣          [摇一摇监听中] [贴边] │
├────────────────────────────────────────────────────────┤
│  ( 默认暂存舱 5 )   ( 报销与发票 3 )   ( + 新建工作篮 ) │
├────────────────────────────────────────────────────────┤
│  ☑ 🖼️ 出差电子发票截图.png    1.2 MB  [🛡️ 已抹除GPS隐私]│
│  ☑ 🖼️ 产品UI改版设计稿.png    2.4 MB  [1440 × 900]     │
│  ☑ 📄 Q4项目复盘汇报.docx     640 KB                   │
│  ☑ 📊 报销明细汇总表.csv       48 KB                   │
│  ☑ 📝 客户收件地址与会议链接   文本片段                 │
├────────────────────────────────────────────────────────┤
│  [ 📦 一键打包 ZIP ] [ 🛡️ 照片去定位隐私 ] [ 🖼️ 多图拼长图 ]│
├────────────────────────────────────────────────────────┤
│  ⚡ 一键塞入剪贴板（切到微信/钉钉直接 Ctrl+V 发全部 5 项）│
└────────────────────────────────────────────────────────┘
```

1. **`📦 零散文件一键打包干净 ZIP`**：选中舱内跨十几个目录收集来的文件，1 秒在舱内生成命名整洁、不含 `.DS_Store` / `Thumbs.db` 等脏文件的 `.zip` 压缩包并自动加入当前舱，发客户清清爽爽！
2. **`🛡️ 发原图前一键抹除 GPS 定位隐私 EXIF`**：自动扫描 JPEG `APP1 Exif` 与 PNG 元数据块，纯本地内存中完成像素级无损剥离重编码，剔除拍摄经纬度、相机序列号与时间戳，卡片即刻亮起 **`🛡️ 已抹除GPS隐私`** 翡翠绿护盾标签。
3. **`🖼️ 多张截图一键无缝拼长图`**：选中多张宽度不一的截图或设计稿，纯 Rust 图像引擎自动智能等比对齐宽度（上限 `1440px` 防爆内存），衬上温润留白画框与细腻分割线，瞬间生成高清竖版长图。

### 4. 🗂️ 多工作篮分区 + 云母霜白 / 曜石暗舱双主题 + Apple 级流体材质
- **多工作篮井井有条**：内置 **「默认暂存舱」**、**「报销与发票」**、**「小红书素材」** 三大分区并支持自定义新建工作篮，几摊工作并行互不串味。
- **Apple HIG 级 Liquid Glass 多层高光材质、同心圆角与流体阻尼动效**：悬浮胶囊顶栏、输出坞、贴边微胶囊与弹窗面板均采用四层光学玻璃材质（顶部镜面高光斜切边 + `1px` 内描边 + 接触/环境双层投影）、`R_outer = R_inner + padding` 同心圆角、SF/苹方光学字距与 `tabular-nums` 等宽数字，以及零延迟 `:active` 微缩按压反馈与无障碍减弱动态/透明度回退。
- **高颜值双主题与零门槛演示**：支持一键切换温润克制的 **「云母霜白 (Frost Mica Light)」** 与深邃通透的 **「曜石暗舱 (Obsidian Glass Dark)」**；首次打开点一下 **`✨ 15秒模拟摇一摇收集`**，即可零门槛观赏跨文件夹素材飞入暂存舱的全流程动态演示！

---

## 📥 小白安心下载指南（双击即用，不留一丝系统垃圾）

### 第一步：前往官方 Releases 下载 `.exe`

1. 直接点击 👉 **[官方 Releases 最新版下载页 (`SWJTU-daiyihui/ShakeShelf`)](https://github.com/SWJTU-daiyihui/ShakeShelf/releases/latest)**（或点击本页面右侧边栏的 **`Releases`**）。
2. 按你的使用习惯二选一即可：

| 文件名称 | 推荐指数 | 一句话教你怎么选 |
| :--- | :---: | :--- |
| **`ShakeShelf_Windows_x64_Portable.exe`**<br>*(绿色单文件免安装版)* | 🌟🌟🌟🌟🌟<br>**强烈推荐** | **双击直接运行！** 仅约 5MB 的单个 `.exe` 文件，无需安装、无需管理员权限、不写注册表。放桌面或 U 盘随开随用，不想要了直接删掉文件就彻底干干净净！ |
| **`ShakeShelf_0.2.1_x64-setup.exe`**<br>*(标准桌面安装包版)* | 🌟🌟🌟🌟 | 传统安装向导版。适合希望自动创建**桌面快捷方式 + 开始菜单固定图标**，或老版 Win10 需要自动检测引导安装微软 WebView2 运行时的用户。 |

---

### 🛡️ 首次双击弹出蓝色框「Windows 已保护你的电脑」怎么办？

**完全正常，放心运行（只需首次点两下，之后永久秒开）：**
- 微软 Windows Defender SmartScreen 对所有**没有每年花数千元购买商业公司 EV 代码签名证书**的新 `.exe` 都会默认弹出“未知发布者”蓝框提醒。
- **ShakeShelf 是 100% 免费、无盈利、无广告的 MIT 个人开源工具**，未购买昂贵的商业证书。

```text
┌──────────────────────────────────────────────────────────┐
│  Windows 已保护你的电脑                                    │
│  ① 先点击左侧带下划线小字 👉  [ 更多信息 (More info) ]     │
│  ──────────────────────────────────────────────────────  │
│  ② 再点击右下角新出现的按钮 👉 [ 仍要运行 (Run anyway) ]   │
└──────────────────────────────────────────────────────────┘
```

> 🔒 **100% 开源透明安全背书**：
> **“本软件由 GitHub Actions 官方服务器从公开源码 100% 透明自动编译，附 SHA256 校验码，绝无任何联网后门与广告”**
>
> - 完整自动构建流水线公开在 [`.github/workflows/release.yml`](./.github/workflows/release.yml)，开发者全程不经手二进制安装包。
> - 安全极客可下载同页的 `SHA256SUMS.txt`，在 PowerShell 运行以下命令核对官方 SHA-256 指纹：
>   ```powershell
>   Get-FileHash .\ShakeShelf_Windows_x64_Portable.exe -Algorithm SHA256
>   ```

---

## 🚀 3 步极速上手指南

1. **① 摇一摇召唤 / 随手拖入**：打开 ShakeShelf 后，在任意文件夹按住要收集的文件**左右轻晃两下鼠标**，悬浮舱即刻闪现到鼠标旁（你也可以随时直接把文件、图片或文字片段拖进磁吸感应区）。
2. **② 跨目录收集 & 顺手加工**：继续去其他十几个文件夹把需要的发票、图片、文档统统丢进对应工作篮；需要时点一下舱内的 **`🛡️ 照片去定位隐私`**、**`🖼️ 多图拼长图`** 或 **`📦 一键打包 ZIP`**。
3. **③ 切到微信一键 `Ctrl + V` 发走**：点击底部醒目的 **`⚡ 一键塞入剪贴板`**，切到微信、钉钉、飞书聊天窗口或邮件正文，直接按下 **`Ctrl + V`** —— 跨十几个目录收集的所有文件瞬间整整齐齐全部上屏！

---

## 🧬 AI 听劝自动进化机制（你许愿，AI 写代码，软件自动进化！）

从 **`v0.2.x`** 起，ShakeShelf 同样内置了完整的 **「听劝自进化闭环」**：

1. **💡 舱内一键许愿 / 提反馈**：点击软件顶部胶囊栏的 **`💡 许愿`** 按钮（或直接提交 [💡 许愿新功能表单](https://github.com/SWJTU-daiyihui/ShakeShelf/issues/new?template=feature_request.yml) / [🐛 问题反馈表单](https://github.com/SWJTU-daiyihui/ShakeShelf/issues/new?template=bug_report.yml)），即可把你想加的效率小动作投递进 GitHub `ai-evolve` 进化池。
2. **🤖 AI 每日巡检开发 + Windows 云端真机预编译**：AI 进化流水线每日巡检高优许愿，自动编写 Rust / 前端代码并提交 Pull Request；GitHub Actions `windows-latest` 对每个 PR 自动跑通全部单元测试与 Windows `.exe` 编译检查。
3. **📱 手机一键合并自动发版 + 老用户在线更新提醒**：维护者在手机上看到 PR 亮起绿色 ✅ 后轻点 `Merge`，CI 即自动识别新版本号、自动打 Tag 并发布最新官方 `.exe` 到 Releases；老用户打开摇摇匣即可收到 **「✨ 发现新版本 · 一键下载升级」** 提醒（也可随时点击顶部 `v0.2.1 · 检查更新`）！

---

## 🌌 独立开发者「纯净 Windows 效率小神器宇宙」

我们坚持用 **Rust + Tauri v2** 为 Windows 用户打造 **“小于 6MB、绿色免安装、100% 纯本地零上传、永久免费开源无广告”** 的精品桌面小工具系列。如果你喜欢 **ShakeShelf（摇摇匣）**，千万别错过同系列第 1 弹爆款：

| 系列编号 | 开源项目 | 一句话解决什么痛点？ | 传送门 |
| :---: | :--- | :--- | :---: |
| **第 1 弹** | **📸 SlideSnap · 咔嚓讲义** | 老师上网课 / 开线上会不发 PPT？框选画面自动识别翻页并过滤老师人影，白嫖系统离线 OCR 提取目录，**下课 1 秒直出「左图右笔记」双栏 Word / PDF 复习讲义**！ | [👉 前往点 Star & 下载](https://github.com/SWJTU-daiyihui/SlideSnap) |
| **第 2 弹** | **🧲 ShakeShelf · 摇摇匣** | 普通 Windows 也能用的摇一摇悬浮超级中转站！跨十几个文件夹收集素材、去照片 GPS 隐私、拼长图、打 ZIP，**切微信直接 `Ctrl+V` 一次性全部发出**！ | **当前仓库 ⭐** |

---

## 🛠️ 开发者构建与架构说明

### 技术栈架构
- **核心引擎 (`src-tauri/src/`)**：Tauri v2 + Rust (Edition 2021)
  - `shake.rs`：跨平台方向反转振幅状态机 `ShakeDetector` + Windows `60Hz` 零钩子光标采样器（`GetCursorPos` / `GetAsyncKeyState` / `GetSystemMetrics` 屏幕安全边界吸附）。
  - `clipboard_win.rs`：跨平台可单测 `DROPFILES` UTF-16LE 字节流构造器 + Win32 原生 `OpenClipboard` / `GlobalAlloc` / `SetClipboardData(CF_HDROP & CF_UNICODETEXT)` 零失败剪贴板注入。
  - `magic.rs`：基于 `zip` crate 的纯净归档打包器、JPEG `APP1 Exif` 检测与 `image` crate 像素级无损重编码隐私剥离器、自适应等宽画框竖向长图拼接器，以及内置 5 合 1 真实文件演示生成器。
- **前端悬浮舱 (`src/`, `index.html`)**：Vite + 纯净 Vanilla ES Modules + 手工定制 Vanilla CSS（支持 `440 × 640` 桌面悬浮胶囊态与浏览器交互工作台双模式无缝切换）。

### 本地开发与编译命令

```bash
# 0. 克隆官方开源仓库
git clone https://github.com/SWJTU-daiyihui/ShakeShelf.git
cd ShakeShelf

# 1. 安装前端依赖并构建静态资源
npm install
npm run build

# 2. 运行 Rust 核心单元测试（摇晃状态机、CF_HDROP 内存布局、EXIF 剥离、拼长图与 ZIP）
cargo test --manifest-path src-tauri/Cargo.toml

# 3. 启动 Tauri v2 本地热重载桌面开发模式（端口 1430）
npx @tauri-apps/cli@2 dev

# 4. 编译正式版 Windows 单文件可执行程序与 NSIS 安装包
npx @tauri-apps/cli@2 build --bundles nsis
```

---

## 📜 开源协议

本项目基于 [MIT License](./LICENSE) 开源发布。

<div align="center">

**如果 ShakeShelf 帮你省下了每天来回翻十几个文件夹找文件的时间，请点亮右上角的 ⭐ Star！**  
*顺手也去第 1 弹 [SlideSnap · 咔嚓讲义](https://github.com/SWJTU-daiyihui/SlideSnap) 逛逛，你的每一颗星都是独立开发连载更新的燃料 ❤️*

</div>
