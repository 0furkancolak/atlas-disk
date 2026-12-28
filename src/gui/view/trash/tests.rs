use super::*;

fn items(count: usize) -> Vec<Item> {
    (0..count).map(|number| Item { path: format!("/data/{number}").into(), bytes: 1024 }).collect()
}

#[test]
fn the_question_names_the_number_and_the_size() {
    assert_eq!(question(&items(2)), format!("Move 2 entries (2.0 KiB) to the {}?", trash::NAME));
}

#[test]
fn a_long_list_is_cut_but_counted() {
    let text = details(&items(MAX_NAMED + 3));
    assert!(text.starts_with("/data/0 (1.0 KiB)\n"), "{text}");
    assert!(text.contains("\nand 3 more\n"), "{text}");
    assert!(!details(&items(1)).contains("more"));
}
