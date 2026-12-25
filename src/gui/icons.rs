//! Icons from Lucide (ISC license, see `assets/icons/LICENSE`), built into the program.

use std::time::Duration;

use gpui::{Hsla, Pixels, Svg, TimedTransformation, Transformation, prelude::*, svg};

const TURN: Duration = Duration::from_secs(1);
const MAX_FRAMES_PER_SECOND: f32 = 30.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Alert,
    Save,
    Changes,
    Cleanup,
    Copies,
    Done,
    Export,
    Filter,
    Grown,
    List,
    Old,
    OpenScan,
    Rings,
    Shrunk,
    Types,
    Water,
    Cancelled,
    ChevronRight,
    Close,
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
            Self::Save => include_bytes!("../../assets/icons/save.svg"),
            Self::Changes => include_bytes!("../../assets/icons/history.svg"),
            Self::Cleanup => include_bytes!("../../assets/icons/sparkles.svg"),
            Self::Copies => include_bytes!("../../assets/icons/copy.svg"),
            Self::Done => include_bytes!("../../assets/icons/check.svg"),
            Self::Export => include_bytes!("../../assets/icons/table.svg"),
            Self::Filter => include_bytes!("../../assets/icons/sliders-horizontal.svg"),
            Self::Grown => include_bytes!("../../assets/icons/trending-up.svg"),
            Self::List => include_bytes!("../../assets/icons/list.svg"),
            Self::Old => include_bytes!("../../assets/icons/hourglass.svg"),
            Self::OpenScan => include_bytes!("../../assets/icons/archive-restore.svg"),
            Self::Rings => include_bytes!("../../assets/icons/circle-dot.svg"),
            Self::Shrunk => include_bytes!("../../assets/icons/trending-down.svg"),
            Self::Types => include_bytes!("../../assets/icons/chart-pie.svg"),
            Self::Water => include_bytes!("../../assets/icons/waves.svg"),
            Self::Cancelled => include_bytes!("../../assets/icons/circle-x.svg"),
            Self::ChevronRight => include_bytes!("../../assets/icons/chevron-right.svg"),
            Self::Close => include_bytes!("../../assets/icons/x.svg"),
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
