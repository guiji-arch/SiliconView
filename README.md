# 硅基看图 · SiliconView

轻量的 Windows 本地看图工具。直接在图片上拖框，双击应用裁剪。用鼠标中键切换无边框全屏，用 Ctrl + S 另存，保留原图。

**[下载 Windows 安装版](https://github.com/guiji-arch/SiliconView/releases/latest/download/SiliconView-Setup-x64.exe)　·　[下载免安装 EXE](https://github.com/guiji-arch/SiliconView/releases/latest/download/SiliconView.exe)　·　[在线介绍](https://guiji-arch.github.io/SiliconView/)　·　[全部发行版](https://github.com/guiji-arch/SiliconView/releases)**

![硅基看图实际裁剪界面，使用原创示例插画《海边露台》](docs/crop.png)

## 选择版本

| 文件 | 用途 |
| --- | --- |
| `SiliconView-Setup-x64.exe` | 中文安装程序，安装到当前用户，添加开始菜单快捷方式和卸载入口，注册 16 个图片扩展名 |
| `SiliconView.exe` | 单文件免安装版，双击启动或将图片拖到 EXE 上，不修改默认程序 |
| `SiliconView.html` | 带操作截图和快捷键说明的离线介绍页，下载后用浏览器打开 |
| `SHA256SUMS.txt` | 三个发行文件的 SHA-256 校验值 |

运行环境为 Windows 10 / 11 x64，需支持 OpenGL 的图形驱动。当前版本未进行代码签名。从本仓库 Releases 下载后，可用 PowerShell 的 `Get-FileHash .\SiliconView.exe -Algorithm SHA256` 比对校验值。

安装程序默认勾选打开 Windows 默认应用设置。按应用名称或文件扩展名选择「硅基看图」并确认。安装和卸载均不改写用户的默认应用选择。详见 [Microsoft 对 Windows 默认应用的说明](https://learn.microsoft.com/en-us/windows/apps/develop/windows-integration/default-apps-platform)。

## 浏览与编辑

打开单张图片会加载同一文件夹中的图片，按文件名自然排序。拖入一组选中的图片时只浏览该组。支持拖入单个文件夹，不递归子目录。浏览本地文件无需账号和网络。

| 操作 | 鼠标或键盘 |
| --- | --- |
| 打开文件 | Ctrl + O，或拖入窗口 |
| 翻页 | 左右方向键、Shift + 滚轮、Home、End |
| 缩放和平移 | 滚轮缩放，按住空格拖动平移 |
| 适应窗口、原始大小 | 0、1 |
| 无边框全屏 | 中键、双击或 F11，再按一次退出 |
| 裁剪 | 左键直接拖框，拖动框内可移动，四角可调整大小 |
| 应用、取消 | 框内双击或 Enter 应用，框外单击或 Esc 取消 |
| 顺时针、逆时针旋转 | R、Shift + R |
| 撤销、另存 | Ctrl + Z、Ctrl + S |
| 复制图片、复制路径、定位文件 | Ctrl + C、Ctrl + Shift + C、Ctrl + E |
| 快捷键 | F1 |

## 格式与边界

- 内置 JPEG、PNG、WebP、GIF、BMP、TIFF 和 ICO 解码。HEIC、HEIF、AVIF、JXR、WDP 依赖系统 WIC 解码器。
- 当前针对静态图片，动画和多页文件仅读取静态画面。单图上限 1.2 亿像素。超出显卡纹理尺寸时使用缩小预览，导出从原始像素计算。
- 支持另存 PNG、JPEG、WebP、BMP 和 TIFF。JPEG 质量可调。JPEG 和 BMP 透明区域合成白底。输出单帧、每通道 8 位，不保留原始 EXIF 和色彩配置。切图前请另存修改。

## 从源码构建

使用 Windows x64、Rust stable MSVC 工具链、Visual Studio C++ Build Tools 和 Windows SDK。依赖已在 `Cargo.lock` 锁定。

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\siliconview.exe
```

制作完整发行版还需 Python 3.11+ 和 NSIS 3。普通 PowerShell 在仓库根目录运行 `.\release.ps1`，输出在 `dist\`。脚本自动测试、编译、生成第三方许可清单、内嵌介绍页资源、制作安装包并计算 SHA-256。仅需编译看图程序时无需安装 Python 或 NSIS。

## 开源说明

本项目由硅基看图 Windows 原型移植为 Rust 桌面应用，使用 egui、eframe、image 等开源组件。自然排序、缩放和图像方向处理参考及改编自 [ImageGlass](https://github.com/d2phap/ImageGlass) 的相关逻辑，原作者 Duong Dieu Phap。项目独立维护，图标与示例插画为本项目设计。

按 [GPL-3.0-or-later](LICENSE) 发布。第三方组件许可见 [THIRD-PARTY.txt](THIRD-PARTY.txt)，介绍页 Instrument Sans 字体许可见 [OFL.txt](docs/OFL.txt)。
