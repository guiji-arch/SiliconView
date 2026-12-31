use crate::photo::Area;
use eframe::egui::*;

#[derive(Default)]
pub struct View {
    pub zoom: f32,
    pub offset: Vec2,
    pub manual: bool,
    pub selection: Option<Area>,
    pub crop_mode: bool,
    pub drag: Option<Drag>,
}
#[derive(Clone, Copy)]
pub enum Drag {
    Pan(Pos2, Vec2),
    Move(Pos2, Area),
    Select(Pos2),
}
impl View {
    pub fn fit(&mut self) {
        self.manual = false;
        self.offset = Vec2::ZERO;
    }
    pub fn cancel(&mut self) {
        self.drag = None;
        self.selection = None;
        self.crop_mode = false;
    }
    pub fn layout(&mut self, canvas: Rect, pixels: Vec2, dpi: f32) -> Rect {
        if !self.manual {
            self.zoom = 1f32
                .min(canvas.width() * dpi / pixels.x)
                .min(canvas.height() * dpi / pixels.y)
                .max(0.00001);
        }
        let size = pixels * self.zoom / dpi;
        let max = ((size - canvas.size()) * 0.5).max(Vec2::ZERO);
        self.offset = self.offset.clamp(-max, max);
        Rect::from_center_size(canvas.center() + self.offset, size)
    }
    pub fn zoom_at(&mut self, center: Pos2, p: Pos2, scale: f32) {
        if self.crop_mode || self.zoom == 0.0 {
            return;
        }
        let z = (self.zoom * scale).clamp(0.0001, 64.0);
        self.offset = p - center - (p - center - self.offset) * (z / self.zoom);
        self.manual = true;
        self.zoom = z;
    }
    pub fn selection_rect(&self, rect: Rect, scale: f32) -> Option<Rect> {
        self.selection.map(|a| {
            Rect::from_min_size(
                rect.min + vec2(a.x as f32, a.y as f32) * scale,
                vec2(a.w as f32, a.h as f32) * scale,
            )
        })
    }
    pub fn begin(&mut self, p: Pos2, pan: bool, rect: Rect, scale: f32) {
        if pan && !self.crop_mode {
            self.drag = Some(Drag::Pan(p, self.offset));
            return;
        }
        if let Some(r) = self.selection_rect(rect, scale) {
            for (corner, anchor) in corners(r) {
                if corner.distance(p) < 9.0 {
                    self.drag = Some(Drag::Select(anchor));
                    return;
                }
            }
            if r.contains(p) {
                self.drag = Some(Drag::Move(p, self.selection.unwrap()));
            } else {
                self.cancel();
            }
        } else if rect.contains(p) {
            self.drag = Some(Drag::Select(p));
        }
    }
    pub fn update(&mut self, p: Pos2, rect: Rect, scale: f32, w: u32, h: u32) {
        let point = |q: Pos2| {
            let d = (q - rect.min) / scale;
            [d.x.round() as i32, d.y.round() as i32]
        };
        match self.drag {
            Some(Drag::Pan(start, initial)) => self.offset = initial + (p - start),
            Some(Drag::Move(start, a)) => {
                let d = (p - start) / scale;
                self.selection = Some(a.moved(d.x.round() as i32, d.y.round() as i32, w, h));
            }
            Some(Drag::Select(anchor)) => {
                if let Some(a) = Area::from_points(point(anchor), point(p), w, h) {
                    self.crop_mode = true;
                    self.selection = Some(a);
                }
            }
            None => (),
        }
    }
}
pub fn corners(r: Rect) -> [(Pos2, Pos2); 4] {
    [
        (r.min, r.max),
        (r.max, r.min),
        (r.left_bottom(), r.right_top()),
        (r.right_top(), r.left_bottom()),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchor_and_pan() {
        let mut view = View::default();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(600., 400.));
        let pixels = vec2(1800., 1200.);
        let old = view.layout(screen, pixels, 1.5);
        assert_eq!(view.zoom, 0.5);
        let p = pos2(180., 120.);
        view.zoom_at(screen.center(), p, 3.);
        let new = view.layout(screen, pixels, 1.5);
        assert!(((p - new.min) / 3. - (p - old.min)).length() < 0.01);
        view.begin(p, true, new, 1.);
        view.update(p + vec2(12., 25.), new, 1., 1800, 1200);
        assert!(!view.crop_mode);
        let shifted = view.layout(screen, pixels, 1.5);
        view.begin(p, false, shifted, 1.);
        view.update(p + vec2(74., 60.), shifted, 1., 1800, 1200);
        let r = view.selection_rect(shifted, 1.).unwrap();
        assert_eq!(r.min, p);
        assert_eq!(r.width(), 74.);
        view.begin(shifted.min, false, shifted, 1.);
        assert!(!view.crop_mode);
    }
    #[test]
    fn move_and_resize() {
        let mut v = View::default();
        let r = Rect::from_min_size(Pos2::ZERO, vec2(500., 400.));
        for (a, b) in [
            (pos2(200., 200.), pos2(50., 50.)),
            (pos2(100., 100.), pos2(110., 120.)),
            (pos2(60., 70.), pos2(40., 40.)),
        ] {
            v.begin(a, false, r, 1.);
            v.update(b, r, 1., 500, 400);
        }
        assert_eq!(
            v.selection,
            Some(Area {
                x: 40,
                y: 40,
                w: 170,
                h: 180
            })
        );
    }
}
