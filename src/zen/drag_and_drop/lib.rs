// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::toolkit::components::ui_component::ZenUIComponent;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct DragData {
    pub should_drop_into_collapsed_tab_group: bool,
    pub anim_drop_element_index: usize,
    pub drop_element: Option<String>,
    pub drop_before: bool,
}

pub struct DropLandingRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub struct ZenDragAndDrop {
    pub is_drag_image_essential: bool,
    pub drop_landing_armed: bool,
    pub drag_images: Vec<Arc<dyn ZenUIComponent>>,
    pub drop_landing_rects: Vec<DropLandingRect>,
    pub drag_image_opacity: f32,
}

impl ZenDragAndDrop {
    pub fn new() -> Self {
        Self {
            is_drag_image_essential: true,
            drop_landing_armed: false,
            drag_images: Vec::new(),
            drop_landing_rects: Vec::new(),
            drag_image_opacity: 1.0,
        }
    }

    pub fn get_drag_image_opacity(&self) -> f32 {
        self.drag_image_opacity
    }

    pub fn drop_landing_armed(&self) -> bool {
        self.drop_landing_armed
    }

    pub fn drag_images(&self) -> Vec<Arc<dyn ZenUIComponent>> {
        self.drag_images.clone()
    }

    pub fn on_drag_start(&mut self, opacity: f32) {
        self.drag_image_opacity = opacity;
    }

    pub fn on_drag_end(&mut self) {
        self.drop_landing_armed = false;
        self.drag_image_opacity = 1.0;
    }

    pub fn arm_drop_landing(&mut self, armed: bool) {
        self.drop_landing_armed = armed;
    }

    pub fn add_drag_image(&mut self, image: Arc<dyn ZenUIComponent>) {
        self.drag_images.push(image);
    }

    pub fn add_drop_landing_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.drop_landing_rects.push(DropLandingRect {
            x,
            y,
            width: w,
            height: h,
        });
    }

    pub fn take_drop_landing_rects(&mut self) -> Vec<DropLandingRect> {
        std::mem::take(&mut self.drop_landing_rects)
    }

    pub fn essential_tile_rect(&self, _event: &str, _dragged_tab: &str) -> (i32, i32) {
        // Mocked
        (100, 100)
    }

    pub fn make_drag_image_non_essential(&mut self, _event: &str) {
        self.is_drag_image_essential = false;
        // Mocked logic for updating clones
    }

    pub fn drag_image_clones(&self, _dragged_tab: &str) -> Vec<(String, String, String)> {
        // Mocked
        vec![(
            "wrapper".to_string(),
            "tab".to_string(),
            "source".to_string(),
        )]
    }
}
