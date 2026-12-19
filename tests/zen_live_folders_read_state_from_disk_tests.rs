// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B331 (2026-12-19): backs queue Q1862 readStateFromDisk — original
// ZenLiveFoldersManager.sys.mjs:616. Ground truth: probe b331_probe.js
// 30/30 (cases R1-R4). IN-CLUSTER: the path rides the DONE store_path
// port (Q1861 — the #storePath field).
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{read_state_from_disk, store_path};
use std::cell::RefCell;
use std::rc::Rc;

struct Host {
    seq: Vec<String>,
    ctor_path: String,
    ctor_compression: String,
    ctors: u32,
    loads: u32,
    reads: u32,
    data: u64,
}

impl Host {
    fn new(data: u64) -> Self {
        Self {
            seq: Vec::new(),
            ctor_path: String::new(),
            ctor_compression: String::new(),
            ctors: 0,
            loads: 0,
            reads: 0,
            data,
        }
    }
}

// The seams share ONE RefCell host (lesson 80: independent capture
// legs — the three FnOnce closures each borrow the shared recorder).
fn shared_h(data: u64) -> Rc<RefCell<Host>> {
    Rc::new(RefCell::new(Host::new(data)))
}

fn run(h: &Rc<RefCell<Host>>, path: &str) -> u64 {
    let h1 = Rc::clone(h);
    let h2 = Rc::clone(h);
    let h3 = Rc::clone(h);
    read_state_from_disk(
        path,
        move |p, c| h1.borrow_mut().create_file(p, c),
        move |f| h2.borrow_mut().load_file(f),
        move |f| h3.borrow_mut().read_file_data(f),
    )
}

impl Host {
    fn create_file(&mut self, path: &str, compression: &str) -> u64 {
        self.seq.push("ctor".into());
        self.ctor_path = path.to_string();
        self.ctor_compression = compression.to_string();
        self.ctors += 1;
        7 // the file handle
    }
    fn load_file(&mut self, _file: u64) {
        self.seq.push("load".into());
        self.loads += 1;
    }
    fn read_file_data(&mut self, _file: u64) -> u64 {
        self.seq.push("read".into());
        self.reads += 1;
        self.data
    }
}

// R1: JSONFile ctor — path VERBATIM + compression "lz4" VERBATIM (:619).
#[test]
fn read_state_ctor_args_verbatim() {
    let h = shared_h(0);
    run(&h, "/path/store.json");
    assert_eq!(h.borrow().ctor_path, "/path/store.json");
    assert_eq!(h.borrow().ctor_compression, "lz4");
}

// R2: the order is ctor → load → data-read (:617-623).
#[test]
fn read_state_order_ctor_load_read() {
    let h = shared_h(0);
    run(&h, "p");
    assert_eq!(h.borrow().seq, vec!["ctor", "load", "read"]);
}

// R3: the return is the POST-load file.data (:623).
#[test]
fn read_state_returns_post_load_data() {
    let h = shared_h(12345);
    let out = run(&h, "p");
    assert_eq!(out, 12345);
}

// R4: the file is constructed ONCE per call (:617 — one JSONFile).
#[test]
fn read_state_one_ctor() {
    let h = shared_h(0);
    run(&h, "p");
    assert_eq!(h.borrow().ctors, 1);
}

// R5: load fires EXACTLY once; the data-read fires exactly once too.
#[test]
fn read_state_load_once() {
    let h = shared_h(0);
    run(&h, "p");
    assert_eq!(h.borrow().loads, 1);
    assert_eq!(h.borrow().reads, 1);
}

// R6: IN-CLUSTER — the path rides the DONE store_path port output
// (Q1861 — the #storePath field the ctor consumes).
#[test]
fn read_state_path_from_store_path_port() {
    let path = store_path("/home/user/.zen", "live-folders.json", |a, b| {
        format!("{a}/{b}")
    });
    let h = shared_h(0);
    run(&h, &path);
    assert_eq!(h.borrow().ctor_path, "/home/user/.zen/live-folders.json");
}

// R7: the store_path handle is opaque — any path string rides VERBATIM
// (the empty path still constructs; the "lz4" literal never varies).
#[test]
fn read_state_path_verbatim() {
    let h = shared_h(0);
    run(&h, "");
    assert_eq!(h.borrow().ctor_path, "");
    assert_eq!(h.borrow().ctor_compression, "lz4");
}
