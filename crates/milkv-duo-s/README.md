# milkv-duo-s

Milk-V Duo S 向けの embedded resource provider 兼 thin resolver component です。consumer は native `imago:experimental-gpio` とこの Wasm dependency を宣言し、board API では `soc_name` から canonical GPIO label を解決します。GPIO 操作そのものは raw `imago:experimental-gpio` を使います。`resources.gpio.profile.path` は不要です。

## Scope

- `J3` の 3.3V GPIO pin のみを公開します。
- onboard blue LED は primary label を `A27`、alias を `blue-led` / `gpio507` に固定します。
- `J4` の 1.8V pin と `physical pin 9` は scope 外です。

## Build

```bash
cargo build -p milkv-duo-s --target wasm32-wasip2 --release
```

生成物は workspace root の `target/wasm32-wasip2/release/milkv_duo_s.wasm` です。

## Consumer `imago.toml`

```toml
[[dependencies]]
version = "0.1.0"
kind = "native"
path = "../../../imago/plugins/imago-experimental-gpio/wit"

[[dependencies]]
version = "0.3.0"
kind = "wasm"
path = "../../../boards/crates/milkv-duo-s/wit"

[dependencies.component]
# local development:
# path = "../../../boards/target/wasm32-wasip2/release/milkv_duo_s.wasm"
# published board Wasm:
oci = "ghcr.io/yieldspace/boards/milkv-duo-s"

[capabilities.deps]
"imago:experimental-gpio" = ["*"]
"boards:milkv-duo-s" = ["*"]
```

`imago deps sync` と build は Wasm component の `imago.resources.v1` custom section を読み、canonical `resources.gpio.digital_pins` を自動生成します。component bytes が変わったら `imago deps sync` をやり直してください。

## Optional Service Override

provider は `resources.gpio.digital_pins` を `mergeable` として公開するので、service 側では既存 label だけを patch できます。未知 label の追加は fail します。

```toml
[resources.gpio]
digital_pins = [
  { label = "A27", aliases = ["blue-led", "status-led", "gpio507"] },
]
```

## Code Usage

consumer code は `soc_name` を正本として board package から label を解決し、その label で raw GPIO resource を取得します。`blue-led` や `j3:13` は convenience alias として runtime catalog に残りますが、board API の主語にはしません。

```rust
let pins = boards::milkv_duo_s::board::list_soc_pins();
assert!(pins.contains(&boards::milkv_duo_s::board::SocPin::A27));

let led_label = boards::milkv_duo_s::board::resolve_digital_out_label(
    boards::milkv_duo_s::board::SocPin::A27,
)?;
let led = imago::experimental_gpio::digital::get_digital_out(&led_label, &[])?;
led.set_active()?;

let io_label = boards::milkv_duo_s::board::resolve_digital_in_out_label(
    boards::milkv_duo_s::board::SocPin::B12,
)?;
let io = imago::experimental_gpio::digital::get_digital_in_out(&io_label, &[])?;
io.toggle()?;
```

## Alias Rules

- J3 pin は `soc_name` を primary label、`j3:<physical-pin>` と `gpio<gpio_num>` を alias に持ちます。
- 例:
  - `B12` -> aliases `j3:13`, `gpio460`
  - `A27` -> aliases `blue-led`, `gpio507`

full catalog と embedded resource payload の正本は `src/profile.rs` を参照してください。

## Validation

```bash
cargo test
cargo build -p milkv-duo-s --target wasm32-wasip2 --release
```

## Release

release-plz は release-only で運用し、release PR は作りません。publish 対象は board crate の Wasm component のみで、WIT package は引き続き repo 内 `crates/*/wit` を正本として扱います。

1. `Cargo.toml` の `version` と `wit/package.wit` の package version を同じ値へ更新します。
2. その commit を `main` へ入れます。
3. GitHub Actions が `milkv-duo-s-v<version>` tag と GitHub release を作成し、`ghcr.io/yieldspace/boards/milkv-duo-s:<version>` へ Wasm を publish します。

## Sources

- [Milk-V Duo S docs](https://milkv.io/docs/duo/getting-started/duos)
- [Milk-V GPIO guide](https://milkv.io/docs/duo/application-development/gpio)
- [Milk-V pin mapping](https://milkv.io/ja/docs/duo/getting-started/arduino)
