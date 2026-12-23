use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let d = match path {
            "folder" => {
                "M3 18V6Q3 4 5 4H10L12.5 7H19Q21 7 21 9V10 M3 18L6 11H23L20 19Q19.7 20 18 20H5Q3 20 3 18Z"
            }
            "export" => "M12 15V3M7 8L12 3L17 8 M4 14V18Q4 21 7 21H17Q20 21 20 18V14",
            "undo" => "M8 5L3 10L8 15M3 10H14C23 10 23 20 15 20H12",
            "redo" => "M16 5L21 10L16 15M21 10H10C1 10 1 20 9 20H12",
            "eye" => "M2 12Q12 -3 22 12Q12 27 2 12Z M15 12A3 3 0 1 1 9 12A3 3 0 1 1 15 12",
            "plus" => "M5 12H19 M12 5V19",
            "minus" => "M5 12H19",
            "fit" => "M3 9V4H8 M16 4H21V9 M21 15V20H16 M8 20H3V15",
            "draw" => {
                "M3 7V4H6 M10 4H13 M17 4H20V7 M3 11V13 M3 17V20H6 M10 20H12 M20 11V12 M13 13L22 16L18 18L16 22Z"
            }
            "hand" => {
                "M6 12V6A1.75 1.75 0 0 1 9.5 6V11V4A1.75 1.75 0 0 1 13 4V11V5A1.75 1.75 0 0 1 16.5 5V12V8A1.75 1.75 0 0 1 20 8V15C20 23 11 24 7 20L2 13C1 11 3 10 4 11L6 13Z"
            }
            "sliders" => {
                "M3 7H6 M10 7H21 M3 17H14 M18 17H21 M11 7A2.5 2.5 0 1 1 6 7A2.5 2.5 0 1 1 11 7 M19 17A2.5 2.5 0 1 1 14 17A2.5 2.5 0 1 1 19 17"
            }
            "face" => {
                "M3 8V5Q3 3 5 3H8 M16 3H19Q21 3 21 5V8 M21 16V19Q21 21 19 21H16 M8 21H5Q3 21 3 19V16 M8 9V10 M16 9V10 M8 15Q12 19 16 15"
            }
            "check" => "M5 12L10 17L20 6",
            "trash" => {
                "M3 6H21 M9 6V3H15V6 M6 6L7 20Q7 21 9 21H15Q17 21 17 20L18 6 M10 10V17 M14 10V17"
            }
            "lock" => "M5 10H19V21H5Z M8 10V7A4 4 0 0 1 16 7V10 M12 14V17",
            "image" => {
                "M5 4H19Q21 4 21 6V18Q21 20 19 20H5Q3 20 3 18V6Q3 4 5 4Z M3 17L8 12L12 16L16 11L21 16 M10 8A1 1 0 1 1 8 8A1 1 0 1 1 10 8"
            }
            "reset" => "M4 10A8.3 8.3 0 1 1 5 16 M4 4V10H10",
            _ => return Ok(None),
        };
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{d}" fill="none" stroke="white" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"/></svg>"#
        );
        Ok(Some(Cow::Owned(svg.into_bytes())))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
