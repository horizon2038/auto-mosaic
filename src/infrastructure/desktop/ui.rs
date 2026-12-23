use super::*;
use gpui::{
    ClickEvent, CursorStyle, Div, ExternalPaths, FontWeight, KeyDownEvent, KeyUpEvent, MouseButton,
    MouseDownEvent, Stateful, Svg, canvas, div, fill, rgb, rgba, svg,
};

const BAR: u32 = 0x1d1e24;
const SIDE: u32 = 0x202127;
const LINE: u32 = 0x34353d;
const HOVER: u32 = 0x353640;
const TEXT: u32 = 0xf1f1f5;
const DIM: u32 = 0xa7a8b5;
const ACCENT: u32 = 0xb6a6ff;
const INK: u32 = 0x231945;
const PAD: f32 = 21.;

fn row() -> Div {
    div().flex().items_center()
}
fn spacer() -> Div {
    div().flex_1()
}
fn separator() -> Div {
    div().w(px(1.)).h(px(20.)).bg(rgb(LINE))
}
fn icon(name: &'static str, side: f32) -> Svg {
    svg()
        .path(name)
        .size(px(side))
        .flex_none()
        .text_color(rgb(0xd6d5df))
}
fn button_base(id: &'static str) -> Stateful<Div> {
    row()
        .id(id)
        .justify_center()
        .gap(px(7.))
        .h(px(34.))
        .rounded(px(7.))
        .flex_none()
        .cursor_pointer()
}
fn button(id: &'static str) -> Stateful<Div> {
    button_base(id)
        .hover(|s| s.bg(rgb(HOVER)))
        .active(|s| s.bg(rgb(0x41424b)))
}
fn icon_button(name: &'static str, enabled: bool) -> Stateful<Div> {
    button(name)
        .w(px(32.))
        .text_color(rgb(if enabled { TEXT } else { 0x636470 }))
        .when(!enabled, |s| s.cursor(CursorStyle::Arrow))
        .child(icon(name, 19.).text_color(rgb(if enabled { TEXT } else { 0x636470 })))
}
fn title(text: &'static str) -> Div {
    div()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
fn logo() -> Div {
    let colors = [
        0xb9a8ff, 0xe0d7ff, 0x8773ef, 0x8d74ff, 0xb6a6ff, 0xdbd1ff, 0x6954d2, 0x927aff, 0xb7a9ff,
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(1.5))
        .children(colors.chunks(3).map(|line| {
            row().gap(px(1.5)).children(
                line.iter()
                    .map(|color| div().size(px(7.)).rounded(px(1.6)).bg(rgb(*color))),
            )
        }))
}

impl Studio {
    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let photo = self.photo.as_ref();
        let undo = photo.is_some_and(|p| p.doc.can_undo());
        let redo = photo.is_some_and(|p| p.doc.can_redo());
        let ready = self.can_export();
        let drag = |e: &MouseDownEvent, w: &mut Window, _: &mut App| {
            if e.click_count == 2 {
                w.zoom_window();
            } else {
                w.start_window_move();
            }
        };
        row()
            .h(px(60.))
            .w_full()
            .flex_none()
            .border_b_1()
            .border_color(rgb(LINE))
            .bg(rgb(BAR))
            .pr(px(18.))
            .gap(px(13.))
            .child(
                row()
                    .pl(px(if cfg!(target_os = "macos") { 90. } else { 18. }))
                    .h_full()
                    .gap(px(10.))
                    .child(logo())
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::BOLD)
                            .child("Auto Mosaic"),
                    )
                    .on_mouse_down(MouseButton::Left, drag),
            )
            .child(separator())
            .child(
                button("open")
                    .px(px(12.))
                    .border_1()
                    .border_color(rgb(0x44454e))
                    .bg(rgb(0x2b2c34))
                    .child(icon("folder", 17.))
                    .child("画像を開く")
                    .on_click(cx.listener(|this, _, w, cx| this.open_dialog(w, cx))),
            )
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(px(8.))
                    .justify_center()
                    .on_mouse_down(MouseButton::Left, drag)
                    .when_some(photo, |el, p| {
                        el.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_color(rgb(0xd4d4dd))
                                .child(p.name()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(12.))
                                .text_color(rgb(DIM))
                                .child(format!(
                                    "{} × {}",
                                    p.doc.original().width(),
                                    p.doc.original().height()
                                )),
                        )
                    }),
            )
            .child(
                row()
                    .gap(px(2.))
                    .child(
                        icon_button("undo", undo)
                            .on_click(cx.listener(|this, _, _, cx| this.history(false, cx))),
                    )
                    .child(
                        icon_button("redo", redo)
                            .on_click(cx.listener(|this, _, _, cx| this.history(true, cx))),
                    ),
            )
            .child(separator())
            .child(
                button_base("save")
                    .px(px(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(rgb(ACCENT))
                    .text_color(rgb(INK))
                    .hover(|s| s.bg(rgb(0xc9beff)))
                    .active(|s| s.bg(rgb(0xa795f0)))
                    .when(!ready, |s| s.opacity(0.45).cursor(CursorStyle::Arrow))
                    .child(icon("export", 17.).text_color(rgb(INK)))
                    .child("書き出す")
                    .on_click(cx.listener(|this, _, w, cx| this.export(w, cx))),
            )
    }

    fn empty_stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(rgb(0x131419))
            .child(
                div()
                    .id("choose-image")
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.))
                    .p(px(36.))
                    .rounded(px(16.))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(BAR)))
                    .child(icon("image", 44.).text_color(rgb(ACCENT)))
                    .child(title("画像をここにドロップ"))
                    .child(
                        div()
                            .text_color(rgb(DIM))
                            .child("またはクリックして画像を選択"),
                    )
                    .on_click(cx.listener(|this, _, w, cx| this.open_dialog(w, cx))),
            )
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let pan = self.pan_tool || self.space;
        row()
            .w_full()
            .flex_none()
            .px(px(16.))
            .h(px(57.))
            .bg(rgb(BAR))
            .border_t_1()
            .border_color(rgb(LINE))
            .child(
                row().w(px(191.)).gap(px(3.)).children(
                    [(false, "draw", "手動追加"), (true, "hand", "移動")]
                        .into_iter()
                        .map(|(mode, id, label)| {
                            button(id)
                                .px(px(10.))
                                .text_color(rgb(DIM))
                                .child(icon(id, 17.))
                                .child(label)
                                .when(mode == pan, |s| {
                                    s.bg(rgb(0x39334e)).text_color(rgb(0xcabdff))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.pan_tool = mode;
                                    cx.notify();
                                }))
                        }),
                ),
            )
            .child(spacer())
            .child(
                row()
                    .gap(px(4.))
                    .child(
                        icon_button("minus", self.camera.zoom > 1.)
                            .on_click(cx.listener(|this, _, _, cx| this.zoom_at(0.8, None, cx))),
                    )
                    .child(
                        div()
                            .text_center()
                            .w(px(53.))
                            .child(format!("{:.0}%", self.camera.zoom * 100.)),
                    )
                    .child(
                        icon_button("plus", self.camera.zoom < 16.)
                            .on_click(cx.listener(|this, _, _, cx| this.zoom_at(1.25, None, cx))),
                    )
                    .child(separator())
                    .child(
                        icon_button("fit", true)
                            .on_click(cx.listener(|this, _, _, cx| this.fit(cx))),
                    ),
            )
            .child(spacer())
            .child(
                row().w(px(191.)).justify_end().child(
                    button("compare")
                        .px(px(10.))
                        .text_color(rgb(0xd7d7e0))
                        .when(self.comparing, |s| {
                            s.bg(rgb(0x44385b)).text_color(rgb(ACCENT))
                        })
                        .child(icon("eye", 18.))
                        .child("長押しで元画像")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                if this.busy.is_none() {
                                    this.comparing = true;
                                    cx.notify();
                                }
                            }),
                        ),
                ),
            )
    }

    fn slider(&self, which: Slider, value: u32, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, unit, id) = match which {
            Slider::Block => ("ブロックサイズ", "px", "block"),
            Slider::Padding => ("顔まわりの余白", "%", "padding"),
        };
        let bounds = self.layout.sliders[which as usize].clone();
        let (min, max) = which.range();
        let ratio = (value - min) as f32 / (max - min) as f32;
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .w_full()
            .child(
                row().justify_between().child(label).child(
                    row()
                        .bg(rgb(0x17181e))
                        .rounded(px(5.))
                        .h(px(25.))
                        .w(px(63.))
                        .gap(px(4.))
                        .justify_center()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(value.to_string()),
                        )
                        .child(div().text_size(px(11.)).text_color(rgb(DIM)).child(unit)),
                ),
            )
            .child(
                div()
                    .id(id)
                    .w_full()
                    .h(px(20.))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                            this.start_slider(which, e.position, cx)
                        }),
                    )
                    .child(
                        canvas(
                            move |area, _, _| bounds.set(area),
                            move |area, _, w, _| {
                                let width = area.size.width - px(14.);
                                let origin = point(area.left() + px(7.), area.center().y - px(2.));
                                for (length, color) in [(width, 0x43444f), (width * ratio, ACCENT)]
                                {
                                    w.paint_quad(
                                        fill(Bounds::new(origin, size(length, px(4.))), rgb(color))
                                            .corner_radii(px(2.)),
                                    );
                                }
                                let center = point(origin.x + width * ratio, area.center().y);
                                w.paint_quad(
                                    fill(
                                        Bounds::centered_at(center, size(px(14.), px(14.))),
                                        rgb(0xf6f4ff),
                                    )
                                    .corner_radii(px(7.)),
                                );
                            },
                        )
                        .size_full(),
                    ),
            )
    }

    fn settings(&self, photo: &Photo, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let edit = photo.doc.edit();
        div()
            .flex_none()
            .flex()
            .flex_col()
            .px(px(PAD))
            .py(px(if compact { 12. } else { 18. }))
            .gap(px(if compact { 10. } else { 15. }))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(
                row()
                    .gap(px(9.))
                    .child(icon("sliders", 18.))
                    .child(title("モザイク設定"))
                    .child(spacer())
                    .child(
                        button("reset")
                            .px(px(5.))
                            .h(px(24.))
                            .gap(px(4.))
                            .text_size(px(11.))
                            .text_color(rgb(DIM))
                            .child(icon("reset", 14.))
                            .child("リセット")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.change(cx, Change::ResetSettings);
                            })),
                    ),
            )
            .child(self.slider(Slider::Block, edit.block(), cx))
            .child(self.slider(Slider::Padding, edit.padding(), cx))
            .child(
                row()
                    .id("guides")
                    .cursor_pointer()
                    .justify_between()
                    .h(px(24.))
                    .child("範囲の枠を表示")
                    .child(
                        row()
                            .w(px(32.))
                            .h(px(19.))
                            .rounded(px(10.))
                            .px(px(2.))
                            .bg(rgb(if self.guides { 0x9582ec } else { 0x545561 }))
                            .when(self.guides, |s| s.justify_end())
                            .child(div().size(px(15.)).bg(rgb(0xffffff)).rounded(px(8.))),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.guides = !this.guides;
                        cx.notify();
                    })),
            )
    }

    fn regions(&self, photo: &Photo, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let edit = photo.doc.edit();
        let faces = edit.regions().iter().filter(|r| r.face).count();
        let manual = edit.regions().len() - faces;
        let count = edit.regions().iter().filter(|r| r.enabled).count();
        let active_faces = count - manual;
        let dims = photo.doc.original().dimensions();
        let mut list = div()
            .id("region-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.layout.list)
            .px(px(13.));
        if faces == 0 {
            let text = if photo.doc.detection_failed() {
                "顔検出に失敗しました。画像をドラッグして手動で追加してください。"
            } else {
                "顔が見つかりませんでした。画像をドラッグして手動で追加できます。"
            };
            list = list.child(
                div()
                    .p(px(9.))
                    .pb(px(15.))
                    .text_color(rgb(DIM))
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .child(text),
            );
        }
        for (index, r) in edit.regions().iter().enumerate() {
            let rect = edit.area(r);
            let enabled = r.enabled;
            let face = r.face;
            let label = if face {
                format!("顔 {:02}", index + 1)
            } else {
                format!("手動 {:02}", index + 1 - faces)
            };
            let preview = photo.preview.clone();
            // Use the same mosaic texture as the canvas. A thumbnail never
            // reveals the original face of an enabled region.
            let thumb = canvas(
                |_, _, _| (),
                move |area, _, window, _| {
                    let scale = area.size.width / rect.w.min(rect.h) as f32;
                    let center = point(
                        rect.x as f32 + rect.w as f32 / 2.,
                        rect.y as f32 + rect.h as f32 / 2.,
                    );
                    let top_left = area.center() - point(scale * center.x, scale * center.y);
                    let frame =
                        Bounds::new(top_left, size(scale * dims.0 as f32, scale * dims.1 as f32));
                    let _ = window.paint_image(area, frame, px(5.).into(), preview, 0, false);
                },
            )
            .size(px(34.));
            let mut line = row()
                .id(("area", index))
                .gap(px(12.))
                .h(px(if compact { 44. } else { 51. }))
                .px(px(9.))
                .rounded(px(8.))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(0x2d2e38)))
                .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                    if *over {
                        this.hovered = Some(index);
                    } else if this.hovered == Some(index) {
                        this.hovered = None;
                    }
                    cx.notify();
                }))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.change(cx, Change::ToggleOrRemove(index));
                }))
                .child(thumb)
                .child(
                    div()
                        .when(!enabled, |s| s.text_color(rgb(DIM)))
                        .child(label),
                )
                .child(spacer());
            line = if face {
                line.child(div().text_color(rgb(DIM)).text_size(px(11.)).child("自動"))
                    .child(
                        row()
                            .size(px(17.))
                            .rounded(px(4.))
                            .justify_center()
                            .when(enabled, |s| {
                                s.bg(rgb(ACCENT))
                                    .text_color(rgb(INK))
                                    .child(icon("check", 15.).text_color(rgb(INK)))
                            })
                            .when(!enabled, |s| s.border_1().border_color(rgb(0x767785))),
                    )
            } else {
                line.child(div().text_color(rgb(DIM)).child(icon("trash", 17.)))
            };
            list = list.child(line);
        }

        let scroll = self.layout.list.clone();
        let indicator = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let overflow = scroll.max_offset().y;
                if overflow <= px(0.) {
                    return;
                }
                let height = bounds.size.height;
                let size_y = (height * (height / (height + overflow))).max(px(18.));
                let offset = (height - size_y) * (-scroll.offset().y / overflow);
                let rect = Bounds::new(bounds.origin + point(px(0.), offset), size(px(3.), size_y));
                window.paint_quad(fill(rect, rgb(0x646570)).corner_radii(px(1.5)));
            },
        )
        .absolute()
        .right(px(5.))
        .w(px(3.))
        .h_full();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .pt(px(if compact { 12. } else { 19. }))
            .pb(px(if compact { 10. } else { 0. }))
            .gap(px(12.))
            .child(
                row()
                    .px(px(PAD))
                    .gap(px(8.))
                    .child(icon("face", 19.))
                    .child(title("適用範囲"))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(ACCENT))
                            .child(format!("{count}")),
                    )
                    .child(spacer())
                    .child(
                        div()
                            .text_color(rgb(DIM))
                            .text_size(px(11.))
                            .child(format!("自動 {active_faces}  /  手動 {manual}")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(list)
                    .child(indicator),
            )
            .when(!compact && faces > 0, |el| {
                el.child(
                    div()
                        .mx(px(PAD))
                        .mb(px(18.))
                        .text_color(rgb(DIM))
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .child("検出漏れがある場合は、画像上をドラッグして追加できます。"),
                )
            })
    }

    fn sidebar(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .h_full()
            .w(px(285.))
            .flex_none()
            .border_l_1()
            .border_color(rgb(LINE))
            .bg(rgb(SIDE))
            .when_some(self.photo.as_ref(), |s, p| {
                s.child(self.settings(p, compact, cx))
                    .child(self.regions(p, compact, cx))
            })
            .child(
                row()
                    .px(px(PAD))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .h(px(65.))
                    .flex_none()
                    .justify_between()
                    .child("保存形式")
                    .child(
                        row().rounded(px(8.)).p(px(3.)).bg(rgb(0x15161c)).children(
                            [(Format::Png, "PNG"), (Format::Jpeg, "JPEG")]
                                .into_iter()
                                .map(|(fmt, label)| {
                                    button(label)
                                        .w(px(62.))
                                        .h(px(27.))
                                        .rounded(px(6.))
                                        .text_size(px(12.))
                                        .text_color(rgb(DIM))
                                        .when(fmt == self.format, |s| {
                                            s.bg(rgb(0x41424d)).text_color(rgb(TEXT))
                                        })
                                        .child(label)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.format = fmt;
                                            cx.notify();
                                        }))
                                }),
                        ),
                    ),
            )
    }

    fn footer(&self) -> impl IntoElement {
        let status = if self.photo.is_none() {
            "PNG　JPEG　WebP　BMP　TIFF"
        } else if self.processing {
            "モザイクを反映中…"
        } else if self.comparing {
            "元画像を表示中"
        } else if self.space || self.pan_tool {
            "ドラッグで移動　·　スクロールで拡大・縮小"
        } else {
            "ドラッグで範囲を追加　·　右クリックで解除　·　スクロールで拡大・縮小"
        };
        row()
            .flex_none()
            .w_full()
            .h(px(32.))
            .px(px(18.))
            .gap(px(7.))
            .bg(rgb(0x191a20))
            .border_t_1()
            .border_color(rgb(LINE))
            .text_color(rgb(DIM))
            .text_size(px(11.))
            .child(status)
            .child(spacer())
            .child(icon("lock", 13.))
            .child("端末内で処理")
            .when_some(self.photo.as_ref(), |s, p| {
                s.child(
                    div()
                        .ml(px(6.))
                        .mr(px(5.))
                        .bg(rgb(LINE))
                        .w(px(1.))
                        .h(px(12.)),
                )
                .child(div().size(px(6.)).rounded(px(3.)).bg(rgb(0x7fdfc4)))
                .child(p.doc.engine())
            })
    }
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = window.viewport_size().height < px(680.);
        let notice = self
            .busy
            .map(|s| (s.to_string(), false))
            .or_else(|| self.notice.clone());
        div()
            .id("studio")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BAR))
            .text_color(rgb(TEXT))
            .text_size(px(13.))
            .on_action(cx.listener(|this, _: &Open, w, cx| this.open_dialog(w, cx)))
            .on_action(cx.listener(|this, _: &Export, w, cx| this.export(w, cx)))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.history(false, cx)))
            .on_action(cx.listener(|this, _: &Redo, _, cx| this.history(true, cx)))
            .on_action(cx.listener(|this, _: &Fit, _, cx| this.fit(cx)))
            .on_action(|_: &Close, w, _| w.remove_window())
            .on_key_down(cx.listener(
                |this, e: &KeyDownEvent, _, cx| match e.keystroke.key.as_str() {
                    "space" => {
                        this.space = true;
                        cx.notify();
                    }
                    "escape" => this.cancel_gesture(cx),
                    _ => {}
                },
            ))
            .on_key_up(cx.listener(|this, e: &KeyUpEvent, _, cx| {
                if e.keystroke.key == "space" {
                    this.space = false;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    this.load(path.clone(), cx);
                }
            }))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::end))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::end))
            .child(self.header(cx))
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .h_full()
                            .flex_1()
                            .min_w_0()
                            .relative()
                            .map(|s| {
                                if self.photo.is_some() {
                                    s.child(self.stage(cx)).child(self.toolbar(cx))
                                } else {
                                    s.child(self.empty_stage(cx))
                                }
                            })
                            .when_some(notice, |s, (message, error)| {
                                s.child(
                                    row()
                                        .absolute()
                                        .bottom(px(78.))
                                        .w_full()
                                        .justify_center()
                                        .child(
                                            div()
                                                .rounded(px(9.))
                                                .max_w(px(510.))
                                                .shadow_lg()
                                                .bg(rgba(0x24252ef5))
                                                .border_1()
                                                .border_color(rgb(0x454653))
                                                .px(px(17.))
                                                .py(px(10.))
                                                .when(error, |s| s.text_color(rgb(0xffb4a5)))
                                                .child(message),
                                        ),
                                )
                            }),
                    )
                    .when(self.photo.is_some(), |s| s.child(self.sidebar(compact, cx))),
            )
            .child(self.footer())
    }
}
