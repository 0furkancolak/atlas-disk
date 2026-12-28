//! Icons from Lucide (ISC license, see `assets/icons/LICENSE`), built into the program.

use std::time::Duration;

use gpui::{Hsla, Pixels, Svg, TimedTransformation, Transformation, prelude::*, svg};

const TURN: Duration = Duration::from_secs(1);
const MAX_FRAMES_PER_SECOND: f32 = 30.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Alert,
    Changes,
    Cleanup,
    Copies,
    Disk,
    Done,
    Filter,
    Grown,
    List,
    Old,
    OpenScan,
    More,
    Shrunk,
    Ticked,
    Trash,
    Types,
    Unticked,
    Sidebar,
    Cancelled,
    ChevronRight,
    Close,
    File,
    Folder,
    FolderOpen,
    FolderSearch,
    Link,
    Loader,
    Refresh,
    Search,
    Up,
}

impl Icon {
    pub fn draw(self, size: Pixels, color: Hsla) -> Svg {
        svg().data(self.source()).size(size).flex_none().text_color(color)
    }

    fn source(self) -> &'static [u8] {
        match self {
            Self::Alert => include_bytes!("../../assets/icons/triangle-alert.svg"),
            Self::Changes => include_bytes!("../../assets/icons/history.svg"),
            Self::Cleanup => include_bytes!("../../assets/icons/package.svg"),
            Self::Copies => include_bytes!("../../assets/icons/copy.svg"),
            Self::Disk => include_bytes!("../../assets/icons/hard-drive.svg"),
            Self::Done => include_bytes!("../../assets/icons/check.svg"),
            Self::Filter => include_bytes!("../../assets/icons/sliders-horizontal.svg"),
            Self::Grown => include_bytes!("../../assets/icons/trending-up.svg"),
            Self::List => include_bytes!("../../assets/icons/list.svg"),
            Self::Old => include_bytes!("../../assets/icons/hourglass.svg"),
            Self::OpenScan => include_bytes!("../../assets/icons/archive-restore.svg"),
            Self::More => include_bytes!("../../assets/icons/ellipsis.svg"),
            Self::Shrunk => include_bytes!("../../assets/icons/trending-down.svg"),
            Self::Ticked => include_bytes!("../../assets/icons/square-check.svg"),
            Self::Trash => include_bytes!("../../assets/icons/trash-2.svg"),
            Self::Unticked => include_bytes!("../../assets/icons/square.svg"),
            Self::Types => include_bytes!("../../assets/icons/chart-pie.svg"),
            Self::Sidebar => include_bytes!("../../assets/icons/panel-left.svg"),
            Self::Cancelled => include_bytes!("../../assets/icons/circle-x.svg"),
            Self::ChevronRight => include_bytes!("../../assets/icons/chevron-right.svg"),
            Self::Close => include_bytes!("../../assets/icons/x.svg"),
            Self::File => include_bytes!("../../assets/icons/file.svg"),
            Self::Folder => include_bytes!("../../assets/icons/folder.svg"),
            Self::FolderOpen => include_bytes!("../../assets/icons/folder-open.svg"),
            Self::FolderSearch => include_bytes!("../../assets/icons/folder-search.svg"),
            Self::Link => include_bytes!("../../assets/icons/link.svg"),
            Self::Loader => include_bytes!("../../assets/icons/loader-circle.svg"),
            Self::Refresh => include_bytes!("../../assets/icons/refresh-cw.svg"),
            Self::Search => include_bytes!("../../assets/icons/search.svg"),
            Self::Up => include_bytes!("../../assets/icons/arrow-up.svg"),
        }
    }
}

/// Turns as long as it is shown.
pub fn spinner(size: Pixels, color: Hsla) -> Svg {
    let rotation = TimedTransformation::rotation(TURN, Transformation::default());
    Icon::Loader.draw(size, color).with_timed_transformation(rotation.with_max_fps(MAX_FRAMES_PER_SECOND))
}
