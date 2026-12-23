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

Each RPC program is organized as its own module tree with `consts` (protocol
constants) and `types` (procedure data):

| Module | Contents |
|--------|----------|
| [`v3`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/v3/) | NFSv3: [`consts`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/v3/consts/) wire constants and [`types`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/v3/types/) argument/result structures, one module per RFC 1813 procedure |
| [`mount`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/mount/) | MOUNT v3: [`consts`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/mount/consts/) limits and [`types`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/mount/types/) procedure structures and entries |
| [`nlm`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/nlm/) | NLM v4: [`consts`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/nlm/consts/) limits and [`types`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/nlm/types/) lock types, cookies and procedure structures |
| [`file`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/file/) | Shared file handles, paths and names: `Handle`, `Path`, `Name`, `BackendId`, `PAYLOAD_SIZE` |
| top level | Shared node attributes and cache-consistency data, re-exported from the crate root: [`Attr`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/struct.Attr.html), [`WccData`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/struct.WccData.html), `WccAttr`, `Type`, `Time`, `Device` |
| [`rpc`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/rpc/) | RPC-level authentication flavors |
| top level | [`Buffer`](https://docs.rs/nfs-mamont-protocol/latest/nfs_mamont_protocol/trait.Buffer.html) byte-buffer contract, `Error` / `STATUS_OK` codes |

## Example

```rust
use nfs_mamont_protocol::file::Handle;
use nfs_mamont_protocol::{Attr, Type};

fn is_directory(attr: &Attr) -> bool {
    attr.file_type == Type::Directory
}
```

## License

This project is licensed under the [MIT License](LICENSE).