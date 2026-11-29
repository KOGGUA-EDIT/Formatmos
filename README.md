# Formatmos

Formatmos 是一款采用 **Material Design 3 / M3 Expressive** 设计体系打造的 Windows 本地媒体格式转换工具，基于 **Rust + egui / eframe (wgpu Vulkan)** 编写，由本机 **FFmpeg** 驱动，所有转码均在本地离线完成，不上传任何文件。

> A local-first Windows media converter built with **Rust + egui/wgpu** following **Material Design 3 Expressive**, powered by local **FFmpeg**.

- **版本 / Version**：`v0.2.0`
- **多语言 / Languages**：支持 5 种联合国官方语言 — **简体中文 · English · Français · Español · Русский**
- **构建产物 / Binary**：`dist\Formatmos.exe`

## 核心特性

- **统一「格式工厂」式转换工作台**：无需在视频、音频、图片页面之间来回切换——拖入任意媒体文件自动识别类型并联动右侧输出设置；支持混合批量转换，视频行支持一键切换「视频转码 / 提取音频」。
- **Material Design 3 Expressive 视觉与动效**：
  - 无边框圆角窗口（`wgpu` Vulkan 原生透明合成、双层 M3 柔和投影、自定义标题栏与 8 向缩放）
  - 三阶段 M3 容器变换开场动画（异步字体加载 + 7 图形形变加载器 + 平滑展开）
  - 5 档响应式断点（Bottom Bar / 折叠导航轨 / 展开导航轨）、共享弹簧滑动胶囊、背面胶囊裁切抽离式下拉菜单
  - 6 套 Material You 动态种子色、深浅色切换、Expressive / Standard / 减少动效三档配置
- **丰富转码参数与全局设置**：
  - **视频**：MP4 / MKV / WebM / MOV / GIF（自适应调色板），H.264 / H.265 / VP9 / AV1 / ProRes / 流复制（无损换封装），编码速度预设、CRF 质量、2160p–480p 分辨率、60–15fps 帧率、音轨处理、GPU 硬件加速（NVENC / QSV / AMF）
  - **音频**：MP3 / M4A / FLAC / WAV / Opus / OGG，码率、采样率（48k/44.1k/32k）、声道布局（原始/立体声/单声道）、EBU R128 响度标准化
  - **图片**：JPG / PNG / WebP / AVIF / BMP / TIFF / ICO，质量滑块、尺寸预设与自定义分辨率、旋转（90°/180°/逆 90°）、清除 EXIF 元数据
  - **全局设置**：ffmpeg/ffprobe 自动检测与独立路径、自定义附加参数、输出命名模板、冲突策略（重命名/覆盖/跳过）、最大并发数（1–8）、Windows 进程优先级（低/正常/高）

## 从源码构建

需要 Rust 1.88+ 工具链与本机 FFmpeg（如 `D:\ruanjian\ffmpeg.exe` 或加入系统 `PATH`）：

```powershell
# 运行测试
cargo test

# 构建发布版并输出至 dist\Formatmos.exe
.\build.ps1
```

## 许可协议

MIT License，详见 [LICENSE](LICENSE)。
