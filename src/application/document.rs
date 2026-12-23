use crate::{Change, Edit, Export, Raster, Setting};
use domain::History;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct RenderRequest {
    pub(crate) source: Arc<Raster>,
    pub(crate) edit: Edit,
}

pub struct Rendered {
    pub(crate) request: RenderRequest,
    pub(crate) pixels: Arc<Raster>,
    pub(crate) engine: &'static str,
}

impl Rendered {
    pub fn pixels(&self) -> &Raster {
        &self.pixels
    }
}

pub struct Document {
    pub(crate) path: Option<PathBuf>,
    history: History,
    draft: Option<(Edit, Change)>,
    rendered: Rendered,
    detection_failed: bool,
}

impl Document {
    pub(crate) fn new(rendered: Rendered, detection_failed: bool) -> Self {
        Self {
            path: None,
            history: History::new(rendered.request.edit.clone()),
            draft: None,
            rendered,
            detection_failed,
        }
    }

    pub fn original(&self) -> &Raster {
        &self.rendered.request.source
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    pub fn detection_failed(&self) -> bool {
        self.detection_failed
    }
    pub fn pixels(&self) -> &Raster {
        self.rendered.pixels()
    }
    pub fn engine(&self) -> &'static str {
        self.rendered.engine
    }
    pub fn edit(&self) -> &Edit {
        self.draft
            .as_ref()
            .map_or(self.history.edit(), |(edit, _)| edit)
    }

    pub fn change(&mut self, change: Change) -> bool {
        self.draft.is_none() && self.history.apply(change)
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo(&mut self) -> bool {
        self.draft.is_none() && self.history.step(false)
    }
    pub fn redo(&mut self) -> bool {
        self.draft.is_none() && self.history.step(true)
    }

    /// A continuous adjustment creates at most one undo entry.
    pub fn adjust(&mut self, setting: Setting, value: u32) -> bool {
        let change = Change::Set(setting, value);
        let mut draft = self.history.edit().clone();
        draft.apply(change);
        let changed = self.edit() != &draft;
        self.draft = Some((draft, change));
        changed
    }

    pub fn commit_adjustment(&mut self) {
        if let Some((_, change)) = self.draft.take() {
            self.history.apply(change);
        }
    }

    pub fn cancel_adjustment(&mut self) {
        self.draft = None;
    }

    pub fn request(&self) -> RenderRequest {
        RenderRequest {
            source: self.rendered.request.source.clone(),
            edit: self.edit().clone(),
        }
    }

    /// Ignore results from an earlier edit or another image, even if dimensions match.
    pub fn accept(&mut self, result: Rendered) -> bool {
        if !Arc::ptr_eq(&self.rendered.request.source, &result.request.source)
            || self.edit() != &result.request.edit
        {
            return false;
        }
        self.rendered = result;
        true
    }

    pub fn can_export(&self) -> bool {
        self.draft.is_none()
            && self.edit() == &self.rendered.request.edit
            && self.edit().regions().iter().any(|r| r.enabled)
    }

    pub fn export(&self) -> Option<Export> {
        self.can_export().then(|| Export {
            source: self.path.clone(),
            pixels: self.rendered.pixels.clone(),
        })
    }
}
