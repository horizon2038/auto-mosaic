use super::{Slider, Studio};
use application::{Change, Dimensions, Rect};
use gpui::{
    BorderStyle, Bounds, Context, CursorStyle, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PinchEvent, Pixels, Point, ScrollEvent, Window, canvas, div, fill, outline,
    point, prelude::*, px, rgb, rgba, size,
};
use std::{cell::Cell, rc::Rc};

type Pos = Point<Pixels>;
type Frame = Bounds<Pixels>;

#[derive(Default)]
pub struct Layout {
    stage: Rc<Cell<Frame>>,
    pub sliders: [Rc<Cell<Frame>>; 2],
    pub list: gpui::ScrollHandle,
}

pub enum Gesture {
    Draw { start: Pos, end: Pos },
    Pan { start: Pos, origin: Pos },
    Adjust { slider: Slider },
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub zoom: f32,
    pan: Pos,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.,
            pan: Pos::default(),
        }
    }
}

impl Camera {
    fn frame(self, stage: Frame, (w, h): Dimensions) -> Frame {
        let fit = ((stage.size.width - px(56.)) / px(w as f32))
            .min((stage.size.height - px(56.)) / px(h as f32))
            .max(0.001);
        let extent = size(
            px(w as f32 * fit * self.zoom),
            px(h as f32 * fit * self.zoom),
        );
        let limit = |full: Pixels, view: Pixels, offset: Pixels| {
            let max = ((full - view + px(56.)) * 0.5).max(px(0.));
            offset.clamp(-max, max)
        };
        let pan = point(
            limit(extent.width, stage.size.width, self.pan.x),
            limit(extent.height, stage.size.height, self.pan.y),
        );
        Frame::centered_at(stage.center() + pan, extent)
    }

    fn magnify(&mut self, stage: Frame, dims: Dimensions, at: Pos, factor: f32) {
        let old = self.frame(stage, dims);
        let zoom = (self.zoom * factor).clamp(1., 16.);
        let ratio = zoom / self.zoom;
        let delta = old.center() - at;
        self.pan = at + point(delta.x * ratio, delta.y * ratio) - stage.center();
        self.zoom = zoom;
        self.pan = self.frame(stage, dims).center() - stage.center();
    }
}

fn image_point(at: Pos, frame: Frame, dims: Dimensions) -> (f32, f32) {
    let p = at - frame.origin;
    (
        p.x / frame.size.width * dims.0 as f32,
        p.y / frame.size.height * dims.1 as f32,
    )
}

fn display_rect(rect: Rect, frame: Frame, dims: Dimensions) -> Frame {
    let sx = frame.size.width / dims.0 as f32;
    let sy = frame.size.height / dims.1 as f32;
    Frame::new(
        frame.origin + point(sx * rect.x as f32, sy * rect.y as f32),
        size(sx * rect.w as f32, sy * rect.h as f32),
    )
}

fn selection(start: Pos, end: Pos, frame: Frame, dims: Dimensions) -> Option<Rect> {
    if (end.x - start.x).abs() < px(3.) || (end.y - start.y).abs() < px(3.) {
        return None;
    }
    Rect::from_corners(
        image_point(start, frame, dims),
        image_point(end, frame, dims),
        dims,
    )
    .filter(|r| r.w > 1 && r.h > 1)
}

fn guide(window: &mut Window, rect: Frame, color: u32, highlight: bool) {
    let line = if highlight { px(3.) } else { px(2.) };
    let arm = px(13.)
        .min(rect.size.width * 0.35)
        .min(rect.size.height * 0.35);
    window.paint_quad(outline(rect, rgba((color << 8) | 0xba), BorderStyle::Solid));
    for x in [rect.left(), rect.right() - line] {
        for y in [rect.top(), rect.bottom() - line] {
            let left = if x == rect.left() {
                x
            } else {
                rect.right() - arm
            };
            let top = if y == rect.top() {
                y
            } else {
                rect.bottom() - arm
            };
            window.paint_quad(fill(
                Frame::new(point(left, y), size(arm, line)),
                rgb(color),
            ));
            window.paint_quad(fill(Frame::new(point(x, top), size(line, arm)), rgb(color)));
        }
    }
}

impl Studio {
    pub fn zoom_at(&mut self, factor: f32, at: Option<Pos>, cx: &mut Context<Self>) {
        if self.gesture.is_some() {
            return;
        }
        if let Some(photo) = &self.photo {
            let stage = self.layout.stage.get();
            self.camera.magnify(
                stage,
                photo.doc.original().dimensions(),
                at.unwrap_or(stage.center()),
                factor,
            );
            cx.notify();
        }
    }

    pub fn fit(&mut self, cx: &mut Context<Self>) {
        self.camera = Camera::default();
        cx.notify();
    }

    fn start(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.busy.is_some() || self.comparing || self.gesture.is_some() {
            return;
        }
        let Some(photo) = &self.photo else {
            return;
        };
        let dims = photo.doc.original().dimensions();
        let stage = self.layout.stage.get();
        let frame = self.camera.frame(stage, dims);
        let start = event.position;
        if event.button == MouseButton::Right {
            let at = image_point(start, frame, dims);
            if let Some(index) = photo.doc.edit().hit_test(at) {
                self.change(cx, Change::ToggleOrRemove(index));
            }
        } else if self.space || self.pan_tool {
            self.gesture = Some(Gesture::Pan {
                start,
                origin: frame.center() - stage.center(),
            });
        } else if frame.contains(&start) {
            self.gesture = Some(Gesture::Draw { start, end: start });
        }
        cx.notify();
    }

    pub fn start_slider(&mut self, slider: Slider, position: Pos, cx: &mut Context<Self>) {
        if self.busy.is_some() || self.comparing || self.gesture.is_some() {
            return;
        }
        if self.photo.is_some() {
            self.gesture = Some(Gesture::Adjust { slider });
            self.drag(position, cx);
        }
    }

    fn drag(&mut self, at: Pos, cx: &mut Context<Self>) {
        let Some(photo) = &mut self.photo else {
            return;
        };
        match &mut self.gesture {
            Some(Gesture::Draw { end, .. }) => *end = at,
            Some(Gesture::Pan { start, origin }) => self.camera.pan = *origin + (at - *start),
            Some(Gesture::Adjust { slider, .. }) => {
                let bounds = self.layout.sliders[*slider as usize].get();
                let fraction =
                    ((at.x - bounds.left() - px(7.)) / (bounds.size.width - px(14.))).clamp(0., 1.);
                let (min, max) = slider.range();
                let value = min + (fraction * (max - min) as f32).round() as u32;
                if photo.doc.adjust(*slider, value) {
                    self.refresh(cx);
                }
            }
            None => return,
        }
        cx.notify();
    }

    pub fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.gesture.is_some() && event.dragging() {
            self.drag(event.position, cx);
        }
    }

    pub fn end(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.comparing {
            self.comparing = false;
            cx.notify();
        }
        if self.gesture.is_none() {
            return;
        }
        self.drag(event.position, cx);
        let gesture = self.gesture.take();
        let Some(photo) = &mut self.photo else {
            return;
        };
        match gesture {
            Some(Gesture::Draw { start, end }) => {
                let dims = photo.doc.original().dimensions();
                let frame = self.camera.frame(self.layout.stage.get(), dims);
                if let Some(rect) = selection(start, end, frame, dims) {
                    self.change(cx, Change::Add(rect));
                    self.layout.list.scroll_to_bottom();
                }
            }
            Some(Gesture::Adjust { .. }) => {
                photo.doc.commit_adjustment();
            }
            _ => {}
        }
        cx.notify();
    }

    pub fn cancel_gesture(&mut self, cx: &mut Context<Self>) {
        match self.gesture.take() {
            Some(Gesture::Adjust { .. }) => {
                if let Some(photo) = &mut self.photo {
                    photo.doc.cancel_adjustment();
                    self.refresh(cx);
                }
            }
            Some(Gesture::Pan { origin, .. }) => self.camera.pan = origin,
            _ => {}
        }
        self.comparing = false;
        cx.notify();
    }

    pub fn stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = self.layout.stage.clone();
        let camera = self.camera;
        let hovered = self.hovered;
        let pending = match self.gesture {
            Some(Gesture::Draw { start, end }) => Some((start, end)),
            _ => None,
        };
        let data = self.photo.as_ref().map(|p| {
            let dims = p.doc.original().dimensions();
            let image = if self.comparing {
                p.original.clone()
            } else {
                p.preview.clone()
            };
            let edit = p.doc.edit();
            let regions = edit
                .regions()
                .iter()
                .enumerate()
                .filter_map(|(i, r)| {
                    let hot = hovered == Some(i);
                    (!self.comparing && r.enabled && (self.guides || hot))
                        .then(|| (edit.area(r), r.face, hot))
                })
                .collect::<Vec<_>>();
            (image, dims, regions)
        });
        let cursor = if matches!(self.gesture, Some(Gesture::Pan { .. })) {
            CursorStyle::ClosedHand
        } else if self.pan_tool || self.space {
            CursorStyle::OpenHand
        } else {
            CursorStyle::Crosshair
        };
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(0x131419))
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::start))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::start))
            .on_pinch(cx.listener(|this, e: &PinchEvent, _, cx| {
                this.zoom_at(1. + e.delta, Some(e.position), cx)
            }))
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                let dy = f32::from(e.delta.pixel_delta(px(34.)).y);
                this.zoom_at((dy * 0.004).exp(), Some(e.position), cx);
            }))
            .child(
                canvas(
                    move |area, _, _| bounds.set(area),
                    move |area, _, window, _| {
                        for row in 0..(f32::from(area.size.height) / 20.) as i32 + 1 {
                            for col in 0..(f32::from(area.size.width) / 20.) as i32 + 1 {
                                let p = point(
                                    area.left() + px(10. + col as f32 * 20.),
                                    area.top() + px(10. + row as f32 * 20.),
                                );
                                window.paint_quad(fill(
                                    Frame::new(p, size(px(1.5), px(1.5))),
                                    rgb(0x292a32),
                                ));
                            }
                        }
                        let Some((image, dims, regions)) = data else {
                            return;
                        };
                        let frame = camera.frame(area, dims);
                        window.paint_quad(fill(frame, rgb(0x35363e)));
                        if let Err(e) =
                            window.paint_image(area, frame, px(0.).into(), image, 0, false)
                        {
                            eprintln!("Preview: {e}");
                        }
                        for (r, face, hot) in regions {
                            let color = if hot {
                                0xffffff
                            } else if face {
                                0xbcadff
                            } else {
                                0x6ce5d3
                            };
                            guide(window, display_rect(r, frame, dims), color, hot);
                        }
                        if let Some((start, end)) = pending
                            && let Some(r) = selection(start, end, frame, dims)
                        {
                            let rect = display_rect(r, frame, dims);
                            window.paint_quad(fill(rect, rgba(0x66eddb44)));
                            guide(window, rect, 0x8ff7e1, true);
                        }
                    },
                )
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_and_pan_keep_source_coordinates() {
        let stage = Frame::new(point(px(12.), px(86.)), size(px(856.), px(556.)));
        let dims = (1600, 1000);
        let mut camera = Camera::default();
        let center = stage.center();
        let at = center + point(px(100.), px(-50.));
        camera.magnify(stage, dims, at, 2.);
        let frame = camera.frame(stage, dims);
        assert_eq!(image_point(at, frame, dims), (1000., 400.));
        assert_eq!(
            selection(at, at + point(px(25.), px(30.)), frame, dims),
            Some(Rect {
                x: 1000,
                y: 400,
                w: 25,
                h: 30
            })
        );
        assert!(selection(at, at, frame, dims).is_none());
        camera.magnify(stage, dims, at, 0.1);
        assert_eq!(camera.frame(stage, dims).center(), center);
    }
}
