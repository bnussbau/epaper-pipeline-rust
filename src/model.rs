use crate::data::{ModelCss, ModelData};
use crate::ProcessingError;
use std::str::FromStr;

macro_rules! models {
    ($($variant:ident => $value:literal),* $(,)?) => {
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Model {
            $($variant),*
        }

        impl Model {
            pub const ALL: &'static [Model] = &[$(Model::$variant),*];

            pub fn value(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),*
                }
            }
        }

        impl FromStr for Model {
            type Err = ProcessingError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($value => Ok(Self::$variant),)*
                    _ => Err(ProcessingError::new(format!("Unknown model '{value}'"))),
                }
            }
        }
    };
}

models! {
    TRMNL_OG => "trmnl_og",
    TRMNL_OG_2BIT => "trmnl_og_2bit",
    TRMNL_X => "trmnl_x",
    TRMNL_OG_BWRY => "trmnl_og_bwry",
    AMAZON_KINDLE_2024 => "amazon_kindle_2024",
    AMAZON_KINDLE_PAPERWHITE_6TH_GEN => "amazon_kindle_paperwhite_6th_gen",
    AMAZON_KINDLE_PAPERWHITE_7TH_GEN => "amazon_kindle_paperwhite_7th_gen",
    INKPLATE_10 => "inkplate_10",
    AMAZON_KINDLE_7 => "amazon_kindle_7",
    INKY_IMPRESSION_7_3 => "inky_impression_7_3",
    KOBO_LIBRA_2 => "kobo_libra_2",
    AMAZON_KINDLE_OASIS_2 => "amazon_kindle_oasis_2",
    KOBO_AURA_ONE => "kobo_aura_one",
    KOBO_AURA_HD => "kobo_aura_hd",
    INKY_IMPRESSION_13_3 => "inky_impression_13_3",
    M5_PAPER_S3 => "m5_paper_s3",
    AMAZON_KINDLE_SCRIBE => "amazon_kindle_scribe",
    SEEED_E1001 => "seeed_e1001",
    SEEED_E1002 => "seeed_e1002",
    WAVESHARE_4_26 => "waveshare_4_26",
    WAVESHARE_7_5_BW => "waveshare_7_5_bw",
    GENERIC_16_9 => "generic_16_9",
    PALMA => "palma",
    ONYX_BOOX_GO_7 => "onyx_boox_go_7",
    KOBO_GLO => "kobo_glo",
    WAVESHARE_7_5_BWR => "waveshare_7_5_bwr",
    WAVESHARE_7_5_BWRY => "waveshare_7_5_bwry",
    ONXY_BOOX_NOVA_AIR_C => "onxy_boox_nova_air_c",
    XTEINK_X4 => "xteink_x4",
    NOOK_SIMPLE_TOUCH => "nook_simple_touch",
    KOBO_SAGE => "kobo_sage",
    AMAZON_KINDLE_VOYAGE => "amazon_kindle_voyage",
    INKPLATE_5_2 => "inkplate_5_2",
    RASPBERRY_PI_TOUCH_2 => "raspberry_pi_touch_2",
    ED133UT2 => "ed133ut2",
    AVALUE_EPD_42S => "avalue_epd_42s",
    KOBO_TOUCH => "kobo_touch",
    KOBO_FORMA => "kobo_forma",
    OPENFRAME => "openframe",
    AMAZON_KINDLE_PAPERWHITE_SIGNATURE_11TH_GEN => "amazon_kindle_paperwhite_signature_11th_gen",
    INKPLATE_6_PLUS => "inkplate_6_plus",
    KOBO_AURA_H2O_2 => "kobo_aura_h2o_2",
    PLAYDATE => "playdate",
    TIDBYT => "tidbyt",
    INKPLATE_6_COLOR => "inkplate_6_color",
    SEEED_E1003 => "seeed_e1003",
    SEEED_E1004 => "seeed_e1004",
    ONYX_BOOX_POKE_5 => "onyx_boox_poke_5",
    REMARKABLE_PAPER_2 => "remarkable_paper_2",
    META_PORTAL => "meta_portal",
    BYOD_CUSTOM => "byod_custom",
    WAVESHARE_5_8_BW => "waveshare_5_8_bw",
    INKPLATE_13_SPECTRA => "inkplate_13_spectra",
    TCL_NXTPAPER_14 => "tcl_nxtpaper_14",
    KOBO_LIBRA_COLOR => "kobo_libra_color",
    XTEINK_X3 => "xteink_x3",
    SEEED_STICKY => "seeed_sticky",
    ONYX_BOOX_GO_10_3_LUMI => "onyx_boox_go_10_3_lumi",
    VESTABOARD => "vestaboard",
    KOBO_CLARA_2E => "kobo_clara_2e",
    JOAN_13 => "joan_13",
    OG => "og",
    OG_PNG => "og_png",
    OG_BMP => "og_bmp",
    OG_PLUS => "og_plus",
    OG_BWRY => "og_bwry",
    V2 => "v2",
}

impl Model {
    /// JSON name after resolving legacy aliases (`OG` and `TRMNL_OG` both read `og_png`).
    pub fn resolved_name(self) -> &'static str {
        match self {
            Self::OG | Self::TRMNL_OG => "og_png",
            Self::TRMNL_OG_2BIT => "og_plus",
            Self::TRMNL_OG_BWRY => "og_bwry",
            Self::TRMNL_X => "v2",
            other => other.value(),
        }
    }

    pub fn get_data(self) -> ModelData {
        ModelData::get_by_name(self.resolved_name()).unwrap_or_else(|error| {
            panic!("embedded models.json is missing {}: {error}", self.value())
        })
    }

    pub fn get_label(self) -> String {
        self.get_data().label
    }

    pub fn get_description(self) -> String {
        self.get_data().description
    }

    pub fn get_width(self) -> i32 {
        self.get_data().width
    }

    pub fn get_height(self) -> i32 {
        self.get_data().height
    }

    pub fn get_colors(self) -> i32 {
        self.get_data().colors
    }

    pub fn get_bit_depth(self) -> i32 {
        self.get_data().bit_depth
    }

    pub fn get_scale_factor(self) -> f64 {
        self.get_data().scale_factor
    }

    pub fn get_rotation(self) -> i32 {
        self.get_data().rotation
    }

    pub fn get_mime_type(self) -> String {
        self.get_data().mime_type
    }

    pub fn get_offset_x(self) -> i32 {
        self.get_data().offset_x
    }

    pub fn get_offset_y(self) -> i32 {
        self.get_data().offset_y
    }

    pub fn get_kind(self) -> String {
        self.get_data().kind
    }

    pub fn get_palette_ids(self) -> Vec<String> {
        self.get_data().palette_ids
    }

    pub fn get_default_palette_id(self) -> Option<String> {
        self.get_data().default_palette_id
    }

    pub fn get_css(self) -> Option<ModelCss> {
        self.get_data().css
    }

    /// Enum variants whose wire value is present in `models.json` for `kind`, in declaration order.
    pub fn get_by_kind(kind: &str) -> Vec<Self> {
        let names: Vec<String> = ModelData::get_by_kind(kind)
            .into_iter()
            .map(|model| model.name)
            .collect();
        Self::ALL
            .iter()
            .copied()
            .filter(|model| names.iter().any(|name| name == model.value()))
            .collect()
    }

    pub fn get_trmnl_models() -> Vec<Self> {
        Self::get_by_kind("trmnl")
    }

    pub fn get_kindle_models() -> Vec<Self> {
        Self::get_by_kind("kindle")
    }

    pub fn get_byod_models() -> Vec<Self> {
        Self::get_by_kind("byod")
    }
}
