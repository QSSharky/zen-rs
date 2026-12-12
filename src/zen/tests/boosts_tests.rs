// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::boosts::{ZenBoost, read_boost_data, get_boost_host};
    use serde_json::json;

    #[test]
    fn test_new_boost() {
        let boost = ZenBoost::new();
        assert_eq!(boost.color_enabled, false);
        assert_eq!(boost.hue_deg, 0.0);
    }

    #[test]
    fn test_read_boost_data() {
        let data = json!({
            "enableColorBoost": true,
            "autoTheme": false,
            "smartInvert": true,
            "dotAngleDeg": 45.0,
            "saturation": 1.5,
            "brightness": 2.0,
            "contrast": 1.2,
            "secondaryDotAngleDegDelta": 10.0,
            "fontFamily": "Arial",
            "textCaseOverride": "uppercase",
            "zapSelectors": ["#zap1", "#zap2"],
            "focusSelectors": ["#focus1"],
            "customCSS": ".test { color: red; }"
        });

        let boost = read_boost_data(&data).unwrap();
        assert!(boost.color_enabled);
        assert!(boost.smart_invert);
        assert_eq!(boost.hue_deg, 45.0);
        assert_eq!(boost.saturation, 1.5);
        assert_eq!(boost.brightness, 2.0);
        assert_eq!(boost.contrast, 1.2);
        assert_eq!(boost.complementary_rotation, 10.0);
    }

    #[test]
    fn test_get_boost_host() {
        let host = get_boost_host("https://example.com/path");
        assert_eq!(host, "https://example.com/path");
    }
}
