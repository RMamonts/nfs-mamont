# nfs-mamont-protocol

On-wire data model of the protocols spoken by the nfs-mamont server.

This crate carries the wire types of the three RPC programs served by
[`nfs-mamont`](https://crates.io/crates/nfs-mamont): NFS version 3, MOUNT version 3
and NLM version 4. It only names the data that travels on the wire — the codec, the
dispatcher and the VFS layer live in `nfs-mamont` and consume these types directly.
The crate has no server-side dependencies and is useful on its own for projects that
speak NFS protocol families or build compatible backends.

> [!CAUTION]
> The project is under active development, and the API may change between releases.

[API documentation](https://docs.rs/nfs-mamont-protocol) |
[Project overview](https://github.com/RMamonts/nfs-mamont#readme)

## Installation

```sh
cargo add nfs-mamont-protocol
```

## What is inside

| Module | Contents |
|--------|----------|
| [`v3`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/v3/) | NFSv3 procedure argument/result structures, one module per RFC 1813 procedure |
| [`file`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/file/) | File handles, paths and names: `Handle`, `Path`, `Name`, `BackendId`, `PAYLOAD_SIZE` |
| [`attr`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/attr/) | Node attributes and cache-consistency data: `Attr`, `WccData`, `WccAttr`, `Type`, `Time`, `Device` |
| [`mount`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/mount/) | MOUNT v3 procedure arguments and results |
| [`nlm`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/nlm/) | NLM v4 lock types, cookies and procedure structures |
| [`rpc`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/rpc/) | RPC-level authentication flavors |
| [`consts`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/consts/) | Wire constants (`nfsv3`), name and path length limits |
| top level | [`Buffer`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/trait.Buffer.html) byte-buffer contract, `Error` / `STATUS_OK` codes |

## Example

```rust
use nfs_mamont_protocol::attr::{Attr, Type};
use nfs_mamont_protocol::file::Handle;

fn is_directory(attr: &Attr) -> bool {
    attr.file_type == Type::Directory
}
```

## License

This project is licensed under the [MIT License](LICENSE).