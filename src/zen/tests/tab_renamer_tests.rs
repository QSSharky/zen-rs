// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::tabs::tab_renamer::ZenTabRenamer;

    #[test]
    fn test_tab_renamer_new() {
        let renamer = ZenTabRenamer::new();
        assert!(renamer.edited.is_none());
    }

    #[tokio::test]
    async fn test_tab_renamer_start() {
        let mut renamer = ZenTabRenamer::new();
        renamer.start("some_event");
    }

    #[tokio::test]
    async fn test_tab_renamer_on_key_down_enter() {
        let mut renamer = ZenTabRenamer::new();
        renamer.current_text = "New Name".to_string();
        renamer.on_key_down("Enter").await;
        assert_eq!(renamer.edited, Some("New Name".to_string()));
    }

    #[tokio::test]
    async fn test_tab_renamer_on_key_down_escape() {
        let mut renamer = ZenTabRenamer::new();
        renamer.current_text = "New Name".to_string();
        renamer.on_key_down("Escape").await;
        assert!(renamer.edited.is_none());
    }

    #[test]
    fn test_tab_renamer_halt() {
        let mut renamer = ZenTabRenamer::new();
        renamer.halt("some_event");
    }

    #[test]
    fn test_tab_renamer_cancel() {
        let mut renamer = ZenTabRenamer::new();
        renamer.edited = Some("Old Name".to_string());
        renamer.cancel();
        assert!(renamer.edited.is_none());
    }
}