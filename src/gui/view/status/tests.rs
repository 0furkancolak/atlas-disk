use super::*;
use crate::filetype::FileType;

#[test]
fn filters_are_described_in_words() {
    let filter = Filter { min_size: 10 << 20, age: Some(AgeLimit::OlderThan(365)), file_type: None };
    assert_eq!(description(filter), "files from 10.0 MiB, unchanged for 365 days or more");
    let filter = Filter { file_type: Some(FileType::Video), ..Filter::default() };
    assert_eq!(description(filter), "video files");
}
