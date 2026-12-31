#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod loader;
mod photo;
mod view;
use eframe::egui::*;
use image::RgbaImage;
use loader::{Job, Loader};
use photo::{Area, Edit};
use std::{
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use view::View;

const BG: Color32 = Color32::from_rgb(17, 20, 24);
const PANEL: Color32 = Color32::from_rgb(27, 31, 37);
const MINT: Color32 = Color32::from_rgb(122, 226, 195);
const TEXT: Color32 = Color32::from_rgb(230, 236, 240);
const DIM: Color32 = Color32::from_rgb(166, 180, 192);
const BRAND: &str = "硅基看图";
const LOGO: &[u8] = include_bytes!("../assets/Silicon.png");
const FORMATS: [(&str, &str); 5] = [
    ("PNG", "png"),
    ("JPEG", "jpg"),
    ("WebP", "webp"),
    ("BMP", "bmp"),
    ("TIFF", "tif"),
];
struct Document {
    original: Arc<RgbaImage>,
    pixels: Arc<RgbaImage>,
    texture: TextureHandle,
    edit: Edit,
    saved: Edit,
    history: Vec<Edit>,
}
impl Document {
    fn new(ctx: &Context, im: Arc<RgbaImage>) -> Self {
        let edit = Edit {
            region: Area::all(im.width(), im.height()),
            turns: 0,
        };
        let texture = texture(ctx, &im);
        Self {
            original: im.clone(),
            pixels: im,
            texture,
            edit,
            saved: edit,
            history: vec![],
        }
    }
    fn change(&mut self, ctx: &Context, edit: Edit, remember: bool) {
        if remember {
            self.history.push(self.edit);
        }
        self.edit = edit;
        self.pixels = edit.render(&self.original);
        self.texture = texture(ctx, &self.pixels);
    }
    fn dirty(&self) -> bool {
        self.edit.region != self.saved.region
    }
}
fn texture(ctx: &Context, im: &RgbaImage) -> TextureHandle {
    let limit = ctx.input(|i| i.max_texture_side).min(8192) as u32;
    let preview;
    let im = if im.width().max(im.height()) > limit {
        let scale = limit as f64 / im.width().max(im.height()) as f64;
        preview = image::imageops::resize(
            im,
            ((im.width() as f64 * scale) as u32).max(1),
            ((im.height() as f64 * scale) as u32).max(1),
            image::imageops::FilterType::Triangle,
        );
        &preview
    } else {
        im
    };
    ctx.load_texture(
        "photo",
        ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], im),
        TextureOptions::LINEAR,
    )
}

struct App {
    loader: Loader,
    id: u64,
    paths: Vec<PathBuf>,
    index: usize,
    doc: Option<Document>,
    view: View,
    full: bool,
    help: bool,
    export: bool,
    format: usize,
    quality: u8,
    notice: Option<(String, Instant)>,
    status: String,
    icon: TextureHandle,
    space_pan: bool,
    last_outside: Option<Instant>,
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut fonts = FontDefinitions::default();
        let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()))
            .join("Fonts");
        for file in ["msyh.ttc", "simhei.ttf", "simsun.ttc", "Deng.ttf"] {
            if let Ok(data) = fs::read(dir.join(file)) {
                fonts
                    .font_data
                    .insert("zh".into(), Arc::new(FontData::from_owned(data)));
                fonts
                    .families
                    .get_mut(&FontFamily::Proportional)
                    .unwrap()
                    .push("zh".into());
                break;
            }
        }
        ctx.set_fonts(fonts);
        let mut style = (*ctx.style()).clone();
        style.visuals = Visuals::dark();
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = PANEL;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(53, 65, 72);
        style.visuals.selection.bg_fill = Color32::from_rgb(38, 105, 100);
        style.spacing.button_padding = vec2(10., 7.);
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        ctx.set_style(style);
        let icon = texture(ctx, &image::load_from_memory(LOGO).unwrap().to_rgba8());
        let mut app = Self {
            loader: Loader::start(ctx.clone()),
            id: 0,
            paths: vec![],
            index: 0,
            doc: None,
            view: View::default(),
            full: false,
            help: false,
            export: false,
            format: 0,
            quality: 94,
            notice: None,
            status: String::new(),
            icon,
            space_pan: false,
            last_outside: None,
        };
        let args = std::env::args_os().skip(1).map(PathBuf::from).collect();
        app.open(args);
        app
    }
    fn say(&mut self, ctx: &Context, msg: impl Into<String>) {
        self.notice = Some((msg.into(), Instant::now()));
        ctx.request_repaint_after(Duration::from_secs(2));
    }
    fn discard(&self) -> bool {
        !self.doc.as_ref().is_some_and(|d| d.dirty())
            || rfd::MessageDialog::new()
                .set_title(BRAND)
                .set_description("当前裁剪还没有另存，确定放弃修改？")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    fn open(&mut self, paths: Vec<PathBuf>) {
        let mut paths: Vec<_> = paths
            .into_iter()
            .filter_map(|p| std::path::absolute(p).ok())
            .collect();
        if paths.len() > 1 {
            paths.retain(|p| photo::supported(p));
        }
        if paths.is_empty() || !self.discard() {
            return;
        }
        self.index = 0;
        self.paths = paths;
        self.load(self.paths.len() == 1);
    }
    fn pick(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("打开图片")
            .add_filter("图片", photo::TYPES)
            .pick_files()
        {
            self.open(files);
        }
    }
    fn load(&mut self, scan: bool) {
        self.id += 1;
        self.doc = None;
        self.view = View::default();
        self.export = false;
        self.notice = None;
        self.status = "正在读取图片…".into();
        let _ = self.loader.tx.send(Job {
            id: self.id,
            paths: self.paths.clone(),
            index: self.index,
            scan,
        });
    }
    fn received(&mut self, ctx: &Context) {
        while let Ok(item) = self.loader.rx.try_recv() {
            if item.job.id != self.id {
                continue;
            }
            self.paths = item.job.paths;
            self.index = item.job.index;
            let title = self.paths[self.index]
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            ctx.send_viewport_cmd(ViewportCommand::Title(format!("{title}   ·   {BRAND}")));
            match item.photo {
                Ok(im) => {
                    self.doc = Some(Document::new(ctx, im));
                    self.status.clear();
                }
                Err(e) => {
                    self.status = e;
                    self.doc = None;
                }
            }
        }
    }
    fn go(&mut self, step: isize) {
        if self.view.crop_mode || self.paths.len() < 2 || !self.discard() {
            return;
        }
        self.index = (self.index as isize + step).rem_euclid(self.paths.len() as isize) as usize;
        self.load(false);
    }
    fn fullscreen(&mut self, ctx: &Context) {
        if self.doc.is_none() && !self.full {
            return;
        }
        self.full = !self.full;
        self.notice = None;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.full));
    }
    fn apply(&mut self, ctx: &Context) {
        if let (Some(doc), Some(sel)) = (&mut self.doc, self.view.selection) {
            doc.change(ctx, doc.edit.crop(sel), true);
            self.view = View::default();
            self.say(ctx, "已裁剪    Ctrl+S 另存");
        }
    }
    fn rotate(&mut self, ctx: &Context, right: bool) {
        if let Some(d) = &mut self.doc {
            let mut edit = d.edit;
            edit.turns = (edit.turns + if right { 1 } else { 3 }) % 4;
            d.change(ctx, edit, true);
            self.view = View::default();
        }
    }
    fn undo(&mut self, ctx: &Context) {
        if let Some(doc) = &mut self.doc {
            if let Some(edit) = doc.history.pop() {
                doc.change(ctx, edit, false);
                self.view = View::default();
                self.say(ctx, "已撤销");
            }
        }
    }
    fn copy(&mut self, ctx: &Context, path: bool) {
        let Some(d) = &self.doc else { return };
        if path {
            ctx.copy_text(self.paths[self.index].to_string_lossy().into_owned());
            self.say(ctx, "已复制路径");
            return;
        }
        let img = &d.pixels;
        let ok = arboard::Clipboard::new()
            .and_then(|mut c| {
                c.set_image(arboard::ImageData {
                    width: img.width() as usize,
                    height: img.height() as usize,
                    bytes: std::borrow::Cow::Borrowed(img.as_raw()),
                })
            })
            .is_ok();
        self.say(
            ctx,
            if ok {
                "已复制图片"
            } else {
                "无法写入剪贴板"
            },
        );
    }
    fn reveal(&self) {
        if let Some(path) = self.paths.get(self.index) {
            let _ = std::process::Command::new("explorer.exe")
                .arg("/select,")
                .arg(path)
                .spawn();
        }
    }
    fn save(&mut self, ctx: &Context) {
        let Some(doc) = &mut self.doc else { return };
        let original = &self.paths[self.index];
        let (label, ext) = FORMATS[self.format];
        let stem = original.file_stem().unwrap_or_default().to_string_lossy();
        let name = format!("{stem}_{}.{ext}", if doc.dirty() { "裁剪" } else { "副本" });
        let Some(mut path) = rfd::FileDialog::new()
            .set_title("另存为")
            .set_file_name(name)
            .set_directory(original.parent().unwrap_or(std::path::Path::new(".")))
            .add_filter(label, &[ext])
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension(ext);
        }
        if photo::ext(&path) != ext {
            self.say(ctx, "扩展名与所选格式不符，请重新选择");
            return;
        }
        match photo::save(&doc.pixels, &path, original, self.quality) {
            Ok(()) => {
                doc.saved = doc.edit;
                self.export = false;
                self.say(
                    ctx,
                    format!(
                        "已保存  {}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ),
                );
            }
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title("未保存")
                    .set_description(e)
                    .show();
            }
        }
    }
    fn zoom(&mut self, ctx: &Context, ratio: f32) {
        let p = ctx.screen_rect().center();
        self.view.zoom_at(p, p, ratio);
    }
    fn keys(&mut self, ctx: &Context) {
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if self.export || self.help {
            if key(Key::Escape) {
                self.export = false;
                self.help = false;
            }
            return;
        }
        if self.view.crop_mode {
            if key(Key::Escape) {
                self.view.cancel();
            } else if key(Key::Enter) {
                self.apply(ctx);
            }
            return;
        }
        let mods = ctx.input(|i| i.modifiers);
        if ctx.input(|i| i.events.iter().any(|ev| matches!(ev, Event::Copy))) {
            self.copy(ctx, mods.shift);
            return;
        }
        if mods.command {
            if key(Key::O) {
                self.pick();
            }
            if key(Key::Z) {
                self.undo(ctx);
            }
            if key(Key::S) && self.doc.is_some() {
                self.export = true;
            }
            if key(Key::E) {
                self.reveal();
            }
            if key(Key::C) {
                self.copy(ctx, mods.shift);
            }
            return;
        }
        if key(Key::F1) {
            self.help = true;
        }
        if key(Key::Escape) {
            if self.full {
                self.fullscreen(ctx);
            } else {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        if key(Key::F11) || key(Key::Enter) {
            self.fullscreen(ctx);
        }
        if ctx.input(|i| {
            i.events.iter().any(|ev| {
                matches!(
                    ev,
                    Event::Key {
                        key: Key::Space,
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            })
        }) {
            self.space_pan = false;
        }
        if key(Key::ArrowRight)
            || key(Key::PageDown)
            || (ctx.input(|i| i.key_released(Key::Space)) && !self.space_pan)
        {
            self.go(1);
        }
        if key(Key::ArrowLeft) || key(Key::PageUp) {
            self.go(-1);
        }
        if key(Key::Home) {
            self.go(-(self.index as isize));
        }
        if key(Key::End) {
            self.go(-1 - self.index as isize);
        }
        if self.doc.is_none() {
            return;
        }
        if key(Key::R) {
            self.rotate(ctx, !mods.shift);
        }
        if key(Key::C) {
            self.view.crop_mode = true;
        }
        if key(Key::Num0) {
            self.view.fit();
        }
        if key(Key::Num1) {
            self.view.manual = true;
            self.view.zoom = 1.;
            self.view.offset = Vec2::ZERO;
        }
        if key(Key::Plus) || key(Key::Equals) {
            self.zoom(ctx, 1.24);
        }
        if key(Key::Minus) {
            self.zoom(ctx, 1. / 1.24);
        }
    }
    fn toolbar(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("tools")
            .exact_height(54.)
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(13, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    if self.view.crop_mode {
                        let label = self.view.selection.map_or("拖出裁剪区域".into(), |a| {
                            format!("{} × {} px", a.w, a.h)
                        });
                        ui.label(RichText::new(label).color(MINT));
                        if ui.available_width() > 440. {
                            ui.add_space(14.);
                            ui.label("框内双击应用，框外单击取消");
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(self.view.selection.is_some(), primary("应用裁剪"))
                                .clicked()
                            {
                                self.apply(ctx);
                            }
                            if ui.button("取消").clicked() {
                                self.view.cancel();
                            }
                        });
                        return;
                    }
                    let wide = ui.available_width() > 860.;
                    if ui.button("打开").on_hover_text("Ctrl + O").clicked() {
                        self.pick();
                    }
                    if self.paths.len() > 1 {
                        if ui.button("‹").on_hover_text("上一张").clicked() {
                            self.go(-1);
                        }
                        ui.label(format!("{} / {}", self.index + 1, self.paths.len()));
                        if ui.button("›").on_hover_text("下一张").clicked() {
                            self.go(1);
                        }
                    }
                    if self.doc.is_some() {
                        ui.separator();
                        if ui.button("−").clicked() {
                            self.zoom(ctx, 1. / 1.24);
                        }
                        let z = if self.view.zoom > 0. {
                            self.view.zoom * 100.
                        } else {
                            100.
                        };
                        if ui
                            .button(RichText::new(format!("{z:.0}%")).color(MINT))
                            .on_hover_text("原始大小  1")
                            .clicked()
                        {
                            self.view.manual = true;
                            self.view.zoom = 1.;
                            self.view.offset = Vec2::ZERO;
                        }
                        if ui.button("+").clicked() {
                            self.zoom(ctx, 1.24);
                        }
                        if ui.button("适应").on_hover_text("0").clicked() {
                            self.view.fit();
                        }
                        ui.separator();
                        if ui.button("旋转").on_hover_text("R / Shift+R").clicked() {
                            self.rotate(ctx, true);
                        }
                        if ui.button("裁剪").on_hover_text("也可直接拖框").clicked() {
                            self.view.crop_mode = true;
                        }
                        if ui
                            .add_enabled(
                                self.doc.as_ref().is_some_and(|d| !d.history.is_empty()),
                                Button::new("撤销"),
                            )
                            .clicked()
                        {
                            self.undo(ctx);
                        }
                        if ui.add(primary("另存为")).clicked() {
                            self.export = true;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("帮助").clicked() {
                            self.help = true;
                        }
                        if let Some(d) = &self.doc {
                            let (w, h) = d.edit.size();
                            if ui.button("全屏").on_hover_text("鼠标中键 / F11").clicked() {
                                self.fullscreen(ctx);
                            }
                            if wide {
                                ui.add_space(12.);
                                ui.label(RichText::new(format!("{w} × {h}")).color(DIM));
                            }
                        }
                    });
                });
            });
    }
    fn empty(&mut self, ui: &mut Ui) {
        let center = ui.max_rect().center();
        ui.vertical_centered(|ui| {
            ui.add_space((center.y - ui.min_rect().top() - 112.).max(0.));
            ui.image((self.icon.id(), vec2(82., 82.)));
            ui.add_space(15.);
            ui.label(
                RichText::new(if self.status.is_empty() {
                    "拖入图片或文件夹"
                } else {
                    &self.status
                })
                .size(22.)
                .strong(),
            );
            ui.add_space(6.);
            ui.label(RichText::new("Ctrl + O  打开图片      ·      F1  查看快捷键").color(DIM));
            ui.add_space(19.);
            if ui.add_sized([130., 38.], primary("打开图片")).clicked() {
                self.pick();
            }
        });
    }
    fn canvas(&mut self, ui: &mut Ui, ctx: &Context) {
        if self.doc.is_none() {
            self.empty(ui);
            return;
        }
        let (canvas, r) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let (w, h) = self.doc.as_ref().unwrap().edit.size();
        let dpi = ctx.pixels_per_point();
        let dims = vec2(w as f32, h as f32);
        let mut rect = self.view.layout(canvas, dims, dpi);
        let scale = self.view.zoom / dpi;
        if r.hovered() && !self.view.crop_mode {
            let (dy, shift) = ui.input(|i| {
                (
                    i.raw_scroll_delta.y + i.raw_scroll_delta.x,
                    i.modifiers.shift,
                )
            });
            if dy != 0. {
                if shift {
                    self.go(if dy > 0. { -1 } else { 1 });
                    return;
                }
                let speed = (dy / 180.).clamp(-0.7, 0.7).exp();
                self.view.zoom_at(
                    canvas.center(),
                    r.hover_pos().unwrap_or(canvas.center()),
                    speed,
                );
            }
        }
        if r.middle_clicked() {
            self.fullscreen(ctx);
        }
        if let Some(p) = r.interact_pointer_pos() {
            if r.drag_started_by(PointerButton::Primary) {
                let start = ctx.input(|i| i.pointer.press_origin()).unwrap_or(p);
                let pan = ui.input(|i| i.key_down(Key::Space));
                if pan {
                    self.space_pan = true;
                }
                self.view.begin(start, pan, rect, scale);
            }
            if r.dragged_by(PointerButton::Primary) || r.drag_stopped_by(PointerButton::Primary) {
                self.view.update(p, rect, scale, w, h);
            }
            if r.clicked() {
                if self.view.crop_mode {
                    let inside = self
                        .view
                        .selection_rect(rect, scale)
                        .unwrap_or(rect)
                        .contains(p);
                    if !inside {
                        self.view.cancel();
                        self.last_outside = Some(Instant::now());
                    } else if r.double_clicked() {
                        self.apply(ctx);
                        return;
                    }
                } else if r.double_clicked()
                    && !self
                        .last_outside
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(500))
                {
                    self.fullscreen(ctx);
                }
            }
        }
        if r.drag_stopped() {
            self.view.drag = None;
        }
        if r.hovered() {
            let mut cursor = if ui.input(|i| i.key_down(Key::Space)) {
                CursorIcon::Grab
            } else {
                CursorIcon::Crosshair
            };
            if let (Some(b), Some(p)) = (self.view.selection_rect(rect, scale), r.hover_pos()) {
                if b.contains(p) {
                    cursor = CursorIcon::Move;
                }
                for (i, (c, _)) in view::corners(b).iter().enumerate() {
                    if c.distance(p) < 9. {
                        cursor = if i < 2 {
                            CursorIcon::ResizeNwSe
                        } else {
                            CursorIcon::ResizeNeSw
                        };
                    }
                }
            }
            ctx.set_cursor_icon(cursor);
        }
        rect = self.view.layout(canvas, dims, dpi);
        let painter = ui.painter_at(canvas);
        let Some(doc) = self.doc.as_ref() else { return };
        painter.image(
            doc.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        if let Some(b) = self.view.selection_rect(rect, self.view.zoom / dpi) {
            for shade in [
                Rect::from_min_max(rect.min, pos2(b.min.x, rect.max.y)),
                Rect::from_min_max(pos2(b.max.x, rect.min.y), rect.max),
                Rect::from_min_max(pos2(b.min.x, rect.min.y), b.right_top()),
                Rect::from_min_max(b.left_bottom(), pos2(b.max.x, rect.max.y)),
            ] {
                painter.rect_filled(shade, 0., Color32::from_black_alpha(155));
            }
            painter.rect_stroke(b, 0., Stroke::new(1.7_f32, MINT), StrokeKind::Inside);
            for i in [1., 2.] {
                let x = b.left() + b.width() * i / 3.;
                let y = b.top() + b.height() * i / 3.;
                let line = Stroke::new(1_f32, Color32::from_white_alpha(150));
                painter.hline(b.x_range(), y, line);
                painter.vline(x, b.y_range(), line);
            }
            for (p, _) in view::corners(b) {
                painter.circle_filled(p, 4., MINT);
            }
        }
        if self.view.crop_mode {
            if r.secondary_clicked() {
                self.view.cancel();
            }
        } else {
            r.context_menu(|ui| {
                for (label, action) in [
                    ("打开图片     Ctrl+O", 0),
                    ("复制图片     Ctrl+C", 1),
                    ("复制路径     Ctrl+Shift+C", 2),
                    ("在文件夹中显示     Ctrl+E", 3),
                    ("另存为 / 格式转换     Ctrl+S", 4),
                    ("向左旋转     Shift+R", 5),
                    ("快捷键     F1", 6),
                ] {
                    if ui.button(label).clicked() {
                        ui.close_menu();
                        match action {
                            0 => self.pick(),
                            1 => self.copy(ctx, false),
                            2 => self.copy(ctx, true),
                            3 => self.reveal(),
                            4 => self.export = true,
                            5 => self.rotate(ctx, false),
                            _ => self.help = true,
                        }
                    }
                }
            });
        }
    }
    fn dialogs(&mut self, ctx: &Context) {
        if self.help {
            Window::new("硅基看图    0.2.0")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut self.help)
                .show(ctx, |ui| {
                    Grid::new("keys").spacing([35., 10.]).show(ui, |ui| {
                        for (a, b) in [
                            ("打开图片", "Ctrl + O"),
                            ("翻页", "方向键 / Shift + 滚轮"),
                            ("首张、末张", "Home / End"),
                            ("缩放、平移", "滚轮 / 空格 + 拖动"),
                            ("适应窗口 / 原始大小", "0 / 1"),
                            ("无边框全屏", "鼠标中键 / 双击 / F11"),
                            ("裁剪", "左键拖框，框内双击应用"),
                            ("取消裁剪", "框外单击 / Esc"),
                            ("旋转", "R / Shift + R"),
                            ("撤销", "Ctrl + Z"),
                            ("另存为", "Ctrl + S"),
                            ("复制图片 / 路径", "Ctrl + C / Ctrl + Shift + C"),
                            ("定位文件", "Ctrl + E"),
                        ] {
                            ui.label(a);
                            ui.label(RichText::new(b).color(MINT));
                            ui.end_row();
                        }
                    });
                });
        }
        if self.export {
            let mut save = false;
            Window::new("另存为")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut self.export)
                .show(ctx, |ui| {
                    ui.label("选择输出格式");
                    ui.horizontal(|ui| {
                        for (index, (label, _)) in FORMATS.iter().enumerate() {
                            ui.selectable_value(&mut self.format, index, *label);
                        }
                    });
                    if self.format == 1 {
                        ui.add(Slider::new(&mut self.quality, 1..=100).text("JPEG 质量"));
                    }
                    ui.add_space(10.);
                    ui.label(
                        RichText::new(if [1, 3].contains(&self.format) {
                            "透明区域将合成白底，原图保留。"
                        } else {
                            "保存为新文件，原图保留。"
                        })
                        .color(DIM),
                    );
                    ui.add_space(8.);
                    save = ui.add(primary("选择保存位置")).clicked();
                });
            if save {
                self.save(ctx);
            }
        }
        if let Some((msg, when)) = &self.notice {
            if when.elapsed() < Duration::from_secs(2) {
                AreaWidget::new("toast".into())
                    .anchor(
                        Align2::CENTER_BOTTOM,
                        [0., if self.full { -25. } else { -76. }],
                    )
                    .interactable(false)
                    .show(ctx, |ui| {
                        Frame::NONE
                            .fill(PANEL)
                            .inner_margin(12)
                            .corner_radius(8)
                            .show(ui, |ui| ui.label(msg));
                    });
            }
        }
    }
}
use eframe::egui::Area as AreaWidget;
fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).color(BG).strong())
        .fill(MINT)
        .corner_radius(6)
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.discard() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        self.received(ctx);
        #[cfg(feature = "screenshots")]
        if std::env::var_os("SILICONVIEW_PREVIEW").is_some()
            && self.doc.is_some()
            && ctx.cumulative_pass_nr() > 3
        {
            let events = ctx.input(|i| i.events.clone());
            for ev in events {
                if let Event::Screenshot { image, .. } = ev {
                    if image.pixels.iter().step_by(100).all(|p| p.r() < 80) {
                        continue;
                    }
                    let buf: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                    let file = if self.view.crop_mode {
                        "local/crop.png"
                    } else {
                        "local/viewer.png"
                    };
                    image::save_buffer(
                        file,
                        &buf,
                        image.width() as u32,
                        image.height() as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    if self.view.crop_mode {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                        return;
                    }
                    self.view.crop_mode = true;
                    self.view.selection = Some(Area {
                        x: 315,
                        y: 110,
                        w: 820,
                        h: 616,
                    });
                }
            }
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
        #[cfg(feature = "screenshots")]
        ctx.request_repaint_after(Duration::from_millis(150));
        let files = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect::<Vec<_>>()
        });
        if !files.is_empty() {
            self.open(files);
        }
        self.keys(ctx);
        if !self.full {
            self.toolbar(ctx);
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(if self.full { Color32::BLACK } else { BG }))
            .show(ctx, |ui| {
                ui.add_enabled_ui(!self.help && !self.export, |ui| self.canvas(ui, ctx));
            });
        self.dialogs(ctx);
    }
}
fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(LOGO).expect("embedded icon");
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1120., 760.])
            .with_min_inner_size([780., 460.])
            .with_drag_and_drop(true),
        centered: true,
        ..Default::default()
    };
    let result = eframe::run_native(BRAND, options, Box::new(|cc| Ok(Box::new(App::new(cc)))));
    if let Err(err) = &result {
        rfd::MessageDialog::new()
            .set_title("无法启动硅基看图")
            .set_description(format!("请检查图形驱动和 OpenGL 支持。\n{err}"))
            .show();
    }
    result
}
