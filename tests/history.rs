use std::path::PathBuf;

use droplet::history::*;

fn history(text: &str) -> History {
    History::new(PathBuf::new(), parse(text))
}

#[test]
fn round_trip() {
    let text = "3\t100\t0\ta.desktop\n1\t0\t1\tb c.desktop\n";
    assert_eq!(serialize(&parse(text)), text);
}

#[test]
fn skips_broken_lines() {
    let entries = parse("garbage\n2\t5\n\n7\t1\t0\tok.desktop");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries["ok.desktop"].count, 7);
}

#[test]
fn seeds_from_rofi() {
    let entries = parse_rofi("12 firefox.desktop\n3 \nbad\n");
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries["firefox.desktop"],
        Entry {
            count: 12,
            last: 0,
            hidden: false
        }
    );
}

#[test]
fn recent_order_and_hiding() {
    let mut h = history("9\t0\t0\tseeded\n1\t50\t0\told\n1\t90\t0\tnew\n5\t90\t1\thidden\n");
    assert_eq!(h.recent(), ["new", "old", "seeded"]);
    assert!(h.hide("new"));
    assert!(!h.hide("missing"));
    assert_eq!(h.recent(), ["old", "seeded"]);
    h.record_launch("hidden");
    assert_eq!(h.recent()[0], "hidden");
    assert_eq!(h.launch_count("hidden"), 6);
}
