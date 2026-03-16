use crate::SocPin;

#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DigitalPinProfile {
    pub(crate) soc_name: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) gpio_num: u16,
    pub(crate) value_path: &'static str,
    pub(crate) supports_input: bool,
    pub(crate) supports_output: bool,
    pub(crate) default_active_level: &'static str,
    pub(crate) allow_pull_resistor: bool,
    pub(crate) header: &'static str,
    pub(crate) physical_pin: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PinDef {
    pub(crate) soc_name: &'static str,
    pub(crate) canonical_label: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) gpio_num: u16,
    pub(crate) header: &'static str,
    pub(crate) physical_pin: u8,
    pub(crate) supports_input: bool,
    pub(crate) supports_output: bool,
    pub(crate) default_active_level: &'static str,
    pub(crate) allow_pull_resistor: bool,
}

macro_rules! json_alias_array {
    () => {
        "[]"
    };
    ($first:literal $(, $rest:literal)* $(,)?) => {
        concat!("[\"", $first, "\"" $(, ",\"", $rest, "\"")*, "]")
    };
}

macro_rules! json_pin_entry {
    (
        $variant:ident,
        [$($alias:literal),* $(,)?],
        $value_path:literal,
        $supports_input:literal,
        $supports_output:literal,
        $default_active_level:literal,
        $allow_pull_resistor:literal
    ) => {
        concat!(
            "{\"label\":\"",
            stringify!($variant),
            "\"",
            ",\"aliases\":",
            json_alias_array!($($alias),*),
            ",\"value_path\":\"",
            $value_path,
            "\"",
            ",\"supports_input\":",
            stringify!($supports_input),
            ",\"supports_output\":",
            stringify!($supports_output),
            ",\"default_active_level\":\"",
            $default_active_level,
            "\"",
            ",\"allow_pull_resistor\":",
            stringify!($allow_pull_resistor),
            "}"
        )
    };
}

macro_rules! json_pin_entries {
    (
        $first_variant:ident,
        [$($first_alias:literal),* $(,)?],
        $first_value_path:literal,
        $first_supports_input:literal,
        $first_supports_output:literal,
        $first_default_active_level:literal,
        $first_allow_pull_resistor:literal
        $(
            ;
            $variant:ident,
            [$($alias:literal),* $(,)?],
            $value_path:literal,
            $supports_input:literal,
            $supports_output:literal,
            $default_active_level:literal,
            $allow_pull_resistor:literal
        )*
        $(;)?
    ) => {
        concat!(
            json_pin_entry!(
                $first_variant,
                [$($first_alias),*],
                $first_value_path,
                $first_supports_input,
                $first_supports_output,
                $first_default_active_level,
                $first_allow_pull_resistor
            )
            $(
                ,
                ",",
                json_pin_entry!(
                    $variant,
                    [$($alias),*],
                    $value_path,
                    $supports_input,
                    $supports_output,
                    $default_active_level,
                    $allow_pull_resistor
                )
            )*
        )
    };
}

macro_rules! define_digital_pin_catalog {
    (
        $first_variant:ident {
            aliases: [$($first_alias:literal),* $(,)?],
            gpio_num: $first_gpio_num:literal,
            value_path: $first_value_path:literal,
            supports_input: $first_supports_input:literal,
            supports_output: $first_supports_output:literal,
            default_active_level: $first_default_active_level:literal,
            allow_pull_resistor: $first_allow_pull_resistor:literal,
            header: $first_header:literal,
            physical_pin: $first_physical_pin:literal $(,)?
        }
        $(
            $variant:ident {
                aliases: [$($alias:literal),* $(,)?],
                gpio_num: $gpio_num:literal,
                value_path: $value_path:literal,
                supports_input: $supports_input:literal,
                supports_output: $supports_output:literal,
                default_active_level: $default_active_level:literal,
                allow_pull_resistor: $allow_pull_resistor:literal,
                header: $header:literal,
                physical_pin: $physical_pin:literal $(,)?
            }
        )*
    ) => {
        #[cfg_attr(not(test), allow(dead_code))]
        pub(crate) const DIGITAL_PIN_PROFILES: &[DigitalPinProfile] = &[
            DigitalPinProfile {
                soc_name: stringify!($first_variant),
                aliases: &[$($first_alias),*],
                gpio_num: $first_gpio_num,
                value_path: $first_value_path,
                supports_input: $first_supports_input,
                supports_output: $first_supports_output,
                default_active_level: $first_default_active_level,
                allow_pull_resistor: $first_allow_pull_resistor,
                header: $first_header,
                physical_pin: $first_physical_pin,
            },
            $(
                DigitalPinProfile {
                    soc_name: stringify!($variant),
                    aliases: &[$($alias),*],
                    gpio_num: $gpio_num,
                    value_path: $value_path,
                    supports_input: $supports_input,
                    supports_output: $supports_output,
                    default_active_level: $default_active_level,
                    allow_pull_resistor: $allow_pull_resistor,
                    header: $header,
                    physical_pin: $physical_pin,
                },
            )*
        ];

        pub(crate) const PIN_DEFS: &[PinDef] = &[
            PinDef {
                soc_name: stringify!($first_variant),
                canonical_label: stringify!($first_variant),
                aliases: &[$($first_alias),*],
                gpio_num: $first_gpio_num,
                header: $first_header,
                physical_pin: $first_physical_pin,
                supports_input: $first_supports_input,
                supports_output: $first_supports_output,
                default_active_level: $first_default_active_level,
                allow_pull_resistor: $first_allow_pull_resistor,
            },
            $(
                PinDef {
                    soc_name: stringify!($variant),
                    canonical_label: stringify!($variant),
                    aliases: &[$($alias),*],
                    gpio_num: $gpio_num,
                    header: $header,
                    physical_pin: $physical_pin,
                    supports_input: $supports_input,
                    supports_output: $supports_output,
                    default_active_level: $default_active_level,
                    allow_pull_resistor: $allow_pull_resistor,
                },
            )*
        ];

        pub(crate) const ALL_SOC_PINS: &[SocPin] = &[
            SocPin::$first_variant,
            $(SocPin::$variant,)*
        ];

        #[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
        pub(crate) const EMBEDDED_RESOURCES_JSON: &str = concat!(
            "{\"schema_version\":1,\"resources\":{\"gpio\":{\"digital_pins\":[",
            json_pin_entries!(
                $first_variant,
                [$($first_alias),*],
                $first_value_path,
                $first_supports_input,
                $first_supports_output,
                $first_default_active_level,
                $first_allow_pull_resistor
                $(
                    ;
                    $variant,
                    [$($alias),*],
                    $value_path,
                    $supports_input,
                    $supports_output,
                    $default_active_level,
                    $allow_pull_resistor
                )*
            ),
            "]}}",
            ",\"merge_policies\":{\"gpio.digital_pins\":\"mergeable\"}}"
        );

        pub(crate) fn pin_def_for_soc_pin(pin: SocPin) -> &'static PinDef {
            let soc_name = match pin {
                SocPin::$first_variant => stringify!($first_variant),
                $(SocPin::$variant => stringify!($variant),)*
            };
            find_pin_def_by_soc_name(soc_name)
        }
    };
}

fn find_pin_def_by_soc_name(soc_name: &str) -> &'static PinDef {
    PIN_DEFS
        .iter()
        .find(|pin| pin.soc_name == soc_name)
        .unwrap_or_else(|| panic!("missing pin definition for {}", soc_name))
}

define_digital_pin_catalog! {
    B20 {
        aliases: ["j3:3", "gpio468"],
        gpio_num: 468,
        value_path: "/sys/class/gpio/gpio468/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 3,
    }
    B21 {
        aliases: ["j3:5", "gpio469"],
        gpio_num: 469,
        value_path: "/sys/class/gpio/gpio469/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 5,
    }
    B18 {
        aliases: ["j3:7", "gpio466"],
        gpio_num: 466,
        value_path: "/sys/class/gpio/gpio466/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 7,
    }
    A16 {
        aliases: ["j3:8", "gpio496"],
        gpio_num: 496,
        value_path: "/sys/class/gpio/gpio496/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 8,
    }
    A17 {
        aliases: ["j3:10", "gpio497"],
        gpio_num: 497,
        value_path: "/sys/class/gpio/gpio497/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 10,
    }
    B11 {
        aliases: ["j3:11", "gpio459"],
        gpio_num: 459,
        value_path: "/sys/class/gpio/gpio459/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 11,
    }
    B19 {
        aliases: ["j3:12", "gpio467"],
        gpio_num: 467,
        value_path: "/sys/class/gpio/gpio467/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 12,
    }
    B12 {
        aliases: ["j3:13", "gpio460"],
        gpio_num: 460,
        value_path: "/sys/class/gpio/gpio460/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 13,
    }
    B22 {
        aliases: ["j3:15", "gpio470"],
        gpio_num: 470,
        value_path: "/sys/class/gpio/gpio470/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 15,
    }
    A20 {
        aliases: ["j3:16", "gpio500"],
        gpio_num: 500,
        value_path: "/sys/class/gpio/gpio500/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 16,
    }
    A19 {
        aliases: ["j3:18", "gpio499"],
        gpio_num: 499,
        value_path: "/sys/class/gpio/gpio499/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 18,
    }
    B13 {
        aliases: ["j3:19", "gpio461"],
        gpio_num: 461,
        value_path: "/sys/class/gpio/gpio461/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 19,
    }
    B14 {
        aliases: ["j3:21", "gpio462"],
        gpio_num: 462,
        value_path: "/sys/class/gpio/gpio462/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 21,
    }
    A18 {
        aliases: ["j3:22", "gpio498"],
        gpio_num: 498,
        value_path: "/sys/class/gpio/gpio498/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 22,
    }
    B15 {
        aliases: ["j3:23", "gpio463"],
        gpio_num: 463,
        value_path: "/sys/class/gpio/gpio463/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 23,
    }
    B16 {
        aliases: ["j3:24", "gpio464"],
        gpio_num: 464,
        value_path: "/sys/class/gpio/gpio464/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 24,
    }
    A28 {
        aliases: ["j3:26", "gpio508"],
        gpio_num: 508,
        value_path: "/sys/class/gpio/gpio508/value",
        supports_input: true,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: true,
        header: "J3",
        physical_pin: 26,
    }
    A27 {
        aliases: ["blue-led", "gpio507"],
        gpio_num: 507,
        value_path: "/sys/class/gpio/gpio507/value",
        supports_input: false,
        supports_output: true,
        default_active_level: "active-high",
        allow_pull_resistor: false,
        header: "onboard",
        physical_pin: 0,
    }
}
