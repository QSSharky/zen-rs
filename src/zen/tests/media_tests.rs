// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::media::ZenMediaCard;
    use crate::toolkit::components::ui_component::DefaultUIComponent;
    use std::sync::Arc;

    #[test]
    fn test_media_card_new() {
        let manager = Arc::new(DefaultUIComponent);
        let window = Arc::new(DefaultUIComponent);
        let browser = Arc::new(DefaultUIComponent);
        let controller = None;

        let card = ZenMediaCard::new(manager, 0, browser, controller);
        assert_eq!(card.element, 0);
    }

    #[test]
    fn test_media_card_is_sharing() {
        let manager = Arc::new(DefaultUIComponent);
        let window = Arc::new(DefaultUIComponent);
        let browser = Arc::new(DefaultUIComponent);
        let controller = None;

        let card = ZenMediaCard::new(manager, 0, browser, controller);
        assert!(card.is_sharing());
    }

    #[test]
    fn test_media_card_should_be_visible() {
        let manager = Arc::new(DefaultUIComponent);
        let window = Arc::new(DefaultUIComponent);
        let browser = Arc::new(DefaultUIComponent);
        let controller = None;

        let card = ZenMediaCard::new(manager, 0, browser, controller);
        assert!(card.should_be_visible());
    }

    #[test]
    fn test_media_card_update_metadata() {
        let manager = Arc::new(DefaultUIComponent);
        let window = Arc::new(DefaultUIComponent);
        let browser = Arc::new(DefaultUIComponent);
        let controller = None;

        let mut card = ZenMediaCard::new(manager, 0, browser, controller);
        card.update_metadata();
    }

    #[test]
    fn test_media_card_format_seconds_to_time() {
        let manager = Arc::new(DefaultUIComponent);
        let window = Arc::new(DefaultUIComponent);
        let browser = Arc::new(DefaultUIComponent);
        let controller = None;

        let card = ZenMediaCard::new(manager, 0, browser, controller);
        assert_eq!(card.format_seconds_to_time(100.0), "01:40");
    }
}
