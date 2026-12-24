//! Icons from Lucide (ISC license, see `assets/icons/LICENSE`), built into the program.

use std::time::Duration;

use gpui::{Hsla, Pixels, Svg, TimedTransformation, Transformation, prelude::*, svg};

const TURN: Duration = Duration::from_secs(1);
const MAX_FRAMES_PER_SECOND: f32 = 30.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Alert,
    Cancelled,
    ChevronRight,
    Close,
    Disk,
    File,
    Folder,
    FolderOpen,
    FolderSearch,
    Link,
    Loader,
    Monitor,
    Moon,
    Refresh,
    Search,
    Sun,
    Up,
}

impl Icon {
    pub fn draw(self, size: Pixels, color: Hsla) -> Svg {
        svg().data(self.source()).size(size).flex_none().text_color(color)
    }

    fn source(self) -> &'static [u8] {
        match self {
            Self::Alert => include_bytes!("../../assets/icons/triangle-alert.svg"),
            Self::Cancelled => include_bytes!("../../assets/icons/circle-x.svg"),
            Self::ChevronRight => include_bytes!("../../assets/icons/chevron-right.svg"),
            Self::Close => include_bytes!("../../assets/icons/x.svg"),
            Self::Disk => include_bytes!("../../assets/icons/hard-drive.svg"),
            Self::File => include_bytes!("../../assets/icons/file.svg"),
            Self::Folder => include_bytes!("../../assets/icons/folder.svg"),
            Self::FolderOpen => include_bytes!("../../assets/icons/folder-open.svg"),
            Self::FolderSearch => include_bytes!("../../assets/icons/folder-search.svg"),
            Self::Link => include_bytes!("../../assets/icons/link.svg"),
            Self::Loader => include_bytes!("../../assets/icons/loader-circle.svg"),
            Self::Monitor => include_bytes!("../../assets/icons/monitor.svg"),
            Self::Moon => include_bytes!("../../assets/icons/moon.svg"),
            Self::Refresh => include_bytes!("../../assets/icons/refresh-cw.svg"),
            Self::Search => include_bytes!("../../assets/icons/search.svg"),
            Self::Sun => include_bytes!("../../assets/icons/sun.svg"),
            Self::Up => include_bytes!("../../assets/icons/arrow-up.svg"),
        }
    }
}

/// Turns as long as it is shown.
pub fn spinner(size: Pixels, color: Hsla) -> Svg {
    let rotation = TimedTransformation::rotation(TURN, Transformation::default());
    Icon::Loader.draw(size, color).with_timed_transformation(rotation.with_max_fps(MAX_FRAMES_PER_SECOND))
}
