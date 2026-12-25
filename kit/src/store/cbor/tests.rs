use super::*;
use crate::store::testing::sample;

fn cbor(value: &impl serde::Serialize) -> Vec<u8> {
    serde_cbor_2::to_vec(value).unwrap()
}

#[test]
fn heads_of_all_kinds_are_read() {
    let read = |bytes: &[u8]| Reader::new(bytes).head().unwrap();
    assert_eq!(read(&cbor(&5u8)), Head::Uint(5));
    assert_eq!(read(&cbor(&u64::MAX)), Head::Uint(u64::MAX));
    assert_eq!(read(&cbor(&-5i8)), Head::Negative(4));
    assert_eq!(read(&cbor(&1.5f64)), Head::Float(1.5));
    assert_eq!(read(&cbor(&0.1f32)), Head::Float(f64::from(0.1f32)));
    assert_eq!(read(&cbor(&0.1f64)), Head::Float(0.1));
    assert_eq!(read(&[0xf9, 0xc4, 0x00]), Head::Float(-4.0));
    assert_eq!(read(&[0xf9, 0x00, 0x01]), Head::Float(2f64.powi(-24)));
    assert_eq!(read(&cbor(&true)), Head::Bool(true));
    assert_eq!(read(&[0xf6]), Head::Null);
    assert_eq!(read(&cbor(&"ab")), Head::Text(Some(2)));
    assert_eq!(read(&[0x9f]), Head::Array(None));
    assert!(Reader::new(&[0x1c]).head().is_err());
}

#[test]
fn strings_are_borrowed() {
    let bytes = cbor(&"motor/rpm");
    assert_eq!(Reader::new(&bytes).str().unwrap(), "motor/rpm");
    assert!(Reader::new(&[0x62, 0xff, 0xfe]).str().is_err());
    assert!(Reader::new(&[0x65, b'a']).str().is_err());
    // a length beyond the bytes, also beyond 32 bits
    let huge = [0x7b, 0, 0, 0, 1, 0, 0, 0, 5, b'a'];
    assert!(Reader::new(&huge).str().is_err());
    assert!(Reader::new(&huge).skip(0).is_err());
}

#[test]
fn a_sequence_is_split_into_its_items() {
    // verifies REQ_PROTO_SEQUENCE
    let a = cbor(&sample(
        1,
        "cpu",
        proto::Data::Array(vec![proto::Data::Float(1.5), proto::Data::Null]),
    ));
    let b = cbor(&"source");
    // indefinite lengths, as other encoders may write them
    let c = [0x9f, 0x01, 0x7f, 0x61, b'x', 0xff, 0xff];
    let all = [&a[..], &b, &c].concat();
    let items: Vec<&[u8]> = items(&all).collect::<Result<_>>().unwrap();
    assert_eq!(items, [&a[..], &b[..], &c[..]]);
    assert_eq!(super::items(&[]).count(), 0);

    // the items end with the first that cannot be read
    let cut = &all[..all.len() - 1];
    let read: Vec<_> = super::items(cut).collect();
    assert_eq!(read.len(), 3);
    assert!(read[2].is_err());
    let broken = [&a[..], &[0xff], &b[..]].concat();
    let read: Vec<_> = super::items(&broken).collect();
    assert_eq!(read.len(), 2);
    assert!(read[1].is_err());
}
