# eip55-checksum

EIP-55 checksum casing for Ethereum addresses, implemented with a small std-only Rust Keccak-256 core. The command accepts an optional `0x` prefix and emits the canonical mixed-case form.

## Quick start

```
cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

No external crates are required; the binary is built from the standard library only.

## Command reference

```
eip55-checksum checksum <address>
eip55-checksum validate <address>
```

| Flag / argument | Required | Description |
| --- | --- | --- |
| `checksum` | yes | Print the EIP-55 mixed-case address. |
| `validate` | yes | Check whether the input already matches the EIP-55 form. |
| `<address>` | yes | 40 hexadecimal characters, with or without `0x`. |

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Command completed and the address parsed. For `validate`, the input is checksum-correct. |
| `1` | Address parsed but failed EIP-55 validation. |
| `2` | Missing command, missing address, unknown command, or malformed address. |

## Sample session

```
$ cargo run -- checksum 0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed

$ cargo run -- validate 0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
valid

$ cargo run -- checksum 0x1234
error: address must contain 40 hex characters, got 4
```

## Tests

```
cargo test
```

Inline tests cover the Keccak-256 empty-string vector and the EIP-55 example addresses. The implementation has no network calls and no third-party dependencies.

## Layout

```
Cargo.toml
src/main.rs      command-line interface
src/lib.rs       library surface
src/eip55.rs     normalization, casing, and validation
src/keccak.rs    Keccak-256 permutation
```
