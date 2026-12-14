[**◈ C1CAD4**](https://github.com/c1cad4)　/　`MARKETS`　/　`RUST`

# cybdex

**Search Solana pairs and read candle data.**

Pass a token symbol or mint after `--`. `CybDexRuntime` returns events for the caller to poll. The lookup needs network access and has no trading step.

```sh
cargo test --locked
cargo run --locked --example demo -- SOL
```

---

[Demo](examples/demo.rs) · [Source](src/) · [Integration](docs/ECOSYSTEM.md)
