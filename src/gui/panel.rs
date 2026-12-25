//! The panels beside the chart.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Contents,
    Files,
    OldFiles,
    Types,
    Cleanup,
    Duplicates,
    Changes,
    Filter,
}

impl Panel {
    /// In the order of the buttons and of the number keys.
    pub const ALL: [Self; 8] = [
        Self::Contents,
        Self::Files,
        Self::OldFiles,
        Self::Types,
        Self::Cleanup,
        Self::Duplicates,
        Self::Changes,
        Self::Filter,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Contents => "In this folder",
            Self::Files => "Largest files",
            Self::OldFiles => "Large and old",
            Self::Types => "File types",
            Self::Cleanup => "Can be created again",
            Self::Duplicates => "Same contents",
            Self::Changes => "What changed",
            Self::Filter => "Filter",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Contents => "Files and folders, largest first",
            Self::Files => "From every folder of the scan",
            Self::OldFiles => "Not changed for a year or longer",
            Self::Types => "Click a type to see only its files",
            Self::Cleanup => "Only a hint: nothing is deleted here",
            Self::Duplicates => "Files from 1 MiB that are equal",
            Self::Changes => "Compared with a saved scan",
            Self::Filter => "Applies to the chart and to every list",
        }
    }
}
