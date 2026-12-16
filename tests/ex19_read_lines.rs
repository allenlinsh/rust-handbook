#[allow(unused_variables)]
#[path = "../exercises/ex19_read_lines.rs"]
mod exercise;

use exercise::count_warnings;
use std::io::ErrorKind;

#[test]
fn matches_only_the_exact_prefix() {
    let log = "WARN x\n WARN y\nWARN\nWARNING z\nwarn x\nWARN \n";
    assert_eq!(count_warnings(log.as_bytes()).unwrap(), 2);
}

#[test]
fn includes_the_unterminated_last_line() {
    let log = "WARN first\r\n\r\nINFO ok\r\nWARN last";
    assert_eq!(count_warnings(log.as_bytes()).unwrap(), 2);
}

#[test]
fn handles_empty_input() {
    assert_eq!(count_warnings("".as_bytes()).unwrap(), 0);
}

#[test]
fn rejects_invalid_utf8_after_a_valid_line() {
    let log = &b"WARN first\n\xff\n"[..];
    assert_eq!(
        count_warnings(log).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}
