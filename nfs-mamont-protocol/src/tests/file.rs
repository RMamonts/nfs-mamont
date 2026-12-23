use std::io;

use crate::file::{BackendId, Handle, Name, Path, PAYLOAD_SIZE};
use crate::v3::consts::NFS3_FHSIZE;
use crate::{MAX_NAME_LEN, MAX_PATH_LEN};

#[test]
fn backend_id_round_trip() {
    let id = BackendId::new(7, 3);
    assert_eq!(id.slot(), 7);
    assert_eq!(id.generation(), 3);
    // Round trip through the wire representation of a full handle.
    let raw = Handle::new(id, [0; PAYLOAD_SIZE]).into_bytes();
    assert_eq!(BackendId::from_bytes([raw[0], raw[1]]), id);
    assert_eq!(BackendId::from_bytes([u8::MAX, u8::MAX]), BackendId::new(255, 255));
}

#[test]
fn handle_layout_and_round_trip() {
    let id = BackendId::new(1, 2);
    let payload = [0xAA; PAYLOAD_SIZE];
    let handle = Handle::new(id, payload);
    assert_eq!(handle.backend_id(), id);
    assert_eq!(handle.payload(), payload);

    // Raw layout: backend id first, then the opaque payload.
    let raw = handle.clone().into_bytes();
    assert_eq!(BackendId::from_bytes([raw[0], raw[1]]), id);
    assert_eq!(&raw[2..], &payload[..]);

    // Round trip through the wire representation.
    assert_eq!(Handle::from_bytes(raw), handle);
}

#[test]
fn handle_payload_size_matches_fhsize() {
    assert_eq!(PAYLOAD_SIZE + 2, NFS3_FHSIZE);
}

#[test]
fn path_new_rejects_too_long() {
    let input = "a".repeat(MAX_PATH_LEN + 1);
    let err = Path::new(input).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn path_new_accepts_valid_length() {
    let path = Path::new("/tmp/file".to_string()).unwrap();
    assert_eq!(path.into_inner(), std::path::PathBuf::from("/tmp/file"));
}

#[test]
fn path_empty() {
    let err = Path::new(String::new()).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn name_new_accepts_valid_length() {
    let name = Name::new("valid".to_string()).unwrap();
    assert_eq!(name.as_str(), "valid");
}

#[test]
fn name_backslash_error() {
    let err = Name::new("/folder/file.rs".to_string()).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn name_new_rejects_too_long() {
    let input = "a".repeat(MAX_NAME_LEN + 1);
    let err = Name::new(input).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn name_empty() {
    let err = Name::new(String::new()).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
}
