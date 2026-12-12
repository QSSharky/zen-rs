// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::folders::folder_component::ZenFolderComponent;

    #[test]
    fn test_folder_component_new() {
        let component = ZenFolderComponent::new();
        assert_eq!(component.markup, "");
    }
}