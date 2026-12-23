mod dialogs;
mod icons;
mod photo;
mod stage;
mod ui;

use application::{
    Application, Change, Format, Setting as Slider,
    ports::{FilePicker, Frontend},
};
pub use dialogs::Dialogs;
use gpui::{
    App, Bounds, Context, FocusHandle, KeyBinding, Menu, MenuItem, TitlebarOptions, Window,
    WindowBounds, WindowOptions, actions, point, prelude::*, px, size,
};
use photo::Photo;
use stage::{Camera, Gesture, Layout};
use std::{path::PathBuf, time::Duration};
use std::{rc::Rc, sync::Arc};

actions!(auto_mosaic, [Open, Export, Undo, Redo, Fit, Close, Quit]);

type Picker = Rc<dyn FilePicker<Parent = Window>>;

struct Studio {
    app: Arc<Application>,
    picker: Picker,
    focus: FocusHandle,
    photo: Option<Photo>,
    camera: Camera,
    layout: Layout,
    gesture: Option<Gesture>,
    pan_tool: bool,
    space: bool,
    comparing: bool,
    guides: bool,
    hovered: Option<usize>,
    format: Format,
    busy: Option<&'static str>,
    processing: bool,
    notice: Option<(String, bool)>,
    notice_id: u64,
}

impl Studio {
    fn new(
        app: Arc<Application>,
        picker: Picker,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.cancel_gesture(cx);
                this.space = false;
                this.comparing = false;
                cx.notify();
            }
        })
        .detach();
        let mut studio = Self {
            app,
            picker,
            focus,
            photo: None,
            camera: Camera::default(),
            layout: Layout::default(),
            gesture: None,
            pan_tool: false,
            space: false,
            comparing: false,
            guides: true,
            hovered: None,
            format: Format::Png,
            busy: None,
            processing: false,
            notice: None,
            notice_id: 0,
        };
        if let Some(path) = path {
            studio.load(path, cx);
        }
        studio
    }

    fn message(&mut self, text: String, error: bool, cx: &mut Context<Self>) {
        self.notice = Some((text, error));
        self.notice_id += 1;
        let id = self.notice_id;
        let timer = cx
            .background_executor()
            .timer(Duration::from_secs(if error { 8 } else { 4 }));
        cx.spawn(async move |this, cx| {
            timer.await;
            _ = this.update(cx, |studio, cx| {
                if studio.notice_id == id {
                    studio.notice = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn load(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.busy.is_some() || self.processing {
            return;
        }
        self.cancel_gesture(cx);
        self.comparing = false;
        self.busy = Some("顔を検出中…");
        self.notice = None;
        cx.notify();
        let app = self.app.clone();
        let task = cx.background_spawn(async move { Photo::open(&app, &path) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            _ = this.update(cx, |studio, cx| {
                studio.busy = None;
                match result {
                    Ok(photo) => {
                        if let Some(old) = studio.photo.replace(photo) {
                            cx.drop_image(old.original, None);
                            cx.drop_image(old.preview, None);
                        }
                        studio.hovered = None;
                        studio.camera = Camera::default();
                        studio.layout.list.set_offset(Default::default());
                        studio.pan_tool = false;
                    }
                    Err(e) => studio.message(format!("画像を開けませんでした　{e}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn open_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy.is_some() || self.processing || self.gesture.is_some() {
            return;
        }
        let dialog = self.picker.open(window);
        self.busy = Some("画像を選択中…");
        cx.notify();
        cx.spawn(async move |this, cx| {
            let file = dialog.await;
            _ = this.update(cx, |studio, cx| {
                studio.busy = None;
                if let Some(file) = file {
                    studio.load(file, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn can_export(&self) -> bool {
        self.busy.is_none()
            && !self.processing
            && self.gesture.is_none()
            && !self.comparing
            && self.photo.as_ref().is_some_and(|p| p.doc.can_export())
    }

    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_export() {
            return;
        }
        let photo = self.photo.as_ref().unwrap();
        let Some(export) = photo.doc.export() else {
            return;
        };
        let format = self.format;
        let dialog = self.picker.save(window, photo.doc.path(), format);
        let app = self.app.clone();
        self.busy = Some("保存先を選択中…");
        cx.notify();
        cx.spawn(async move |this, cx| {
            let Some(path) = dialog.await else {
                _ = this.update(cx, |studio, cx| {
                    studio.busy = None;
                    cx.notify();
                });
                return;
            };
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            _ = this.update(cx, |studio, cx| {
                studio.busy = Some("書き出し中…");
                cx.notify();
            });
            let result = cx
                .background_spawn(async move { app.save_copy(&export, &path, format) })
                .await;
            _ = this.update(cx, |studio, cx| {
                studio.busy = None;
                match result {
                    Ok(()) => studio.message(format!("{name} を保存しました"), false, cx),
                    Err(e) => studio.message(format!("保存できませんでした　{e}"), true, cx),
                }
            });
        })
        .detach();
    }

    // Keep at most one render in flight. If edits arrive meanwhile, render
    // only the most recent state and never offer a stale result for export.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.processing {
            return;
        }
        let Some(photo) = &self.photo else {
            return;
        };
        let request = photo.doc.request();
        let app = self.app.clone();
        self.processing = true;
        let task = cx.background_spawn(async move {
            let result = app.render(request);
            let preview = photo::preview(result.pixels());
            (result, preview)
        });
        cx.spawn(async move |this, cx| {
            let (result, preview) = task.await;
            _ = this.update(cx, |studio, cx| {
                studio.processing = false;
                let Some(photo) = studio.photo.as_mut() else {
                    return;
                };
                if !photo.doc.accept(result) {
                    studio.refresh(cx);
                    return;
                }
                let old = std::mem::replace(&mut photo.preview, preview);
                cx.drop_image(old, None);
                cx.notify();
            });
        })
        .detach();
    }

    fn change(&mut self, cx: &mut Context<Self>, change: Change) {
        if self.busy.is_some() || self.comparing || self.gesture.is_some() {
            return;
        }
        if self.photo.as_mut().is_some_and(|p| p.doc.change(change)) {
            self.hovered = None;
            self.refresh(cx);
        }
    }

    fn history(&mut self, redo: bool, cx: &mut Context<Self>) {
        if self.gesture.is_some() || self.busy.is_some() || self.comparing {
            return;
        }
        if self
            .photo
            .as_mut()
            .is_some_and(|p| if redo { p.doc.redo() } else { p.doc.undo() })
        {
            self.hovered = None;
            self.refresh(cx);
        }
    }
}

pub struct Desktop {
    picker: Picker,
}

impl Desktop {
    pub fn new(picker: Picker) -> Self {
        Self { picker }
    }
}

impl Frontend for Desktop {
    fn run(self, create: fn() -> Application) {
        let app = Arc::new(create());
        let picker = self.picker;
        let path = std::env::args_os()
            .skip(1)
            .find(|a| !a.to_string_lossy().starts_with('-'))
            .map(PathBuf::from);
        gpui_platform::application()
            .with_assets(icons::Icons)
            .run(move |cx: &mut App| {
                macro_rules! shortcut {
                    ($key:literal) => {
                        if cfg!(target_os = "macos") {
                            concat!("cmd-", $key)
                        } else {
                            concat!("ctrl-", $key)
                        }
                    };
                }
                cx.bind_keys([
                    KeyBinding::new(shortcut!("o"), Open, None),
                    KeyBinding::new(shortcut!("s"), Export, None),
                    KeyBinding::new(shortcut!("z"), Undo, None),
                    KeyBinding::new(shortcut!("shift-z"), Redo, None),
                    KeyBinding::new(shortcut!("0"), Fit, None),
                    KeyBinding::new(shortcut!("w"), Close, None),
                    KeyBinding::new(shortcut!("q"), Quit, None),
                ]);
                cx.on_action(|_: &Quit, cx| cx.quit());
                cx.set_menus([
                    Menu::new("Auto Mosaic").items([MenuItem::action("Auto Mosaic を終了", Quit)]),
                    Menu::new("ファイル").items([
                        MenuItem::action("画像を開く…", Open),
                        MenuItem::action("書き出す…", Export),
                        MenuItem::separator(),
                        MenuItem::action("閉じる", Close),
                    ]),
                    Menu::new("編集").items([
                        MenuItem::action("取り消す", Undo),
                        MenuItem::action("やり直す", Redo),
                    ]),
                    Menu::new("表示").items([MenuItem::action("画面に合わせる", Fit)]),
                ]);
                cx.on_window_closed(|cx, _| {
                    if cx.windows().is_empty() {
                        cx.quit();
                    }
                })
                .detach();
                let mut initial = size(px(1200.), px(790.));
                if let Some(display) = cx.primary_display() {
                    let screen = display.bounds().size;
                    initial.width = initial.width.min(screen.width - px(48.));
                    initial.height = initial.height.min(screen.height - px(88.));
                }
                let bounds = Bounds::centered(None, initial, cx);
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        window_min_size: Some(size(px(900.), px(610.))),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Auto Mosaic".into()),
                            appears_transparent: cfg!(target_os = "macos"),
                            traffic_light_position: cfg!(target_os = "macos")
                                .then_some(point(px(17.), px(23.))),
                        }),
                        app_owns_titlebar_drag: cfg!(target_os = "macos"),
                        ..Default::default()
                    },
                    |window, cx| cx.new(|cx| Studio::new(app, picker, path, window, cx)),
                )
                .expect("open Auto Mosaic");
                cx.activate(true);
            });
    }
}
