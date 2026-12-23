pub type Dimensions = (u32, u32);

/// Top-left origin in oriented source pixels. Right and bottom edges are exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn from_corners(a: (f32, f32), b: (f32, f32), (w, h): Dimensions) -> Option<Self> {
        let x = a.0.min(b.0).floor().clamp(0., w as f32) as u32;
        let y = a.1.min(b.1).floor().clamp(0., h as f32) as u32;
        let end_x = a.0.max(b.0).ceil().clamp(0., w as f32) as u32;
        let end_y = a.1.max(b.1).ceil().clamp(0., h as f32) as u32;
        (end_x > x && end_y > y).then_some(Self {
            x,
            y,
            w: end_x - x,
            h: end_y - y,
        })
    }

    fn clipped(self, (w, h): Dimensions) -> Option<Self> {
        let w = self.w.min(w.saturating_sub(self.x));
        let h = self.h.min(h.saturating_sub(self.y));
        (w > 0 && h > 0).then_some(Self { w, h, ..self })
    }

    pub fn contains(self, (x, y): (f32, f32)) -> bool {
        x >= self.x as f32
            && x < (self.x.saturating_add(self.w)) as f32
            && y >= self.y as f32
            && y < (self.y.saturating_add(self.h)) as f32
    }

    fn padded(self, percent: u32, (w, h): Dimensions) -> Self {
        let dx = (self.w * percent).div_ceil(100);
        let dy = (self.h * percent).div_ceil(100);
        let x = self.x.saturating_sub(dx);
        let y = self.y.saturating_sub(dy);
        Self {
            x,
            y,
            w: (self.x + self.w + dx).min(w) - x,
            h: (self.y + self.h + dy).min(h) - y,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub rect: Rect,
    pub face: bool,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    regions: Vec<Region>,
    block: u32,
    padding: u32,
    dims: Dimensions,
}

#[derive(Clone, Copy, Debug)]
pub enum Setting {
    Block,
    Padding,
}

impl Setting {
    pub fn range(self) -> (u32, u32) {
        match self {
            Self::Block => (4, 128),
            Self::Padding => (0, 60),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Change {
    Add(Rect),
    ToggleOrRemove(usize),
    ResetSettings,
    Set(Setting, u32),
}

impl Edit {
    pub fn new(faces: Vec<Rect>, dims: Dimensions) -> Self {
        let mut faces: Vec<_> = faces.into_iter().filter_map(|r| r.clipped(dims)).collect();
        faces.sort_by_key(|r| (r.x, r.y));
        let scale = faces
            .iter()
            .map(|r| r.w.max(r.h))
            .max()
            .unwrap_or_else(|| dims.0.max(dims.1) / 8);
        Self {
            dims,
            regions: faces
                .into_iter()
                .map(|rect| Region {
                    rect,
                    face: true,
                    enabled: true,
                })
                .collect(),
            block: (scale / 6).clamp(8, 128),
            padding: 20,
        }
    }

    pub fn regions(&self) -> &[Region] {
        &self.regions
    }
    pub fn block(&self) -> u32 {
        self.block
    }
    pub fn padding(&self) -> u32 {
        self.padding
    }
    pub fn dimensions(&self) -> Dimensions {
        self.dims
    }

    pub fn area(&self, region: &Region) -> Rect {
        if region.face {
            region.rect.padded(self.padding, self.dims)
        } else {
            region.rect
        }
    }

    pub fn active(&self) -> Vec<Rect> {
        self.regions
            .iter()
            .filter(|r| r.enabled)
            .map(|r| self.area(r))
            .collect()
    }

    pub fn hit_test(&self, at: (f32, f32)) -> Option<usize> {
        self.regions
            .iter()
            .rposition(|r| r.enabled && self.area(r).contains(at))
    }

    pub fn apply(&mut self, change: Change) {
        match change {
            Change::Add(rect) => self.add(rect),
            Change::ToggleOrRemove(index) => self.toggle_or_remove(index),
            Change::ResetSettings => {
                let faces = self
                    .regions
                    .iter()
                    .filter(|r| r.face)
                    .map(|r| r.rect)
                    .collect();
                let defaults = Self::new(faces, self.dims);
                self.block = defaults.block;
                self.padding = defaults.padding;
            }
            Change::Set(setting, value) => {
                let (min, max) = setting.range();
                let field = match setting {
                    Setting::Block => &mut self.block,
                    Setting::Padding => &mut self.padding,
                };
                *field = value.clamp(min, max);
            }
        }
    }

    fn add(&mut self, rect: Rect) {
        let Some(rect) = rect.clipped(self.dims) else {
            return;
        };
        if rect.w < 2 || rect.h < 2 {
            return;
        }
        self.regions.push(Region {
            rect,
            face: false,
            enabled: true,
        });
    }

    fn toggle_or_remove(&mut self, index: usize) {
        let Some(region) = self.regions.get_mut(index) else {
            return;
        };
        if region.face {
            region.enabled = !region.enabled;
        } else {
            self.regions.remove(index);
        }
    }
}

pub struct History {
    edit: Edit,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    pub fn new(edit: Edit) -> Self {
        Self {
            edit,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn edit(&self) -> &Edit {
        &self.edit
    }

    pub fn apply(&mut self, change: Change) -> bool {
        let before = self.edit.clone();
        self.edit.apply(change);
        self.record(before)
    }

    fn record(&mut self, before: Edit) -> bool {
        if before == self.edit {
            return false;
        }
        if self.undo.len() >= 100 {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn step(&mut self, redo: bool) -> bool {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(edit) = from.pop() {
            to.push(std::mem::replace(&mut self.edit, edit));
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_drag_clips_and_rounds_outwards() {
        assert_eq!(
            Rect::from_corners((57.4, 90.), (-12., 5.3), (80, 60)),
            Some(Rect {
                x: 0,
                y: 5,
                w: 58,
                h: 55
            })
        );
        assert_eq!(Rect::from_corners((-20., 0.), (-2., 12.), (80, 60)), None);
    }

    #[test]
    fn padding_only_expands_faces_and_respects_edges() {
        let rect = Rect {
            x: 1,
            y: 18,
            w: 20,
            h: 10,
        };
        let mut e = Edit::new(vec![rect], (30, 29));
        e.add(rect);
        assert_eq!(
            e.active(),
            [
                Rect {
                    x: 0,
                    y: 16,
                    w: 25,
                    h: 13
                },
                rect
            ]
        );
        e.toggle_or_remove(0);
        assert_eq!(e.active(), [rect]);
    }

    #[test]
    fn undo_keeps_manual_and_automatic_edits_independent() {
        let rect = Rect {
            x: 4,
            y: 5,
            w: 8,
            h: 10,
        };
        let mut h = History::new(Edit::new(vec![rect], (50, 50)));
        let before = h.edit.clone();
        h.edit.add(rect);
        h.record(before);
        let before = h.edit.clone();
        h.edit.toggle_or_remove(0);
        h.record(before);
        assert!(h.step(false));
        assert_eq!(h.edit.active().len(), 2);
        assert!(h.step(true));
        assert_eq!(h.edit.active(), [rect]);
        assert!(h.step(false));
        let before = h.edit.clone();
        h.edit.toggle_or_remove(1);
        h.record(before);
        assert!(!h.can_redo());
        assert!(h.edit.regions[0].face);
    }
}
