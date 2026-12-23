use std::io::Cursor;

use nfs_mamont_protocol::v3::types::mk_node;
use nfs_mamont_protocol::v3::types::set_attr;

use crate::parser::nfsv3::mk_node::{args, what};
use crate::parser::Error;

#[rustfmt::skip]
const EMPTY_NEW_ATTR: &[u8] = &[
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
];

#[rustfmt::skip]
const ARGS_PREFIX_NODE: &[u8] = &[
    0x00, 0x00, 0x00, 0x0A, 0x00, 0x01, 0x02, 0x03,
    0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x04, b'n', b'o', b'd', b'e',
];

fn wrap_what_with_args(what_bytes: &[u8]) -> Vec<u8> {
    [ARGS_PREFIX_NODE, what_bytes].concat()
}

#[test]
fn test_mknod_fifo() {
    let data = wrap_what_with_args(&[[0, 0, 0, 7].as_slice(), EMPTY_NEW_ATTR].concat());
    let result = args(&mut Cursor::new(data)).unwrap();

    assert_eq!(
        *result.object.dir.as_bytes(),
        [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09]
    );
    assert_eq!(result.object.name.as_str(), "node");
    assert!(matches!(
        result.what,
        mk_node::What::Fifo(set_attr::NewAttr {
            mode: None,
            uid: None,
            gid: None,
            size: None,
            atime: set_attr::SetTime::DontChange,
            mtime: set_attr::SetTime::DontChange,
        })
    ));
}

#[test]
fn test_what_block() {
    let data = [
        [0, 0, 0, 3].as_slice(),
        EMPTY_NEW_ATTR,
        [0, 0, 0, 17].as_slice(),
        [0, 0, 0, 34].as_slice(),
    ]
    .concat();
    let result = what(&mut Cursor::new(data)).unwrap();

    assert!(matches!(
        result,
        mk_node::What::Block(
            set_attr::NewAttr {
                mode: None,
                uid: None,
                gid: None,
                size: None,
                atime: set_attr::SetTime::DontChange,
                mtime: set_attr::SetTime::DontChange,
            },
            nfs_mamont_protocol::Device { major: 17, minor: 34 }
        )
    ));
}

#[test]
fn test_what_char() {
    let data = [
        [0, 0, 0, 4].as_slice(),
        EMPTY_NEW_ATTR,
        [0, 0, 0, 170].as_slice(),
        [0, 0, 0, 187].as_slice(),
    ]
    .concat();
    let result = what(&mut Cursor::new(data)).unwrap();

    assert!(matches!(
        result,
        mk_node::What::Char(
            set_attr::NewAttr {
                mode: None,
                uid: None,
                gid: None,
                size: None,
                atime: set_attr::SetTime::DontChange,
                mtime: set_attr::SetTime::DontChange,
            },
            nfs_mamont_protocol::Device { major: 170, minor: 187 }
        )
    ));
}

#[test]
fn test_what_socket() {
    let data = [[0, 0, 0, 6].as_slice(), EMPTY_NEW_ATTR].concat();
    let result = what(&mut Cursor::new(data)).unwrap();

    assert!(matches!(
        result,
        mk_node::What::Socket(set_attr::NewAttr {
            mode: None,
            uid: None,
            gid: None,
            size: None,
            atime: set_attr::SetTime::DontChange,
            mtime: set_attr::SetTime::DontChange,
        })
    ));
}

#[test]
fn test_what_invalid_discriminants() {
    for disc in [1_u32, 2, 5, 8] {
        let bytes = disc.to_be_bytes();
        assert!(matches!(what(&mut Cursor::new(bytes)), Err(Error::EnumDiscMismatch)));
    }
}

#[test]
fn test_args_invalid_what_discriminant() {
    let data = wrap_what_with_args(&[0, 0, 0, 1]);

    assert!(matches!(args(&mut Cursor::new(data)), Err(Error::EnumDiscMismatch)));
}

#[test]
fn test_args_truncated_after_what() {
    let data = wrap_what_with_args(&[0, 0, 0, 7]);

    assert!(matches!(args(&mut Cursor::new(data)), Err(Error::InvalidData)));
}
