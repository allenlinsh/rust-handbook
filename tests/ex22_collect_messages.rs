#[allow(unused_variables)]
#[path = "../exercises/ex22_collect_messages.rs"]
mod exercise;

use exercise::collect_messages;
use std::sync::mpsc::channel;

#[test]
fn handles_a_closed_empty_channel() {
    let (tx, rx) = channel();
    drop(tx);
    assert!(collect_messages(rx).is_empty());
}

#[test]
fn orders_sparse_sequence_numbers_numerically() {
    let (tx, rx) = channel();
    tx.send((10, "ten".into())).unwrap();
    tx.send((2, "two".into())).unwrap();
    tx.send((7, "seven".into())).unwrap();
    drop(tx);
    assert_eq!(collect_messages(rx), ["two", "seven", "ten"]);
}

#[test]
fn keeps_duplicate_texts() {
    let (tx, rx) = channel();
    tx.send((1, "same".into())).unwrap();
    tx.send((2, "same".into())).unwrap();
    drop(tx);
    assert_eq!(collect_messages(rx), ["same", "same"]);
}

#[test]
fn reads_from_both_producers() {
    let (tx, rx) = channel();
    let other = tx.clone();
    let a = std::thread::spawn(move || tx.send((4, "a".into())).unwrap());
    let b = std::thread::spawn(move || other.send((1, "b".into())).unwrap());
    assert_eq!(collect_messages(rx), ["b", "a"]);
    a.join().unwrap();
    b.join().unwrap();
}
