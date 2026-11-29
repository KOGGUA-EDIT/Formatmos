# Formatmos

Formatmos 是一个 Windows 桌面媒体格式转换应用，界面采用 Material 3 Expressive 设计风格，基于 Rust + eframe/egui 编写，转码由本机 ffmpeg 完成，不上传任何文件。

- 包名：`formatmos`
- 可执行文件：`formatmos.exe`（release 构建后复制为 `dist\Formatmos.exe`）
- 版本：0.1.0
- 初始窗口 1280×880，最小 1060×700

## 界面预览

![转换页](docs/convert.png)

![任务队列](docs/queue.png)

![设置](docs/settings.png)

## 功能

应用按文件类型分为三个转换页面，外加任务队列与设置页。文件按扩展名归类：

- **视频**：mp4、mkv、mov、avi、webm、m4v、mpg、mpeg、ts、m2ts、flv、wmv、ogv、rmvb、mts、3gp、mxf、vob、asf、f4v
- **音频**：mp3、wav、flac、aac、m4a、ogg、opus、wma、aiff、aif、ape、amr、mka
- **图片**：jpg、jpeg、png、webp、bmp、tif、tiff、avif、heic、jfif、ico

### 视频转换

- 封装：MP4、MKV、WebM、MOV
- 编码：H.264、H.265、VP9、AV1、ProRes；切换时会自动修正为合法组合（如 WebM 下不可用 H.264、ProRes 自动落到 MOV）
- 质量：CRF 滑块（ProRes 为固定高质量中间编码，不参与质量调节）
- 分辨率：原始、2160p、1080p、720p、480p
- 帧率：原始、60、30、24
- 音轨：原样复制、AAC 192k、AAC 128k、静音；WebM 下 AAC 自动改用 Opus，MOV 下原样复制改用 PCM
- H.264、H.265 可开启 NVIDIA NVENC 硬件加速

### 音频转换

- 输出格式：MP3、M4A（AAC）、FLAC、WAV、Opus、OGG（Vorbis）
- 有损格式可选码率；FLAC、WAV 为无损，OGG 使用固定质量等级，这三类不提供码率选项
- 立体声开关：开启时下混为双声道，关闭则保留原始声道布局
- 音频页同时接受视频文件，用于直接提取音轨

### 图片转换

- 输出格式：JPG、PNG、WebP、AVIF、BMP、TIFF
- 质量 1–100（PNG、BMP、TIFF 为无损，质量参数不生效）
- 尺寸：原始、长边 4096、长边 2048、长边 1080、50%、自定义（16–8192，自动取偶数）

### 任务队列

- 展示排队中、转换中、已完成、失败、已取消五种状态
- 转换中显示进度百分比、编码速度与剩余时间
- 支持取消排队/运行中的任务；失败或取消的任务可重试；已完成任务可在资源管理器中定位；可清空已完成项
- 后台引擎按设定的并发数运行，界面不被转码过程阻塞
- 失败原因取 ffmpeg 输出的最后一行；常见错误（文件损坏、路径不存在、没有权限、输出已存在、缺少编码器）会转成中文提示

### 设置

- 引擎：ffmpeg 路径与版本状态、自动检测
- 输出：默认输出目录（留空则与源文件同目录）、完成后打开所在文件夹、覆盖同名文件
- 性能：同时转换的任务数（设置范围 1–8，界面滑块 1–4）
- 外观：主题色（四组种子色）、深色模式、Expressive 弹簧动效开关
- 设置以 JSON 保存在 `%APPDATA%\Formatmos\settings.json`

## 运行依赖：ffmpeg 与 ffprobe

应用本身不内置 ffmpeg，运行前需要准备 `ffmpeg.exe` 与 `ffprobe.exe`。

代码中的调用方式：

- 转换任务由任务引擎直接启动设置中保存的 ffmpeg 可执行文件，公共参数为 `-hide_banner -y -progress pipe:1 -nostats -i <输入文件>`，随后追加各预设生成的编码参数与输出路径；进度从 ffmpeg 标准输出的进度管道解析，错误信息取自标准错误尾部。
- 元数据探测调用 ffprobe，参数为 `-v error -show_format -show_streams -of json <文件>`，返回 JSON 后解析时长、码率、宽高、帧率、视频/音频编码、采样率与声道数。

可执行文件的查找方式：

- 首次加载设置时自动检测：先检查代码内置的几个常见安装目录下的 `ffmpeg.exe`，找不到再执行 `where ffmpeg` 从 PATH 中取第一个结果；ffprobe 由 ffmpeg 所在目录下的 `ffprobe.exe` 派生。
- 也可以在设置页手动填写 ffmpeg 路径；ffprobe 需与 ffmpeg 位于同一目录。
- 若自动检测失败，请将 ffmpeg 与 ffprobe 放入 PATH（供 `where ffmpeg` 检测），或在设置中直接指定可执行文件的完整路径。

## 项目结构

- `Cargo.toml`：包名 `formatmos`、版本 0.1.0、edition 2024；声明 eframe、serde、serde_json、dirs、windows-sys 等依赖与 release 优化配置。
- `src/main.rs`：eframe 入口，窗口标题、初始尺寸 1280×880、最小尺寸 1060×700，程序化绘制应用图标。
- `src/app/mod.rs`：应用外壳，顶栏、左侧导航栏、底部操作栏与中央页面路由；退出时保存设置并停止引擎。
- `src/app/state.rs`：应用状态，页面、暂存文件、任务条目、设置、引擎与探测服务；负责添加/移除文件、提交转换、接收引擎与探测事件、处理窗口拖放。
- `src/app/pages.rs`：各页面布局，转换页、队列页、设置页、导航栏、顶栏、操作栏与浮层提示。
- `src/app/dialog.rs`：原生文件与目录选择对话框封装（`pick_media` / `pick_folder`），底层为 `GetOpenFileNameW` 与 `SHBrowseForFolderW`。
- `src/core/mod.rs`：文件类型分类（视频/音频/图片，按扩展名判定），以及不弹出控制台窗口的子进程命令构造。
- `src/core/job.rs`：转换任务引擎，管理器线程与并发 worker，支持提交、取消、调整并发；通过通道上报启动、进度、完成事件，并解析 ffmpeg 进度输出。
- `src/core/preset.rs`：输出预设与 ffmpeg 参数生成，视频、音频、图片三组格式及质量、分辨率、帧率、音轨、码率、尺寸等选项。
- `src/core/probe.rs`：ffprobe 包装，解析 JSON 元数据，后台探测线程池批量读取文件信息，不阻塞界面线程。
- `src/core/settings.rs`：设置持久化、ffmpeg/ffprobe 自动检测、输出目录解析与并发数规整。
- `src/ui/mod.rs`：UI 模块出口，重导出调色板、控件套件、弹簧动效与动态颜色。
- `src/ui/kit.rs`：在 egui 上安装 Material 3 样式，字号阶梯、间距、控件视觉与配色。
- `src/ui/widgets.rs`：自绘 M3 基础控件，按钮、图标、开关、滑块、导航项、卡片、芯片、进度条与文本样式。
- `src/ui/extra.rs`：面向转换台的扩展组件，导航项、文本/路径输入框、选项网格、开关行、状态徽章、拖放区、应用标识，以及尺寸与时长格式化。
- `src/ui/motion.rs`：一维弹簧物理（Expressive / Standard 两套参数）与缓动函数。
- `src/ui/dynamic_color.rs`：种子色经 CIELAB 近似 HCT 流程派生六组 M3 色调板，含相对亮度与对比度计算。
- `src/ui/palette.rs`：Material 3 角色色板，含明暗两套配色。
- `src/fonts.rs`：注册系统 CJK 字体（微软雅黑等候选），支持通过环境变量指定自定义字体文件。

## 构建与产物

### 环境要求

- Rust 工具链：rust-version 1.88，edition 2024
- Windows 下使用 MSVC 工具链（安装 Visual Studio Build Tools 的 C++ 桌面开发组件）
- 构建目标为 eframe 的 glow 后端

### 方式一：直接使用 cargo

```powershell
cargo build --release
```

产物位于：

```
target\release\formatmos.exe
```

### 方式二：使用构建脚本

```powershell
.\build.ps1
```

脚本以自身所在目录为项目根目录，先检查 `cargo` 是否可用，再执行 `cargo build --release`；构建成功后校验 `target\release\formatmos.exe` 存在，创建 `dist` 目录（如不存在）并复制为：

```
dist\Formatmos.exe
```

## 操作方式

当前界面以鼠标操作为主，源码中未实现键盘快捷键：

- 点击左侧导航项在视频转换、音频转换、图片转换、队列、设置之间切换
- 点击拖放区或「添加文件」按钮打开原生文件选择框；也可以直接把文件拖进窗口任意位置
- 点击选项芯片/选项网格选择格式、分辨率、帧率、音轨、码率或尺寸
- 拖动滑块调整质量、码率或并发数；点击开关切换硬件加速、立体声、深色模式等选项
- 队列页点击对应图标执行取消、重试、在资源管理器中定位或删除任务

## 许可证

MIT，见 [LICENSE](LICENSE)。

应用本身不附带 ffmpeg；运行时调用本机的 ffmpeg 可执行文件，其许可证（LGPL 或 GPL，取决于构建选项）由使用者自行遵守。
