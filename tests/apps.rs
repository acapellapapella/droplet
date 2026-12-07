use droplet::apps::strip_field_codes;

#[test]
fn field_codes() {
    assert_eq!(strip_field_codes("htop %U"), "htop ");
    assert_eq!(strip_field_codes("echo 100%% %f done"), "echo 100%  done");
    assert_eq!(strip_field_codes("trailing %"), "trailing %");
}
