# 硅基看图 v0.2.0

首个 Rust 公开发行版，适用于 Windows 10 / 11 x64。

[在线介绍与操作预览](https://guiji-arch.github.io/SiliconView/) · [使用说明](https://github.com/guiji-arch/SiliconView/blob/v0.2.0/README.md)

## 下载哪个文件

- **SiliconView-Setup-x64.exe** 是中文安装版，包含开始菜单入口、图片打开方式、离线介绍页和卸载程序。
- **SiliconView.exe** 是免安装版，下载后直接运行。
- **SiliconView.html** 是离线介绍页。下载后在浏览器中打开，可切换浏览与裁剪截图。
- **SHA256SUMS.txt** 用于核对下载文件。GitHub 自动提供对应版本源代码。

## 主要功能

- 鼠标中键切换无边框全屏，滚轮缩放，空格加左键平移。
- 直接拖框裁剪，框内双击应用、框外单击取消。支持旋转和撤销。
- Ctrl + S 另存为 PNG、JPEG、WebP、BMP 或 TIFF，JPEG 质量可调。
- 支持拖入图片、文件夹和多选文件。无需注册，本地处理图片。

## 已知限制

使用支持 OpenGL 的显卡驱动。程序未做代码签名。安装版注册 16 个图片扩展名，默认应用需在 Windows 设置中确认。HEIC、AVIF 等格式需系统解码器。动画与多页图仅读静态画面，另存不保留原始 EXIF。

![硅基看图裁剪界面](https://raw.githubusercontent.com/guiji-arch/SiliconView/v0.2.0/docs/crop.png)
