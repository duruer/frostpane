//! Monitors and the pixel <-> point mapping (desktop-native 2, snowballs 2).
//!
//! Global points: X = pixel left / scale; Y = primaryTop - pixel bottom / scale,
//! where primaryTop = primary pixel height / primary scale. This reproduces the
//! original layout (Y up, origin at the primary monitor's bottom-left) and is
//! exact when all monitors share one scale.
//!
//! With different scales those frames can overlap. Only then each monitor gets
//! its own place instead ([`Axis`]): the primary monitor stays where it is, the
//! others keep their order around it and no two frames touch. A point then
//! belongs to one monitor only. Frames that are apart anyway stay as they are:
//! there a monitor keeps its points when another one comes or goes, and saved
//! objects keep their place. Points are not continuous across a border between
//! different scales; [`Layout::seen_from`] and [`Layout::resolve`] carry a point over.

use crate::geom::{Frame, PixelRect, Vec2};

/// One monitor as reported by the platform layer.
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorInfo {
    /// Stable display id (device path, else GDI name).
    pub id: String,
    /// Friendly name for the UI.
    pub name: String,
    pub pixels: PixelRect,
    pub work: PixelRect,
    /// Effective DPI / 96. Values <= 0 or NaN are treated as 1.0.
    pub scale: f64,
    pub primary: bool,
}

/// A monitor placed in global points.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub info: MonitorInfo,
    /// Whole monitor in global points.
    pub points: Frame,
    /// Work area (monitor minus taskbars) in global points.
    pub work_points: Frame,
}

impl Screen {
    pub fn scale(&self) -> f64 {
        self.info.scale
    }

    /// Screen-local frame (Y up, origin at this monitor's bottom-left) of a pixel rect.
    pub fn local(&self, r: PixelRect) -> Frame {
        let s = self.info.scale;
        let p = self.info.pixels;
        Frame::new(
            (r.left - p.left) as f64 / s,
            (p.bottom - r.bottom) as f64 / s,
            r.width() as f64 / s,
            r.height() as f64 / s,
        )
    }

    /// Global-points frame of a pixel rect, using this monitor's scale.
    pub fn map(&self, r: PixelRect) -> Frame {
        self.local(r).offset(self.points.x, self.points.y)
    }

    pub fn to_points(&self, px: f64, py: f64) -> Vec2 {
        let s = self.info.scale;
        let p = self.info.pixels;
        Vec2::new(self.points.x + (px - p.left as f64) / s, self.points.y + (p.bottom as f64 - py) / s)
    }

    pub fn to_pixels(&self, v: Vec2) -> (f64, f64) {
        let s = self.info.scale;
        let p = self.info.pixels;
        (p.left as f64 + (v.x - self.points.x) * s, p.bottom as f64 - (v.y - self.points.y) * s)
    }
}

/// All monitors in global points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    screens: Vec<Screen>,
}

fn sane_scale(s: f64) -> f64 {
    if s.is_finite() && s > 0.0 { s } else { 1.0 }
}

/// One pixel axis cut at every monitor edge, for monitors with different
/// scales. A stretch between two cuts is as long as its largest monitor needs
/// it to be (the smallest scale there), so monitors that are apart in pixels
/// are apart in points. Lengths are whole points with at least a fraction of a
/// point to spare: rounding cannot make two frames meet.
struct Axis {
    /// `(pixel, points)` of each cut, in order.
    cuts: Vec<(i32, f64)>,
}

impl Axis {
    /// `spans` = `(start, end, scale)` of each monitor.
    fn new(spans: &[(i32, i32, f64)]) -> Self {
        let mut edges: Vec<i32> = spans.iter().flat_map(|s| [s.0, s.1]).collect();
        edges.sort_unstable();
        edges.dedup();
        let smallest = |it: &mut dyn Iterator<Item = f64>| it.fold(f64::INFINITY, f64::min);
        let any = smallest(&mut spans.iter().map(|s| s.2));
        let mut cuts: Vec<(i32, f64)> = Vec::new();
        let mut at = 0.0;
        for &e in &edges {
            if let Some(&(from, _)) = cuts.last() {
                let here = smallest(&mut spans.iter().filter(|s| s.0 <= from && s.1 >= e).map(|s| s.2));
                let scale = if here.is_finite() { here } else { any };
                at += ((f64::from(e) - f64::from(from)) / scale).floor() + 1.0;
            }
            cuts.push((e, at));
        }
        Self { cuts }
    }

    /// Points at the monitor edge `px`.
    fn at(&self, px: i32) -> f64 {
        self.cuts.iter().find(|c| c.0 == px).map_or(0.0, |c| c.1)
    }
}

/// Bottom-left corners in global points of monitors with different scales.
/// `home` is the reference monitor and `corner` its own corner.
fn places(monitors: &[MonitorInfo], home: &MonitorInfo, corner: Vec2) -> Vec<Vec2> {
    let x = Axis::new(&monitors.iter().map(|m| (m.pixels.left, m.pixels.right, m.scale)).collect::<Vec<_>>());
    let y = Axis::new(&monitors.iter().map(|m| (m.pixels.top, m.pixels.bottom, m.scale)).collect::<Vec<_>>());
    let (x0, y0) = (corner.x.round() - x.at(home.pixels.left), corner.y.round() + y.at(home.pixels.bottom));
    monitors.iter().map(|m| Vec2::new(x0 + x.at(m.pixels.left), y0 - y.at(m.pixels.bottom))).collect()
}

/// True when two frames share an area (not only an edge, up to rounding).
fn collide(frames: &[Frame]) -> bool {
    let slim = |f: &Frame| f.inset(1e-6, 1e-6);
    frames.iter().enumerate().any(|(i, a)| frames[i + 1..].iter().any(|b| slim(a).intersects(&slim(b))))
}

fn one_scale(mut scales: impl Iterator<Item = f64>) -> bool {
    let first = scales.next();
    scales.all(|s| Some(s) == first)
}

impl Layout {
    pub fn new(monitors: Vec<MonitorInfo>) -> Self {
        let monitors: Vec<MonitorInfo> = monitors
            .into_iter()
            .map(|mut m| {
                m.scale = sane_scale(m.scale);
                m
            })
            .collect();
        let primary = monitors.iter().find(|m| m.primary).or(monitors.first());
        let primary_top = primary.map(|m| m.pixels.height() as f64 / m.scale).unwrap_or(0.0);
        let corner =
            |m: &MonitorInfo| Vec2::new(m.pixels.left as f64 / m.scale, primary_top - m.pixels.bottom as f64 / m.scale);
        let plain = |m: &MonitorInfo| {
            let (at, p) = (corner(m), m.pixels);
            Frame::new(at.x, at.y, p.width() as f64 / m.scale, p.height() as f64 / m.scale)
        };
        let mixed = !one_scale(monitors.iter().map(|m| m.scale));
        let corners: Vec<Vec2> = match primary {
            Some(home) if mixed && collide(&monitors.iter().map(plain).collect::<Vec<_>>()) => {
                places(&monitors, home, corner(home))
            }
            _ => monitors.iter().map(corner).collect(),
        };
        let screens = monitors
            .into_iter()
            .zip(corners)
            .map(|(info, at)| {
                let s = info.scale;
                let p = info.pixels;
                let points = Frame::new(at.x, at.y, p.width() as f64 / s, p.height() as f64 / s);
                let w = info.work;
                let work_points = Frame::new(
                    points.x + (w.left - p.left) as f64 / s,
                    points.y + (p.bottom - w.bottom) as f64 / s,
                    w.width() as f64 / s,
                    w.height() as f64 / s,
                );
                Screen { info, points, work_points }
            })
            .collect();
        Self { screens }
    }

    pub fn screens(&self) -> &[Screen] {
        &self.screens
    }

    pub fn is_empty(&self) -> bool {
        self.screens.is_empty()
    }

    /// True when every monitor has the same scale: global points are then one
    /// continuous plane, and [`Self::seen_from`] and [`Self::resolve`] change nothing.
    pub fn uniform(&self) -> bool {
        one_scale(self.screens.iter().map(Screen::scale))
    }

    /// Primary monitor, else the first one.
    pub fn primary(&self) -> Option<&Screen> {
        self.screens.iter().find(|s| s.info.primary).or(self.screens.first())
    }

    pub fn by_id(&self, id: &str) -> Option<&Screen> {
        self.screens.iter().find(|s| s.info.id == id)
    }

    fn nearest(&self, d: impl Fn(&Screen) -> f64) -> Option<&Screen> {
        let mut best: Option<(&Screen, f64)> = None;
        for s in &self.screens {
            let v = d(s);
            if best.is_none_or(|(_, b)| v < b) {
                best = Some((s, v));
            }
        }
        best.map(|(s, _)| s)
    }

    /// Monitor containing the pixel (half-open), else the nearest one.
    pub fn at_pixel(&self, px: f64, py: f64) -> Option<&Screen> {
        self.screens
            .iter()
            .find(|s| s.info.pixels.contains(px, py))
            .or_else(|| self.nearest(|s| s.info.pixels.dist_sq(px, py)))
    }

    /// Monitor containing the point (half-open), else the nearest one.
    pub fn at_point(&self, p: Vec2) -> Option<&Screen> {
        self.screens.iter().find(|s| s.points.contains(p)).or_else(|| self.nearest(|s| s.points.dist_sq(p)))
    }

    /// Pixels -> global points. Unchanged when there are no monitors.
    pub fn to_points(&self, px: f64, py: f64) -> Vec2 {
        match self.at_pixel(px, py) {
            Some(s) => self.own_point(s, px, py),
            None => Vec2::new(px, py),
        }
    }

    /// The point of a pixel on `s`. The top pixel row lies exactly on the edge
    /// a monitor above may share; with another scale there it is kept inside
    /// `s`, or the point would be read back with the wrong scale.
    fn own_point(&self, s: &Screen, px: f64, py: f64) -> Vec2 {
        let p = s.to_points(px, py);
        let top = s.points.max_y();
        if p.y == top && !self.uniform() { Vec2::new(p.x, top - 1e-7) } else { p }
    }

    /// Global points -> pixels. Unchanged when there are no monitors.
    pub fn to_pixels(&self, p: Vec2) -> (f64, f64) {
        match self.at_point(p) {
            Some(s) => s.to_pixels(p),
            None => (p.x, p.y),
        }
    }

    /// The point `p` as the monitor of `anchor` counts it, going on past that
    /// monitor's edges: use it to measure from `anchor` to `p`.
    pub fn seen_from(&self, anchor: Vec2, p: Vec2) -> Vec2 {
        match (self.at_point(anchor), self.at_point(p)) {
            (Some(home), Some(own)) if !self.uniform() && !std::ptr::eq(home, own) => {
                let (x, y) = own.to_pixels(p);
                home.to_points(x, y)
            }
            _ => p,
        }
    }

    /// The reverse of [`Self::seen_from`]: `q` is counted from the monitor of
    /// `anchor` and may be past its edges. Returns the point of the same pixel
    /// on the monitor that shows it. When none does, `q` itself, held back at
    /// the edge if it would count as a point of some other monitor.
    pub fn resolve(&self, anchor: Vec2, q: Vec2) -> Vec2 {
        let Some(home) = self.at_point(anchor).filter(|_| !self.uniform()) else { return q };
        let (x, y) = home.to_pixels(q);
        match self.screens.iter().find(|s| s.info.pixels.contains(x, y)) {
            Some(s) if !std::ptr::eq(s, home) => self.own_point(s, x, y),
            None if self.at_point(q).is_some_and(|s| !std::ptr::eq(s, home)) => {
                let f = home.points.inset(1e-3, 1e-3);
                Vec2::new(q.x.max(f.min_x()).min(f.max_x()), q.y.max(f.min_y()).min(f.max_y()))
            }
            _ => q,
        }
    }

    /// Window rect in pixels for a frame in global points (snowballs 2
    /// `ToPixels`), using the monitor of `home`: the frame centre, or the
    /// cursor while the window is dragged. Size at least 1 px.
    pub fn frame_to_pixels(&self, home: Vec2, f: Frame) -> PixelRect {
        let (left, top, scale) = match self.at_point(home) {
            Some(s) => {
                let sc = s.info.scale;
                let p = s.info.pixels;
                (p.left as f64 + (f.min_x() - s.points.x) * sc, p.bottom as f64 - (f.max_y() - s.points.y) * sc, sc)
            }
            None => (f.min_x(), -f.max_y(), 1.0),
        };
        let w = ((f.w * scale).round() as i32).max(1);
        let h = ((f.h * scale).round() as i32).max(1);
        let (l, t) = (left.round() as i32, top.round() as i32);
        PixelRect::new(l, t, l + w, t + h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(id: &str, px: PixelRect, scale: f64, primary: bool) -> MonitorInfo {
        let work = PixelRect::new(px.left, px.top, px.right, px.bottom - 48);
        MonitorInfo { id: id.into(), name: id.into(), pixels: px, work, scale, primary }
    }

    fn two() -> Layout {
        Layout::new(vec![
            mon("b", PixelRect::new(1920, 0, 3840, 1080), 1.0, false),
            mon("a", PixelRect::new(0, 0, 1920, 1080), 1.0, true),
        ])
    }

    #[test]
    fn frames_and_primary() {
        let l = two();
        assert!(!l.is_empty());
        assert_eq!(l.primary().unwrap().info.id, "a");
        assert_eq!(l.by_id("b").unwrap().points, Frame::new(1920.0, 0.0, 1920.0, 1080.0));
        assert!(l.by_id("zz").is_none());
        let a = l.by_id("a").unwrap();
        assert_eq!(a.points, Frame::new(0.0, 0.0, 1920.0, 1080.0));
        assert_eq!(a.work_points, Frame::new(0.0, 48.0, 1920.0, 1032.0));
        assert_eq!(a.scale(), 1.0);
        assert_eq!(l.screens().len(), 2);
    }

    #[test]
    fn scaled_and_fallback_primary() {
        // no primary flag: first monitor is the reference; bad scale -> 1.0
        let l = Layout::new(vec![
            mon("x", PixelRect::new(0, 0, 2880, 1800), 2.0, false),
            mon("y", PixelRect::new(2880, 0, 3880, 1000), f64::NAN, false),
        ]);
        let x = &l.screens()[0];
        assert_eq!(x.points, Frame::new(0.0, 0.0, 1440.0, 900.0));
        assert_eq!(l.primary().unwrap().info.id, "x");
        assert_eq!(l.screens()[1].info.scale, 1.0);
        // local / map
        let r = PixelRect::new(200, 1000, 600, 1400);
        assert_eq!(x.local(r), Frame::new(100.0, 200.0, 200.0, 200.0));
        assert_eq!(x.map(r), Frame::new(100.0, 200.0, 200.0, 200.0));
    }

    #[test]
    fn conversions() {
        let l = two();
        let p = l.to_points(100.0, 1000.0);
        assert_eq!(p, Vec2::new(100.0, 80.0));
        assert_eq!(l.to_pixels(p), (100.0, 1000.0));
        // off-screen pixel -> nearest monitor
        assert_eq!(l.at_pixel(5000.0, 10.0).unwrap().info.id, "b");
        assert_eq!(l.at_point(Vec2::new(-50.0, 10.0)).unwrap().info.id, "a");
        assert_eq!(l.at_point(Vec2::new(2000.0, 10.0)).unwrap().info.id, "b");
        let empty = Layout::default();
        assert_eq!(empty.to_points(3.0, 4.0), Vec2::new(3.0, 4.0));
        assert_eq!(empty.to_pixels(Vec2::new(3.0, 4.0)), (3.0, 4.0));
        assert!(empty.primary().is_none());
    }

    #[test]
    fn frame_to_pixels_rounds_and_flips() {
        let l = two();
        let r = l.frame_to_pixels(Vec2::new(20.0, 1000.0), Frame::new(10.0, 1000.0, 20.4, 0.2));
        assert_eq!(r, PixelRect::new(10, 80, 30, 81));
        let e = Layout::default().frame_to_pixels(Vec2::ZERO, Frame::new(1.0, 2.0, 3.0, 4.0));
        assert_eq!(e, PixelRect::new(1, -6, 4, -2));
    }

    /// `(left, top, width, height, scale)`.
    type Shape = (i32, i32, i32, i32, f64);

    /// Monitor sets; the first one is primary.
    fn arrangements() -> Vec<Vec<Shape>> {
        const SCALES: [f64; 6] = [1.0, 1.25, 1.5, 1.75, 2.0, 35.0 / 12.0];
        let mut all = Vec::new();
        for a in SCALES {
            for b in SCALES {
                let main = (0, 0, 1920, 1080, a);
                for second in [
                    (1920, 0, 3840, 2160, b),
                    (1920, -700, 3840, 2160, b),
                    (-3840, 0, 3840, 2160, b),
                    (-2560, 333, 2560, 1440, b),
                    (0, -2160, 3840, 2160, b),
                    (-960, 1080, 3840, 2160, b),
                    (2500, 1500, 1366, 768, b),
                    (1920, 1080, 1280, 1024, b),
                ] {
                    all.push(vec![main, second]);
                }
                for c in SCALES {
                    all.push(vec![main, (1920, 0, 2560, 1440, b), (4480, 0, 3840, 2160, c)]);
                    all.push(vec![main, (-2560, -300, 2560, 1440, b), (1920, 200, 3840, 2160, c)]);
                    all.push(vec![main, (1920, 0, 2560, 1440, b), (0, 1080, 1920, 1200, c)]);
                    all.push(vec![main, (0, -1440, 2560, 1440, b), (-1080, -500, 1080, 1920, c)]);
                    all.push(vec![main, (3000, 0, 1024, 768, b), (100, 2000, 1024, 768, c)]);
                }
            }
        }
        all
    }

    fn arranged(set: &[Shape]) -> Layout {
        let one =
            |(i, &(l, t, w, h, s)): (usize, &Shape)| mon(&i.to_string(), PixelRect::new(l, t, l + w, t + h), s, i == 0);
        Layout::new(set.iter().enumerate().map(one).collect())
    }

    #[test]
    fn every_pixel_has_its_own_point() {
        for set in arrangements() {
            let l = arranged(&set);
            for s in l.screens() {
                let p = s.info.pixels;
                let steps = |lo: i32, hi: i32| (lo..hi).step_by(97).chain([lo + 1, hi - 2, hi - 1]);
                for x in steps(p.left, p.right) {
                    for y in steps(p.top, p.bottom) {
                        let v = l.to_points(f64::from(x), f64::from(y));
                        assert_eq!(l.at_point(v).unwrap().scale(), s.scale(), "{set:?} {x},{y}");
                        let (bx, by) = l.to_pixels(v);
                        assert!(
                            (bx - f64::from(x)).abs() < 1e-6 && (by - f64::from(y)).abs() < 1e-6,
                            "{set:?}: {x},{y} came back as {bx},{by}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn frames_never_overlap_and_moved_ones_keep_their_order() {
        for set in arrangements() {
            let l = arranged(&set);
            let main = l.primary().unwrap();
            assert_eq!(main.points, Frame::new(0.0, 0.0, 1920.0 / main.scale(), 1080.0 / main.scale()));
            let old = |s: &Screen| Vec2::new(f64::from(s.info.pixels.left) / s.scale(), s.points.y);
            let moved = l.screens().iter().any(|s| s.points.min() != old(s));
            for (i, a) in l.screens().iter().enumerate() {
                for b in &l.screens()[i + 1..] {
                    let (f, g) = (a.points, b.points);
                    assert!(!collide(&[f, g]), "{set:?}: {f:?} meets {g:?}");
                    if !moved {
                        continue;
                    }
                    let (p, q) = (a.info.pixels, b.info.pixels);
                    assert_eq!(p.left < q.left, f.x < g.x, "{set:?}");
                    assert_eq!(p.bottom > q.bottom, f.y < g.y, "{set:?}");
                }
            }
        }
    }

    #[test]
    fn one_scale_keeps_the_plain_formula() {
        for mut set in arrangements() {
            let s = set[0].4;
            set.iter_mut().for_each(|m| m.4 = s);
            let l = arranged(&set);
            assert!(l.uniform());
            for (m, &(left, top, w, h, _)) in l.screens().iter().zip(&set) {
                let y = 1080.0 / s - f64::from(top + h) / s;
                assert_eq!(m.points, Frame::new(f64::from(left) / s, y, f64::from(w) / s, f64::from(h) / s));
            }
            let (a, q) = (Vec2::new(10.0, 10.0), Vec2::new(4000.3, -77.7));
            assert_eq!((l.seen_from(a, q), l.resolve(a, q)), (q, q));
        }
    }

    #[test]
    fn frames_that_are_apart_do_not_depend_on_each_other() {
        // A 175% laptop below two 100% monitors.
        let (main, right, left) =
            ((0, 0, 2880, 1800, 1.75), (2555, -1440, 2560, 1440, 1.0), (-5, -1440, 2560, 1440, 1.0));
        let (all, less) = (arranged(&[main, right, left]), arranged(&[main, right]));
        let top = 1800.0 / 1.75;
        assert_eq!(all.screens()[1].points, Frame::new(2555.0, top, 2560.0, 1440.0));
        assert_eq!(all.screens()[2].points, Frame::new(-5.0, top, 2560.0, 1440.0));
        assert_eq!(less.screens()[1].points, all.screens()[1].points);
    }

    #[test]
    fn a_point_no_monitor_shows_never_lands_on_another_one() {
        // Bottoms aligned: nothing is to the left of the upper half of the second.
        let l = arranged(&[(0, 0, 1920, 1080, 1.0), (1920, -1080, 3840, 2160, 2.0)]);
        let from = l.to_points(1960.0, -500.0);
        let past = Vec2::new(from.x - 40.0, from.y);
        assert_eq!(l.at_point(past).unwrap().scale(), 1.0);
        let q = l.resolve(from, past);
        assert_eq!(l.at_point(q).unwrap().scale(), 2.0, "{q:?}");
        assert!((q.x - 1921.0).abs() < 0.01 && q.y == from.y, "{q:?}");
        // Past a corner it is only nearer to the other monitor: held back too.
        let l = arranged(&[(0, 0, 2880, 1800, 1.75), (-5, -1440, 2560, 1440, 1.0)]);
        let main = l.primary().unwrap().points;
        let from = Vec2::new(1400.0, main.max_y() - 8.0);
        let q = l.resolve(from, Vec2::new(-20.0, main.max_y() - 2.0));
        assert_eq!(l.at_point(q).unwrap().scale(), 1.75, "{q:?}");
        // Far from every other monitor it may leave the screen.
        let from = Vec2::new(100.0, 100.0);
        let down = Vec2::new(from.x, -5000.0);
        assert_eq!(l.resolve(from, down), down);
    }

    #[test]
    fn a_4k_monitor_at_200_percent_beside_a_full_hd_one() {
        let l = arranged(&[(0, 0, 1920, 1080, 1.0), (1920, 0, 3840, 2160, 2.0)]);
        assert_eq!(l.screens()[1].points, Frame::new(1921.0, -541.0, 1920.0, 1080.0));
        assert_eq!(l.screens()[1].work_points, Frame::new(1921.0, -517.0, 1920.0, 1056.0));
        // The box goes with the monitor of `home`, even past its edge.
        let f = Frame::new(1911.0, -441.0, 20.0, 20.0);
        assert_eq!(l.frame_to_pixels(Vec2::new(1930.0, -431.0), f), PixelRect::new(1900, 1920, 1940, 1960));
    }

    #[test]
    fn points_carry_over_the_border() {
        let l = arranged(&[(0, 0, 1920, 1080, 1.0), (1920, 0, 3840, 2160, 2.0)]);
        // Pixel (2000, 900) is 80 px past the right edge of the first monitor.
        let (a, there) = (Vec2::new(1900.0, 180.0), l.to_points(2000.0, 900.0));
        assert_eq!(there, Vec2::new(1961.0, 89.0));
        assert_eq!(l.seen_from(a, there), Vec2::new(2000.0, 180.0));
        assert_eq!(l.resolve(a, Vec2::new(2000.0, 180.0)), there);
        // On its own monitor, and off all of them, a point stays.
        assert_eq!(l.seen_from(a, Vec2::new(5.0, 6.0)), Vec2::new(5.0, 6.0));
        assert_eq!(l.resolve(a, Vec2::new(5.0, 6.0)), Vec2::new(5.0, 6.0));
        assert_eq!(l.resolve(a, Vec2::new(1000.0, -50.0)), Vec2::new(1000.0, -50.0));
        let empty = Layout::default();
        assert!(empty.uniform());
        assert_eq!(empty.seen_from(a, there), there);
        assert_eq!(empty.resolve(a, there), there);
    }
}
