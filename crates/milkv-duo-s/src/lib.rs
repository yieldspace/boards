wit_bindgen::generate!({
    path: "wit",
    world: "board-provider",
    generate_all,
});

use exports::boards::milkv_duo_s::board::{BoardError, Guest, PinInfo, SocPin};
mod profile;

#[cfg(any(test, target_arch = "wasm32"))]
use profile::EMBEDDED_RESOURCES_JSON;
#[cfg(test)]
use profile::PIN_DEFS;
use profile::{ALL_SOC_PINS, PinDef, pin_def_for_soc_pin};

struct BoardProvider;

#[cfg(target_arch = "wasm32")]
export!(BoardProvider);

#[cfg(target_arch = "wasm32")]
const fn embedded_resources_section_bytes<const N: usize>(json: &str) -> [u8; N] {
    let bytes = json.as_bytes();
    let mut output = [0u8; N];
    let mut index = 0;
    while index < N {
        output[index] = bytes[index];
        index += 1;
    }
    output
}

#[cfg(target_arch = "wasm32")]
#[used]
#[unsafe(link_section = "imago.resources.v1")]
static IMAGO_RESOURCES_SECTION: [u8; EMBEDDED_RESOURCES_JSON.len()] =
    embedded_resources_section_bytes::<{ EMBEDDED_RESOURCES_JSON.len() }>(EMBEDDED_RESOURCES_JSON);

impl Guest for BoardProvider {
    fn list_soc_pins() -> Vec<SocPin> {
        ALL_SOC_PINS.to_vec()
    }

    fn describe_pin(pin: SocPin) -> PinInfo {
        export_pin_info(pin_def_for_soc_pin(pin), pin)
    }

    fn resolve_digital_in_label(pin: SocPin) -> Result<String, BoardError> {
        resolve_label_for_mode(pin, RequestedMode::Input)
    }

    fn resolve_digital_out_label(pin: SocPin) -> Result<String, BoardError> {
        resolve_label_for_mode(pin, RequestedMode::Output)
    }

    fn resolve_digital_in_out_label(pin: SocPin) -> Result<String, BoardError> {
        resolve_label_for_mode(pin, RequestedMode::InOut)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestedMode {
    Input,
    Output,
    InOut,
}

fn resolve_label_for_mode(pin: SocPin, mode: RequestedMode) -> Result<String, BoardError> {
    let pin_def = pin_def_for_soc_pin(pin);
    ensure_mode_supported(pin_def, mode)?;
    Ok(pin_def.canonical_label.to_string())
}

fn ensure_mode_supported(pin: &PinDef, mode: RequestedMode) -> Result<(), BoardError> {
    let supported = match mode {
        RequestedMode::Input => pin.supports_input,
        RequestedMode::Output => pin.supports_output,
        RequestedMode::InOut => pin.supports_input && pin.supports_output,
    };
    if supported {
        Ok(())
    } else {
        Err(BoardError::ModeNotSupported)
    }
}

fn export_pin_info(pin: &PinDef, soc_pin: SocPin) -> PinInfo {
    PinInfo {
        soc_pin,
        soc_name: pin.soc_name.to_string(),
        header: pin.header.to_string(),
        physical_pin: pin.physical_pin,
        gpio_num: pin.gpio_num,
        canonical_label: pin.canonical_label.to_string(),
        aliases: pin
            .aliases
            .iter()
            .map(|alias| (*alias).to_string())
            .collect(),
        supports_input: pin.supports_input,
        supports_output: pin.supports_output,
    }
}

#[cfg(test)]
fn pin_def_by_soc_name(soc_name: &str) -> Option<&'static PinDef> {
    PIN_DEFS.iter().find(|pin| pin.soc_name == soc_name)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::Value as JsonValue;

    use super::*;
    use crate::profile::{DIGITAL_PIN_PROFILES, DigitalPinProfile};

    fn entry_by_soc(soc_name: &str) -> &'static DigitalPinProfile {
        DIGITAL_PIN_PROFILES
            .iter()
            .find(|entry| entry.soc_name == soc_name)
            .unwrap_or_else(|| panic!("missing pin entry for {}", soc_name))
    }

    #[test]
    fn generated_soc_pin_catalog_matches_profile() {
        assert_eq!(
            ALL_SOC_PINS.len(),
            DIGITAL_PIN_PROFILES.len(),
            "generated enum catalog must cover every profile entry"
        );
        assert_eq!(
            PIN_DEFS.len(),
            DIGITAL_PIN_PROFILES.len(),
            "pin definitions must cover every profile entry"
        );

        for pin in ALL_SOC_PINS {
            let pin_def = pin_def_for_soc_pin(*pin);
            let entry = entry_by_soc(pin_def.soc_name);
            assert_eq!(pin_def_by_soc_name(entry.soc_name), Some(pin_def));
            assert_eq!(pin_def.canonical_label, entry.soc_name);
            assert_eq!(pin_def.aliases, entry.aliases);
            assert_eq!(pin_def.header, entry.header);
            assert_eq!(pin_def.physical_pin, entry.physical_pin);
            assert_eq!(pin_def.gpio_num, entry.gpio_num);
            assert_eq!(pin_def.supports_input, entry.supports_input);
            assert_eq!(pin_def.supports_output, entry.supports_output);
        }
    }

    #[test]
    fn describe_pin_exposes_canonical_label_and_aliases() {
        let pin = BoardProvider::describe_pin(SocPin::A27);

        assert_eq!(pin.soc_name, "A27");
        assert_eq!(pin.canonical_label, "A27");
        assert_eq!(
            pin.aliases,
            vec!["blue-led".to_string(), "gpio507".to_string()]
        );
        assert_eq!(pin.header, "onboard");
        assert_eq!(pin.physical_pin, 0);
        assert!(pin.supports_output);
        assert!(!pin.supports_input);
    }

    #[test]
    fn resolve_digital_out_label_allows_a27() {
        let label = BoardProvider::resolve_digital_out_label(SocPin::A27)
            .expect("A27 should resolve for digital output");

        assert_eq!(label, "A27");
    }

    #[test]
    fn resolve_digital_in_and_in_out_reject_a27() {
        assert!(matches!(
            BoardProvider::resolve_digital_in_label(SocPin::A27),
            Err(BoardError::ModeNotSupported)
        ));
        assert!(matches!(
            BoardProvider::resolve_digital_in_out_label(SocPin::A27),
            Err(BoardError::ModeNotSupported)
        ));
    }

    #[test]
    fn bidirectional_pin_resolves_same_canonical_label_for_all_modes() {
        let input = BoardProvider::resolve_digital_in_label(SocPin::B12)
            .expect("B12 should resolve for digital input");
        let output = BoardProvider::resolve_digital_out_label(SocPin::B12)
            .expect("B12 should resolve for digital output");
        let in_out = BoardProvider::resolve_digital_in_out_label(SocPin::B12)
            .expect("B12 should resolve for digital in-out");

        assert_eq!(input, "B12");
        assert_eq!(output, "B12");
        assert_eq!(in_out, "B12");
    }

    #[test]
    fn profile_public_names_are_unique() {
        let mut public_names = BTreeSet::new();

        for entry in DIGITAL_PIN_PROFILES {
            assert!(
                public_names.insert(entry.soc_name),
                "duplicate soc_name '{}'",
                entry.soc_name
            );
            for alias in entry.aliases {
                assert!(
                    public_names.insert(alias),
                    "duplicate public alias '{}'",
                    alias
                );
            }
        }
    }

    #[test]
    fn embedded_resource_payload_keeps_expected_schema_and_primary_label() {
        let payload: JsonValue =
            serde_json::from_str(EMBEDDED_RESOURCES_JSON).expect("embedded payload should parse");
        assert_eq!(payload["schema_version"], 1);
        assert_eq!(
            payload["merge_policies"]["gpio.digital_pins"],
            JsonValue::String("mergeable".to_string())
        );
        let digital_pins = payload["resources"]["gpio"]["digital_pins"]
            .as_array()
            .expect("digital_pins must be an array");
        let a27 = digital_pins
            .iter()
            .find(|entry| entry["label"] == "A27")
            .expect("A27 entry must be embedded");

        assert_eq!(
            a27["aliases"],
            serde_json::json!(["blue-led", "gpio507"]),
            "provider aliases should remain available to raw GPIO lookups"
        );
    }
}
